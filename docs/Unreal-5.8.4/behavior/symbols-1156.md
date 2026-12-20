# Записи 1155001–1156000

[По модулям](README.md) · [Предыдущий том](symbols-1155.md) · [Следующий том](symbols-1157.md)

<a id="sym-1155001"></a>

## Trace_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 197 · prototype

```
UBA_API uba::Trace * Trace_Create(const uba::tchar * name,const uba::tchar * channel=TC ("Default"))
```

Комментарий исходника

```
Trace (automatically created by session if not provided)
```

<a id="sym-1155002"></a>

## Trace_TaskBegin

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 198 · prototype

```
UBA_API uba::u32 Trace_TaskBegin(uba::Trace * trace,const uba::tchar * description,const uba::tchar * details,uba::u32 color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155003"></a>

## Trace_TaskHint

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 199 · prototype

```
UBA_API void Trace_TaskHint(uba::Trace * trace,uba::u32 taskId,const uba::tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155004"></a>

## Trace_TaskEnd

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 200 · prototype

```
UBA_API void Trace_TaskEnd(uba::Trace * trace,uba::u32 taskId,bool success)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155005"></a>

## Trace_UpdateStatus

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 201 · prototype

```
UBA_API void Trace_UpdateStatus(uba::Trace * trace,uba::u32 statusRow,uba::u32 statusColumn,const uba::tchar * statusText,uba::LogEntryType statusType,const uba::tchar * statusLink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155006"></a>

## Trace_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 202 · prototype

```
UBA_API void Trace_Destroy(uba::Trace * trace,const uba::tchar * writeFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155007"></a>

## Trace_SetGlobal

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 203 · prototype

```
UBA_API void Trace_SetGlobal(uba::Trace * trace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155008"></a>

## Uba_SetCustomAssertHandler

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 207 · prototype

```
UBA_API void Uba_SetCustomAssertHandler(Uba_CustomAssertHandler * handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155009"></a>

## Uba_FindImports

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 210 · prototype

```
UBA_API void Uba_FindImports(const uba::tchar * binary,ImportFunc * func,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155010"></a>

## Uba_GetExclusiveAccess

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 212 · prototype

```
UBA_API bool Uba_GetExclusiveAccess(const uba::tchar * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155011"></a>

## Uba_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 215 · prototype

```
UBA_API void * Uba_Create(const uba::tchar * configFile)
```

Комментарий исходника

```
High level interface using config file instead. Uses scheduler under the hood
```

<a id="sym-1155012"></a>

## Uba_RunProcess

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 216 · prototype

```
UBA_API uba::u32 Uba_RunProcess(void * uba,const uba::tchar * app,const uba::tchar * args,const uba::tchar * workDir,const uba::tchar * desc,void * userData,ProcessHandle_ExitCallback * exit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155013"></a>

## Uba_RegisterNewFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 217 · prototype

```
UBA_API void Uba_RegisterNewFile(void * uba,const uba::tchar * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155014"></a>

## Uba_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 218 · prototype

```
UBA_API void Uba_Destroy(void * uba)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155015"></a>

## CreateCallbackLogWriter

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 222 · prototype

```
UBA_API uba::LogWriter * CreateCallbackLogWriter(uba::CallbackLogWriter::BeginScopeCallback begin,uba::CallbackLogWriter::EndScopeCallback end,uba::CallbackLogWriter::LogCallback log)
```

Комментарий исходника

```
DEPRECATED, don't use
```

<a id="sym-1155016"></a>

## DestroyCallbackLogWriter

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 223 · prototype

```
UBA_API void DestroyCallbackLogWriter(uba::LogWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155017"></a>

## DestroyProcessHandle

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 224 · prototype

```
UBA_API void DestroyProcessHandle(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155018"></a>

## RootPaths_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 225 · prototype

```
UBA_API uba::RootPaths * RootPaths_Create(uba::LogWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155019"></a>

## RootPaths_RegisterRoot

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 226 · prototype

```
UBA_API bool RootPaths_RegisterRoot(uba::RootPaths * rootPaths,const uba::tchar * path,bool includeInKey,uba::u8 id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155020"></a>

## RootPaths_RegisterSystemRoots

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 227 · prototype

```
UBA_API bool RootPaths_RegisterSystemRoots(uba::RootPaths * rootPaths,uba::u8 startId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155021"></a>

## RootPaths_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 228 · prototype

```
UBA_API void RootPaths_Destroy(uba::RootPaths * rootPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155022"></a>

## CacheClient_WriteToCache

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 229 · prototype

```
UBA_API bool CacheClient_WriteToCache(uba::CacheClient * cacheClient,uba::RootPaths * rootPaths,uba::u32 bucket,const uba::ProcessHandle * process,const uba::u8 * inputs,uba::u32 inputsSize,const uba::u8 * outputs,uba::u32 outputsSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155023"></a>

## CacheClient_FetchFromCache

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 230 · prototype

```
UBA_API uba::u32 CacheClient_FetchFromCache(uba::CacheClient * cacheClient,uba::RootPaths * rootPaths,uba::u32 bucket,const uba::ProcessStartInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155024"></a>

## CacheClient_FetchFromCache2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 231 · prototype

```
UBA_API uba::CacheResult * CacheClient_FetchFromCache2(uba::CacheClient * cacheClient,uba::RootPaths * rootPaths,uba::u32 bucket,const uba::ProcessStartInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155025"></a>

## uba::ShouldForceRunLocally

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaChromiumWorkarounds.h, строка 25 · function

```
bool uba::ShouldForceRunLocally(const TString & description)
```

AST с фрагментами · строки 25–77

```
27 Объявляет — static const StringView forceRunLocally[] = { // Requires three bug fixes in Wine TCV("color_data.cc"), TCV("tracing_service_idl.h"), TCV("elevation_service_idl.h"), TCV("dxcetw.h"), TCV("updater_idl.h"), TCV("updater_internal_idl.h"), TCV("updater_legacy_idl.h"), TCV("at_rule_descriptors.cc"), TCV("css_value_keywords.cc"), TCV("css_property_names.cc"), TCV("acls.stamp"), // Heavy steps, don't schedule on slow machine
			TCV("eslint.config.mjs"),

			// Crazy much traffic, lots of files.. runs much faster locally
			TCV("generated_resources__strings_grit.d.stamp"),
			TCV("components_strings__strings_grit.d.stamp"),

			#if PLATFORM_LINUX
			TCV("v8_context_snapshot.bin"), // Requires glibc 2.38 and Epic's horde farm uses AWS AL2023 #endif // TMP FOR AOSP TCV("m.trusty_security_vm_x86_64.elf_.generato trusty_security..."), // Takes a very long time TCV("m.i18n.module.intra.core.api.stubs.source_android_common...."), // Takes a very long time TCV("m.art.module.intra.core.api.stubs.source_android_common.m..."), // Takes a very long time TCV("m.UserDictionaryProvider_android_common.dexpreopt.UserDic..."), // Ran remotely at end and hung TCV("m.EasterEgg_android_common.dexpreopt.EasterEg package.inv..."), // Ran remotely at end and hung TCV("g.java.java platformprotos.jar"), };
62 Перебор — for (StringView str : forceRunLocally)
63   Если (description == str.data)
64     Возвращает true
66 Объявляет — StringView sv(description);
67 Если (sv.EndsWith(TCV(".css.js")))
68   Возвращает true
69 Если (sv.EndsWith(TCV("_ts.json")))
70   Возвращает true
73 Если (sv.StartsWith(TCV("solin ")) || sv.StartsWith(TCV("lin ")) || sv.StartsWith(TCV("alin ")))
74   Возвращает true
76 Возвращает false
```

<a id="sym-1155026"></a>

## uba::GetPriorityWeight

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaChromiumWorkarounds.h, строка 84 · function

```
double uba::GetPriorityWeight(const StringPool & stringPool,const NinjaBuildEdge & edge)
```

AST · строки 84–126

```
86 Если (edge.outputs.empty())
87   Возвращает 0.0
89 Объявляет — CharStringView ruleName = stringPool.GetString(edge.ruleName);
90 Объявляет — CharStringView firstOutput = stringPool.GetString(edge.outputs[0]);
92 Объявляет — const char* baseStart = firstOutput.data;
93 Цикл — for (u32 i = 0; i < firstOutput.length; ++i)
94   Если (firstOutput.data[i] == '/' || firstOutput.data[i] == '\\')
95     Записывает в baseStart значение firstOutput.data + i + 1
96 Объявляет — u32 baseLen = u32(firstOutput.data + firstOutput.length - baseStart);
98 Объявляет — auto ruleIs = [&](const char* r, u32 rLen) { return ruleName.length == rLen && memcmp(ruleName.data, r, rLen) == 0; };
102 Объявляет — auto baseIs = [&](const char* b, u32 bLen) { return baseLen == bLen && memcmp(baseStart, b, bLen) == 0; };
107 Операция — #define UBA_RULE_IS(r) ruleIs(r, u32(sizeof(r) - 1))
108 Операция — #define UBA_BASE_IS(b) baseIs(b, u32(sizeof(b) - 1))
110 Объявляет — constexpr double Critical = 1e8;
111 Объявляет — constexpr double Expensive = 1e6;
113 Если (UBA_RULE_IS("g.java.java"))
115   Если (UBA_BASE_IS("BluetoothLib.jar"))
115     Возвращает Critical
116   Если (UBA_BASE_IS("platformprotos.jar"))
116     Возвращает Critical
120 Если (UBA_RULE_IS("g.java.kotlin"))
121   Возвращает Expensive
123 Операция — #undef UBA_RULE_IS
124 Операция — #undef UBA_BASE_IS
125 Возвращает 0.0
```

<a id="sym-1155027"></a>

## uba::GetPriorityWeight::__anoned0fbc340102

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaChromiumWorkarounds.h, строка 99 · function

```
uba::GetPriorityWeight::__anoned0fbc340102(const char* r, u32 rLen)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&]
100 Возвращает ruleName.length == rLen && memcmp(ruleName.data, r, rLen) == 0
```

<a id="sym-1155028"></a>

## uba::GetPriorityWeight::__anoned0fbc340202

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaChromiumWorkarounds.h, строка 103 · function

```
uba::GetPriorityWeight::__anoned0fbc340202(const char* b, u32 bLen)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&]
104 Возвращает baseLen == bLen && memcmp(baseStart, b, bLen) == 0
```

<a id="sym-1155029"></a>

## uba::NinjaLogIndex::Load

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 56 · prototype

```
bool uba::NinjaLogIndex::Load(Logger & logger,StringView ninjaDir,StringView workingDir)
```

Комментарий исходника

```
Parse .ninja_log and .ninja_deps from ninjaDir. Missing files are treated
as "no prior build" and return true with empty maps — not an error.
Paths in the log are stored relative to workingDir; we resolve them
against workingDir to get absolute paths before hashing.
```

<a id="sym-1155030"></a>

## uba::NinjaDepsLog::NinjaDepsLog

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 72 · prototype

```
uba::NinjaDepsLog::NinjaDepsLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155031"></a>

## uba::NinjaDepsLog::~NinjaDepsLog

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 73 · prototype

```
uba::NinjaDepsLog::~NinjaDepsLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155032"></a>

## uba::NinjaDepsLog::Init

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 77 · prototype

```
void uba::NinjaDepsLog::Init(StringView workingDir,u64 buildStartTime)
```

Комментарий исходника

```
Call before any RecordResult calls.
workingDir must end with a path separator.
```

<a id="sym-1155033"></a>

## uba::NinjaDepsLog::RegisterOutputs

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 82 · prototype

```
void uba::NinjaDepsLog::RegisterOutputs(const ProcessHandle & handle)
```

Комментарий исходника

```
Add handle.GetTrackedOutputs() to cross-edge written-set. MUST be
called synchronously from the exit callback before any async
RecordResult dispatch — producer-before-consumer ordering relies on it.
```

<a id="sym-1155034"></a>

## uba::NinjaDepsLog::RegisterStaticOutput

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 88 · prototype

```
void uba::NinjaDepsLog::RegisterStaticOutput(StringView absPath)
```

Комментарий исходника

```
Register one statically-declared edge output (absolute path) into the
cross-edge set. Called from EnqueueCommands BEFORE any edge runs, so
the set is complete the moment RecordResult executes — independent of
run order, cache state, or partial-build failures.
```

<a id="sym-1155035"></a>

## uba::NinjaDepsLog::FilterDepsForOutputs

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 92 · prototype

```
void uba::NinjaDepsLog::FilterDepsForOutputs(Logger & logger)
```

Комментарий исходника

```
Walk kept deps records and drop dep_ids whose path is in m_outputKeys.
Belt-and-braces for anything that slipped past the per-call filter.
```

<a id="sym-1155036"></a>

## uba::NinjaDepsLog::RecordResult

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 103 · prototype

```
void uba::NinjaDepsLog::RecordResult(Logger & logger,const ProcessHandle & handle,const tchar * primaryOutputAbsPath=nullptr,bool restat=false,u64 cmdHashOverride=0)
```

Комментарий исходника

```
Record deps + timing for a successful process (exit code == 0).
primaryOutputAbsPath, when non-null, is the edge's declared primary
output (use it to avoid keying off a sidecar like .pdb / .rc.res.d).
restat=true (rule has restat=1 / phony_output): mtime stored as Now()
so a no-op rerun doesn't dirty-mark the edge next run.
cmdHashOverride, non-zero: stored verbatim; otherwise we hash
si.arguments. Callers know the pre-Expand command; arguments here may
be post-Expand (sh -c "..."), so the override avoids coupling the log
format to Expand()'s transformations.
```

<a id="sym-1155037"></a>

## uba::NinjaDepsLog::Save

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 109 · prototype

```
bool uba::NinjaDepsLog::Save(Logger & logger,StringView ninjaDir)
```

Комментарий исходника

```
ninjaDir must end with a path separator.
```

<a id="sym-1155038"></a>

## uba::NinjaDepsLog::GetOrAddPath

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 113 · prototype

```
u32 uba::NinjaDepsLog::GetOrAddPath(StringView absPath)
```

Комментарий исходника

```
Returns the path ID; writes a path record to m_pathBuf if new.
```

<a id="sym-1155039"></a>

## uba::NinjaDepsLog::MakeRelative

Source/Programs/UnrealBuildAccelerator/Ninja/Private/UbaNinjaDepsLog.h, строка 116 · prototype

```
void uba::NinjaDepsLog::MakeRelative(StringBufferBase & out,StringView absPath) const
```

Комментарий исходника

```
Strip m_workingDir prefix from absPath if present; otherwise copy as-is.
```

<a id="sym-1155040"></a>

## uba::ResolveNinjaDir

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaBuild.h, строка 17 · prototype

```
void uba::ResolveNinjaDir(StringBufferBase & out,const tchar * ninjaFile,StringView workingDir)
```

Комментарий исходника

```
Absolute directory of the ninja file (trailing sep). Falls back to workingDir.
```

<a id="sym-1155041"></a>

## uba::ParseNinjaFile

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaBuild.h, строка 49 · prototype

```
bool uba::ParseNinjaFile(LoggerWithWriter & logger,NinjaParser & parser,const tchar * ninjaFile,const Vector<TString> & specifiedTargets,NinjaParseState & outState,const tchar * buildRoot=nullptr)
```

Комментарий исходника

```
Phase 1: intern target IDs, register edge-parsed callback, parse the ninja file.
Safe to run on a background thread.
`buildRoot` is the anchor for relative paths inside the file (ninja's
cwd-at-invocation / `-C dir`). Null defaults to the ninja file's own dir,
only correct when those coincide (`-C out/Default` for chromium/llvm).
```

<a id="sym-1155042"></a>

## uba::EnqueueCommands

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaBuild.h, строка 94 · prototype

```
bool uba::EnqueueCommands(const EnqueueCommandsContext & context)
```

Комментарий исходника

```
Phase 2: BFS target selection, output cleaning, weight computation, scheduler enqueue.
checkUpToDate=false: skip mtime check, enqueue every needed edge.
verbose: print `[N/total] <command>` per edge (matches `ninja -v`).
toolCommands: mimics `ninja -t commands` then returns without scheduling.
```

<a id="sym-1155043"></a>

## uba::TokenSpan::empty

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 41 · function

```
bool uba::TokenSpan::empty() const
```

Результат определяет оператор == для левого операнда count и правого операнда 0.

AST · строки 41–41

```
41 Возвращает count == 0
```

<a id="sym-1155044"></a>

## uba::TokenSpan::size

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 42 · function

```
u32 uba::TokenSpan::size() const
```

AST · строки 42–42

```
42 Возвращает count
```

<a id="sym-1155045"></a>

## uba::TokenSpan::operator []

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 43 · function

```
const u32 & uba::TokenSpan::operator [](u32 i) const
```

Возвращает результат индексирования tokens значением i. Проверка допустимости индекса внутри оператора [] зависит от типа tokens.

Границы Ctags · строки 43–43

```
43 Возвращает tokens[i]
```

<a id="sym-1155046"></a>

## uba::TokenSpan::data

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 44 · function

```
const u32 * uba::TokenSpan::data() const
```

AST · строки 44–44

```
44 Возвращает tokens
```

<a id="sym-1155047"></a>

## uba::TokenSpan::begin

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 45 · function

```
const u32 * uba::TokenSpan::begin() const
```

AST · строки 45–45

```
45 Возвращает tokens
```

<a id="sym-1155048"></a>

## uba::TokenSpan::end

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 46 · function

```
const u32 * uba::TokenSpan::end() const
```

AST · строки 46–46

```
46 Возвращает tokens + count
```

<a id="sym-1155049"></a>

## uba::NinjaBuildEdge::NinjaBuildEdge

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 51 · prototype

```
uba::NinjaBuildEdge::NinjaBuildEdge()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1155050"></a>

## uba::NinjaBuildEdge::NinjaBuildEdge

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 52 · prototype

```
uba::NinjaBuildEdge::NinjaBuildEdge(NinjaBuildEdge &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1155051"></a>

## uba::NinjaParser::NinjaParser

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 117 · prototype

```
uba::NinjaParser::NinjaParser(MemoryBlock & memoryBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155052"></a>

## uba::NinjaParser::~NinjaParser

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 118 · prototype

```
uba::NinjaParser::~NinjaParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155053"></a>

## uba::NinjaParser::Parse

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 124 · prototype

```
bool uba::NinjaParser::Parse(Logger & logger,const tchar * filename,const tchar * buildRoot=nullptr)
```

Комментарий исходника

```
`buildRoot` anchors subninja/include resolution (ninja's cwd-at-invocation
or `-C dir`). Null defaults to the file's own dir, only correct when
they coincide (`-C out/Default` for chromium/llvm; wrong for Android
`-f out/combined.ninja` from android root).
```

<a id="sym-1155054"></a>

## uba::NinjaParser::SetEdgeParsedCallback

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 126 · function

```
void uba::NinjaParser::SetEdgeParsedCallback(EdgeParsedCallback callback,void * userData)
```

AST · строки 126–130

```
128 Записывает в m_edgeParsedCallback значение callback
129 Записывает в m_edgeCallbackUserData значение userData
```

<a id="sym-1155055"></a>

## uba::NinjaParser::GetRules

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 132 · function

```
const Vector<NinjaRule> & uba::NinjaParser::GetRules() const
```

Границы Ctags · строки 132–132

```
132 Возвращает m_rules
```

<a id="sym-1155056"></a>

## uba::NinjaParser::GetEdges

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 133 · function

```
const Vector<NinjaBuildEdge> & uba::NinjaParser::GetEdges() const
```

Границы Ctags · строки 133–133

```
133 Возвращает m_edges
```

<a id="sym-1155057"></a>

## uba::NinjaParser::GetVariables

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 134 · function

```
const UnorderedMap<u32,u32> & uba::NinjaParser::GetVariables() const
```

Границы Ctags · строки 134–134

```
134 Возвращает m_globalVars
```

<a id="sym-1155058"></a>

## uba::NinjaParser::GetDefaults

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 135 · function

```
const Vector<u32> & uba::NinjaParser::GetDefaults() const
```

Границы Ctags · строки 135–135

```
135 Возвращает m_defaults
```

<a id="sym-1155059"></a>

## uba::NinjaParser::GetRuleMap

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 136 · function

```
const UnorderedMap<u32,u32> & uba::NinjaParser::GetRuleMap() const
```

Границы Ctags · строки 136–136

```
136 Возвращает m_ruleMap
```

<a id="sym-1155060"></a>

## uba::NinjaParser::GetPools

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 137 · function

```
const Vector<NinjaPool> & uba::NinjaParser::GetPools() const
```

Границы Ctags · строки 137–137

```
137 Возвращает m_pools
```

<a id="sym-1155061"></a>

## uba::NinjaParser::GetStringPool

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 138 · function

```
const StringPool & uba::NinjaParser::GetStringPool() const
```

Границы Ctags · строки 138–138

```
138 Возвращает m_stringPool
```

<a id="sym-1155062"></a>

## uba::NinjaParser::ExpandCommand

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 141 · prototype

```
void uba::NinjaParser::ExpandCommand(const NinjaBuildEdge & edge,Vector<char> & out,Vector<char> & tempBuffer)
```

Комментарий исходника

```
Expands directly into `out` (no per-call allocations).
```

<a id="sym-1155063"></a>

## uba::NinjaParser::ExpandVariables

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 142 · prototype

```
void uba::NinjaParser::ExpandVariables(const char * str,u32 len,Vector<char> & out,const UnorderedMap<u32,u32> * edgeVars=nullptr,u32 scopeId=0,u32 skipVarId=StringId_Empty,bool shellEscapeDollarSpace=false,const EdgeSpecialVars * specials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155064"></a>

## uba::NinjaParser::GetParseTimeMs

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 144 · function

```
u64 uba::NinjaParser::GetParseTimeMs() const
```

AST · строки 144–144

```
144 Возвращает m_parseTimeMs
```

<a id="sym-1155065"></a>

## uba::NinjaParser::GetLineCount

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 145 · function

```
u32 uba::NinjaParser::GetLineCount() const
```

Возвращает результат m_lineCount.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает m_lineCount.load(std::memory_order_relaxed)
```

<a id="sym-1155066"></a>

## uba::NinjaParser::ParseFile

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 170 · prototype

```
bool uba::NinjaParser::ParseFile(Logger & logger,const tchar * filename,u32 scopeId,ParseOutputs outputs,SubninjaQueueRef subninja,MemoryBlock * tokenArena=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155067"></a>

## uba::NinjaParser::ParseImpl

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 173 · prototype

```
bool uba::NinjaParser::ParseImpl(ParseContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155068"></a>

## uba::NinjaParser::ParseRule

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 174 · prototype

```
bool uba::NinjaParser::ParseRule(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155069"></a>

## uba::NinjaParser::ParseBuild

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 175 · prototype

```
bool uba::NinjaParser::ParseBuild(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155070"></a>

## uba::NinjaParser::ParseVariable

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 176 · prototype

```
bool uba::NinjaParser::ParseVariable(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155071"></a>

## uba::NinjaParser::ParseDefault

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 177 · prototype

```
bool uba::NinjaParser::ParseDefault(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155072"></a>

## uba::NinjaParser::ParsePool

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 178 · prototype

```
bool uba::NinjaParser::ParsePool(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155073"></a>

## uba::NinjaParser::ParseInclude

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 179 · prototype

```
bool uba::NinjaParser::ParseInclude(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155074"></a>

## uba::NinjaParser::ParseSubninja

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 180 · prototype

```
bool uba::NinjaParser::ParseSubninja(ParseContext & ctx,const char * line,u32 lineLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155075"></a>

## uba::NinjaParser::AllocateScopeId

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 183 · prototype

```
u32 uba::NinjaParser::AllocateScopeId(u32 parentScopeId)
```

Комментарий исходника

```
Thread-safe (m_scopeAllocLock); returns 1-based scope id.
```

<a id="sym-1155076"></a>

## uba::NinjaParser::ReadLine

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 185 · prototype

```
bool uba::NinjaParser::ReadLine(ParseContext & ctx,const char * & outLine,u32 & outLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155077"></a>

## uba::NinjaParser::ReadIndentedLines

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 186 · prototype

```
bool uba::NinjaParser::ReadIndentedLines(ParseContext & ctx,UnorderedMap<u32,u32> & vars)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155078"></a>

## uba::NinjaParser::SkipWhitespace

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 187 · prototype

```
void uba::NinjaParser::SkipWhitespace(const char * & p,const char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155079"></a>

## uba::NinjaParser::SplitPaths

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaParser.h, строка 188 · prototype

```
void uba::NinjaParser::SplitPaths(ParseContext & ctx,const char * str,u32 len,Vector<u32> & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155080"></a>

## uba::CharStringView::CharStringView

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 16 · prototype

```
uba::CharStringView::CharStringView()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1155081"></a>

## uba::CharStringView::CharStringView

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 17 · function

```
uba::CharStringView::CharStringView(const char * str,u32 len)
```

AST · строки 17–17

```
17 Инициализирует — : data(str), length(len)
17 Пустое тело функции.
```

<a id="sym-1155082"></a>

## uba::CharStringView::operator ==

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 19 · function

```
bool uba::CharStringView::operator ==(const CharStringView & other) const
```

AST · строки 19–24

```
21 Если (length != other.length)
22   Возвращает false
23 Возвращает memcmp(data, other.data, length) == 0
```

<a id="sym-1155083"></a>

## uba::StringPool::StringPool

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 35 · prototype

```
uba::StringPool::StringPool(MemoryBlock & memoryBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155084"></a>

## uba::StringPool::Intern

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 38 · prototype

```
u32 uba::StringPool::Intern(const char * str,u32 length)
```

Комментарий исходника

```
Thread-safe; locks at most one shard mutex.
```

<a id="sym-1155085"></a>

## uba::StringPool::Intern

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 39 · function

```
u32 uba::StringPool::Intern(const CharStringView & view)
```

Возвращает результат Intern с аргументами view.data, view.length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Intern(view.data, view.length)
```

<a id="sym-1155086"></a>

## uba::StringPool::InternThreadSafe

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 40 · function

```
u32 uba::StringPool::InternThreadSafe(const char * str,u32 length)
```

Возвращает результат Intern с аргументами str, length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает Intern(str, length)
```

<a id="sym-1155087"></a>

## uba::StringPool::GetString

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 42 · function

```
CharStringView uba::StringPool::GetString(u32 id) const
```

AST · строки 42–49

```
44 Если (id == 0)
44   Возвращает CharStringView{ "", 0 }
45 Если (id >= m_nextId.load(std::memory_order_acquire))
46   Возвращает CharStringView{ "", 0 }
47 Объявляет — const StringEntry& entry = m_strings[id];
48 Возвращает CharStringView{ entry.data, entry.length }
```

<a id="sym-1155088"></a>

## uba::StringPool::GetCStr

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 51 · function

```
const char * uba::StringPool::GetCStr(u32 id) const
```

AST · строки 51–56

```
53 Если (id == 0)
53   Возвращает ""
54 Если (id >= m_nextId.load(std::memory_order_acquire))
54   Возвращает ""
55 Возвращает m_strings[id].data
```

<a id="sym-1155089"></a>

## uba::StringPool::Reserve

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 59 · prototype

```
void uba::StringPool::Reserve(u32 capacity)
```

Комментарий исходника

```
MUST be called before any concurrent Intern — resizes m_strings.
```

<a id="sym-1155090"></a>

## uba::StringPool::Size

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 62 · function

```
u32 uba::StringPool::Size() const
```

Возвращает результат m_nextId.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает m_nextId.load(std::memory_order_acquire)
```

<a id="sym-1155091"></a>

## uba::StringPool::HashString

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 96 · prototype

```
u32 uba::StringPool::HashString(const char * data,u32 length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155092"></a>

## uba::StringPool::RehashShard

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 98 · prototype

```
void uba::StringPool::RehashShard(Shard & shard,u32 newSize)
```

Комментарий исходника

```
Non-static — read m_strings on grow. Caller holds the shard mutex.
```

<a id="sym-1155093"></a>

## uba::StringPool::FindSlot

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 99 · prototype

```
u32 uba::StringPool::FindSlot(const Shard & shard,u32 hash,const char * str,u32 length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1155094"></a>

## uba::StringPool::InternImplLocked

Source/Programs/UnrealBuildAccelerator/Ninja/Public/UbaNinjaStringPool.h, строка 100 · prototype

```
u32 uba::StringPool::InternImplLocked(Shard & shard,const char * str,u32 length,u32 hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155095"></a>

## uba::ImportLibWriter::Write

Source/Programs/UnrealBuildAccelerator/ObjTool/Private/UbaImportLibWriter.h, строка 16 · prototype

```
bool uba::ImportLibWriter::Write(Logger & logger,const Vector<ObjectFile * > & objFiles,const char * libName,const tchar * libFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155096"></a>

## uba::ImportLibWriter::Write

Source/Programs/UnrealBuildAccelerator/ObjTool/Private/UbaImportLibWriter.h, строка 17 · prototype

```
bool uba::ImportLibWriter::Write(Logger & logger,const UnorderedExports & exports,const char * libName,const tchar * libFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155097"></a>

## uba::ImportStubWriterElf::Write

Source/Programs/UnrealBuildAccelerator/ObjTool/Private/UbaImportStubWriterElf.h, строка 19 · prototype

```
bool uba::ImportStubWriterElf::Write(Logger & logger,MemoryBlock & out,const UnorderedExports & exports,const char * soName,u16 machine)
```

Комментарий исходника

```
machine: EM_X86_64 (62) or EM_AARCH64 (183). exports: name + isData + size per symbol.
```

<a id="sym-1155098"></a>

## uba::ImportStubWriterElf::Write

Source/Programs/UnrealBuildAccelerator/ObjTool/Private/UbaImportStubWriterElf.h, строка 20 · prototype

```
bool uba::ImportStubWriterElf::Write(Logger & logger,const UnorderedExports & exports,const char * soName,u16 machine,const tchar * outFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155099"></a>

## uba::CreateTestFile

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 28 · prototype

```
bool uba::CreateTestFile(Logger & logger,StringView testRootDir,StringView fileName,StringView content,u32 attributes=DefaultAttributes ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1155100"></a>

## uba::CreateTestFile

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 29 · prototype

```
bool uba::CreateTestFile(StringBufferBase & outFile,Logger & logger,StringView testRootDir,StringView fileName,StringView content,u32 attributes=DefaultAttributes ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1155101"></a>

## uba::DeleteTestFile

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 30 · prototype

```
bool uba::DeleteTestFile(Logger & logger,StringView testRootDir,StringView fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155102"></a>

## uba::FileExists

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 31 · prototype

```
bool uba::FileExists(Logger & logger,StringView dir,StringView fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155103"></a>

## uba::FilesEqual

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 32 · prototype

```
bool uba::FilesEqual(Logger & logger,const tchar * file1,const tchar * file2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155104"></a>

## uba::RunLocal

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 36 · prototype

```
bool uba::RunLocal(LoggerWithWriter & logger,const StringBufferBase & testRootDir,const TestSessionFunction & testFunc,uintptr_t extraData=0,bool enableDetour=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155105"></a>

## uba::RunRemote

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 37 · prototype

```
bool uba::RunRemote(LoggerWithWriter & logger,const StringBufferBase & testRootDir,const TestSessionFunction & testFunc,bool deleteAll=true,bool serverShouldListen=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155106"></a>

## uba::GetTestAppPath

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 38 · prototype

```
void uba::GetTestAppPath(LoggerWithWriter & logger,StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155107"></a>

## uba::GetSystemApplication

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 39 · prototype

```
const tchar * uba::GetSystemApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155108"></a>

## uba::GetSystemArguments

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 40 · prototype

```
const tchar * uba::GetSystemArguments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155109"></a>

## uba::TrackSystemUsage::TrackSystemUsage

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 44 · prototype

```
uba::TrackSystemUsage::TrackSystemUsage(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155110"></a>

## uba::TrackSystemUsage::~TrackSystemUsage

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 45 · prototype

```
uba::TrackSystemUsage::~TrackSystemUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155111"></a>

## uba::TestGroupChain::TestGroupChain

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 75 · function

```
uba::TestGroupChain::TestGroupChain(TestGroup * group)
```

AST · строки 75–79

```
77 Записывает в group->nextGroup значение g_firstTestGroup
78 Записывает в g_firstTestGroup значение group
```

<a id="sym-1155112"></a>

## uba::TestRegistrar::TestRegistrar

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 84 · function

```
uba::TestRegistrar::TestRegistrar(TestGroup & group,Test * test)
```

AST · строки 84–91

```
86 Если (group.lastTest)
87   Записывает в group.lastTest->next значение test
88 Иначе
89   Записывает в group.firstTest значение test
90 Записывает в group.lastTest значение test
```

<a id="sym-1155113"></a>

## uba::SubTestContext::Enter

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 102 · function

```
bool uba::SubTestContext::Enter(const tchar * subName)
```

AST · строки 102–106

```
104 Записывает в sawAnySubTest значение true
105 Возвращает FindOrInsert(subName) == activeIndex
```

<a id="sym-1155114"></a>

## uba::SubTestContext::FindOrInsert

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 109 · prototype

```
u32 uba::SubTestContext::FindOrInsert(const tchar * subName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155115"></a>

## uba::RunTestWithSubTests

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 113 · prototype

```
bool uba::RunTestWithSubTests(const tchar * fullName,LoggerWithWriter & logger,const StringBufferBase & testRootDir,TestFuncWithSubCtx impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155116"></a>

## uba::RunRegisteredTests

Source/Programs/UnrealBuildAccelerator/Test/Private/UbaTest.h, строка 115 · prototype

```
bool uba::RunRegisteredTests(const tchar * filter,LoggerWithWriter & logger,LoggerWithWriter & testLogger,const StringBufferBase & testRootDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155117"></a>

## uba::GetVersionString

Source/Programs/UnrealBuildAccelerator/Version/Public/UbaVersion.h, строка 13 · prototype

```
const tchar * uba::GetVersionString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155118"></a>

## uba::TraceView::Session::GetFullName

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 160 · prototype

```
void uba::TraceView::Session::GetFullName(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155119"></a>

## uba::TraceView::ProcessLocation::operator ==

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 168 · function

```
bool uba::TraceView::ProcessLocation::operator ==(const ProcessLocation & o) const
```

AST · строки 168–168

```
168 Возвращает sessionIndex == o.sessionIndex && processorIndex == o.processorIndex && processIndex == o.processIndex
```

<a id="sym-1155120"></a>

## uba::TraceView::GetProcess

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 179 · prototype

```
const Process & uba::TraceView::GetProcess(const ProcessLocation & loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155121"></a>

## uba::TraceView::GetSession

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 180 · prototype

```
const Session & uba::TraceView::GetSession(const ProcessLocation & loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155122"></a>

## uba::TraceView::Clear

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 181 · prototype

```
void uba::TraceView::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155123"></a>

## uba::TraceReader::TraceReader

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 234 · prototype

```
uba::TraceReader::TraceReader(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155124"></a>

## uba::TraceReader::~TraceReader

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 235 · prototype

```
uba::TraceReader::~TraceReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155125"></a>

## uba::TraceReader::ReadFile

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 238 · prototype

```
bool uba::TraceReader::ReadFile(TraceView & out,const tchar * fileName,bool replay)
```

Комментарий исходника

```
Use for file read
```

<a id="sym-1155126"></a>

## uba::TraceReader::UpdateReadFile

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 239 · prototype

```
bool uba::TraceReader::UpdateReadFile(TraceView & out,u64 maxTime,bool & outChanged)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155127"></a>

## uba::TraceReader::StartReadClient

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 242 · prototype

```
bool uba::TraceReader::StartReadClient(TraceView & out,NetworkClient & client)
```

Комментарий исходника

```
Use for network
```

<a id="sym-1155128"></a>

## uba::TraceReader::UpdateReadClient

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 243 · prototype

```
bool uba::TraceReader::UpdateReadClient(TraceView & out,NetworkClient & client,bool & outChanged)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155129"></a>

## uba::TraceReader::UpdateReceiveClient

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 244 · prototype

```
bool uba::TraceReader::UpdateReceiveClient(NetworkClient & client)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155130"></a>

## uba::TraceReader::StartReadNamed

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 247 · prototype

```
bool uba::TraceReader::StartReadNamed(TraceView & out,const tchar * namedTrace,bool silentFail=false,bool replay=false)
```

Комментарий исходника

```
Use for local
```

<a id="sym-1155131"></a>

## uba::TraceReader::UpdateReadNamed

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 248 · prototype

```
bool uba::TraceReader::UpdateReadNamed(TraceView & out,u64 maxTime,bool & outChanged)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155132"></a>

## uba::TraceReader::ReadMemory

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 250 · prototype

```
bool uba::TraceReader::ReadMemory(TraceView & out,bool trackHost,u64 maxTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155133"></a>

## uba::TraceReader::ReadTrace

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 251 · prototype

```
bool uba::TraceReader::ReadTrace(TraceView & out,BinaryReader & reader,u64 maxTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155134"></a>

## uba::TraceReader::StopAllActive

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 252 · prototype

```
void uba::TraceReader::StopAllActive(TraceView & out,u64 stopTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155135"></a>

## uba::TraceReader::Reset

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 253 · prototype

```
void uba::TraceReader::Reset(TraceView & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155136"></a>

## uba::TraceReader::Unmap

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 254 · prototype

```
void uba::TraceReader::Unmap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155137"></a>

## uba::TraceReader::SaveAs

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 256 · prototype

```
bool uba::TraceReader::SaveAs(const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155138"></a>

## uba::TraceReader::ReadClientId

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 258 · prototype

```
Guid uba::TraceReader::ReadClientId(TraceView & out,BinaryReader & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155139"></a>

## uba::TraceReader::GetSession

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 259 · prototype

```
TraceView::Session & uba::TraceReader::GetSession(TraceView & out,u32 sessionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155140"></a>

## uba::TraceReader::GetSession

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 260 · prototype

```
TraceView::Session * uba::TraceReader::GetSession(TraceView & out,const Guid & clientUid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155141"></a>

## uba::TraceReader::ProcessBegin

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 262 · prototype

```
TraceView::Process * uba::TraceReader::ProcessBegin(TraceView & out,u32 sessionIndex,u32 id,u64 time,TString && description,TString && breadcrumbs,TraceView::ProcessType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155142"></a>

## uba::TraceReader::ProcessEnd

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 263 · prototype

```
TraceView::Process * uba::TraceReader::ProcessEnd(TraceView & out,u32 & outSessionIndex,u32 id,u64 time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155143"></a>

## uba::TraceReader::ReadSessionInfo

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaTraceReader.h, строка 265 · prototype

```
TraceView::SessionInfo uba::TraceReader::ReadSessionInfo(StringBufferBase & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155144"></a>

## uba::Visualizer::Visualizer

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 16 · prototype

```
uba::Visualizer::Visualizer(VisualizerConfig & config,Logger & logger,VisualizerBackend & backend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155145"></a>

## uba::Visualizer::InitBrushes

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 17 · prototype

```
void uba::Visualizer::InitBrushes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155146"></a>

## uba::Visualizer::GetPlayTime

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 19 · prototype

```
u64 uba::Visualizer::GetPlayTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155147"></a>

## uba::Visualizer::GetTimelineHeight

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 20 · prototype

```
int uba::Visualizer::GetTimelineHeight()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155148"></a>

## uba::Visualizer::GetTimelineTop

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 21 · prototype

```
int uba::Visualizer::GetTimelineTop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155149"></a>

## uba::Visualizer::GetTitlePrefix

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 22 · prototype

```
StringBufferBase & uba::Visualizer::GetTitlePrefix(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155150"></a>

## uba::Visualizer::GetWorldTime

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 23 · prototype

```
StringBuffer<128> uba::Visualizer::GetWorldTime(u64 time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155151"></a>

## uba::Visualizer::GetWorldTime

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 24 · prototype

```
StringBuffer<128> uba::Visualizer::GetWorldTime(float seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155152"></a>

## uba::Visualizer::ActiveProcessesShouldFillHeight

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 25 · prototype

```
bool uba::Visualizer::ActiveProcessesShouldFillHeight()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155153"></a>

## uba::Visualizer::HitTest

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 31 · prototype

```
void uba::Visualizer::HitTest(HitTestResult & outResult,PaintContext & context,const POINT & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155154"></a>

## uba::Visualizer::PaintAll

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 32 · prototype

```
void uba::Visualizer::PaintAll(PaintContext & context,const RECT & clientRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155155"></a>

## uba::Visualizer::PaintProcessRect

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 33 · prototype

```
void uba::Visualizer::PaintProcessRect(PaintContext & context,TraceView::Process & process,RECT rect,const RECT & progressRect,bool selected,bool writingBitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155156"></a>

## uba::Visualizer::PaintActiveProcesses

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 34 · prototype

```
void uba::Visualizer::PaintActiveProcesses(PaintContext & context,int & posY,const Function<void (TraceView::ProcessLocation &,u32,bool)> & drawProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155157"></a>

## uba::Visualizer::PaintTimeline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 35 · prototype

```
void uba::Visualizer::PaintTimeline(PaintContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155158"></a>

## uba::Visualizer::PaintDetailedStats

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 37 · prototype

```
void uba::Visualizer::PaintDetailedStats(PaintContext & context,int & posY,const RECT & progressRect,TraceView::Session & session,bool isRemote,u64 playTime,const DrawTextFunc & drawTextFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155159"></a>

## uba::Visualizer::PrintCacheWriteStats

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 38 · prototype

```
void uba::Visualizer::PrintCacheWriteStats(Logger & logger,u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155160"></a>

## uba::Visualizer::WriteProcessStats

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 39 · prototype

```
void uba::Visualizer::WriteProcessStats(Logger & out,const TraceView::Process & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155161"></a>

## uba::Visualizer::WriteWorkStats

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 40 · prototype

```
void uba::Visualizer::WriteWorkStats(Logger & out,const TraceView::WorkRecord & record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155162"></a>

## uba::Visualizer::PaintEmptyScreen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 42 · prototype

```
void uba::Visualizer::PaintEmptyScreen(PaintContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155163"></a>

## uba::Visualizer::FinishIncompatible

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 43 · prototype

```
void uba::Visualizer::FinishIncompatible()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155164"></a>

## uba::Visualizer::Redraw

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 44 · prototype

```
void uba::Visualizer::Redraw(bool now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155165"></a>

## uba::Visualizer::UpdateScrollbars

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 45 · prototype

```
void uba::Visualizer::UpdateScrollbars(bool redraw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155166"></a>

## uba::Visualizer::PostNewTitle

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 46 · prototype

```
void uba::Visualizer::PostNewTitle(const StringView & title)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155167"></a>

## uba::Visualizer::UpdateSelection

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 47 · prototype

```
bool uba::Visualizer::UpdateSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155168"></a>

## uba::Visualizer::StopUpdate

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 48 · prototype

```
void uba::Visualizer::StopUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155169"></a>

## uba::Visualizer::GetFontMetrics

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 49 · prototype

```
void uba::Visualizer::GetFontMetrics(int & outFh,int & outOffset,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155170"></a>

## uba::Visualizer::NewTrace

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 51 · prototype

```
bool uba::Visualizer::NewTrace(u32 replay,bool paused)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155171"></a>

## uba::Visualizer::UpdateTrace

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 52 · prototype

```
bool uba::Visualizer::UpdateTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155172"></a>

## uba::Visualizer::UpdateAutoscroll

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 53 · prototype

```
bool uba::Visualizer::UpdateAutoscroll()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155173"></a>

## uba::Visualizer::Reset

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 54 · prototype

```
void uba::Visualizer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155174"></a>

## uba::Visualizer::Unselect

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 55 · prototype

```
bool uba::Visualizer::Unselect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155175"></a>

## uba::Visualizer::UpdateFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 56 · prototype

```
void uba::Visualizer::UpdateFont(Font & font,int height,bool createUnderline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155176"></a>

## uba::Visualizer::UpdateDefaultFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 57 · prototype

```
void uba::Visualizer::UpdateDefaultFont()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155177"></a>

## uba::Visualizer::UpdateProcessFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 58 · prototype

```
void uba::Visualizer::UpdateProcessFont()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155178"></a>

## uba::Visualizer::DirtyBitmaps

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 59 · prototype

```
void uba::Visualizer::DirtyBitmaps(bool full)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155179"></a>

## uba::Visualizer::UpdateSelection

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 60 · prototype

```
bool uba::Visualizer::UpdateSelection(POINT pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155180"></a>

## uba::Visualizer::UnselectAndRedraw

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 61 · prototype

```
void uba::Visualizer::UnselectAndRedraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155181"></a>

## uba::Visualizer::Stats::operator ==

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 91 · prototype

```
bool uba::Visualizer::Stats::operator ==(const Stats & o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1155182"></a>

## uba::Visualizer::DrawCenteredText

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizer.h, строка 226 · prototype

```
void uba::Visualizer::DrawCenteredText(VisualizerBackend::PaintContext & context,const StringBuffer<> * rows,u32 rowCount,BrushHandle backgroundBrush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155183"></a>

## uba::VisualizerBackend::PaintContext::GetClientSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 41 · prototype

```
SIZE uba::VisualizerBackend::PaintContext::GetClientSize()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155184"></a>

## uba::VisualizerBackend::PaintContext::SetPen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 42 · prototype

```
void uba::VisualizerBackend::PaintContext::SetPen(PenHandle pen)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155185"></a>

## uba::VisualizerBackend::PaintContext::SetBrush

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 43 · prototype

```
void uba::VisualizerBackend::PaintContext::SetBrush(BrushHandle b)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155186"></a>

## uba::VisualizerBackend::PaintContext::SetFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 44 · prototype

```
void uba::VisualizerBackend::PaintContext::SetFont(const Font & font,bool underlined=false)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155187"></a>

## uba::VisualizerBackend::PaintContext::SetTextColor

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 45 · prototype

```
void uba::VisualizerBackend::PaintContext::SetTextColor(COLORREF color)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155188"></a>

## uba::VisualizerBackend::PaintContext::Text

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 46 · prototype

```
void uba::VisualizerBackend::PaintContext::Text(int x,int y,StringView str,const RECT * clipRect)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155189"></a>

## uba::VisualizerBackend::PaintContext::GetTextColor

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 47 · prototype

```
COLORREF uba::VisualizerBackend::PaintContext::GetTextColor()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155190"></a>

## uba::VisualizerBackend::PaintContext::GetFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 48 · prototype

```
Font & uba::VisualizerBackend::PaintContext::GetFont()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155191"></a>

## uba::VisualizerBackend::PaintContext::FillRect

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 49 · prototype

```
void uba::VisualizerBackend::PaintContext::FillRect(const RECT & r,BrushHandle b)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155192"></a>

## uba::VisualizerBackend::PaintContext::Rectangle

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 50 · prototype

```
void uba::VisualizerBackend::PaintContext::Rectangle(int left,int top,int right,int bottom)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155193"></a>

## uba::VisualizerBackend::PaintContext::Line

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 51 · prototype

```
void uba::VisualizerBackend::PaintContext::Line(int fromX,int fromY,int toX,int toY)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155194"></a>

## uba::VisualizerBackend::PaintContext::Polyline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 52 · prototype

```
void uba::VisualizerBackend::PaintContext::Polyline(u32 cacheId,const Vector<POINT> & polyLine)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155195"></a>

## uba::VisualizerBackend::PaintContext::PolyPolyline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 53 · prototype

```
void uba::VisualizerBackend::PaintContext::PolyPolyline(const POINT * points,const u32 * lines,u32 lineCount)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155196"></a>

## uba::VisualizerBackend::PaintContext::GetTextSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 54 · prototype

```
SIZE uba::VisualizerBackend::PaintContext::GetTextSize(StringView str)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155197"></a>

## uba::VisualizerBackend::PaintContext::DrawCached

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 55 · prototype

```
void uba::VisualizerBackend::PaintContext::DrawCached(TraceView::BitmapCache & process,RECT rect,int offsetY,int textHeight,Font & processFont,RECT clippingRect,const Function<void (PaintContext & textCacheContext)> & func)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155198"></a>

## uba::VisualizerBackend::PaintContext::EndCached

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 56 · function

```
void uba::VisualizerBackend::PaintContext::EndCached()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1155199"></a>

## uba::VisualizerBackend::PaintContext::GetCursorClientPos

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 58 · prototype

```
POINT uba::VisualizerBackend::PaintContext::GetCursorClientPos()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155200"></a>

## uba::VisualizerBackend::GetName

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 61 · prototype

```
const tchar * uba::VisualizerBackend::GetName()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155201"></a>

## uba::VisualizerBackend::Init

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 62 · prototype

```
void uba::VisualizerBackend::Init(void * windowHandle)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155202"></a>

## uba::VisualizerBackend::Reset

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 63 · prototype

```
void uba::VisualizerBackend::Reset()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155203"></a>

## uba::VisualizerBackend::Resize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 65 · prototype

```
void uba::VisualizerBackend::Resize(int width,int height)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155204"></a>

## uba::VisualizerBackend::Paint

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 66 · prototype

```
void uba::VisualizerBackend::Paint(const Function<void (PaintContext & context,RECT rect)> & func)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155205"></a>

## uba::VisualizerBackend::CreateContext

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 68 · prototype

```
PaintContext * uba::VisualizerBackend::CreateContext(int clientWidth,int clientHeight)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155206"></a>

## uba::VisualizerBackend::DeleteContext

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 69 · prototype

```
void uba::VisualizerBackend::DeleteContext(PaintContext *)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155207"></a>

## uba::VisualizerBackend::CreateSolidBrush

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 71 · prototype

```
BrushHandle uba::VisualizerBackend::CreateSolidBrush(COLORREF color)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155208"></a>

## uba::VisualizerBackend::CreatePen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 72 · prototype

```
PenHandle uba::VisualizerBackend::CreatePen(COLORREF color)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155209"></a>

## uba::VisualizerBackend::CreateFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 74 · prototype

```
FontHandle uba::VisualizerBackend::CreateFont(const tchar * font,int height,bool createUnderline)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155210"></a>

## uba::VisualizerBackend::DeleteFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerBackend.h, строка 75 · prototype

```
void uba::VisualizerBackend::DeleteFont(FontHandle font)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1155211"></a>

## uba::VisualizerConfig::VisualizerConfig

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerConfig.h, строка 42 · prototype

```
uba::VisualizerConfig::VisualizerConfig(const tchar * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155212"></a>

## uba::VisualizerConfig::Load

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerConfig.h, строка 44 · prototype

```
bool uba::VisualizerConfig::Load(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155213"></a>

## uba::VisualizerConfig::Save

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/UbaVisualizerConfig.h, строка 45 · prototype

```
bool uba::VisualizerConfig::Save(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155214"></a>

## uba::VisualizerBackendD2D::ToRgbD2D

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 25 · function

```
D2D1::ColorF uba::VisualizerBackendD2D::ToRgbD2D(COLORREF c)
```

AST · строки 25–28

```
27 Возвращает ((c & 0x000000FF) << 16) | (c & 0x0000FF00) | ((c & 0x00FF0000) >> 16)
```

<a id="sym-1155215"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::PaintContextD2D

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 32 · function

```
uba::VisualizerBackendD2D::PaintContextD2D::PaintContextD2D(VisualizerBackendD2D & o,ID2D1RenderTarget & rt,SIZE cs)
```

AST · строки 32–37

```
33 Инициализирует — : owner(o) , renderTarget(rt) , clientSize(cs)
36 Пустое тело функции.
```

<a id="sym-1155216"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::GetClientSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 39 · function

```
SIZE uba::VisualizerBackendD2D::PaintContextD2D::GetClientSize()
```

AST · строки 39–42

```
41 Возвращает clientSize
```

<a id="sym-1155217"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::SetPen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 43 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::SetPen(PenHandle pen)
```

Выполняет присваивание activePen из pen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в activePen значение pen
```

<a id="sym-1155218"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::SetBrush

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 47 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::SetBrush(BrushHandle b)
```

Выполняет присваивание activeBrush из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в activeBrush значение b
```

<a id="sym-1155219"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::SetFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 51 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::SetFont(const Font & font,bool underlined=false)
```

AST · строки 51–55

```
53 Записывает в activeFont значение font
54 Записывает в activeFontHandle значение (IDWriteTextFormat*)(underlined ? font.handleUnderlined : font.handle)
```

<a id="sym-1155220"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::SetTextColor

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 56 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::SetTextColor(COLORREF color)
```

AST · строки 56–63

```
58 Если (activeTextColor != color)
60   Записывает в activeTextColor значение color
61   Вызывает owner.m_textBrush->SetColor(ToRgbD2D(color))
```

<a id="sym-1155221"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::Text

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 64 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::Text(int x,int y,StringView str,const RECT * clipRect)
```

AST · строки 64–101

```
66 Если (!activeFontHandle)
67   Завершает вызов без значения
69 Объявляет — D2D1_RECT_F layoutRect = D2D1::RectF(float(x), float(y), float(x + 10000), float(y + 100));
71 Если (clipRect)
75   Объявляет — D2D1_RECT_F cr = layoutRect;
76   Записывает в cr.right значение float(clipRect->right)
77   Записывает в cr.bottom значение float(clipRect->bottom)
78   Если (cr.bottom < 0)
79     Завершает вызов без значения
80   Вызывает renderTarget.PushAxisAlignedClip(cr, D2D1_ANTIALIAS_MODE_ALIASED)
82 Объявляет — auto g = MakeGuard([&]() { if (clipRect) renderTarget.PopAxisAlignedClip(); });
84 Если ((FontHandle)activeFontHandle == activeFont.handleUnderlined)
86   Объявляет — IDWriteTextLayout* layout = nullptr;
87   Объявляет — HRESULT hr = owner.m_dwFactory->CreateTextLayout(str.data, str.count, activeFontHandle, 10000.0f, 1000.0f, &layout);
88   Если (SUCCEEDED(hr) && layout)
90     Объявляет — DWRITE_TEXT_METRICS m{};
91     Объявляет — DWRITE_TEXT_RANGE range{ 0, str.count };
92     Вызывает layout->SetUnderline(TRUE, range)
93     Объявляет — D2D1_POINT_2F origin = D2D1::Point2F(layoutRect.left, layoutRect.top);
94     Вызывает renderTarget.DrawTextLayout(origin, layout, owner.m_textBrush)
95     Вызывает layout->Release()
96     Завершает вызов без значения
100 Вызывает renderTarget.DrawText(str.data, str.count, activeFontHandle, &layoutRect, owner.m_textBrush)
```

<a id="sym-1155222"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::Text::__anond586d5e90102

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 82 · function

```
uba::VisualizerBackendD2D::PaintContextD2D::Text::__anond586d5e90102()
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [&]
82 Если (clipRect)
82   Вызывает renderTarget.PopAxisAlignedClip()
```

<a id="sym-1155223"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::GetTextColor

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 102 · function

```
COLORREF uba::VisualizerBackendD2D::PaintContextD2D::GetTextColor()
```

AST · строки 102–105

```
104 Возвращает activeTextColor
```

<a id="sym-1155224"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::GetFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 106 · function

```
Font & uba::VisualizerBackendD2D::PaintContextD2D::GetFont()
```

Границы Ctags · строки 106–109

```
108 Возвращает activeFont
```

<a id="sym-1155225"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::FillRect

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 110 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::FillRect(const RECT & r,BrushHandle b)
```

AST · строки 110–114

```
112 Объявляет — D2D1_RECT_F rect = D2D1::RectF(float(r.left), float(r.top), float(r.right), float(r.bottom));
113 Вызывает renderTarget.FillRectangle(rect, (ID2D1SolidColorBrush*)b)
```

<a id="sym-1155226"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::Rectangle

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 115 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::Rectangle(int left,int top,int right,int bottom)
```

AST · строки 115–120

```
117 Объявляет — D2D1_RECT_F rect = D2D1::RectF(float(left)+0.5f, float(top)+0.5f, float(right)-0.5f, float(bottom)-0.5f);
118 Объявляет — float strokeWidth = 1.0f;
119 Вызывает renderTarget.DrawRectangle(rect, (ID2D1SolidColorBrush*)activePen, strokeWidth)
```

<a id="sym-1155227"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::Line

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 121 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::Line(int fromX,int fromY,int toX,int toY)
```

AST · строки 121–127

```
123 Объявляет — D2D1_POINT_2F p0 = D2D1::Point2F(float(fromX)+0.5f, float(fromY)+0.5f);
124 Объявляет — D2D1_POINT_2F p1 = D2D1::Point2F(float(toX)+0.5f, float(toY)+0.5f);
125 Объявляет — float strokeWidth = 1.0f;
126 Вызывает renderTarget.DrawLine(p0, p1, (ID2D1SolidColorBrush*)activePen, strokeWidth, nullptr)
```

<a id="sym-1155228"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::Polyline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 128 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::Polyline(u32 cacheId,const Vector<POINT> & polyLine)
```

AST · строки 128–141

```
130 Объявляет — float strokeWidth = 1.0f;
131 Объявляет — D2D1_POINT_2F prev = {};
132 Объявляет — bool first = true;
133 Перебор — for (auto& p : polyLine)
135   Объявляет — D2D1_POINT_2F pf = D2D1::Point2F(float(p.x), float(p.y));
136   Если (!first)
137     Вызывает renderTarget.DrawLine(prev, pf, (ID2D1SolidColorBrush*)activePen, strokeWidth, nullptr)
138   Записывает в first значение false
139   Записывает в prev значение pf
```

<a id="sym-1155229"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::PolyPolyline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 142 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::PolyPolyline(const POINT * points,const u32 * lines,u32 lineCount)
```

AST · строки 142–160

```
144 Объявляет — float strokeWidth = 1.0f;
145 Объявляет — const POINT* pointsIt = points;
146 Цикл — for (u32 i=0; i!=lineCount; ++i)
148   Объявляет — D2D1_POINT_2F prev = {};
149   Объявляет — bool first = true;
150   Цикл — for (u32 j=0; j!=lines[i]; ++j)
152     Объявляет — D2D1_POINT_2F pf = D2D1::Point2F(float(pointsIt->x), float(pointsIt->y));
153     Если (!first)
154       Вызывает renderTarget.DrawLine(prev, pf, (ID2D1SolidColorBrush*)activePen, strokeWidth, nullptr)
155     Записывает в first значение false
156     Записывает в prev значение pf
157     Операция — ++pointsIt
```

<a id="sym-1155230"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::GetTextSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 161 · function

```
SIZE uba::VisualizerBackendD2D::PaintContextD2D::GetTextSize(StringView str)
```

AST · строки 161–171

```
163 Объявляет — IDWriteTextLayout* layout = nullptr;
164 Объявляет — HRESULT hr = owner.m_dwFactory->CreateTextLayout(str.data, str.count, activeFontHandle, 10000.0f, 1000.0f, &layout);
165 Если (FAILED(hr) || !layout)
166   Возвращает { 0, 0 }
167 Объявляет — DWRITE_TEXT_METRICS m{};
168 Вызывает layout->GetMetrics(&m)
169 Вызывает layout->Release()
170 Возвращает { int(m.width), int(m.height) }
```

<a id="sym-1155231"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::DrawCached

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 172 · function

```
void uba::VisualizerBackendD2D::PaintContextD2D::DrawCached(TraceView::BitmapCache & process,RECT rect,int offsetY,int textHeight,Font & processFont,RECT clippingRect,const Function<void (PaintContext & textCacheContext)> & func)
```

AST · строки 172–243

```
174 Если (!process.bitmap || process.bitmapDirty)
176   Если (!process.bitmap)
178     Если (owner.m_lastBitmapOffset + processFont.height > owner.m_bitmapCacheHeight)
180       Объявляет — ID2D1BitmapRenderTarget* textRT = nullptr;
181       Объявляет — HRESULT hr = renderTarget.CreateCompatibleRenderTarget(D2D1::SizeF(float(256), float(owner.m_bitmapCacheHeight)), &textRT);
183       Если (FAILED(hr) || !textRT)
184         Завершает вызов без значения
186       Если (owner.m_lastBitmap)
187         Вызывает owner.m_textBitmaps.push_back(owner.m_lastBitmap)
189       Записывает в owner.m_lastBitmapOffset значение 0
190       Записывает в owner.m_lastBitmap значение textRT
192     Записывает в process.bitmap значение (HBITMAP)owner.m_lastBitmap
193     Записывает в process.bitmapOffset значение owner.m_lastBitmapOffset
194     Обновляет owner.m_lastBitmapOffset операцией += с processFont.height
196   Если (lastSelectedBitmap != (ID2D1BitmapRenderTarget*)process.bitmap)
197     Записывает в lastSelectedBitmap значение (ID2D1BitmapRenderTarget*)process.bitmap
199   Вызывает lastSelectedBitmap->BeginDraw()
200   Объявляет — PaintContextD2D textCacheContext{ owner, *lastSelectedBitmap, { 256, owner.m_bitmapCacheHeight } };
201   Вызывает textCacheContext.SetFont(activeFont)
202   Вызывает func(textCacheContext)
203   Вызывает lastSelectedBitmap->EndDraw()
206 Если (lastSelectedBitmap != (ID2D1BitmapRenderTarget*)process.bitmap)
207   Записывает в lastSelectedBitmap значение (ID2D1BitmapRenderTarget*)process.bitmap
209 Объявляет — int processWidth = rect.right - rect.left;
210 Объявляет — int width = Min(processWidth, 256);
211 Объявляет — int bitmapOffsetY = process.bitmapOffset;
212 Объявляет — int bltOffsetY = offsetY;
213 Если (bltOffsetY < 0)
215   Обновляет bitmapOffsetY операцией -= с bltOffsetY
216   Записывает в bltOffsetY значение 0
218 Объявляет — int height = Min(textHeight, processFont.height);
219 Если (bltOffsetY + height > textHeight)
220   Записывает в height значение textHeight - bltOffsetY
222 Объявляет — int left = rect.left;
223 Если (left <= -256 || height <= 0)
224   Завершает вызов без значения
226 Объявляет — int bitmapOffsetX = rect.left - left;
228 Если (left < clippingRect.left)
230   Объявляет — int diff = clippingRect.left - left;
231   Записывает в rect.left значение clippingRect.left
232   Обновляет width операцией -= с diff
233   Обновляет bitmapOffsetX операцией += с diff
236 Объявляет — D2D1_RECT_F destRect = D2D1::RectF(float(rect.left), float(rect.top + bltOffsetY), float(rect.left + width), float(rect.top + bltOffsetY + height));
237 Объявляет — D2D1_RECT_F sourceRect = D2D1::RectF(float(bitmapOffsetX), float(bitmapOffsetY), float(bitmapOffsetX + width), float(bitmapOffsetY + height));
239 Объявляет — ID2D1Bitmap* textBitmap = nullptr;
240 Вызывает lastSelectedBitmap->GetBitmap(&textBitmap)
241 Вызывает renderTarget.DrawBitmap(textBitmap, &destRect, 1.0f, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, &sourceRect)
242 Вызывает textBitmap->Release()
```

<a id="sym-1155232"></a>

## uba::VisualizerBackendD2D::PaintContextD2D::GetCursorClientPos

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 244 · function

```
POINT uba::VisualizerBackendD2D::PaintContextD2D::GetCursorClientPos()
```

AST · строки 244–250

```
246 Объявляет — POINT p;
247 Вызывает GetCursorPos(&p)
248 Вызывает ScreenToClient(owner.m_owner.m_hwnd, &p)
249 Возвращает p
```

<a id="sym-1155233"></a>

## uba::VisualizerBackendD2D::VisualizerBackendD2D

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 263 · function

```
uba::VisualizerBackendD2D::VisualizerBackendD2D(VisualizerWin & o)
```

AST · строки 263–265

```
263 Инициализирует — : m_owner(o)
264 Пустое тело функции.
```

<a id="sym-1155234"></a>

## uba::VisualizerBackendD2D::GetName

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 267 · function

```
const tchar * uba::VisualizerBackendD2D::GetName()
```

Возвращает результат TC с аргументами "D2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает TC("D2D")
```

<a id="sym-1155235"></a>

## uba::VisualizerBackendD2D::Create

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 269 · function

```
bool uba::VisualizerBackendD2D::Create()
```

AST · строки 269–278

```
271 Объявляет — D2D1_FACTORY_OPTIONS options{};
273 Если (D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, options, &m_d2dFactory) != S_OK)
274   Возвращает false
275 Если (DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory), reinterpret_cast<IUnknown**>(&m_dwFactory)) != S_OK)
276   Возвращает false
277 Возвращает true
```

<a id="sym-1155236"></a>

## uba::VisualizerBackendD2D::Init

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 280 · function

```
void uba::VisualizerBackendD2D::Init(void * windowHandle)
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-1155237"></a>

## uba::VisualizerBackendD2D::Reset

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 284 · function

```
void uba::VisualizerBackendD2D::Reset()
```

AST · строки 284–295

```
286 Записывает в m_dirty значение true
287 Перебор — for (auto b : m_brushes)
288   Вызывает b->Release()
289 Вызывает m_brushes.clear()
290 Перебор — for (auto bm : m_textBitmaps)
291   Вызывает bm->Release()
292 Вызывает m_textBitmaps.clear()
293 Записывает в m_lastBitmap значение 0
294 Записывает в m_lastBitmapOffset значение m_bitmapCacheHeight
```

<a id="sym-1155238"></a>

## uba::VisualizerBackendD2D::Resize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 297 · function

```
void uba::VisualizerBackendD2D::Resize(int width,int height)
```

AST · строки 297–301

```
299 Если (m_d2dRenderTarget)
300   Вызывает m_d2dRenderTarget->Resize(D2D1::SizeU(width, height))
```

<a id="sym-1155239"></a>

## uba::VisualizerBackendD2D::Paint

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 303 · function

```
void uba::VisualizerBackendD2D::Paint(const Function<void (PaintContext & context,RECT rect)> & func)
```

AST · строки 303–351

```
305 Если (!m_d2dRenderTarget)
307   Объявляет — D2D1_SIZE_U size = D2D1::SizeU(m_owner.m_clientWidth, m_owner.m_clientHeight);
308   Объявляет — auto prop = D2D1::RenderTargetProperties();
309   Объявляет — auto hwndProp = D2D1::HwndRenderTargetProperties((HWND)m_owner.m_hwnd, size);
310   Если (m_d2dFactory->CreateHwndRenderTarget(prop, hwndProp, &m_d2dRenderTarget) != S_OK)
311     Завершает вызов без значения
316   Объявляет — float dpiX, dpiY;
317   Вызывает m_d2dRenderTarget->GetDpi(&dpiX, &dpiY)
318   Объявляет — int maxCacheHeightDip = int(float(m_d2dRenderTarget->GetMaximumBitmapSize()) * 96.0f / dpiY);
319   Записывает в m_bitmapCacheHeight значение Min<int>(BitmapCacheHeight, maxCacheHeightDip)
320   Записывает в m_lastBitmapOffset значение m_bitmapCacheHeight
323 Если (m_dirty)
325   Вызывает m_owner.InitBrushes()
326   Вызывает m_d2dRenderTarget->CreateSolidColorBrush(ToRgbD2D(m_owner.m_textColor), &m_textBrush)
327   Записывает в m_dirty значение false
329 Объявляет — PAINTSTRUCT ps;
330 Вызывает BeginPaint(m_owner.m_hwnd, &ps)
332 Вызывает m_d2dRenderTarget->BeginDraw()
334 Объявляет — COLORREF bgColor = m_owner.m_config.DarkMode ? RGB(37, 37, 38) : RGB(180, 180, 180);
335 Вызывает m_d2dRenderTarget->Clear(ToRgbD2D(bgColor))
337 Объявляет — int clientWidth = m_owner.m_clientWidth;
338 Объявляет — int clientHeight = m_owner.m_clientHeight;
339 Объявляет — PaintContextD2D context(*this, *m_d2dRenderTarget, { clientWidth, clientHeight });
340 Вызывает func(context, { 0, 0, clientWidth, clientHeight })
342 Объявляет — HRESULT hr = m_d2dRenderTarget->EndDraw();
343 Если (hr == D2DERR_RECREATE_TARGET)
345   Вызывает Reset()
346   Вызывает m_d2dRenderTarget->Release()
347   Записывает в m_d2dRenderTarget значение nullptr
350 Вызывает EndPaint(m_owner.m_hwnd, &ps)
```

<a id="sym-1155240"></a>

## uba::VisualizerBackendD2D::CreateContext

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 353 · function

```
PaintContext * uba::VisualizerBackendD2D::CreateContext(int clientWidth,int clientHeight)
```

AST · строки 353–356

```
355 Возвращает new PaintContextD2D(*this, *m_d2dRenderTarget, { m_owner.m_clientWidth, m_owner.m_clientHeight })
```

<a id="sym-1155241"></a>

## uba::VisualizerBackendD2D::DeleteContext

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 358 · function

```
void uba::VisualizerBackendD2D::DeleteContext(PaintContext * context)
```

AST · строки 358–361

```
360 Операция — delete (PaintContextD2D*)context
```

<a id="sym-1155242"></a>

## uba::VisualizerBackendD2D::CreateSolidBrush

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 363 · function

```
BrushHandle uba::VisualizerBackendD2D::CreateSolidBrush(COLORREF color)
```

AST · строки 363–369

```
365 Объявляет — ID2D1SolidColorBrush* brush;
366 Вызывает m_d2dRenderTarget->CreateSolidColorBrush(ToRgbD2D(color), &brush)
367 Вызывает m_brushes.push_back(brush)
368 Возвращает (BrushHandle)brush
```

<a id="sym-1155243"></a>

## uba::VisualizerBackendD2D::CreatePen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 371 · function

```
PenHandle uba::VisualizerBackendD2D::CreatePen(COLORREF color)
```

AST · строки 371–374

```
373 Возвращает (PenHandle)CreateSolidBrush(color)
```

<a id="sym-1155244"></a>

## uba::VisualizerBackendD2D::CreateFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 376 · function

```
FontHandle uba::VisualizerBackendD2D::CreateFont(const tchar * font,int height,bool createUnderline)
```

AST · строки 376–387

```
378 Объявляет — auto weight = DWRITE_FONT_WEIGHT_NORMAL;
379 Объявляет — auto style = DWRITE_FONT_STYLE_NORMAL;
380 Объявляет — auto stretch = DWRITE_FONT_STRETCH_NORMAL;
381 Объявляет — IDWriteTextFormat* textFormat = 0;
382 Если (m_dwFactory->CreateTextFormat(font, nullptr, weight, style, stretch, float(height - 4), L"en-us", &textFormat) != S_OK)
383   Возвращает 0
384 Вызывает textFormat->SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING)
385 Вызывает textFormat->SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)
386 Возвращает (FontHandle)textFormat
```

<a id="sym-1155245"></a>

## uba::VisualizerBackendD2D::DeleteFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendD2D.h, строка 389 · function

```
void uba::VisualizerBackendD2D::DeleteFont(FontHandle font)
```

AST · строки 389–392

```
391 Вызывает ((IDWriteTextFormat*)font)->Release()
```

<a id="sym-1155246"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::GetClientSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 20 · function

```
SIZE uba::VisualizerBackendGDI::PaintContextGDI::GetClientSize()
```

AST · строки 20–20

```
20 Возвращает clientSize
```

<a id="sym-1155247"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::SetTextColor

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 21 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::SetTextColor(COLORREF color)
```

AST · строки 21–21

```
21 Вызывает ::SetTextColor(hdc, color)
```

<a id="sym-1155248"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::GetTextColor

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 22 · function

```
COLORREF uba::VisualizerBackendGDI::PaintContextGDI::GetTextColor()
```

AST · строки 22–22

```
22 Возвращает ::GetTextColor(hdc)
```

<a id="sym-1155249"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::SetPen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 23 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::SetPen(PenHandle pen)
```

AST · строки 23–23

```
23 Вызывает ::SelectObject(hdc, pen)
```

<a id="sym-1155250"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::Text

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 24 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::Text(int x,int y,StringView str,const RECT * clipRect)
```

AST · строки 24–27

```
26 Вызывает ::ExtTextOutW(hdc, x, y, clipRect ? ETO_CLIPPED : 0, clipRect, str.data, str.count, NULL)
```

<a id="sym-1155251"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::SetFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 29 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::SetFont(const Font & font,bool underlined)
```

AST · строки 29–44

```
31 Если (underlined)
33   Если (font.handleUnderlined != activeFontHandle)
34     Вызывает ::SelectObject(hdc, font.handleUnderlined)
35   Записывает в activeFontHandle значение font.handleUnderlined
37 Иначе
39   Если (font.handle != activeFontHandle)
40     Вызывает ::SelectObject(hdc, font.handle)
41   Записывает в activeFontHandle значение font.handle
43 Записывает в activeFont значение font
```

<a id="sym-1155252"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::GetFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 46 · function

```
Font & uba::VisualizerBackendGDI::PaintContextGDI::GetFont()
```

Границы Ctags · строки 46–49

```
48 Возвращает activeFont
```

<a id="sym-1155253"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::SetBrush

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 51 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::SetBrush(BrushHandle b)
```

AST · строки 51–58

```
53 Если (lastSelectedBrush != b)
55   Вызывает SelectObject(hdc, b)
56   Записывает в lastSelectedBrush значение b
```

<a id="sym-1155254"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::FillRect

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 60 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::FillRect(const RECT & r,BrushHandle b)
```

AST · строки 60–64

```
62 Вызывает SetBrush(b)
63 Вызывает PatBlt(hdc, r.left, r.top, r.right - r.left, r.bottom - r.top, PATCOPY)
```

<a id="sym-1155255"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::Rectangle

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 66 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::Rectangle(int left,int top,int right,int bottom)
```

AST · строки 66–70

```
68 Вызывает SetBrush((BrushHandle)GetStockObject(NULL_BRUSH))
69 Вызывает ::Rectangle(hdc, left, top, right, bottom)
```

<a id="sym-1155256"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::Line

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 72 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::Line(int fromX,int fromY,int toX,int toY)
```

AST · строки 72–76

```
74 Вызывает ::MoveToEx(hdc, fromX, fromY, NULL)
75 Вызывает ::LineTo(hdc, toX, toY)
```

<a id="sym-1155257"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::Polyline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 78 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::Polyline(u32 cacheId,const Vector<POINT> & polyLine)
```

AST · строки 78–81

```
80 Вызывает ::Polyline(hdc, polyLine.data(), int(polyLine.size()))
```

<a id="sym-1155258"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::PolyPolyline

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 83 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::PolyPolyline(const POINT * points,const u32 * lines,u32 lineCount)
```

AST · строки 83–86

```
85 Вызывает ::PolyPolyline(hdc, points, (const DWORD*)lines, int(lineCount))
```

<a id="sym-1155259"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::GetTextSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 88 · function

```
SIZE uba::VisualizerBackendGDI::PaintContextGDI::GetTextSize(StringView str)
```

AST · строки 88–92

```
90 Объявляет — SIZE s;
91 Возвращает GetTextExtentPoint32W(hdc, str.data, str.count, &s) ? s : SIZE()
```

<a id="sym-1155260"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::DrawCached

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 94 · function

```
void uba::VisualizerBackendGDI::PaintContextGDI::DrawCached(TraceView::BitmapCache & process,RECT rect,int offsetY,int textHeight,Font & processFont,RECT clippingRect,const Function<void (PaintContext & textCacheContext)> & func)
```

AST · строки 94–155

```
96 Если (!process.bitmap || process.bitmapDirty)
98   Если (!process.bitmap)
100     Если (owner.m_lastBitmapOffset == BitmapCacheHeight)
102       Если (owner.m_lastBitmap)
103         Вызывает owner.m_textBitmaps.push_back(owner.m_lastBitmap)
105       Записывает в owner.m_lastBitmapOffset значение 0
106       Записывает в owner.m_lastBitmap значение CreateCompatibleBitmap(hdc, 256, BitmapCacheHeight)
108     Записывает в process.bitmap значение owner.m_lastBitmap
109     Записывает в process.bitmapOffset значение owner.m_lastBitmapOffset
110     Обновляет owner.m_lastBitmapOffset операцией += с processFont.height
112   Если (lastSelectedBitmap != process.bitmap)
114     Вызывает SelectObject(textDC, process.bitmap)
115     Записывает в lastSelectedBitmap значение process.bitmap
118   Объявляет — PaintContextGDI textCacheContext{owner, NULL, textDC, clientSize };
119   Вызывает func(textCacheContext)
122 Если (lastSelectedBitmap != process.bitmap)
124   Вызывает SelectObject(textDC, process.bitmap)
125   Записывает в lastSelectedBitmap значение process.bitmap
128 Объявляет — int processWidth = rect.right - rect.left;
129 Объявляет — int width = Min(processWidth, 256);
130 Объявляет — int bitmapOffsetY = process.bitmapOffset;
131 Объявляет — int bltOffsetY = offsetY;
132 Если (bltOffsetY < 0)
134   Обновляет bitmapOffsetY операцией -= с bltOffsetY
135   Записывает в bltOffsetY значение 0
137 Объявляет — int height = Min(textHeight, processFont.height);
138 Если (bltOffsetY + height > textHeight)
139   Записывает в height значение textHeight - bltOffsetY
141 Объявляет — int left = rect.left;
142 Если (left <= -256 || height <= 0)
143   Завершает вызов без значения
145 Объявляет — int bitmapOffsetX = rect.left - left;
147 Если (left < clippingRect.left)
149   Объявляет — int diff = clippingRect.left - left;
150   Записывает в rect.left значение clippingRect.left
151   Обновляет width операцией -= с diff
152   Обновляет bitmapOffsetX операцией += с diff
154 Вызывает BitBlt(hdc, rect.left, rect.top + bltOffsetY, width, height, textDC, bitmapOffsetX, bitmapOffsetY, SRCCOPY)
```

<a id="sym-1155261"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::GetCursorClientPos

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 157 · function

```
POINT uba::VisualizerBackendGDI::PaintContextGDI::GetCursorClientPos()
```

AST · строки 157–163

```
159 Объявляет — POINT p;
160 Вызывает GetCursorPos(&p)
161 Вызывает ScreenToClient(hwnd, &p)
162 Возвращает p
```

<a id="sym-1155262"></a>

## uba::VisualizerBackendGDI::PaintContextGDI::PaintContextGDI

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 165 · function

```
uba::VisualizerBackendGDI::PaintContextGDI::PaintContextGDI(VisualizerBackendGDI & o,HWND hw,HDC dc,SIZE cs,HDC tdc=0)
```

AST · строки 165–165

```
165 Инициализирует — : owner(o), hwnd(hw), hdc(dc), clientSize(cs), textDC(tdc)
165 Пустое тело функции.
```

<a id="sym-1155263"></a>

## uba::VisualizerBackendGDI::VisualizerBackendGDI

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 181 · function

```
uba::VisualizerBackendGDI::VisualizerBackendGDI(VisualizerWin & owner)
```

AST · строки 181–183

```
181 Инициализирует — : m_owner(owner)
182 Пустое тело функции.
```

<a id="sym-1155264"></a>

## uba::VisualizerBackendGDI::GetName

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 185 · function

```
const tchar * uba::VisualizerBackendGDI::GetName()
```

Возвращает результат TC с аргументами "GDI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает TC("GDI")
```

<a id="sym-1155265"></a>

## uba::VisualizerBackendGDI::Init

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 187 · function

```
void uba::VisualizerBackendGDI::Init(void * windowHandle)
```

Передаёт управление m_owner.InitBrushes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает m_owner.InitBrushes()
```

<a id="sym-1155266"></a>

## uba::VisualizerBackendGDI::Reset

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 192 · function

```
void uba::VisualizerBackendGDI::Reset()
```

AST · строки 192–201

```
194 Перебор — for (HBITMAP bm : m_textBitmaps)
195   Вызывает DeleteObject(bm)
196 Вызывает m_textBitmaps.clear()
197 Вызывает DeleteObject(m_lastBitmap)
198 Записывает в m_lastBitmap значение 0
199 Записывает в m_lastBitmapOffset значение BitmapCacheHeight
200 Вызывает m_owner.InitBrushes()
```

<a id="sym-1155267"></a>

## uba::VisualizerBackendGDI::Resize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 203 · function

```
void uba::VisualizerBackendGDI::Resize(int width,int height)
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-1155268"></a>

## uba::VisualizerBackendGDI::Paint

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 207 · function

```
void uba::VisualizerBackendGDI::Paint(const Function<void (PaintContext & context,RECT rect)> & func)
```

AST · строки 207–254

```
209 Объявляет — HWND hwnd = m_owner.m_hwnd;
210 Объявляет — int clientWidth = m_owner.m_clientWidth;
211 Объявляет — int clientHeight = m_owner.m_clientHeight;
213 Объявляет — HDC hdc = GetDC(hwnd);
215 Объявляет — HDC memDC = CreateCompatibleDC(hdc);
217 Если (m_cachedBitmapSize.cx != clientWidth || m_cachedBitmapSize.cy != clientHeight)
219   Если (m_cachedBitmap)
220     Вызывает DeleteObject(m_cachedBitmap)
221   Записывает в m_cachedBitmap значение CreateCompatibleBitmap(hdc, clientWidth, clientHeight)
222   Записывает в m_cachedBitmapSize значение { clientWidth, clientHeight }
224 Объявляет — HGDIOBJ oldBmp = SelectObject(memDC, m_cachedBitmap);
226 Объявляет — RECT rect = { 0, 0, clientWidth, clientHeight };
227 Вызывает FillRect(memDC, &rect, (HBRUSH)m_owner.m_backgroundBrush)
228 Вызывает SetBkColor(memDC, m_owner.m_config.DarkMode ? RGB(70, 70, 70) : RGB(180, 180, 180))
229 Вызывает SetBkMode(memDC, TRANSPARENT)
231 Объявляет — HDC textDC = CreateCompatibleDC(memDC);
232 Вызывает SetTextColor(textDC, m_owner.m_textColor)
233 Вызывает SelectObject(textDC, m_owner.m_processFont.handle)
234 Вызывает SelectObject(textDC, GetStockObject(NULL_BRUSH))
235 Вызывает SetBkMode(textDC, TRANSPARENT)
237 Объявляет — HBITMAP nullBmp = CreateCompatibleBitmap(memDC, 1, 1);
238 Объявляет — HBITMAP oldBmp2 = (HBITMAP)SelectObject(textDC, nullBmp);
240 Объявляет — VisualizerBackendGDI::PaintContextGDI context(*this, hwnd, memDC, { clientWidth, clientHeight }, textDC);
242 Вызывает func(context, rect)
244 Вызывает SelectObject(textDC, oldBmp2)
245 Вызывает DeleteObject(nullBmp)
246 Вызывает DeleteDC(textDC)
248 Вызывает BitBlt(hdc, 0, 0, rect.right - rect.left, rect.bottom - rect.top, memDC, 0, 0, SRCCOPY)
250 Вызывает SelectObject(memDC, oldBmp)
251 Вызывает DeleteDC(memDC)
253 Вызывает ReleaseDC(hwnd, hdc)
```

<a id="sym-1155269"></a>

## uba::VisualizerBackendGDI::CreateContext

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 256 · function

```
PaintContext * uba::VisualizerBackendGDI::CreateContext(int clientWidth,int clientHeight)
```

AST · строки 256–259

```
258 Возвращает new PaintContextGDI(*this, NULL, NULL, { clientWidth, clientHeight })
```

<a id="sym-1155270"></a>

## uba::VisualizerBackendGDI::DeleteContext

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 261 · function

```
void uba::VisualizerBackendGDI::DeleteContext(PaintContext * context)
```

AST · строки 261–264

```
263 Операция — delete (PaintContextGDI*)context
```

<a id="sym-1155271"></a>

## uba::VisualizerBackendGDI::CreateSolidBrush

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 266 · function

```
BrushHandle uba::VisualizerBackendGDI::CreateSolidBrush(COLORREF color)
```

AST · строки 266–269

```
268 Возвращает ::CreateSolidBrush(color)
```

<a id="sym-1155272"></a>

## uba::VisualizerBackendGDI::CreatePen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 271 · function

```
PenHandle uba::VisualizerBackendGDI::CreatePen(COLORREF color)
```

AST · строки 271–274

```
273 Возвращает ::CreatePen(PS_SOLID, 1, color)
```

<a id="sym-1155273"></a>

## uba::VisualizerBackendGDI::CreateFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 276 · function

```
FontHandle uba::VisualizerBackendGDI::CreateFont(const tchar * font,int height,bool createUnderline)
```

AST · строки 276–280

```
278 Объявляет — DWORD underline = createUnderline ? 1 : 0;
279 Возвращает ::CreateFontW(4 - height, 0, 0, 0, FW_NORMAL, 0, underline, 0, ANSI_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH, font)
```

<a id="sym-1155274"></a>

## uba::VisualizerBackendGDI::DeleteFont

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerBackendGDI.h, строка 282 · function

```
void uba::VisualizerBackendGDI::DeleteFont(FontHandle font)
```

AST · строки 282–285

```
284 Вызывает ::DeleteObject(font)
```

<a id="sym-1155275"></a>

## uba::VisualizerWin::VisualizerWin

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 17 · prototype

```
uba::VisualizerWin::VisualizerWin(VisualizerConfig & config,Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155276"></a>

## uba::VisualizerWin::~VisualizerWin

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 18 · prototype

```
uba::VisualizerWin::~VisualizerWin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155277"></a>

## uba::VisualizerWin::ShowUsingListener

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 20 · prototype

```
bool uba::VisualizerWin::ShowUsingListener(const wchar_t * channelName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155278"></a>

## uba::VisualizerWin::ShowUsingNamedTrace

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 21 · prototype

```
bool uba::VisualizerWin::ShowUsingNamedTrace(const wchar_t * namedTrace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155279"></a>

## uba::VisualizerWin::ShowUsingSocket

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 22 · prototype

```
bool uba::VisualizerWin::ShowUsingSocket(NetworkBackend & backend,const wchar_t * host,u16 port=DefaultPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155280"></a>

## uba::VisualizerWin::ShowUsingFile

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 23 · prototype

```
bool uba::VisualizerWin::ShowUsingFile(const wchar_t * fileName,u32 replay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155281"></a>

## uba::VisualizerWin::HasWindow

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 25 · prototype

```
bool uba::VisualizerWin::HasWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155282"></a>

## uba::VisualizerWin::GetHwnd

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 26 · prototype

```
HWND uba::VisualizerWin::GetHwnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155283"></a>

## uba::VisualizerWin::Lock

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 27 · prototype

```
void uba::VisualizerWin::Lock(bool lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155284"></a>

## uba::VisualizerWin::StartHwndThread

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 30 · prototype

```
bool uba::VisualizerWin::StartHwndThread()
```

Комментарий исходника

```
private:
```

<a id="sym-1155285"></a>

## uba::VisualizerWin::PaintEmptyScreen

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 31 · prototype

```
void uba::VisualizerWin::PaintEmptyScreen(PaintContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155286"></a>

## uba::VisualizerWin::FinishIncompatible

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 32 · prototype

```
void uba::VisualizerWin::FinishIncompatible()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155287"></a>

## uba::VisualizerWin::CopyTextToClipboard

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 34 · prototype

```
void uba::VisualizerWin::CopyTextToClipboard(const TString & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155288"></a>

## uba::VisualizerWin::UpdateSelection

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 35 · prototype

```
bool uba::VisualizerWin::UpdateSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155289"></a>

## uba::VisualizerWin::UpdateScrollbars

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 36 · prototype

```
void uba::VisualizerWin::UpdateScrollbars(bool redraw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155290"></a>

## uba::VisualizerWin::ThreadLoop

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 37 · prototype

```
void uba::VisualizerWin::ThreadLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155291"></a>

## uba::VisualizerWin::Pause

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 38 · prototype

```
void uba::VisualizerWin::Pause(bool pause)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155292"></a>

## uba::VisualizerWin::StartDragToScroll

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 39 · prototype

```
void uba::VisualizerWin::StartDragToScroll(const POINT & anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155293"></a>

## uba::VisualizerWin::StopDragToScroll

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 40 · prototype

```
void uba::VisualizerWin::StopDragToScroll()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155294"></a>

## uba::VisualizerWin::SaveSettings

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 41 · prototype

```
void uba::VisualizerWin::SaveSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155295"></a>

## uba::VisualizerWin::ChangeFontSize

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 43 · prototype

```
void uba::VisualizerWin::ChangeFontSize(int offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155296"></a>

## uba::VisualizerWin::Redraw

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 44 · prototype

```
void uba::VisualizerWin::Redraw(bool now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155297"></a>

## uba::VisualizerWin::StopUpdate

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 45 · prototype

```
void uba::VisualizerWin::StopUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155298"></a>

## uba::VisualizerWin::UpdateTheme

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 46 · prototype

```
void uba::VisualizerWin::UpdateTheme()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155299"></a>

## uba::VisualizerWin::QueryInterface

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 49 · prototype

```
HRESULT STDMETHODCALLTYPE uba::VisualizerWin::QueryInterface(REFIID riid,void ** ppvObject)
```

Комментарий исходника

```
IUnknown interface
```

<a id="sym-1155300"></a>

## uba::VisualizerWin::AddRef

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 50 · prototype

```
ULONG STDMETHODCALLTYPE uba::VisualizerWin::AddRef(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155301"></a>

## uba::VisualizerWin::Release

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 51 · prototype

```
ULONG STDMETHODCALLTYPE uba::VisualizerWin::Release(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155302"></a>

## uba::VisualizerWin::DragEnter

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 53 · prototype

```
HRESULT STDMETHODCALLTYPE uba::VisualizerWin::DragEnter(__RPC__in_opt IDataObject * pDataObj,::DWORD grfKeyState,POINTL pt,__RPC__inout::DWORD * pdwEffect)
```

Комментарий исходника

```
IDropTarget interface
```

<a id="sym-1155303"></a>

## uba::VisualizerWin::DragOver

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 54 · prototype

```
HRESULT STDMETHODCALLTYPE uba::VisualizerWin::DragOver(::DWORD grfKeyState,POINTL pt,__RPC__inout::DWORD * pdwEffect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155304"></a>

## uba::VisualizerWin::DragLeave

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 55 · prototype

```
HRESULT STDMETHODCALLTYPE uba::VisualizerWin::DragLeave(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155305"></a>

## uba::VisualizerWin::Drop

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 56 · prototype

```
HRESULT STDMETHODCALLTYPE uba::VisualizerWin::Drop(__RPC__in_opt IDataObject * pDataObj,::DWORD grfKeyState,POINTL pt,__RPC__inout::DWORD * pdwEffect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155306"></a>

## uba::VisualizerWin::PostNewTrace

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 85 · prototype

```
void uba::VisualizerWin::PostNewTrace(u32 replay,bool paused)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155307"></a>

## uba::VisualizerWin::PostNewTitle

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 86 · prototype

```
void uba::VisualizerWin::PostNewTitle(const StringView & title)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155308"></a>

## uba::VisualizerWin::PostQuit

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 87 · prototype

```
void uba::VisualizerWin::PostQuit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155309"></a>

## uba::VisualizerWin::WinProc

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 88 · prototype

```
LRESULT uba::VisualizerWin::WinProc(HWND hWnd,UINT Msg,WPARAM wParam,LPARAM lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155310"></a>

## uba::VisualizerWin::StaticWinProc

Source/Programs/UnrealBuildAccelerator/Visualizer/Private/Windows/UbaVisualizerWin.h, строка 89 · prototype

```
LRESULT CALLBACK uba::VisualizerWin::StaticWinProc(HWND hWnd,UINT Msg,WPARAM wParam,LPARAM lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155311"></a>

## Lightmass::FLightSampleData::FLightSampleData

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 116 · function

```
Lightmass::FLightSampleData::FLightSampleData()
```

AST · строки 116–124

```
118 Записывает в bIsMapped значение false
119 Вызывает FMemory::Memzero(Coefficients,sizeof(Coefficients))
120 Записывает в SkyOcclusion[0] значение 0
121 Записывает в SkyOcclusion[1] значение 0
122 Записывает в SkyOcclusion[2] значение 0
123 Записывает в AOMaterialMask значение 0
```

<a id="sym-1155312"></a>

## Lightmass::FLightSampleData::GetColor

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 145 · function

```
FColor Lightmass::FLightSampleData::GetColor(int32 Component) const
```

AST · строки 145–152

```
147 Возвращает FColor( (uint8)FMath::Clamp<int32>(Coefficients[Component][0] * 255, 0, 255), (uint8)FMath::Clamp<int32>(Coefficients[Component][1] * 255, 0, 255), (uint8)FMath::Clamp<int32>(Coefficients[Component][2] * 255, 0, 255), 0)
```

<a id="sym-1155313"></a>

## Lightmass::FLightSample::FLightSample

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 160 · function

```
Lightmass::FLightSample::FLightSample()
```

AST · строки 160–160

```
160 Инициализирует — : FLightSampleData()
160 Пустое тело функции.
```

<a id="sym-1155314"></a>

## Lightmass::FLightSample::FLightSample

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 161 · function

```
Lightmass::FLightSample::FLightSample(EForceInit)
```

AST · строки 161–161

```
161 Инициализирует — : FLightSampleData()
161 Пустое тело функции.
```

<a id="sym-1155315"></a>

## Lightmass::FLightMapData2DData::FLightMapData2DData

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 193 · function

```
Lightmass::FLightMapData2DData::FLightMapData2DData(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 193–198

```
193 Инициализирует — : SizeX(InSizeX), SizeY(InSizeY), bHasSkyShadowing(false)
197 Пустое тело функции.
```

<a id="sym-1155316"></a>

## Lightmass::FShadowSampleData::GetColor

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 229 · function

```
FColor Lightmass::FShadowSampleData::GetColor(int32 Component) const
```

AST · строки 229–233

```
231 Объявляет — uint8 Gray = (uint8)FMath::Clamp<int32>(Visibility * 255, 0, 255);
232 Возвращает FColor(Gray, Gray, Gray, 0)
```

<a id="sym-1155317"></a>

## Lightmass::FShadowMapData2DData::FShadowMapData2DData

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 247 · function

```
Lightmass::FShadowMapData2DData::FShadowMapData2DData(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 247–251

```
247 Инициализирует — : SizeX(InSizeX), SizeY(InSizeY)
250 Пустое тело функции.
```

<a id="sym-1155318"></a>

## Lightmass::FSignedDistanceFieldShadowMapData2DData::FSignedDistanceFieldShadowMapData2DData

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 280 · function

```
Lightmass::FSignedDistanceFieldShadowMapData2DData::FSignedDistanceFieldShadowMapData2DData(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 280–283

```
280 Инициализирует — : FShadowMapData2DData(InSizeX, InSizeY)
282 Пустое тело функции.
```

<a id="sym-1155319"></a>

## Lightmass::FDebugStaticLightingRay::FDebugStaticLightingRay

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 359 · function

```
Lightmass::FDebugStaticLightingRay::FDebugStaticLightingRay()
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-1155320"></a>

## Lightmass::FDebugStaticLightingRay::FDebugStaticLightingRay

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 360 · function

```
Lightmass::FDebugStaticLightingRay::FDebugStaticLightingRay(const FVector4f & InStart,const FVector4f & InEnd,bool bInHit,bool bInPositive=false)
```

AST · строки 360–365

```
360 Инициализирует — : Start(InStart), End(InEnd), bHit(bInHit), bPositive(bInPositive)
365 Пустое тело функции.
```

<a id="sym-1155321"></a>

## Lightmass::FDebugLightingCacheRecord::FDebugLightingCacheRecord

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 382 · function

```
Lightmass::FDebugLightingCacheRecord::FDebugLightingCacheRecord()
```

AST · строки 382–385

```
382 Инициализирует — : bNearSelectedTexel(false), bAffectsSelectedTexel(false)
385 Пустое тело функции.
```

<a id="sym-1155322"></a>

## Lightmass::FDebugPhoton::FDebugPhoton

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 395 · function

```
Lightmass::FDebugPhoton::FDebugPhoton()
```

AST · строки 395–397

```
395 Инициализирует — : Id(-1)
397 Пустое тело функции.
```

<a id="sym-1155323"></a>

## Lightmass::FDebugPhoton::FDebugPhoton

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 399 · function

```
Lightmass::FDebugPhoton::FDebugPhoton(int32 InId,const FVector4f & InPosition,const FVector4f & InDirection,const FVector4f & InNormal)
```

AST · строки 399–404

```
399 Инициализирует — : Id(InId), Position(InPosition), Direction(InDirection), Normal(InNormal)
404 Пустое тело функции.
```

<a id="sym-1155324"></a>

## Lightmass::FDebugOctreeNode::FDebugOctreeNode

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 412 · function

```
Lightmass::FDebugOctreeNode::FDebugOctreeNode(const FVector4f & InCenter,const FVector4f & InExtent)
```

AST · строки 412–415

```
412 Инициализирует — : Center(InCenter), Extent(InExtent)
415 Пустое тело функции.
```

<a id="sym-1155325"></a>

## Lightmass::FDebugLightingOutput::FDebugLightingOutput

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 463 · function

```
Lightmass::FDebugLightingOutput::FDebugLightingOutput()
```

AST · строки 463–471

```
463 Инициализирует — : bValid(false), bDirectPhotonValid(false)
467 Цикл — for (int32 CornerIndex = 0; CornerIndex < NumTexelCorners; CornerIndex++)
469   Записывает в bCornerValid[CornerIndex] значение false
```

<a id="sym-1155326"></a>

## Lightmass::FDebugVolumeLightingSample::FDebugVolumeLightingSample

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 479 · function

```
Lightmass::FDebugVolumeLightingSample::FDebugVolumeLightingSample(const FVector4f & InPositionAndRadius,const FLinearColor & InAverageIncidentRadiance)
```

AST · строки 479–482

```
479 Инициализирует — : PositionAndRadius(InPositionAndRadius), AverageIncidentRadiance(InAverageIncidentRadiance)
482 Пустое тело функции.
```

<a id="sym-1155327"></a>

## Lightmass::CreateChannelNameWithLMExecutableHash

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 509 · function

```
FString Lightmass::CreateChannelNameWithLMExecutableHash(const FGuid & Guid,const int32 Version,const FSHAHash & LMExecutableHash,const FString & Extension)
```

AST · строки 509–512

```
511 Возвращает FString::Printf(TEXT("v%d.%08X%08X%08X%08X.%s.%s"), Version, Guid.A, Guid.B, Guid.C, Guid.D, *LMExecutableHash.ToString(), *Extension)
```

<a id="sym-1155328"></a>

## Lightmass::CreateChannelName

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 513 · function

```
FString Lightmass::CreateChannelName(const FGuid & Guid,const int32 Version,const FString & Extension)
```

AST · строки 513–516

```
515 Возвращает FString::Printf(TEXT("v%d.%08X%08X%08X%08X.%s"), Version, Guid.A, Guid.B, Guid.C, Guid.D, *Extension)
```

<a id="sym-1155329"></a>

## Lightmass::CreateChannelNameWithLMExecutableHash

Source/Programs/UnrealLightmass/Public/ImportExport.h, строка 528 · function

```
FString Lightmass::CreateChannelNameWithLMExecutableHash(const FSHAHash & Hash,const int32 Version,const FSHAHash & LMExecutableHash,const FString & Extension)
```

AST · строки 528–531

```
530 Возвращает FString::Printf(TEXT("v%d.%s.%s.%s"), Version, *Hash.ToString(), *LMExecutableHash.ToString(), *Extension)
```

<a id="sym-1155330"></a>

## Lightmass::FMaterialData::FMaterialData

Source/Programs/UnrealLightmass/Public/MaterialExport.h, строка 86 · function

```
Lightmass::FMaterialData::FMaterialData()
```

AST · строки 86–94

```
86 Инициализирует — : EmissiveBoost(1.0f) , DiffuseBoost(1.0f) , EmissiveSize(0) , DiffuseSize(0) , TransmissionSize(0) , NormalSize(0)
93 Пустое тело функции.
```

<a id="sym-1155331"></a>

## Lightmass::FSceneFileHeader::FSceneFileHeader

Source/Programs/UnrealLightmass/Public/SceneExport.h, строка 828 · function

```
Lightmass::FSceneFileHeader::FSceneFileHeader()
```

AST · строки 828–828

```
828 Пустое тело функции.
```

<a id="sym-1155332"></a>

## Lightmass::FSceneFileHeader::FSceneFileHeader

Source/Programs/UnrealLightmass/Public/SceneExport.h, строка 831 · prototype

```
Lightmass::FSceneFileHeader::FSceneFileHeader(const FSceneFileHeader & Other)
```

Комментарий исходника

```
Copy ctor that doesn't modify padding in FSceneFileHeader.
```

<a id="sym-1155333"></a>

## Lightmass::FLightData::ComputeLightProfileMultiplier

Source/Programs/UnrealLightmass/Public/SceneExport.h, строка 922 · function

```
float Lightmass::FLightData::ComputeLightProfileMultiplier(const TArray<uint8> & LightProfileTextureData,FVector3f WorldPosition,FVector3f LightPosition,FVector3f LightDirection,FVector3f LightTangent) const
```

AST · строки 922–949

```
925 Если (LightFlags & Lightmass::GI_LIGHT_USE_LIGHTPROFILE)
927   Объявляет — FVector3f LightBitangent = FVector3f::CrossProduct( LightTangent, LightDirection ).GetSafeNormal();
929   Объявляет — FMatrix44f LightTransform = FMatrix44f( LightDirection, LightBitangent, LightTangent, FVector4f(0.f, 0.f, 0.f, 1.f) );
930   Объявляет — FMatrix44f InvLightTransform = LightTransform.GetTransposed();
932   Объявляет — FVector3f ToLight = (LightPosition - WorldPosition).GetSafeNormal();
933   Объявляет — FVector3f LocalToLight = InvLightTransform.TransformVector( ToLight );
936   Объявляет — float DotProd = FVector3f::DotProduct(ToLight, LightDirection);
938   Объявляет — float Angle = FMath::Asin(DotProd);
940   Объявляет — float NormAngle = Angle / PI + 0.5f;
942   Объявляет — float TangentAngle = FMath::Atan2( -LocalToLight.Z, -LocalToLight.Y );
943   Объявляет — float NormTangentAngle = TangentAngle / (PI * 2.f) + 0.5f;
945   Возвращает FilterLightProfile( LightProfileTextureData, NormAngle, NormTangentAngle )
948 Возвращает 1.0f
```

<a id="sym-1155334"></a>

## Lightmass::FLightData::FilterLightProfile

Source/Programs/UnrealLightmass/Public/SceneExport.h, строка 954 · function

```
float Lightmass::FLightData::FilterLightProfile(const TArray<uint8> & LightProfileTextureData,const float X,const float Y) const
```

AST · строки 954–983

```
956 Объявляет — const uint32 SizeX = FMath::Sqrt( static_cast<float>(LightProfileTextureDataSize) );
957 Объявляет — const uint32 SizeY = LightProfileTextureDataSize / SizeX;
962 Объявляет — float UnNormalizedX = FMath::Clamp(X * SizeX, 0.0f, (float)(SizeX - 1));
963 Объявляет — float UnNormalizedY = FMath::Clamp(Y * SizeY, 0.0f, (float)(SizeY - 1));
965 Объявляет — uint32 X0 = (uint32)UnNormalizedX;
966 Объявляет — uint32 X1 = FMath::Min(X0 + 1, SizeX - 1);
968 Объявляет — uint32 Y0 = (uint32)UnNormalizedY;
969 Объявляет — uint32 Y1 = FMath::Min(Y0 + 1, SizeY - 1);
971 Объявляет — float XFraction = UnNormalizedX - X0;
972 Объявляет — float YFraction = UnNormalizedY - Y0;
974 Объявляет — float V00 = LightProfileTextureData[Y0 * SizeX + X0] / 255.0f;
975 Объявляет — float V10 = LightProfileTextureData[Y1 * SizeX + X0] / 255.0f;
976 Объявляет — float V01 = LightProfileTextureData[Y0 * SizeX + X1] / 255.0f;
977 Объявляет — float V11 = LightProfileTextureData[Y1 * SizeX + X1] / 255.0f;
979 Объявляет — float V0 = FMath::Lerp(V00, V10, YFraction);
980 Объявляет — float V1 = FMath::Lerp(V01, V11, YFraction);
982 Возвращает FMath::Lerp(V0, V1, XFraction)
```

<a id="sym-1155335"></a>

## Lightmass::FMaterialElementData::FMaterialElementData

Source/Programs/UnrealLightmass/Public/SceneExport.h, строка 1075 · function

```
Lightmass::FMaterialElementData::FMaterialElementData()
```

AST · строки 1075–1086

```
1075 Инициализирует — : bUseTwoSidedLighting(false) , bShadowIndirectOnly(false) , bUseEmissiveForStaticLighting(true) , bUseVertexNormalForHemisphereGather(false) , EmissiveLightFalloffExponent(2.0f) , EmissiveLightExplicitInfluenceRadius(0.0f) , EmissiveBoost(1.0f) , DiffuseBoost(1.0f) , FullyOccludedSamplesFraction(1.0f)
1085 Пустое тело функции.
```

<a id="sym-1155336"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/AIController.h, строка 42 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FAIMoveCompletedSignature,FAIRequestID,RequestID,EPathFollowingResult::Type,Result)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FAIMoveCompletedSignature,FAIRequestID,RequestID,EPathFollowingResult::Type,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1155337"></a>

## FFocusKnowledge::FFocusItem::FFocusItem

Source/Runtime/AIModule/Classes/AIController.h, строка 65 · function

```
FFocusKnowledge::FFocusItem::FFocusItem()
```

AST · строки 65–69

```
67 Записывает в Actor значение nullptr
68 Записывает в Position значение FAISystem::InvalidLocation
```

<a id="sym-1155338"></a>

## AAIController::AAIController

Source/Runtime/AIModule/Classes/AIController.h, строка 158 · prototype

```
AAIController::AAIController(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1159.md#sym-1158340)

<a id="sym-1155339"></a>

## AAIController::SetPawn

Source/Runtime/AIModule/Classes/AIController.h, строка 160 · prototype

```
void AAIController::SetPawn(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158365)

<a id="sym-1155340"></a>

## AAIController::MoveToActor

Source/Runtime/AIModule/Classes/AIController.h, строка 172 · prototype

```
EPathFollowingRequestResult::Type AAIController::MoveToActor(AActor * Goal,float AcceptanceRadius=-1,bool bStopOnOverlap=true,bool bUsePathfinding=true,bool bCanStrafe=true,TSubclassOf<UNavigationQueryFilter> FilterClass={},bool bAllowPartialPath=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158366)

Комментарий исходника

```
Makes AI go toward specified Goal actor (destination will be continuously updated), aborts any active path following
 @param AcceptanceRadius - finish move if pawn gets close enough
 @param bStopOnOverlap - add pawn's radius to AcceptanceRadius
 @param bUsePathfinding - use navigation data to calculate path (otherwise it will go in straight line)
 @param bCanStrafe - set focus related flag: bAllowStrafe
 @param FilterClass - navigation filter for pathfinding adjustments. If none specified DefaultNavigationFilterClass will be used
 @param bAllowPartialPath - use incomplete path when goal can't be reached
@note AcceptanceRadius has default value or -1 due to Header Parser not being able to recognize UPathFollowingComponent::DefaultAcceptanceRadius
```

<a id="sym-1155341"></a>

## AAIController::MoveToLocation

Source/Runtime/AIModule/Classes/AIController.h, строка 187 · prototype

```
EPathFollowingRequestResult::Type AAIController::MoveToLocation(const FVector & Dest,float AcceptanceRadius=-1,bool bStopOnOverlap=true,bool bUsePathfinding=true,bool bProjectDestinationToNavigation=false,bool bCanStrafe=true,TSubclassOf<UNavigationQueryFilter> FilterClass={},bool bAllowPartialPath=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158367)

Комментарий исходника

```
Makes AI go toward specified Dest location, aborts any active path following
 @param AcceptanceRadius - finish move if pawn gets close enough
 @param bStopOnOverlap - add pawn's radius to AcceptanceRadius
 @param bUsePathfinding - use navigation data to calculate path (otherwise it will go in straight line)
 @param bProjectDestinationToNavigation - project location on navigation data before using it
 @param bCanStrafe - set focus related flag: bAllowStrafe
 @param FilterClass - navigation filter for pathfinding adjustments. If none specified DefaultNavigationFilterClass will be used
 @param bAllowPartialPath - use incomplete path when goal can't be reached
@note AcceptanceRadius has default value or -1 due to Header Parser not being able to recognize UPathFollowingComponent::DefaultAcceptanceRadius
```

<a id="sym-1155342"></a>

## AAIController::MoveTo

Source/Runtime/AIModule/Classes/AIController.h, строка 196 · prototype

```
FPathFollowingRequestResult AAIController::MoveTo(const FAIMoveRequest & MoveRequest,FNavPathSharedPtr * OutPath=nullptr)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158369)

Комментарий исходника

```
Makes AI go toward specified destination
 @param MoveRequest - details about move
 @param OutPath - optional output param, filled in with assigned path
 @return struct holding MoveId and enum code
```

<a id="sym-1155343"></a>

## AAIController::RequestMove

Source/Runtime/AIModule/Classes/AIController.h, строка 199 · prototype

```
FAIRequestID AAIController::RequestMove(const FAIMoveRequest & MoveRequest,FNavPathSharedPtr Path)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158370)

Комментарий исходника

```
Passes move request and path object to path following
```

<a id="sym-1155344"></a>

## AAIController::FindPathForMoveRequest

Source/Runtime/AIModule/Classes/AIController.h, строка 206 · prototype

```
void AAIController::FindPathForMoveRequest(const FAIMoveRequest & MoveRequest,FPathFindingQuery & Query,FNavPathSharedPtr & OutPath) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158377)

Комментарий исходника

```
Finds path for given move request
 @param MoveRequest - details about move
 @param Query - pathfinding query for navigation system
 @param OutPath - generated path
```

<a id="sym-1155345"></a>

## AAIController::BuildPathfindingQuery

Source/Runtime/AIModule/Classes/AIController.h, строка 209 · prototype

```
bool AAIController::BuildPathfindingQuery(const FAIMoveRequest & MoveRequest,FPathFindingQuery & OutQuery) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158375)

Комментарий исходника

```
Helper function for creating pathfinding query for this agent from move request data
```

<a id="sym-1155346"></a>

## AAIController::BuildPathfindingQuery

Source/Runtime/AIModule/Classes/AIController.h, строка 212 · prototype

```
bool AAIController::BuildPathfindingQuery(const FAIMoveRequest & MoveRequest,const FVector & StartLocation,FPathFindingQuery & OutQuery) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158376)

Комментарий исходника

```
Helper function for creating pathfinding query for this agent from move request data and starting location
```

<a id="sym-1155347"></a>

## AAIController::PreparePathfinding

Source/Runtime/AIModule/Classes/AIController.h, строка 215 · prototype

```
UE_DEPRECATED_FORGAME (4.13,"This function is now deprecated, please use FindPathForMoveRequest() for adjusting Query or BuildPathfindingQuery() for getting one.")bool AAIController::PreparePathfinding(const FAIMoveRequest & MoveRequest,FPathFindingQuery & Query)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155348"></a>

## AAIController::RequestPathAndMove

Source/Runtime/AIModule/Classes/AIController.h, строка 218 · prototype

```
AAIController::RequestPathAndMove(const FAIMoveRequest & MoveRequest,FPathFindingQuery & Query)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155349"></a>

## AAIController::PauseMove

Source/Runtime/AIModule/Classes/AIController.h, строка 221 · prototype

```
bool AAIController::PauseMove(FAIRequestID RequestToPause)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158371)

Комментарий исходника

```
if AI is currently moving due to request given by RequestToPause, then the move will be paused
```

<a id="sym-1155350"></a>

## AAIController::ResumeMove

Source/Runtime/AIModule/Classes/AIController.h, строка 224 · prototype

```
bool AAIController::ResumeMove(FAIRequestID RequestToResume)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158372)

Комментарий исходника

```
resumes last AI-performed, paused request provided it's ID was equivalent to RequestToResume
```

<a id="sym-1155351"></a>

## AAIController::StopMovement

Source/Runtime/AIModule/Classes/AIController.h, строка 227 · prototype

```
void AAIController::StopMovement()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158373)

Комментарий исходника

```
Aborts the move the controller is currently performing
```

<a id="sym-1155352"></a>

## AAIController::OnMoveCompleted

Source/Runtime/AIModule/Classes/AIController.h, строка 230 · prototype

```
void AAIController::OnMoveCompleted(FAIRequestID RequestID,const FPathFollowingResult & Result)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158386)

Комментарий исходника

```
Called on completing current movement request
```

<a id="sym-1155353"></a>

## AAIController::OnMoveCompleted

Source/Runtime/AIModule/Classes/AIController.h, строка 233 · prototype

```
UE_DEPRECATED_FORGAME (4.13,"This function is now deprecated, please use version with EPathFollowingResultDetails parameter.")void AAIController::OnMoveCompleted(FAIRequestID RequestID,EPathFollowingResult::Type Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155354"></a>

## AAIController::GetCurrentMoveRequestID

Source/Runtime/AIModule/Classes/AIController.h, строка 236 · prototype

```
FAIRequestID AAIController::GetCurrentMoveRequestID() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158388)

Комментарий исходника

```
Returns the Move Request ID for the current move
```

<a id="sym-1155355"></a>

## AAIController::GetDefaultNavigationFilterClass

Source/Runtime/AIModule/Classes/AIController.h, строка 242 · function

```
TSubclassOf<UNavigationQueryFilter> AAIController::GetDefaultNavigationFilterClass() const
```

AST · строки 242–242

```
242 Возвращает DefaultNavigationFilterClass
```

<a id="sym-1155356"></a>

## AAIController::GetMoveStatus

Source/Runtime/AIModule/Classes/AIController.h, строка 246 · prototype

```
EPathFollowingStatus::Type AAIController::GetMoveStatus() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158380)

Комментарий исходника

```
Returns status of path following
```

<a id="sym-1155357"></a>

## AAIController::HasPartialPath

Source/Runtime/AIModule/Classes/AIController.h, строка 250 · prototype

```
bool AAIController::HasPartialPath() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158381)

Комментарий исходника

```
Returns true if the current PathFollowingComponent's path is partial (does not reach desired destination).
```

<a id="sym-1155358"></a>

## AAIController::GetImmediateMoveDestination

Source/Runtime/AIModule/Classes/AIController.h, строка 254 · prototype

```
FVector AAIController::GetImmediateMoveDestination() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158384)

Комментарий исходника

```
Returns position of current path segment's end.
```

<a id="sym-1155359"></a>

## AAIController::SetMoveBlockDetection

Source/Runtime/AIModule/Classes/AIController.h, строка 258 · prototype

```
void AAIController::SetMoveBlockDetection(bool bEnable)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158385)

Комментарий исходника

```
Updates state of movement block detection.
```

<a id="sym-1155360"></a>

## AAIController::RunBehaviorTree

Source/Runtime/AIModule/Classes/AIController.h, строка 262 · prototype

```
bool AAIController::RunBehaviorTree(UBehaviorTree * BTAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158389)

Комментарий исходника

```
Starts executing behavior tree.
```

<a id="sym-1155361"></a>

## AAIController::SetControlRotation

Source/Runtime/AIModule/Classes/AIController.h, строка 266 · prototype

```
void AAIController::SetControlRotation(const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158361)

Комментарий исходника

```
Set the control rotation. The RootComponent's rotation will also be updated to match
if bSkipRootComponentUpdate is false and RootComponent->bAbsoluteRotation is true.
```

<a id="sym-1155362"></a>

## AAIController::CleanupBrainComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 269 · prototype

```
void AAIController::CleanupBrainComponent()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158390)

<a id="sym-1155363"></a>

## AAIController::MergePaths

Source/Runtime/AIModule/Classes/AIController.h, строка 272 · prototype

```
void AAIController::MergePaths(const FNavPathSharedPtr & InitialPath,FNavPathSharedPtr & InOutMergedPath) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158368)

Комментарий исходника

```
Merges the remaining points of InitialPath, with the points of InOutMergedPath. The resulting merged path is outputted into InOutMergedPath.
```

<a id="sym-1155364"></a>

## AAIController::UseBlackboard

Source/Runtime/AIModule/Classes/AIController.h, строка 282 · prototype

```
bool AAIController::UseBlackboard(UBlackboardData * BlackboardAsset,UBlackboardComponent * & BlackboardComponent)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158394)

Комментарий исходника

```
Makes AI use the specified Blackboard asset & creates a Blackboard Component if one does not already exist.
@param	BlackboardAsset			The Blackboard asset to use.
@param	BlackboardComponent		The Blackboard component that was used or created to work with the passed-in Blackboard Asset.
@return true if we successfully linked the blackboard asset to the blackboard component.
```

<a id="sym-1155365"></a>

## AAIController::ShouldSyncBlackboardWith

Source/Runtime/AIModule/Classes/AIController.h, строка 285 · prototype

```
bool AAIController::ShouldSyncBlackboardWith(const UBlackboardComponent & OtherBlackboardComponent) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158395)

Комментарий исходника

```
does this AIController allow given UBlackboardComponent sync data with it
```

<a id="sym-1155366"></a>

## AAIController::ClaimTaskResource

Source/Runtime/AIModule/Classes/AIController.h, строка 288 · prototype

```
void AAIController::ClaimTaskResource(TSubclassOf<UGameplayTaskResource> ResourceClass)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158391)

<a id="sym-1155367"></a>

## AAIController::UnclaimTaskResource

Source/Runtime/AIModule/Classes/AIController.h, строка 291 · prototype

```
void AAIController::UnclaimTaskResource(TSubclassOf<UGameplayTaskResource> ResourceClass)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158392)

<a id="sym-1155368"></a>

## AAIController::OnUsingBlackBoard

Source/Runtime/AIModule/Classes/AIController.h, строка 295 · prototype

```
void AAIController::OnUsingBlackBoard(UBlackboardComponent * BlackboardComp,UBlackboardData * BlackboardAsset)
```

Явное объявление · строки 295–295

```
295 Объявляет событие AAIController::OnUsingBlackBoard для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1155369"></a>

## AAIController::InitializeBlackboard

Source/Runtime/AIModule/Classes/AIController.h, строка 297 · prototype

```
bool AAIController::InitializeBlackboard(UBlackboardComponent & BlackboardComp,UBlackboardData & BlackboardAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158393)

<a id="sym-1155370"></a>

## AAIController::GetFocalPoint

Source/Runtime/AIModule/Classes/AIController.h, строка 302 · prototype

```
FVector AAIController::GetFocalPoint() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158349)

Комментарий исходника

```
Retrieve the final position that controller should be looking at.
```

<a id="sym-1155371"></a>

## AAIController::GetFocalPointForPriority

Source/Runtime/AIModule/Classes/AIController.h, строка 304 · prototype

```
FVector AAIController::GetFocalPointForPriority(EAIFocusPriority::Type InPriority) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158348)

<a id="sym-1155372"></a>

## AAIController::GetFocalPointOnActor

Source/Runtime/AIModule/Classes/AIController.h, строка 308 · prototype

```
FVector AAIController::GetFocalPointOnActor(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158351)

Комментарий исходника

```
Retrieve the focal point this controller should focus to on given actor.
```

<a id="sym-1155373"></a>

## AAIController::K2_SetFocalPoint

Source/Runtime/AIModule/Classes/AIController.h, строка 312 · prototype

```
void AAIController::K2_SetFocalPoint(FVector FP)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158353)

Комментарий исходника

```
Set the position that controller should be looking at.
```

<a id="sym-1155374"></a>

## AAIController::K2_SetFocus

Source/Runtime/AIModule/Classes/AIController.h, строка 316 · prototype

```
void AAIController::K2_SetFocus(AActor * NewFocus)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158352)

Комментарий исходника

```
Set Focus for actor, will set FocalPoint as a result.
```

<a id="sym-1155375"></a>

## AAIController::GetFocusActor

Source/Runtime/AIModule/Classes/AIController.h, строка 320 · prototype

```
AActor * AAIController::GetFocusActor() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158350)

Комментарий исходника

```
Get the focused actor.
```

<a id="sym-1155376"></a>

## AAIController::GetFocusActorForPriority

Source/Runtime/AIModule/Classes/AIController.h, строка 322 · function

```
AActor * AAIController::GetFocusActorForPriority(EAIFocusPriority::Type InPriority) const
```

AST · строки 322–322

```
322 Возвращает FocusInformation.Priorities.IsValidIndex(InPriority) ? FocusInformation.Priorities[InPriority].Actor.Get() : nullptr
```

<a id="sym-1155377"></a>

## AAIController::K2_ClearFocus

Source/Runtime/AIModule/Classes/AIController.h, строка 326 · prototype

```
void AAIController::K2_ClearFocus()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158354)

Комментарий исходника

```
Clears Focus, will also clear FocalPoint as a result
```

<a id="sym-1155378"></a>

## AAIController::SuggestTossVelocity

Source/Runtime/AIModule/Classes/AIController.h, строка 341 · prototype

```
bool AAIController::SuggestTossVelocity(FVector & OutTossVelocity,FVector Start,FVector End,float TossSpeed,bool bPreferHighArc,float CollisionRadius=0,bool bOnlyTraceUp=false)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158396)

Комментарий исходника

```
Computes a launch velocity vector to toss a projectile and hit the given destination.
Performance note: Potentially expensive. Nonzero CollisionRadius and bOnlyTraceUp=false are the more expensive options.

@param OutTossVelocity - out param stuffed with the computed velocity to use
@param Start - desired start point of arc
@param End - desired end point of arc
@param TossSpeed - Initial speed of the theoretical projectile. Assumed to only change due to gravity for the entire lifetime of the projectile
@param CollisionSize (optional) - is the size of bounding box of the tossed actor (defaults to (0,0,0)
@param bOnlyTraceUp  (optional) - when true collision checks verifying the arc will only be done along the upward portion of the arc
@return - true if a valid arc was computed, false if no valid solution could be found
```

<a id="sym-1155379"></a>

## AAIController::Tick

Source/Runtime/AIModule/Classes/AIController.h, строка 344 · prototype

```
void AAIController::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158341)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1155380"></a>

## AAIController::PostInitializeComponents

Source/Runtime/AIModule/Classes/AIController.h, строка 345 · prototype

```
void AAIController::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158342)

<a id="sym-1155381"></a>

## AAIController::PostRegisterAllComponents

Source/Runtime/AIModule/Classes/AIController.h, строка 346 · prototype

```
void AAIController::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158343)

<a id="sym-1155382"></a>

## AAIController::OnPossess

Source/Runtime/AIModule/Classes/AIController.h, строка 351 · prototype

```
void AAIController::OnPossess(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158363)

<a id="sym-1155383"></a>

## AAIController::OnUnPossess

Source/Runtime/AIModule/Classes/AIController.h, строка 352 · prototype

```
void AAIController::OnUnPossess()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158364)

<a id="sym-1155384"></a>

## AAIController::ShouldPostponePathUpdates

Source/Runtime/AIModule/Classes/AIController.h, строка 355 · prototype

```
bool AAIController::ShouldPostponePathUpdates() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158374)

<a id="sym-1155385"></a>

## AAIController::DisplayDebug

Source/Runtime/AIModule/Classes/AIController.h, строка 356 · prototype

```
void AAIController::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158345)

<a id="sym-1155386"></a>

## AAIController::GrabDebugSnapshot

Source/Runtime/AIModule/Classes/AIController.h, строка 359 · prototype

```
void AAIController::GrabDebugSnapshot(FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158346)

<a id="sym-1155387"></a>

## AAIController::Reset

Source/Runtime/AIModule/Classes/AIController.h, строка 362 · prototype

```
void AAIController::Reset()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158344)

<a id="sym-1155388"></a>

## AAIController::LineOfSightTo

Source/Runtime/AIModule/Classes/AIController.h, строка 371 · prototype

```
bool AAIController::LineOfSightTo(const AActor * Other,FVector ViewPoint=FVector (ForceInit),bool bAlternateChecks=false) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158358)

Комментарий исходника

```
Checks line to center and top of other actor
@param Other is the actor whose visibility is being checked.
@param ViewPoint is eye position visibility is being checked from.  If vect(0,0,0) passed in, uses current viewtarget's eye position.
@param bAlternateChecks used only in AIController implementation
@return true if controller's pawn can see Other actor.
```

<a id="sym-1155389"></a>

## AAIController::ActorsPerceptionUpdated

Source/Runtime/AIModule/Classes/AIController.h, строка 375 · prototype

```
void AAIController::ActorsPerceptionUpdated(const TArray<AActor * > & UpdatedActors)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158359)

Комментарий исходника

```
Notifies AIController of changes in given actors' perception
```

<a id="sym-1155390"></a>

## AAIController::UpdateControlRotation

Source/Runtime/AIModule/Classes/AIController.h, строка 378 · prototype

```
void AAIController::UpdateControlRotation(float DeltaTime,bool bUpdatePawn=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158362)

Комментарий исходника

```
Update direction AI is looking based on FocalPoint
```

<a id="sym-1155391"></a>

## AAIController::SetFocalPoint

Source/Runtime/AIModule/Classes/AIController.h, строка 381 · prototype

```
void AAIController::SetFocalPoint(FVector NewFocus,EAIFocusPriority::Type InPriority=EAIFocusPriority::Gameplay)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158347)

Комментарий исходника

```
Set FocalPoint for given priority as absolute position or offset from base.
```

<a id="sym-1155392"></a>

## AAIController::SetFocus

Source/Runtime/AIModule/Classes/AIController.h, строка 384 · prototype

```
void AAIController::SetFocus(AActor * NewFocus,EAIFocusPriority::Type InPriority=EAIFocusPriority::Gameplay)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158355)

Комментарий исходника

```
Set Focus actor for given priority, will set FocalPoint as a result.
```

<a id="sym-1155393"></a>

## AAIController::ClearFocus

Source/Runtime/AIModule/Classes/AIController.h, строка 388 · prototype

```
void AAIController::ClearFocus(EAIFocusPriority::Type InPriority)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158356)

Комментарий исходника

```
Clears Focus for given priority, will also clear FocalPoint as a result
@param InPriority focus priority to clear. If you don't know what to use you probably mean EAIFocusPriority::Gameplay
```

<a id="sym-1155394"></a>

## AAIController::SetPerceptionComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 390 · prototype

```
void AAIController::SetPerceptionComponent(UAIPerceptionComponent & InPerceptionComponent)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158357)

<a id="sym-1155395"></a>

## AAIController::GetPerceptionComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 394 · function

```
UAIPerceptionComponent * AAIController::GetPerceptionComponent()
```

Возвращает результат GetAIPerceptionComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает GetAIPerceptionComponent()
```

<a id="sym-1155396"></a>

## AAIController::IsFollowingAPath

Source/Runtime/AIModule/Classes/AIController.h, строка 399 · prototype

```
bool AAIController::IsFollowingAPath() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158382)

Комментарий исходника

```
----------------------------------------------------------------------//
INavAgentInterface
----------------------------------------------------------------------//
```

<a id="sym-1155397"></a>

## AAIController::GetPathFollowingAgent

Source/Runtime/AIModule/Classes/AIController.h, строка 400 · prototype

```
IPathFollowingAgentInterface * AAIController::GetPathFollowingAgent() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158383)

<a id="sym-1155398"></a>

## AAIController::SetGenericTeamId

Source/Runtime/AIModule/Classes/AIController.h, строка 408 · prototype

```
void AAIController::SetGenericTeamId(const FGenericTeamId & NewTeamID)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158400)

<a id="sym-1155399"></a>

## AAIController::GetGenericTeamId

Source/Runtime/AIModule/Classes/AIController.h, строка 409 · function

```
FGenericTeamId AAIController::GetGenericTeamId() const
```

AST · строки 409–409

```
409 Возвращает TeamID
```

<a id="sym-1155400"></a>

## AAIController::GetGameplayTasksComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 414 · function

```
UGameplayTasksComponent * AAIController::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

Возвращает результат GetGameplayTasksComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает GetGameplayTasksComponent()
```

<a id="sym-1155401"></a>

## AAIController::GetGameplayTaskOwner

Source/Runtime/AIModule/Classes/AIController.h, строка 415 · function

```
AActor * AAIController::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

AST · строки 415–415

```
415 Возвращает const_cast<AAIController*>(this)
```

<a id="sym-1155402"></a>

## AAIController::GetGameplayTaskAvatar

Source/Runtime/AIModule/Classes/AIController.h, строка 416 · function

```
AActor * AAIController::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

Возвращает результат GetPawn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает GetPawn()
```

<a id="sym-1155403"></a>

## AAIController::GetGameplayTaskDefaultPriority

Source/Runtime/AIModule/Classes/AIController.h, строка 417 · function

```
uint8 AAIController::GetGameplayTaskDefaultPriority() const
```

AST · строки 417–417

```
417 Возвращает FGameplayTasks::DefaultPriority - 1
```

<a id="sym-1155404"></a>

## AAIController::GetGameplayTasksComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 419 · function

```
UGameplayTasksComponent * AAIController::GetGameplayTasksComponent() const
```

AST · строки 419–419

```
419 Возвращает CachedGameplayTasksComponent
```

<a id="sym-1155405"></a>

## AAIController::OnGameplayTaskInitialized

Source/Runtime/AIModule/Classes/AIController.h, строка 422 · function

```
void AAIController::OnGameplayTaskInitialized(UGameplayTask & Task)
```

AST · строки 422–422

```
422 Пустое тело функции.
```

<a id="sym-1155406"></a>

## AAIController::OnGameplayTaskActivated

Source/Runtime/AIModule/Classes/AIController.h, строка 423 · function

```
void AAIController::OnGameplayTaskActivated(UGameplayTask & Task)
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-1155407"></a>

## AAIController::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Classes/AIController.h, строка 424 · function

```
void AAIController::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 424–424

```
424 Пустое тело функции.
```

<a id="sym-1155408"></a>

## AAIController::OnGameplayTaskResourcesClaimed

Source/Runtime/AIModule/Classes/AIController.h, строка 427 · prototype

```
void AAIController::OnGameplayTaskResourcesClaimed(FGameplayResourceSet NewlyClaimed,FGameplayResourceSet FreshlyReleased)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158398)

<a id="sym-1155409"></a>

## AAIController::GetDebugIcon

Source/Runtime/AIModule/Classes/AIController.h, строка 432 · prototype

```
FString AAIController::GetDebugIcon() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158397)

Комментарий исходника

```
----------------------------------------------------------------------//
debug/dev-time
----------------------------------------------------------------------//
```

<a id="sym-1155410"></a>

## AAIController::ToggleAIIgnorePlayers

Source/Runtime/AIModule/Classes/AIController.h, строка 435 · function

```
void AAIController::ToggleAIIgnorePlayers()
```

AST · строки 435–435

```
435 Записывает в bAIIgnorePlayers значение !bAIIgnorePlayers
```

<a id="sym-1155411"></a>

## AAIController::AreAIIgnoringPlayers

Source/Runtime/AIModule/Classes/AIController.h, строка 436 · function

```
bool AAIController::AreAIIgnoringPlayers()
```

AST · строки 436–436

```
436 Возвращает bAIIgnorePlayers
```

<a id="sym-1155412"></a>

## AAIController::GetPathFollowingComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 444 · function

```
UPathFollowingComponent * AAIController::GetPathFollowingComponent() const
```

AST · строки 444–444

```
444 Возвращает PathFollowingComponent
```

<a id="sym-1155413"></a>

## AAIController::GetAIPerceptionComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 446 · function

```
UAIPerceptionComponent * AAIController::GetAIPerceptionComponent()
```

AST · строки 446–446

```
446 Возвращает PerceptionComponent
```

<a id="sym-1155414"></a>

## AAIController::GetAIPerceptionComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 448 · function

```
const UAIPerceptionComponent * AAIController::GetAIPerceptionComponent() const
```

AST · строки 448–448

```
448 Возвращает PerceptionComponent
```

<a id="sym-1155415"></a>

## AAIController::GetBrainComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 450 · function

```
UBrainComponent * AAIController::GetBrainComponent() const
```

AST · строки 450–450

```
450 Возвращает BrainComponent
```

<a id="sym-1155416"></a>

## AAIController::GetBlackboardComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 451 · function

```
const UBlackboardComponent * AAIController::GetBlackboardComponent() const
```

AST · строки 451–451

```
451 Возвращает Blackboard
```

<a id="sym-1155417"></a>

## AAIController::GetBlackboardComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 452 · function

```
UBlackboardComponent * AAIController::GetBlackboardComponent()
```

AST · строки 452–452

```
452 Возвращает Blackboard
```

<a id="sym-1155418"></a>

## AAIController::SetPathFollowingComponent

Source/Runtime/AIModule/Classes/AIController.h, строка 457 · prototype

```
void AAIController::SetPathFollowingComponent(UPathFollowingComponent * NewPFComponent)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158399)

Комментарий исходника

```
Note that this function does not do any pathfollowing state transfer. 
Intended to be called as part of initialization/setup process
```

<a id="sym-1155419"></a>

## FAISystem::IsValidControllerAndHasValidPawn

Source/Runtime/AIModule/Classes/AIController.h, строка 465 · function

```
bool FAISystem::IsValidControllerAndHasValidPawn(const AController * Controller)
```

AST · строки 465–469

```
467 Возвращает Controller != nullptr && Controller->IsPendingKillPending() == false && Controller->GetPawn() != nullptr && Controller->GetPawn()->IsPendingKillPending() == false
```

<a id="sym-1155420"></a>

## IAIResourceInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/AIModule/Classes/AIResourceInterface.h, строка 19 · function

```
IAIResourceInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 19–22

```
22 Пустое тело функции.
```

<a id="sym-1155421"></a>

## IAIResourceInterface::ClearResourceLock

Source/Runtime/AIModule/Classes/AIResourceInterface.h, строка 25 · function

```
void IAIResourceInterface::ClearResourceLock(EAIRequestPriority::Type LockSource)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1155422"></a>

## IAIResourceInterface::ForceUnlockResource

Source/Runtime/AIModule/Classes/AIResourceInterface.h, строка 28 · function

```
void IAIResourceInterface::ForceUnlockResource()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1155423"></a>

## IAIResourceInterface::IsResourceLocked

Source/Runtime/AIModule/Classes/AIResourceInterface.h, строка 31 · function

```
bool IAIResourceInterface::IsResourceLocked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1155424"></a>

## UAIResource_Movement::GenerateDebugDescription

Source/Runtime/AIModule/Classes/AIResources.h, строка 15 · prototype

```
FString UAIResource_Movement::GenerateDebugDescription() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158428)

<a id="sym-1155425"></a>

## UAISubsystem::UAISubsystem

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 24 · prototype

```
UAISubsystem::UAISubsystem(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1159.md#sym-1158430)

<a id="sym-1155426"></a>

## UAISubsystem::GetWorld

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 26 · prototype

```
UWorld * UAISubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158431)

<a id="sym-1155427"></a>

## UAISubsystem::BeginDestroy

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 27 · prototype

```
void UAISubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158432)

<a id="sym-1155428"></a>

## UAISubsystem::GetTickableGameObjectWorld

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 30 · function

```
UWorld * UAISubsystem::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorldFast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает GetWorldFast()
```

<a id="sym-1155429"></a>

## UAISubsystem::Tick

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 31 · function

```
void UAISubsystem::Tick(float DeltaTime)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1155430"></a>

## UAISubsystem::GetTickableTickType

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 32 · prototype

```
ETickableTickType UAISubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158433)

<a id="sym-1155431"></a>

## UAISubsystem::GetStatId

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 33 · prototype

```
TStatId UAISubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158434)

<a id="sym-1155432"></a>

## UAISubsystem::GetWorldFast

Source/Runtime/AIModule/Classes/AISubsystem.h, строка 36 · function

```
UWorld * UAISubsystem::GetWorldFast() const
```

AST · строки 36–36

```
36 Возвращает AISystem ? AISystem->GetOuterWorld() : GetOuter()->GetWorld()
```

<a id="sym-1155433"></a>

## UAISystem::UAISystem

Source/Runtime/AIModule/Classes/AISystem.h, строка 140 · prototype

```
UAISystem::UAISystem(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158436)

<a id="sym-1155434"></a>

## UAISystem::BeginDestroy

Source/Runtime/AIModule/Classes/AISystem.h, строка 142 · prototype

```
void UAISystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158437)

<a id="sym-1155435"></a>

## UAISystem::PostInitProperties

Source/Runtime/AIModule/Classes/AISystem.h, строка 144 · prototype

```
void UAISystem::PostInitProperties()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158438)

<a id="sym-1155436"></a>

## UAISystem::InitializeActorsForPlay

Source/Runtime/AIModule/Classes/AISystem.h, строка 147 · prototype

```
void UAISystem::InitializeActorsForPlay(bool bTimeGotReset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158442)

Комментарий исходника

```
UAISystemBase begin
```

<a id="sym-1155437"></a>

## UAISystem::WorldOriginLocationChanged

Source/Runtime/AIModule/Classes/AISystem.h, строка 148 · prototype

```
void UAISystem::WorldOriginLocationChanged(FIntVector OldOriginLocation,FIntVector NewOriginLocation)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158443)

<a id="sym-1155438"></a>

## UAISystem::CleanupWorld

Source/Runtime/AIModule/Classes/AISystem.h, строка 149 · prototype

```
void UAISystem::CleanupWorld(bool bSessionEnded=true,bool bCleanupResources=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158445)

<a id="sym-1155439"></a>

## UAISystem::CleanupWorld

Source/Runtime/AIModule/Classes/AISystem.h, строка 151 · prototype

```
void UAISystem::CleanupWorld(bool bSessionEnded,bool bCleanupResources,UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158444)

<a id="sym-1155440"></a>

## UAISystem::StartPlay

Source/Runtime/AIModule/Classes/AISystem.h, строка 152 · prototype

```
void UAISystem::StartPlay()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158439)

<a id="sym-1155441"></a>

## UAISystem::GetBehaviorTreeManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 156 · function

```
UBehaviorTreeManager * UAISystem::GetBehaviorTreeManager()
```

AST · строки 156–156

```
156 Возвращает BehaviorTreeManager
```

<a id="sym-1155442"></a>

## UAISystem::GetBehaviorTreeManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 158 · function

```
const UBehaviorTreeManager * UAISystem::GetBehaviorTreeManager() const
```

AST · строки 158–158

```
158 Возвращает BehaviorTreeManager
```

<a id="sym-1155443"></a>

## UAISystem::GetEnvironmentQueryManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 161 · function

```
UEnvQueryManager * UAISystem::GetEnvironmentQueryManager()
```

AST · строки 161–161

```
161 Возвращает EnvironmentQueryManager
```

<a id="sym-1155444"></a>

## UAISystem::GetEnvironmentQueryManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 163 · function

```
const UEnvQueryManager * UAISystem::GetEnvironmentQueryManager() const
```

AST · строки 163–163

```
163 Возвращает EnvironmentQueryManager
```

<a id="sym-1155445"></a>

## UAISystem::GetPerceptionSystem

Source/Runtime/AIModule/Classes/AISystem.h, строка 165 · function

```
UAIPerceptionSystem * UAISystem::GetPerceptionSystem()
```

AST · строки 165–165

```
165 Возвращает PerceptionSystem
```

<a id="sym-1155446"></a>

## UAISystem::GetPerceptionSystem

Source/Runtime/AIModule/Classes/AISystem.h, строка 166 · function

```
const UAIPerceptionSystem * UAISystem::GetPerceptionSystem() const
```

AST · строки 166–166

```
166 Возвращает PerceptionSystem
```

<a id="sym-1155447"></a>

## UAISystem::GetHotSpotManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 168 · function

```
UAIHotSpotManager * UAISystem::GetHotSpotManager()
```

AST · строки 168–168

```
168 Возвращает HotSpotManager
```

<a id="sym-1155448"></a>

## UAISystem::GetHotSpotManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 169 · function

```
const UAIHotSpotManager * UAISystem::GetHotSpotManager() const
```

AST · строки 169–169

```
169 Возвращает HotSpotManager
```

<a id="sym-1155449"></a>

## UAISystem::GetNavLocalGridManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 171 · function

```
UNavLocalGridManager * UAISystem::GetNavLocalGridManager()
```

AST · строки 171–171

```
171 Возвращает NavLocalGrids
```

<a id="sym-1155450"></a>

## UAISystem::GetNavLocalGridManager

Source/Runtime/AIModule/Classes/AISystem.h, строка 172 · function

```
const UNavLocalGridManager * UAISystem::GetNavLocalGridManager() const
```

AST · строки 172–172

```
172 Возвращает NavLocalGrids
```

<a id="sym-1155451"></a>

## UAISystem::GetCurrentSafe

Source/Runtime/AIModule/Classes/AISystem.h, строка 174 · function

```
UAISystem * UAISystem::GetCurrentSafe(UWorld * World)
```

AST · строки 174–177

```
176 Возвращает World != nullptr ? Cast<UAISystem>(World->GetAISystem()) : NULL
```

<a id="sym-1155452"></a>

## UAISystem::GetCurrent

Source/Runtime/AIModule/Classes/AISystem.h, строка 179 · function

```
UAISystem * UAISystem::GetCurrent(UWorld & World)
```

AST · строки 179–182

```
181 Возвращает Cast<UAISystem>(World.GetAISystem())
```

<a id="sym-1155453"></a>

## UAISystem::GetOuterWorld

Source/Runtime/AIModule/Classes/AISystem.h, строка 184 · function

```
UWorld * UAISystem::GetOuterWorld() const
```

AST · строки 184–184

```
184 Возвращает Cast<UWorld>(GetOuter())
```

<a id="sym-1155454"></a>

## UAISystem::GetWorld

Source/Runtime/AIModule/Classes/AISystem.h, строка 186 · function

```
UWorld * UAISystem::GetWorld() const
```

Возвращает результат GetOuterWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает GetOuterWorld()
```

<a id="sym-1155455"></a>

## UAISystem::AddReferenceFromProxyObject

Source/Runtime/AIModule/Classes/AISystem.h, строка 188 · function

```
void UAISystem::AddReferenceFromProxyObject(UAIAsyncTaskBlueprintProxy * BlueprintProxy)
```

Передаёт управление AllProxyObjects.AddUnique с аргументами BlueprintProxy. Сам вызов записан как отдельная инструкция.

AST · строки 188–188

```
188 Вызывает AllProxyObjects.AddUnique(BlueprintProxy)
```

<a id="sym-1155456"></a>

## UAISystem::RemoveReferenceToProxyObject

Source/Runtime/AIModule/Classes/AISystem.h, строка 190 · function

```
void UAISystem::RemoveReferenceToProxyObject(UAIAsyncTaskBlueprintProxy * BlueprintProxy)
```

Передаёт управление AllProxyObjects.RemoveSwap с аргументами BlueprintProxy. Сам вызов записан как отдельная инструкция.

AST · строки 190–190

```
190 Вызывает AllProxyObjects.RemoveSwap(BlueprintProxy)
```

<a id="sym-1155457"></a>

## UAISystem::AIIgnorePlayers

Source/Runtime/AIModule/Classes/AISystem.h, строка 196 · prototype

```
void UAISystem::AIIgnorePlayers()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158446)

Комментарий исходника

```
----------------------------------------------------------------------//
cheats
----------------------------------------------------------------------//
```

<a id="sym-1155458"></a>

## UAISystem::AILoggingVerbose

Source/Runtime/AIModule/Classes/AISystem.h, строка 199 · prototype

```
void UAISystem::AILoggingVerbose()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158447)

<a id="sym-1155459"></a>

## UAISystem::RunEQS

Source/Runtime/AIModule/Classes/AISystem.h, строка 202 · prototype

```
void UAISystem::RunEQS(const FString & QueryName,UObject * Target)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158448)

Комментарий исходника

```
insta-runs EQS query for given Target
```

<a id="sym-1155460"></a>

## UAISystem::FBlackboardDataToComponentsIterator::FBlackboardDataToComponentsIterator

Source/Runtime/AIModule/Classes/AISystem.h, строка 211 · prototype

```
UAISystem::FBlackboardDataToComponentsIterator::FBlackboardDataToComponentsIterator(FBlackboardDataToComponentsMap & BlackboardDataToComponentsMap,class UBlackboardData * BlackboardAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158449)

<a id="sym-1155461"></a>

## UAISystem::FBlackboardDataToComponentsIterator::operator ++

Source/Runtime/AIModule/Classes/AISystem.h, строка 213 · function

```
FBlackboardDataToComponentsIterator & UAISystem::FBlackboardDataToComponentsIterator::operator ++()
```

Границы Ctags · строки 213–218

```
215 Операция — ++GetCurrentIteratorRef()
216 Вызывает TryMoveIteratorToParentBlackboard()
217 Возвращает *this
```

<a id="sym-1155462"></a>

## UAISystem::FBlackboardDataToComponentsIterator::operator ++

Source/Runtime/AIModule/Classes/AISystem.h, строка 219 · function

```
FBlackboardDataToComponentsIterator UAISystem::FBlackboardDataToComponentsIterator::operator ++(int)
```

AST · строки 219–225

```
221 Объявляет — FBlackboardDataToComponentsIterator Tmp(*this);
222 Операция — ++GetCurrentIteratorRef()
223 Вызывает TryMoveIteratorToParentBlackboard()
224 Возвращает Tmp
```

<a id="sym-1155463"></a>

## UAISystem::FBlackboardDataToComponentsIterator::operator bool

Source/Runtime/AIModule/Classes/AISystem.h, строка 227 · function

```
UAISystem::FBlackboardDataToComponentsIterator::operator bool() const
```

Границы Ctags · строки 227–227

```
227 Возвращает CurrentIteratorIndex < Iterators.Num() && (bool)GetCurrentIteratorRef()
```

<a id="sym-1155464"></a>

## UAISystem::FBlackboardDataToComponentsIterator::operator !

Source/Runtime/AIModule/Classes/AISystem.h, строка 228 · function

```
bool UAISystem::FBlackboardDataToComponentsIterator::operator !() const
```

AST · строки 228–228

```
228 Возвращает !(bool)*this
```

<a id="sym-1155465"></a>

## UAISystem::FBlackboardDataToComponentsIterator::Key

Source/Runtime/AIModule/Classes/AISystem.h, строка 230 · function

```
UBlackboardData * UAISystem::FBlackboardDataToComponentsIterator::Key() const
```

AST · строки 230–230

```
230 Возвращает GetCurrentIteratorRef().Key().Get()
```

<a id="sym-1155466"></a>

## UAISystem::FBlackboardDataToComponentsIterator::Value

Source/Runtime/AIModule/Classes/AISystem.h, строка 231 · function

```
UBlackboardComponent * UAISystem::FBlackboardDataToComponentsIterator::Value() const
```

AST · строки 231–231

```
231 Возвращает GetCurrentIteratorRef().Value().Get()
```

<a id="sym-1155467"></a>

## UAISystem::FBlackboardDataToComponentsIterator::GetCurrentIteratorRef

Source/Runtime/AIModule/Classes/AISystem.h, строка 234 · function

```
const FBlackboardDataToComponentsMap::TConstKeyIterator & UAISystem::FBlackboardDataToComponentsIterator::GetCurrentIteratorRef() const
```

Возвращает результат индексирования Iterators значением CurrentIteratorIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Iterators.

Границы Ctags · строки 234–234

```
234 Возвращает Iterators[CurrentIteratorIndex]
```

<a id="sym-1155468"></a>

## UAISystem::FBlackboardDataToComponentsIterator::GetCurrentIteratorRef

Source/Runtime/AIModule/Classes/AISystem.h, строка 235 · function

```
FBlackboardDataToComponentsMap::TConstKeyIterator & UAISystem::FBlackboardDataToComponentsIterator::GetCurrentIteratorRef()
```

Возвращает результат индексирования Iterators значением CurrentIteratorIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Iterators.

Границы Ctags · строки 235–235

```
235 Возвращает Iterators[CurrentIteratorIndex]
```

<a id="sym-1155469"></a>

## UAISystem::FBlackboardDataToComponentsIterator::TryMoveIteratorToParentBlackboard

Source/Runtime/AIModule/Classes/AISystem.h, строка 237 · function

```
void UAISystem::FBlackboardDataToComponentsIterator::TryMoveIteratorToParentBlackboard()
```

AST · строки 237–244

```
239 Если (!GetCurrentIteratorRef() && CurrentIteratorIndex < Iterators.Num() - 1)
241   Операция — ++CurrentIteratorIndex
242   Вызывает TryMoveIteratorToParentBlackboard()
```

<a id="sym-1155470"></a>

## UAISystem::RegisterBlackboardComponent

Source/Runtime/AIModule/Classes/AISystem.h, строка 260 · prototype

```
void UAISystem::RegisterBlackboardComponent(class UBlackboardData & BlackboardAsset,class UBlackboardComponent & BlackboardComp)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158450)

Комментарий исходника

```
Registers a UBlackboardComponent instance with this blackboard data asset.
This will also register the component for each parent UBlackboardData
asset. This should be called after the component has been initialized
(i.e. InitializeComponent). The user is responsible for calling
UnregisterBlackboardComponent (i.e. UninitializeComponent).
```

<a id="sym-1155471"></a>

## UAISystem::UnregisterBlackboardComponent

Source/Runtime/AIModule/Classes/AISystem.h, строка 267 · prototype

```
void UAISystem::UnregisterBlackboardComponent(class UBlackboardData & BlackboardAsset,class UBlackboardComponent & BlackboardComp)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158451)

Комментарий исходника

```
Unregisters a UBlackboardComponent instance with this blackboard data
asset. This should be called before the component has been uninitialized
(i.e. UninitializeComponent).
```

<a id="sym-1155472"></a>

## UAISystem::CreateBlackboardDataToComponentsIterator

Source/Runtime/AIModule/Classes/AISystem.h, строка 274 · prototype

```
FBlackboardDataToComponentsIterator UAISystem::CreateBlackboardDataToComponentsIterator(class UBlackboardData & BlackboardAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158452)

Комментарий исходника

```
Creates a forward only iterator for that will iterate all
UBlackboardComponent instances that reference the specified
BlackboardAsset and it's parents.
```

<a id="sym-1155473"></a>

## UAISystem::ConditionalLoadDebuggerPlugin

Source/Runtime/AIModule/Classes/AISystem.h, строка 276 · prototype

```
void UAISystem::ConditionalLoadDebuggerPlugin()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158453)

<a id="sym-1155474"></a>

## UAISystem::GetRandomStream

Source/Runtime/AIModule/Classes/AISystem.h, строка 278 · function

```
const FRandomStream & UAISystem::GetRandomStream()
```

Границы Ctags · строки 278–278

```
278 Возвращает RandomStream
```

<a id="sym-1155475"></a>

## UAISystem::SeedRandomStream

Source/Runtime/AIModule/Classes/AISystem.h, строка 279 · function

```
void UAISystem::SeedRandomStream(const int32 Seed)
```

Возвращает результат RandomStream.Initialize с аргументами Seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает RandomStream.Initialize(Seed)
```

<a id="sym-1155476"></a>

## UAISystem::OnActorSpawned

Source/Runtime/AIModule/Classes/AISystem.h, строка 282 · prototype

```
void UAISystem::OnActorSpawned(AActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158440)

<a id="sym-1155477"></a>

## UAISystem::OnPawnBeginPlay

Source/Runtime/AIModule/Classes/AISystem.h, строка 283 · prototype

```
void UAISystem::OnPawnBeginPlay(APawn * Pawn)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158441)

<a id="sym-1155478"></a>

## UAISystem::LoadDebuggerPlugin

Source/Runtime/AIModule/Classes/AISystem.h, строка 285 · prototype

```
void UAISystem::LoadDebuggerPlugin()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158454)

<a id="sym-1155479"></a>

## FAISystem::IsValidLocation

Source/Runtime/AIModule/Classes/AITypes.h, строка 29 · function

```
bool FAISystem::IsValidLocation(const FVector & TestLocation)
```

AST · строки 29–34

```
31 Возвращает -InvalidLocation.X < TestLocation.X && TestLocation.X < InvalidLocation.X && -InvalidLocation.Y < TestLocation.Y && TestLocation.Y < InvalidLocation.Y && -InvalidLocation.Z < TestLocation.Z && TestLocation.Z < InvalidLocation.Z
```

<a id="sym-1155480"></a>

## FAISystem::IsValidDirection

Source/Runtime/AIModule/Classes/AITypes.h, строка 36 · function

```
bool FAISystem::IsValidDirection(const FVector & TestVector)
```

AST · строки 36–39

```
38 Возвращает IsValidLocation(TestVector) == true && TestVector.IsZero() == false
```

<a id="sym-1155481"></a>

## FAISystem::IsValidRotation

Source/Runtime/AIModule/Classes/AITypes.h, строка 41 · function

```
bool FAISystem::IsValidRotation(const FRotator & TestRotation)
```

Результат определяет оператор != для левого операнда TestRotation и правого операнда InvalidRotation.

AST · строки 41–44

```
43 Возвращает TestRotation != InvalidRotation
```

<a id="sym-1155482"></a>

## FAISystem::IsValidOrientation

Source/Runtime/AIModule/Classes/AITypes.h, строка 46 · function

```
bool FAISystem::IsValidOrientation(const FQuat & TestOrientation)
```

Результат определяет оператор != для левого операнда TestOrientation и правого операнда InvalidOrientation.

AST · строки 46–49

```
48 Возвращает TestOrientation != InvalidOrientation
```

<a id="sym-1155483"></a>

## FAISystem::PickAIOption

Source/Runtime/AIModule/Classes/AITypes.h, строка 77 · function

```
bool FAISystem::PickAIOption(EAIOptionFlag::Type Option,bool DefaultOption)
```

AST · строки 77–80

```
79 Возвращает Option == EAIOptionFlag::Default ? DefaultOption : (Option == EAIOptionFlag::Enable)
```

<a id="sym-1155484"></a>

## FAISystem::BoolToAIOption

Source/Runtime/AIModule/Classes/AITypes.h, строка 82 · function

```
EAIOptionFlag::Type FAISystem::BoolToAIOption(bool Value)
```

Выбирает возвращаемое выражение по условию Value. При истинном условии вычисляется EAIOptionFlag::Enable, при ложном — EAIOptionFlag::Disable.

AST · строки 82–85

```
84 Возвращает Value ? EAIOptionFlag::Enable : EAIOptionFlag::Disable
```

<a id="sym-1155485"></a>

## FAINamedID::GetCounter

Source/Runtime/AIModule/Classes/AITypes.h, строка 171 · function

```
TCounter & FAINamedID::GetCounter()
```

Границы Ctags · строки 171–174

```
173 Возвращает Counter
```

<a id="sym-1155486"></a>

## FAINamedID::FAINamedID

Source/Runtime/AIModule/Classes/AITypes.h, строка 177 · function

```
FAINamedID::FAINamedID(const FName & InName,typename TCounter::Type InIndex)
```

AST · строки 177–181

```
178 Инициализирует — : Index(InIndex), Name(InName)
180 Вызывает GetCounter().OnIndexForced(InIndex)
```

<a id="sym-1155487"></a>

## FAINamedID::FAINamedID

Source/Runtime/AIModule/Classes/AITypes.h, строка 184 · function

```
FAINamedID::FAINamedID(const FName & InName)
```

AST · строки 184–186

```
185 Инициализирует — : Index(GetCounter().GetNextAvailableID()), Name(InName)
186 Пустое тело функции.
```

<a id="sym-1155488"></a>

## FAINamedID::FAINamedID

Source/Runtime/AIModule/Classes/AITypes.h, строка 188 · function

```
FAINamedID::FAINamedID(const FAINamedID & Other)
```

AST · строки 188–190

```
189 Инициализирует — : Index(Other.Index), Name(Other.Name)
190 Пустое тело функции.
```

<a id="sym-1155489"></a>

## FAINamedID::operator =

Source/Runtime/AIModule/Classes/AITypes.h, строка 192 · function

```
FAINamedID & FAINamedID::operator =(const FAINamedID & Other)
```

Границы Ctags · строки 192–196

```
194 Операция — new(this) FAINamedID(Other)
195 Возвращает *this
```

<a id="sym-1155490"></a>

## FAINamedID::FAINamedID

Source/Runtime/AIModule/Classes/AITypes.h, строка 198 · function

```
FAINamedID::FAINamedID()
```

AST · строки 198–200

```
199 Инициализирует — : Index(typename TCounter::Type(-1)), Name(TEXT("Invalid"))
200 Пустое тело функции.
```

<a id="sym-1155491"></a>

## FAINamedID::operator typename TCounter::Type

Source/Runtime/AIModule/Classes/AITypes.h, строка 202 · function

```
FAINamedID::operator typename TCounter::Type() const
```

Границы Ctags · строки 202–202

```
202 Возвращает Index
```

<a id="sym-1155492"></a>

## FAINamedID::IsValid

Source/Runtime/AIModule/Classes/AITypes.h, строка 203 · function

```
bool FAINamedID::IsValid() const
```

AST · строки 203–203

```
203 Возвращает Index != InvalidID().Index
```

<a id="sym-1155493"></a>

## FAINamedID::GetSize

Source/Runtime/AIModule/Classes/AITypes.h, строка 205 · function

```
uint32 FAINamedID::GetSize()
```

AST · строки 205–205

```
205 Возвращает GetCounter().GetSize()
```

<a id="sym-1155494"></a>

## FAINamedID::InvalidID

Source/Runtime/AIModule/Classes/AITypes.h, строка 207 · function

```
FAINamedID<TCounter> FAINamedID::InvalidID()
```

AST · строки 207–211

```
209 Объявляет — static const FAINamedID<TCounter> InvalidIDInstance;
210 Возвращает InvalidIDInstance
```

<a id="sym-1155495"></a>

## GetTypeHash

Source/Runtime/AIModule/Classes/AITypes.h, строка 213 · function

```
uint32 GetTypeHash(const FAINamedID & ID)
```

Возвращает результат GetTypeHash с аргументами ID.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает GetTypeHash(ID.Index)
```

<a id="sym-1155496"></a>

## FAIGenericID::GetCounter

Source/Runtime/AIModule/Classes/AITypes.h, строка 226 · function

```
TCounter & FAIGenericID::GetCounter()
```

Границы Ctags · строки 226–229

```
228 Возвращает Counter
```

<a id="sym-1155497"></a>

## FAIGenericID::FAIGenericID

Source/Runtime/AIModule/Classes/AITypes.h, строка 231 · function

```
FAIGenericID::FAIGenericID(typename TCounter::Type InIndex)
```

AST · строки 231–233

```
232 Инициализирует — : Index(InIndex)
233 Пустое тело функции.
```

<a id="sym-1155498"></a>

## FAIGenericID::FAIGenericID

Source/Runtime/AIModule/Classes/AITypes.h, строка 237 · function

```
FAIGenericID::FAIGenericID(const FAIGenericID & Other)
```

AST · строки 237–239

```
238 Инициализирует — : Index(Other.Index)
239 Пустое тело функции.
```

<a id="sym-1155499"></a>

## FAIGenericID::operator =

Source/Runtime/AIModule/Classes/AITypes.h, строка 241 · function

```
FAIGenericID & FAIGenericID::operator =(const FAIGenericID & Other)
```

Границы Ctags · строки 241–245

```
243 Операция — new(this) FAIGenericID(Other)
244 Возвращает *this
```

<a id="sym-1155500"></a>

## FAIGenericID::FAIGenericID

Source/Runtime/AIModule/Classes/AITypes.h, строка 247 · function

```
FAIGenericID::FAIGenericID()
```

AST · строки 247–249

```
248 Инициализирует — : Index(typename TCounter::Type(-1))
249 Пустое тело функции.
```

<a id="sym-1155501"></a>

## FAIGenericID::GetNextID

Source/Runtime/AIModule/Classes/AITypes.h, строка 251 · function

```
FAIGenericID FAIGenericID::GetNextID()
```

AST · строки 251–251

```
251 Возвращает FAIGenericID(GetCounter().GetNextAvailableID())
```

<a id="sym-1155502"></a>

## FAIGenericID::operator typename TCounter::Type

Source/Runtime/AIModule/Classes/AITypes.h, строка 254 · function

```
FAIGenericID::operator typename TCounter::Type() const
```

Границы Ctags · строки 254–254

```
254 Возвращает Index
```

<a id="sym-1155503"></a>

## FAIGenericID::IsValid

Source/Runtime/AIModule/Classes/AITypes.h, строка 256 · function

```
bool FAIGenericID::IsValid() const
```

AST · строки 256–256

```
256 Возвращает Index != InvalidID().Index
```

<a id="sym-1155504"></a>

## FAIGenericID::operator ==

Source/Runtime/AIModule/Classes/AITypes.h, строка 258 · function

```
bool FAIGenericID::operator ==(const FAIGenericID Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 258–258

```
258 Возвращает Index == Other.Index
```

<a id="sym-1155505"></a>

## FAIGenericID::operator !=

Source/Runtime/AIModule/Classes/AITypes.h, строка 259 · function

```
bool FAIGenericID::operator !=(const FAIGenericID Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 259–259

```
259 Возвращает Index != Other.Index
```

<a id="sym-1155506"></a>

## FAIGenericID::GetSize

Source/Runtime/AIModule/Classes/AITypes.h, строка 261 · function

```
uint32 FAIGenericID::GetSize()
```

AST · строки 261–261

```
261 Возвращает GetCounter().GetSize()
```

<a id="sym-1155507"></a>

## FAIGenericID::InvalidID

Source/Runtime/AIModule/Classes/AITypes.h, строка 263 · function

```
FAIGenericID<TCounter> FAIGenericID::InvalidID()
```

AST · строки 263–267

```
265 Объявляет — static const FAIGenericID<TCounter> InvalidIDInstance;
266 Возвращает InvalidIDInstance
```

<a id="sym-1155508"></a>

## GetTypeHash

Source/Runtime/AIModule/Classes/AITypes.h, строка 269 · function

```
uint32 GetTypeHash(const FAIGenericID & ID)
```

Возвращает результат GetTypeHash с аргументами ID.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает GetTypeHash(ID.Index)
```

<a id="sym-1155509"></a>

## FAIBasicCounter::FAIBasicCounter

Source/Runtime/AIModule/Classes/AITypes.h, строка 282 · function

```
FAIBasicCounter::FAIBasicCounter()
```

AST · строки 282–282

```
282 Инициализирует — : NextAvailableID(Type(0))
282 Пустое тело функции.
```

<a id="sym-1155510"></a>

## FAIBasicCounter::GetNextAvailableID

Source/Runtime/AIModule/Classes/AITypes.h, строка 283 · function

```
Type FAIBasicCounter::GetNextAvailableID()
```

AST · строки 283–283

```
283 Возвращает NextAvailableID++
```

<a id="sym-1155511"></a>

## FAIBasicCounter::GetSize

Source/Runtime/AIModule/Classes/AITypes.h, строка 284 · function

```
uint32 FAIBasicCounter::GetSize() const
```

Возвращает результат uint32 с аргументами NextAvailableID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает uint32(NextAvailableID)
```

<a id="sym-1155512"></a>

## FAIBasicCounter::OnIndexForced

Source/Runtime/AIModule/Classes/AITypes.h, строка 285 · function

```
void FAIBasicCounter::OnIndexForced(Type ForcedIndex)
```

AST · строки 285–285

```
285 Записывает в NextAvailableID значение FMath::Max<Type>(ForcedIndex + 1, NextAvailableID)
```

<a id="sym-1155513"></a>

## FAIResourcesSet::FAIResourcesSet

Source/Runtime/AIModule/Classes/AITypes.h, строка 302 · function

```
FAIResourcesSet::FAIResourcesSet(uint32 ResourceSetDescription=NoResources)
```

AST · строки 302–302

```
302 Инициализирует — : Flags(ResourceSetDescription)
302 Пустое тело функции.
```

<a id="sym-1155514"></a>

## FAIResourcesSet::FAIResourcesSet

Source/Runtime/AIModule/Classes/AITypes.h, строка 303 · function

```
FAIResourcesSet::FAIResourcesSet(const FAIResourceID & Resource)
```

AST · строки 303–306

```
303 Инициализирует — : Flags(0)
305 Вызывает AddResource(Resource)
```

<a id="sym-1155515"></a>

## FAIResourcesSet::AddResourceIndex

Source/Runtime/AIModule/Classes/AITypes.h, строка 308 · function

```
FAIResourcesSet & FAIResourcesSet::AddResourceIndex(uint8 ResourceIndex)
```

Границы Ctags · строки 308–308

```
308 Обновляет Flags операцией |= с (1 << ResourceIndex)
308 Возвращает *this
```

<a id="sym-1155516"></a>

## FAIResourcesSet::RemoveResourceIndex

Source/Runtime/AIModule/Classes/AITypes.h, строка 309 · function

```
FAIResourcesSet & FAIResourcesSet::RemoveResourceIndex(uint8 ResourceIndex)
```

Границы Ctags · строки 309–309

```
309 Обновляет Flags операцией &= с ~(1 << ResourceIndex)
309 Возвращает *this
```

<a id="sym-1155517"></a>

## FAIResourcesSet::ContainsResourceIndex

Source/Runtime/AIModule/Classes/AITypes.h, строка 310 · function

```
bool FAIResourcesSet::ContainsResourceIndex(uint8 ResourceID) const
```

AST · строки 310–310

```
310 Возвращает (Flags & (1 << ResourceID)) != 0
```

<a id="sym-1155518"></a>

## FAIResourcesSet::AddResource

Source/Runtime/AIModule/Classes/AITypes.h, строка 312 · function

```
FAIResourcesSet & FAIResourcesSet::AddResource(const FAIResourceID & Resource)
```

Границы Ctags · строки 312–312

```
312 Вызывает AddResourceIndex(Resource.Index)
312 Возвращает *this
```

<a id="sym-1155519"></a>

## FAIResourcesSet::RemoveResource

Source/Runtime/AIModule/Classes/AITypes.h, строка 313 · function

```
FAIResourcesSet & FAIResourcesSet::RemoveResource(const FAIResourceID & Resource)
```

Границы Ctags · строки 313–313

```
313 Вызывает RemoveResourceIndex(Resource.Index)
313 Возвращает *this
```

<a id="sym-1155520"></a>

## FAIResourcesSet::ContainsResource

Source/Runtime/AIModule/Classes/AITypes.h, строка 314 · function

```
bool FAIResourcesSet::ContainsResource(const FAIResourceID & Resource) const
```

Возвращает результат ContainsResourceIndex с аргументами Resource.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает ContainsResourceIndex(Resource.Index)
```

<a id="sym-1155521"></a>

## FAIResourcesSet::IsEmpty

Source/Runtime/AIModule/Classes/AITypes.h, строка 316 · function

```
bool FAIResourcesSet::IsEmpty() const
```

Результат определяет оператор == для левого операнда Flags и правого операнда 0.

AST · строки 316–316

```
316 Возвращает Flags == 0
```

<a id="sym-1155522"></a>

## FAIResourcesSet::Clear

Source/Runtime/AIModule/Classes/AITypes.h, строка 317 · function

```
void FAIResourcesSet::Clear()
```

Выполняет присваивание Flags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–317

```
317 Записывает в Flags значение 0
```

<a id="sym-1155523"></a>

## FAIResourceLock::FAIResourceLock

Source/Runtime/AIModule/Classes/AITypes.h, строка 326 · prototype

```
FAIResourceLock::FAIResourceLock()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158458)

<a id="sym-1155524"></a>

## FAIResourceLock::SetLock

Source/Runtime/AIModule/Classes/AITypes.h, строка 328 · prototype

```
void FAIResourceLock::SetLock(EAIRequestPriority::Type LockPriority)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158459)

<a id="sym-1155525"></a>

## FAIResourceLock::ClearLock

Source/Runtime/AIModule/Classes/AITypes.h, строка 329 · prototype

```
void FAIResourceLock::ClearLock(EAIRequestPriority::Type LockPriority)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158460)

<a id="sym-1155526"></a>

## FAIResourceLock::SetUseResourceLockCount

Source/Runtime/AIModule/Classes/AITypes.h, строка 332 · prototype

```
void FAIResourceLock::SetUseResourceLockCount(bool inUseResourceLockCount)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158461)

Комментарий исходника

```
set whether we should use resource lock count.  clears all existing locks.
```

<a id="sym-1155527"></a>

## FAIResourceLock::ForceClearAllLocks

Source/Runtime/AIModule/Classes/AITypes.h, строка 335 · prototype

```
void FAIResourceLock::ForceClearAllLocks()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158462)

Комментарий исходника

```
force-clears all locks
```

<a id="sym-1155528"></a>

## FAIResourceLock::IsLocked

Source/Runtime/AIModule/Classes/AITypes.h, строка 337 · function

```
bool FAIResourceLock::IsLocked() const
```

Результат определяет оператор != для левого операнда Locks и правого операнда 0.

AST · строки 337–340

```
339 Возвращает Locks != 0
```

<a id="sym-1155529"></a>

## FAIResourceLock::IsLockedBy

Source/Runtime/AIModule/Classes/AITypes.h, строка 342 · function

```
bool FAIResourceLock::IsLockedBy(EAIRequestPriority::Type LockPriority) const
```

AST · строки 342–345

```
344 Возвращает (Locks & (1 << LockPriority)) != 0
```

<a id="sym-1155530"></a>

## FAIResourceLock::IsAvailableFor

Source/Runtime/AIModule/Classes/AITypes.h, строка 350 · function

```
bool FAIResourceLock::IsAvailableFor(EAIRequestPriority::Type LockPriority) const
```

AST · строки 350–360

```
352 Цикл — for (int32 Priority = EAIRequestPriority::MAX - 1; Priority >= LockPriority; --Priority)
354   Если ((Locks & (1 << Priority)) != 0)
356     Возвращает false
359 Возвращает true
```

<a id="sym-1155531"></a>

## FAIResourceLock::GetLockPriorityName

Source/Runtime/AIModule/Classes/AITypes.h, строка 362 · prototype

```
FString FAIResourceLock::GetLockPriorityName() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158463)

<a id="sym-1155532"></a>

## FAIResourceLock::operator +=

Source/Runtime/AIModule/Classes/AITypes.h, строка 364 · function

```
void FAIResourceLock::operator +=(const FAIResourceLock & Other)
```

AST · строки 364–367

```
366 Обновляет Locks операцией |= с Other.Locks
```

<a id="sym-1155533"></a>

## FAIResourceLock::operator ==

Source/Runtime/AIModule/Classes/AITypes.h, строка 369 · function

```
bool FAIResourceLock::operator ==(const FAIResourceLock & Other) const
```

Результат определяет оператор == для левого операнда Locks и правого операнда Other.Locks.

AST · строки 369–372

```
371 Возвращает Locks == Other.Locks
```

<a id="sym-1155534"></a>

## FAIResources::RegisterResource

Source/Runtime/AIModule/Classes/AITypes.h, строка 387 · prototype

```
void FAIResources::RegisterResource(const FAIResourceID & Resource)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158464)

<a id="sym-1155535"></a>

## FAIResources::GetResource

Source/Runtime/AIModule/Classes/AITypes.h, строка 388 · prototype

```
const FAIResourceID & FAIResources::GetResource(int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158465)

<a id="sym-1155536"></a>

## FAIResources::GetResourcesCount

Source/Runtime/AIModule/Classes/AITypes.h, строка 389 · prototype

```
int32 FAIResources::GetResourcesCount()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158466)

<a id="sym-1155537"></a>

## FAIResources::GetSetDescription

Source/Runtime/AIModule/Classes/AITypes.h, строка 390 · prototype

```
FString FAIResources::GetSetDescription(FAIResourcesSet ResourceSet)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158467)

<a id="sym-1155538"></a>

## FAIRequestID::FAIRequestID

Source/Runtime/AIModule/Classes/AITypes.h, строка 407 · function

```
FAIRequestID::FAIRequestID(uint32 InRequestID=InvalidRequestID)
```

AST · строки 407–408

```
407 Инициализирует — : RequestID(InRequestID)
408 Пустое тело функции.
```

<a id="sym-1155539"></a>

## FAIRequestID::IsEquivalent

Source/Runtime/AIModule/Classes/AITypes.h, строка 412 · function

```
bool FAIRequestID::IsEquivalent(uint32 OtherID) const
```

AST · строки 412–415

```
414 Возвращает OtherID != InvalidRequestID && this->IsValid() && (RequestID == OtherID || RequestID == AnyRequestID || OtherID == AnyRequestID)
```

<a id="sym-1155540"></a>

## FAIRequestID::IsEquivalent

Source/Runtime/AIModule/Classes/AITypes.h, строка 417 · function

```
bool FAIRequestID::IsEquivalent(FAIRequestID Other) const
```

Возвращает результат IsEquivalent с аргументами Other.RequestID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает IsEquivalent(Other.RequestID)
```

<a id="sym-1155541"></a>

## FAIRequestID::IsValid

Source/Runtime/AIModule/Classes/AITypes.h, строка 422 · function

```
bool FAIRequestID::IsValid() const
```

Результат определяет оператор != для левого операнда RequestID и правого операнда InvalidRequestID.

AST · строки 422–425

```
424 Возвращает RequestID != InvalidRequestID
```

<a id="sym-1155542"></a>

## FAIRequestID::GetID

Source/Runtime/AIModule/Classes/AITypes.h, строка 427 · function

```
uint32 FAIRequestID::GetID() const
```

AST · строки 427–427

```
427 Возвращает RequestID
```

<a id="sym-1155543"></a>

## FAIRequestID::operator =

Source/Runtime/AIModule/Classes/AITypes.h, строка 429 · function

```
void FAIRequestID::operator =(uint32 OtherID)
```

Выполняет присваивание RequestID из OtherID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–432

```
431 Записывает в RequestID значение OtherID
```

<a id="sym-1155544"></a>

## FAIRequestID::operator uint32

Source/Runtime/AIModule/Classes/AITypes.h, строка 434 · function

```
FAIRequestID::operator uint32() const
```

Границы Ctags · строки 434–437

```
436 Возвращает RequestID
```

<a id="sym-1155545"></a>

## FAIRequestID::ToString

Source/Runtime/AIModule/Classes/AITypes.h, строка 439 · function

```
FString FAIRequestID::ToString() const
```

AST · строки 439–442

```
441 Возвращает FString::FromInt(int32(RequestID))
```

<a id="sym-1155546"></a>

## FAIMoveRequest::FAIMoveRequest

Source/Runtime/AIModule/Classes/AITypes.h, строка 458 · prototype

```
GENERATED_USTRUCT_BODY () FAIMoveRequest::FAIMoveRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1155547"></a>

## FAIMoveRequest::FAIMoveRequest

Source/Runtime/AIModule/Classes/AITypes.h, строка 459 · prototype

```
FAIMoveRequest::FAIMoveRequest(const AActor * InGoalActor)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158473)

<a id="sym-1155548"></a>

## FAIMoveRequest::FAIMoveRequest

Source/Runtime/AIModule/Classes/AITypes.h, строка 460 · prototype

```
FAIMoveRequest::FAIMoveRequest(const FVector & InGoalLocation)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158474)

<a id="sym-1155549"></a>

## FAIMoveRequest::SetNavigationFilter

Source/Runtime/AIModule/Classes/AITypes.h, строка 462 · function

```
FAIMoveRequest & FAIMoveRequest::SetNavigationFilter(TSubclassOf<UNavigationQueryFilter> Filter)
```

Границы Ctags · строки 462–462

```
462 Записывает в FilterClass значение Filter
462 Возвращает *this
```

<a id="sym-1155550"></a>

## FAIMoveRequest::SetUsePathfinding

Source/Runtime/AIModule/Classes/AITypes.h, строка 463 · function

```
FAIMoveRequest & FAIMoveRequest::SetUsePathfinding(bool bPathfinding)
```

Границы Ctags · строки 463–463

```
463 Записывает в bUsePathfinding значение bPathfinding
463 Возвращает *this
```

<a id="sym-1155551"></a>

## FAIMoveRequest::SetAllowPartialPath

Source/Runtime/AIModule/Classes/AITypes.h, строка 464 · function

```
FAIMoveRequest & FAIMoveRequest::SetAllowPartialPath(bool bAllowPartial)
```

Границы Ctags · строки 464–464

```
464 Записывает в bAllowPartialPath значение bAllowPartial
464 Возвращает *this
```

<a id="sym-1155552"></a>

## FAIMoveRequest::SetRequireNavigableEndLocation

Source/Runtime/AIModule/Classes/AITypes.h, строка 465 · function

```
FAIMoveRequest & FAIMoveRequest::SetRequireNavigableEndLocation(bool bRequire)
```

Границы Ctags · строки 465–465

```
465 Записывает в bRequireNavigableEndLocation значение bRequire
465 Возвращает *this
```

<a id="sym-1155553"></a>

## FAIMoveRequest::SetApplyCostLimitFromHeuristic

Source/Runtime/AIModule/Classes/AITypes.h, строка 471 · function

```
FAIMoveRequest & FAIMoveRequest::SetApplyCostLimitFromHeuristic(bool bApply,float InCostLimitFactor=FLT_MAX,float InMinimumCostLimit=0.f)
```

Границы Ctags · строки 471–471

```
471 Записывает в bApplyCostLimitFromHeuristic значение bApply
471 Записывает в CostLimitFactor значение InCostLimitFactor
471 Записывает в MinimumCostLimit значение InMinimumCostLimit
471 Возвращает *this
```

<a id="sym-1155554"></a>

## FAIMoveRequest::SetProjectGoalLocation

Source/Runtime/AIModule/Classes/AITypes.h, строка 472 · function

```
FAIMoveRequest & FAIMoveRequest::SetProjectGoalLocation(bool bProject)
```

Границы Ctags · строки 472–472

```
472 Записывает в bProjectGoalOnNavigation значение bProject
472 Возвращает *this
```

<a id="sym-1155555"></a>

## FAIMoveRequest::SetCanStrafe

Source/Runtime/AIModule/Classes/AITypes.h, строка 474 · function

```
FAIMoveRequest & FAIMoveRequest::SetCanStrafe(bool bStrafe)
```

Границы Ctags · строки 474–474

```
474 Записывает в bCanStrafe значение bStrafe
474 Возвращает *this
```

<a id="sym-1155556"></a>

## FAIMoveRequest::SetReachTestIncludesAgentRadius

Source/Runtime/AIModule/Classes/AITypes.h, строка 475 · function

```
FAIMoveRequest & FAIMoveRequest::SetReachTestIncludesAgentRadius(bool bIncludeRadius)
```

Границы Ctags · строки 475–475

```
475 Записывает в bReachTestIncludesAgentRadius значение bIncludeRadius
475 Возвращает *this
```

<a id="sym-1155557"></a>

## FAIMoveRequest::SetReachTestIncludesGoalRadius

Source/Runtime/AIModule/Classes/AITypes.h, строка 476 · function

```
FAIMoveRequest & FAIMoveRequest::SetReachTestIncludesGoalRadius(bool bIncludeRadius)
```

Границы Ctags · строки 476–476

```
476 Записывает в bReachTestIncludesGoalRadius значение bIncludeRadius
476 Возвращает *this
```

<a id="sym-1155558"></a>

## FAIMoveRequest::SetAcceptanceRadius

Source/Runtime/AIModule/Classes/AITypes.h, строка 477 · function

```
FAIMoveRequest & FAIMoveRequest::SetAcceptanceRadius(float Radius)
```

Границы Ctags · строки 477–477

```
477 Записывает в AcceptanceRadius значение Radius
477 Возвращает *this
```

<a id="sym-1155559"></a>

## FAIMoveRequest::SetUserData

Source/Runtime/AIModule/Classes/AITypes.h, строка 478 · function

```
FAIMoveRequest & FAIMoveRequest::SetUserData(const FCustomMoveSharedPtr & InUserData)
```

Границы Ctags · строки 478–478

```
478 Записывает в UserData значение InUserData
478 Возвращает *this
```

<a id="sym-1155560"></a>

## FAIMoveRequest::SetUserFlags

Source/Runtime/AIModule/Classes/AITypes.h, строка 479 · function

```
FAIMoveRequest & FAIMoveRequest::SetUserFlags(int32 InUserFlags)
```

Границы Ctags · строки 479–479

```
479 Записывает в UserFlags значение InUserFlags
479 Возвращает *this
```

<a id="sym-1155561"></a>

## FAIMoveRequest::SetStartFromPreviousPath

Source/Runtime/AIModule/Classes/AITypes.h, строка 480 · function

```
FAIMoveRequest & FAIMoveRequest::SetStartFromPreviousPath(const bool bInStartFromPreviousPath)
```

Границы Ctags · строки 480–480

```
480 Записывает в bStartFromPreviousPath значение bInStartFromPreviousPath
480 Возвращает *this
```

<a id="sym-1155562"></a>

## FAIMoveRequest::IsValid

Source/Runtime/AIModule/Classes/AITypes.h, строка 483 · function

```
bool FAIMoveRequest::IsValid() const
```

AST · строки 483–483

```
483 Возвращает bInitialized && (!bMoveToActor || GoalActor.IsValid())
```

<a id="sym-1155563"></a>

## FAIMoveRequest::IsMoveToActorRequest

Source/Runtime/AIModule/Classes/AITypes.h, строка 485 · function

```
bool FAIMoveRequest::IsMoveToActorRequest() const
```

AST · строки 485–485

```
485 Возвращает bMoveToActor
```

<a id="sym-1155564"></a>

## FAIMoveRequest::GetGoalActor

Source/Runtime/AIModule/Classes/AITypes.h, строка 486 · function

```
AActor * FAIMoveRequest::GetGoalActor() const
```

AST · строки 486–486

```
486 Возвращает bMoveToActor ? GoalActor.Get() : nullptr
```

<a id="sym-1155565"></a>

## FAIMoveRequest::GetGoalLocation

Source/Runtime/AIModule/Classes/AITypes.h, строка 487 · function

```
FVector FAIMoveRequest::GetGoalLocation() const
```

AST · строки 487–487

```
487 Возвращает GoalLocation
```

<a id="sym-1155566"></a>

## FAIMoveRequest::GetDestination

Source/Runtime/AIModule/Classes/AITypes.h, строка 490 · prototype

```
FVector FAIMoveRequest::GetDestination() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158477)

Комментарий исходника

```
retrieves request's requested destination location, GoalActor's location 
or GoalLocation, depending on the request itself
```

<a id="sym-1155567"></a>

## FAIMoveRequest::IsUsingPathfinding

Source/Runtime/AIModule/Classes/AITypes.h, строка 492 · function

```
bool FAIMoveRequest::IsUsingPathfinding() const
```

AST · строки 492–492

```
492 Возвращает bUsePathfinding
```

<a id="sym-1155568"></a>

## FAIMoveRequest::IsUsingPartialPaths

Source/Runtime/AIModule/Classes/AITypes.h, строка 493 · function

```
bool FAIMoveRequest::IsUsingPartialPaths() const
```

AST · строки 493–493

```
493 Возвращает bAllowPartialPath
```

<a id="sym-1155569"></a>

## FAIMoveRequest::IsNavigableEndLocationRequired

Source/Runtime/AIModule/Classes/AITypes.h, строка 494 · function

```
bool FAIMoveRequest::IsNavigableEndLocationRequired() const
```

AST · строки 494–494

```
494 Возвращает bRequireNavigableEndLocation
```

<a id="sym-1155570"></a>

## FAIMoveRequest::IsProjectingGoal

Source/Runtime/AIModule/Classes/AITypes.h, строка 495 · function

```
bool FAIMoveRequest::IsProjectingGoal() const
```

AST · строки 495–495

```
495 Возвращает bProjectGoalOnNavigation
```

<a id="sym-1155571"></a>

## FAIMoveRequest::IsApplyingCostLimitFromHeuristic

Source/Runtime/AIModule/Classes/AITypes.h, строка 496 · function

```
bool FAIMoveRequest::IsApplyingCostLimitFromHeuristic() const
```

AST · строки 496–496

```
496 Возвращает bApplyCostLimitFromHeuristic
```

<a id="sym-1155572"></a>

## FAIMoveRequest::GetCostLimitFactor

Source/Runtime/AIModule/Classes/AITypes.h, строка 497 · function

```
float FAIMoveRequest::GetCostLimitFactor() const
```

AST · строки 497–497

```
497 Возвращает CostLimitFactor
```

<a id="sym-1155573"></a>

## FAIMoveRequest::GetMinimumCostLimit

Source/Runtime/AIModule/Classes/AITypes.h, строка 498 · function

```
float FAIMoveRequest::GetMinimumCostLimit() const
```

AST · строки 498–498

```
498 Возвращает MinimumCostLimit
```

<a id="sym-1155574"></a>

## FAIMoveRequest::GetNavigationFilter

Source/Runtime/AIModule/Classes/AITypes.h, строка 499 · function

```
TSubclassOf<UNavigationQueryFilter> FAIMoveRequest::GetNavigationFilter() const
```

AST · строки 499–499

```
499 Возвращает FilterClass
```

<a id="sym-1155575"></a>

## FAIMoveRequest::CanStrafe

Source/Runtime/AIModule/Classes/AITypes.h, строка 501 · function

```
bool FAIMoveRequest::CanStrafe() const
```

AST · строки 501–501

```
501 Возвращает bCanStrafe
```

<a id="sym-1155576"></a>

## FAIMoveRequest::IsReachTestIncludingAgentRadius

Source/Runtime/AIModule/Classes/AITypes.h, строка 502 · function

```
bool FAIMoveRequest::IsReachTestIncludingAgentRadius() const
```

AST · строки 502–502

```
502 Возвращает bReachTestIncludesAgentRadius
```

<a id="sym-1155577"></a>

## FAIMoveRequest::IsReachTestIncludingGoalRadius

Source/Runtime/AIModule/Classes/AITypes.h, строка 503 · function

```
bool FAIMoveRequest::IsReachTestIncludingGoalRadius() const
```

AST · строки 503–503

```
503 Возвращает bReachTestIncludesGoalRadius
```

<a id="sym-1155578"></a>

## FAIMoveRequest::GetAcceptanceRadius

Source/Runtime/AIModule/Classes/AITypes.h, строка 504 · function

```
float FAIMoveRequest::GetAcceptanceRadius() const
```

AST · строки 504–504

```
504 Возвращает AcceptanceRadius
```

<a id="sym-1155579"></a>

## FAIMoveRequest::GetUserData

Source/Runtime/AIModule/Classes/AITypes.h, строка 505 · function

```
const FCustomMoveSharedPtr & FAIMoveRequest::GetUserData() const
```

Границы Ctags · строки 505–505

```
505 Возвращает UserData
```

<a id="sym-1155580"></a>

## FAIMoveRequest::GetUserFlags

Source/Runtime/AIModule/Classes/AITypes.h, строка 506 · function

```
int32 FAIMoveRequest::GetUserFlags() const
```

AST · строки 506–506

```
506 Возвращает UserFlags
```

<a id="sym-1155581"></a>

## FAIMoveRequest::ShouldStartFromPreviousPath

Source/Runtime/AIModule/Classes/AITypes.h, строка 508 · function

```
const bool FAIMoveRequest::ShouldStartFromPreviousPath() const
```

AST · строки 508–508

```
508 Возвращает bStartFromPreviousPath
```

<a id="sym-1155582"></a>

## FAIMoveRequest::SetGoalActor

Source/Runtime/AIModule/Classes/AITypes.h, строка 509 · prototype

```
void FAIMoveRequest::SetGoalActor(const AActor * InGoalActor)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158475)

<a id="sym-1155583"></a>

## FAIMoveRequest::SetGoalLocation

Source/Runtime/AIModule/Classes/AITypes.h, строка 510 · prototype

```
void FAIMoveRequest::SetGoalLocation(const FVector & InGoalLocation)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158476)

<a id="sym-1155584"></a>

## FAIMoveRequest::UpdateGoalLocation

Source/Runtime/AIModule/Classes/AITypes.h, строка 512 · prototype

```
bool FAIMoveRequest::UpdateGoalLocation(const FVector & NewLocation) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158478)

<a id="sym-1155585"></a>

## FAIMoveRequest::ToString

Source/Runtime/AIModule/Classes/AITypes.h, строка 513 · prototype

```
FString FAIMoveRequest::ToString() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158479)

<a id="sym-1155586"></a>

## FIntervalCountdown::FIntervalCountdown

Source/Runtime/AIModule/Classes/AITypes.h, строка 600 · function

```
FIntervalCountdown::FIntervalCountdown(const float InInterval=-1.f)
```

AST · строки 600–600

```
600 Инициализирует — : Interval(InInterval), TimeLeft(0)
600 Пустое тело функции.
```

<a id="sym-1155587"></a>

## FIntervalCountdown::Set

Source/Runtime/AIModule/Classes/AITypes.h, строка 602 · function

```
void FIntervalCountdown::Set(const float InNewTimeLeft)
```

Выполняет присваивание TimeLeft из InNewTimeLeft. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 602–605

```
604 Записывает в TimeLeft значение InNewTimeLeft
```

<a id="sym-1155588"></a>

## FIntervalCountdown::Tick

Source/Runtime/AIModule/Classes/AITypes.h, строка 608 · function

```
bool FIntervalCountdown::Tick(const float TimeDelta)
```

AST · строки 608–612

```
610 Обновляет TimeLeft операцией -= с TimeDelta
611 Возвращает TimeLeft <= 0
```

<a id="sym-1155589"></a>

## FIntervalCountdown::Reset

Source/Runtime/AIModule/Classes/AITypes.h, строка 615 · function

```
void FIntervalCountdown::Reset()
```

Выполняет присваивание TimeLeft из Interval. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 615–618

```
617 Записывает в TimeLeft значение Interval
```

<a id="sym-1155590"></a>

## FIntervalCountdown::GetElapsedTime

Source/Runtime/AIModule/Classes/AITypes.h, строка 621 · function

```
float FIntervalCountdown::GetElapsedTime() const
```

AST · строки 621–626

```
623 Вызывает ensure(Interval > 0)
625 Возвращает (Interval - TimeLeft)
```

<a id="sym-1155591"></a>

## FIntervalCountdown::GetElapsedTimeWithFallback

Source/Runtime/AIModule/Classes/AITypes.h, строка 629 · function

```
float FIntervalCountdown::GetElapsedTimeWithFallback(const float FallbackValue) const
```

AST · строки 629–632

```
631 Возвращает Interval > 0 ? GetElapsedTime() : FallbackValue
```

<a id="sym-1155592"></a>

## UBTAuxiliaryNode::WrappedOnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 35 · prototype

```
void UBTAuxiliaryNode::WrappedOnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158481)

Комментарий исходника

```
wrapper for node instancing: OnBecomeRelevant
```

<a id="sym-1155593"></a>

## UBTAuxiliaryNode::WrappedOnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 38 · prototype

```
void UBTAuxiliaryNode::WrappedOnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158482)

Комментарий исходника

```
wrapper for node instancing: OnCeaseRelevant
```

<a id="sym-1155594"></a>

## UBTAuxiliaryNode::WrappedTickNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 46 · prototype

```
bool UBTAuxiliaryNode::WrappedTickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds,float & NextNeededDeltaTime) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158483)

Комментарий исходника

```
wrapper for node instancing: TickNode
@param OwnerComp	The behavior tree owner of this node
@param NodeMemory	The instance memory of the current node
@param DeltaSeconds		DeltaTime since last call
@param NextNeededDeltaTime		In out parameter, if this node needs a smaller DeltaTime it is the node's responsibility to change it
@returns	True if it actually done some processing or false if it was skipped because of not ticking or in between time interval
```

<a id="sym-1155595"></a>

## UBTAuxiliaryNode::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 48 · prototype

```
void UBTAuxiliaryNode::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158486)

<a id="sym-1155596"></a>

## UBTAuxiliaryNode::GetSpecialMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 49 · prototype

```
uint16 UBTAuxiliaryNode::GetSpecialMemorySize() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158490)

<a id="sym-1155597"></a>

## UBTAuxiliaryNode::InitializeParentLink

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 52 · prototype

```
void UBTAuxiliaryNode::InitializeParentLink(uint8 InChildIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158491)

Комментарий исходника

```
fill in data about tree structure
```

<a id="sym-1155598"></a>

## UBTAuxiliaryNode::GetMyNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 55 · prototype

```
const UBTNode * UBTAuxiliaryNode::GetMyNode() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158492)

Комментарий исходника

```
@return parent task node
```

<a id="sym-1155599"></a>

## UBTAuxiliaryNode::GetChildIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 58 · prototype

```
uint8 UBTAuxiliaryNode::GetChildIndex() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155607)

Комментарий исходника

```
@return index of child in parent's array or MAX_uint8
```

<a id="sym-1155600"></a>

## UBTAuxiliaryNode::GetNextNeededDeltaTime

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 64 · prototype

```
float UBTAuxiliaryNode::GetNextNeededDeltaTime(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158493)

Комментарий исходника

```
Get The next needed deltatime for this node
@param OwnerComp	The behavior tree owner of this node
@param NodeMemory	The instance memory of the current node
@return The next needed DeltaTime
```

<a id="sym-1155601"></a>

## UBTAuxiliaryNode::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 87 · prototype

```
void UBTAuxiliaryNode::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158487)

Комментарий исходника

```
called when auxiliary node becomes active
this function should be considered as const (don't modify state of object) if node is not instanced!  
bNotifyBecomeRelevant must be set to true for this function to be called 
Calling INIT_AUXILIARY_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155602"></a>

## UBTAuxiliaryNode::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 93 · prototype

```
void UBTAuxiliaryNode::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158488)

Комментарий исходника

```
called when auxiliary node becomes inactive
this function should be considered as const (don't modify state of object) if node is not instanced!  
bNotifyCeaseRelevant must be set to true for this function to be called 
Calling INIT_AUXILIARY_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155603"></a>

## UBTAuxiliaryNode::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 99 · prototype

```
void UBTAuxiliaryNode::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158489)

Комментарий исходника

```
tick function
this function should be considered as const (don't modify state of object) if node is not instanced!   
bNotifyTick must be set to true for this function to be called 
Calling INIT_AUXILIARY_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155604"></a>

## UBTAuxiliaryNode::SetNextTickTime

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 102 · prototype

```
void UBTAuxiliaryNode::SetNextTickTime(uint8 * NodeMemory,float RemainingTime) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158484)

Комментарий исходника

```
sets next tick time
```

<a id="sym-1155605"></a>

## UBTAuxiliaryNode::GetNextTickRemainingTime

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 105 · prototype

```
float UBTAuxiliaryNode::GetNextTickRemainingTime(uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158485)

Комментарий исходника

```
gets remaining time for next tick
```

<a id="sym-1155606"></a>

## UBTAuxiliaryNode::InitNotifyFlags

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 108 · function

```
void UBTAuxiliaryNode::InitNotifyFlags(TickNode,OnBecomeRelevant,OnCeaseRelevant)
```

AST · строки 108–113

```
110 Записывает в bNotifyTick значение !std::is_same_v<decltype(&UBTAuxiliaryNode::TickNode), TickNode>
111 Записывает в bNotifyBecomeRelevant значение !std::is_same_v<decltype(&UBTAuxiliaryNode::OnBecomeRelevant), OnBecomeRelevant>
112 Записывает в bNotifyCeaseRelevant значение !std::is_same_v<decltype(&UBTAuxiliaryNode::OnCeaseRelevant), OnCeaseRelevant>
```

<a id="sym-1155607"></a>

## UBTAuxiliaryNode::GetChildIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTAuxiliaryNode.h, строка 122 · function

```
uint8 UBTAuxiliaryNode::GetChildIndex() const
```

AST · строки 122–125

```
124 Возвращает ChildIndex
```

<a id="sym-1155608"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(int32,FGetNextChildDelegate,FBehaviorTreeSearchData &,int32,EBTNodeResult::Type)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FGetNextChildDelegate,FBehaviorTreeSearchData &,int32,EBTNodeResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1155609"></a>

## FBTDecoratorLogic::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 53 · prototype

```
FBTDecoratorLogic::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1155610"></a>

## FBTDecoratorLogic::FBTDecoratorLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 61 · function

```
FBTDecoratorLogic::FBTDecoratorLogic()
```

AST · строки 61–61

```
61 Инициализирует — : Operation(EBTDecoratorLogic::Invalid), Number(0)
61 Пустое тело функции.
```

<a id="sym-1155611"></a>

## FBTDecoratorLogic::FBTDecoratorLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 62 · function

```
FBTDecoratorLogic::FBTDecoratorLogic(uint8 InOperation,uint16 InNumber)
```

AST · строки 62–62

```
62 Инициализирует — : Operation(InOperation), Number(InNumber)
62 Пустое тело функции.
```

<a id="sym-1155612"></a>

## FBTCompositeChild::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 68 · prototype

```
FBTCompositeChild::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1155613"></a>

## UBTCompositeNode::~UBTCompositeNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 99 · prototype

```
UBTCompositeNode::~UBTCompositeNode()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158495)

<a id="sym-1155614"></a>

## UBTCompositeNode::InitializeComposite

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 102 · prototype

```
void UBTCompositeNode::InitializeComposite(uint16 InLastExecutionIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158496)

Комментарий исходника

```
fill in data about tree structure
```

<a id="sym-1155615"></a>

## UBTCompositeNode::FindChildToExecute

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 105 · prototype

```
int32 UBTCompositeNode::FindChildToExecute(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & LastResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158497)

Комментарий исходника

```
find next child branch to execute
```

<a id="sym-1155616"></a>

## UBTCompositeNode::GetChildIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 108 · prototype

```
int32 UBTCompositeNode::GetChildIndex(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158498)

Комментарий исходника

```
get index of child node (handle subtrees)
```

<a id="sym-1155617"></a>

## UBTCompositeNode::GetChildIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 110 · prototype

```
int32 UBTCompositeNode::GetChildIndex(const UBTNode & ChildNode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158499)

Комментарий исходника

```
get index of child node
```

<a id="sym-1155618"></a>

## UBTCompositeNode::OnChildActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 113 · prototype

```
void UBTCompositeNode::OnChildActivation(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158500)

Комментарий исходника

```
called before passing search to child node
```

<a id="sym-1155619"></a>

## UBTCompositeNode::OnChildActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 114 · prototype

```
void UBTCompositeNode::OnChildActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158501)

<a id="sym-1155620"></a>

## UBTCompositeNode::OnChildDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 123 · prototype

```
void UBTCompositeNode::OnChildDeactivation(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode,EBTNodeResult::Type & NodeResult,const bool bRequestedFromValidInstance) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158502)

Комментарий исходника

```
Notification called after child has finished search
@param SearchData for any new addition or removal of extra aux nodes/ descriptor
@param ChildNode is the children being deactivated
@param NodeResult the raison of the deactivation
@param bRequestedFromValidInstance the new requested search start is within the current active instances
```

<a id="sym-1155621"></a>

## UBTCompositeNode::OnChildDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 131 · prototype

```
void UBTCompositeNode::OnChildDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIndex,EBTNodeResult::Type & NodeResult,const bool bRequestedFromValidInstance) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158503)

Комментарий исходника

```
Notification called after child has finished search
@param SearchData for any new addition or removal of extra aux nodes/ descriptor
@param ChildIndex of the child node being deactivated
@param NodeResult the raison of the deactivation
@param bRequestedFromValidInstance the new request search start is within the current active instances
```

<a id="sym-1155622"></a>

## UBTCompositeNode::OnNodeActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 134 · prototype

```
void UBTCompositeNode::OnNodeActivation(FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158504)

Комментарий исходника

```
called when start enters this node
```

<a id="sym-1155623"></a>

## UBTCompositeNode::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 137 · prototype

```
void UBTCompositeNode::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158505)

Комментарий исходника

```
called when search leaves this node
```

<a id="sym-1155624"></a>

## UBTCompositeNode::OnNodeRestart

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 140 · prototype

```
void UBTCompositeNode::OnNodeRestart(FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158506)

Комментарий исходника

```
called when search needs to reactivate this node
```

<a id="sym-1155625"></a>

## UBTCompositeNode::ConditionalNotifyChildExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 143 · prototype

```
void UBTCompositeNode::ConditionalNotifyChildExecution(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const UBTNode & ChildNode,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158513)

Комментарий исходника

```
notify about task execution start
```

<a id="sym-1155626"></a>

## UBTCompositeNode::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 146 · prototype

```
uint16 UBTCompositeNode::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158533)

Комментарий исходника

```
size of instance memory
```

<a id="sym-1155627"></a>

## UBTCompositeNode::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 147 · prototype

```
void UBTCompositeNode::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158534)

<a id="sym-1155628"></a>

## UBTCompositeNode::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 148 · prototype

```
void UBTCompositeNode::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158535)

<a id="sym-1155629"></a>

## UBTCompositeNode::GetChildNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 151 · prototype

```
UBTNode * UBTCompositeNode::GetChildNode(int32 Index) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155657)

Комментарий исходника

```
@return child node at given index
```

<a id="sym-1155630"></a>

## UBTCompositeNode::GetChildrenNum

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 154 · prototype

```
int32 UBTCompositeNode::GetChildrenNum() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155658)

Комментарий исходника

```
@return children count
```

<a id="sym-1155631"></a>

## UBTCompositeNode::GetChildExecutionIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 157 · prototype

```
uint16 UBTCompositeNode::GetChildExecutionIndex(int32 Index,EBTChildIndex ChildMode=EBTChildIndex::TaskNode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158525)

Комментарий исходника

```
@return execution index of child node
```

<a id="sym-1155632"></a>

## UBTCompositeNode::GetLastExecutionIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 160 · prototype

```
uint16 UBTCompositeNode::GetLastExecutionIndex() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155659)

Комментарий исходника

```
@return execution index of last node in child branches
```

<a id="sym-1155633"></a>

## UBTCompositeNode::SetChildOverride

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 163 · prototype

```
void UBTCompositeNode::SetChildOverride(FBehaviorTreeSearchData & SearchData,int8 Index) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158523)

Комментарий исходника

```
set override for next child index
```

<a id="sym-1155634"></a>

## UBTCompositeNode::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 166 · prototype

```
void UBTCompositeNode::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158530)

Комментарий исходника

```
gathers description of all runtime parameters
```

<a id="sym-1155635"></a>

## UBTCompositeNode::CanPushSubtree

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 169 · prototype

```
bool UBTCompositeNode::CanPushSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158526)

Комментарий исходника

```
check if child node can execute new subtree
```

<a id="sym-1155636"></a>

## UBTCompositeNode::CanAbortLowerPriority

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 173 · prototype

```
bool UBTCompositeNode::CanAbortLowerPriority() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158532)

Комментарий исходника

```
@return allowed flow abort modes for decorators
```

<a id="sym-1155637"></a>

## UBTCompositeNode::CanAbortSelf

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 174 · prototype

```
bool UBTCompositeNode::CanAbortSelf() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158531)

<a id="sym-1155638"></a>

## UBTCompositeNode::GetMatchingChildIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 178 · prototype

```
int32 UBTCompositeNode::GetMatchingChildIndex(int32 ActiveInstanceIdx,FBTNodeIndex & NodeIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158520)

Комментарий исходника

```
find branch containing specified node index
```

<a id="sym-1155639"></a>

## UBTCompositeNode::GetBranchExecutionIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 181 · prototype

```
uint16 UBTCompositeNode::GetBranchExecutionIndex(uint16 NodeInBranchIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158521)

Комментарий исходника

```
get first execution index of given branch
```

<a id="sym-1155640"></a>

## UBTCompositeNode::DoDecoratorsAllowExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 184 · prototype

```
bool UBTCompositeNode::DoDecoratorsAllowExecution(UBehaviorTreeComponent & OwnerComp,const int32 InstanceIdx,const int32 ChildIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158519)

Комментарий исходника

```
is child execution allowed by decorators?
```

<a id="sym-1155641"></a>

## UBTCompositeNode::IsApplyingDecoratorScope

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 186 · prototype

```
bool UBTCompositeNode::IsApplyingDecoratorScope() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155660)

<a id="sym-1155642"></a>

## UBTCompositeNode::OnChildDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 190 · function

```
void UBTCompositeNode::OnChildDeactivation(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode,EBTNodeResult::Type & NodeResult) const
```

Передаёт управление OnChildDeactivation с аргументами SearchData, ChildNode, NodeResult, /*bRequestedFromValidInstance*/true. Сам вызов записан как отдельная инструкция.

AST · строки 190–190

```
190 Вызывает OnChildDeactivation(SearchData, ChildNode, NodeResult, /*bRequestedFromValidInstance*/true)
```

<a id="sym-1155643"></a>

## UBTCompositeNode::OnChildDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 192 · function

```
void UBTCompositeNode::OnChildDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIndex,EBTNodeResult::Type & NodeResult) const
```

Передаёт управление OnChildDeactivation с аргументами SearchData, ChildIndex, NodeResult, /*bRequestedFromValidInstance*/true . Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает OnChildDeactivation(SearchData, ChildIndex, NodeResult, /*bRequestedFromValidInstance*/true )
```

<a id="sym-1155644"></a>

## UBTCompositeNode::NotifyChildExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 224 · prototype

```
void UBTCompositeNode::NotifyChildExecution(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158510)

Комментарий исходника

```
called just after child execution, allows to modify result  
bUseChildExecutionNotify must be set to true for this function to be called 
Calling INIT_COMPOSITE_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155645"></a>

## UBTCompositeNode::NotifyNodeActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 229 · prototype

```
void UBTCompositeNode::NotifyNodeActivation(FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158511)

Комментарий исходника

```
called when start enters this node  
bUseNodeActivationNotify must be set to true for this function to be called 
Calling INIT_COMPOSITE_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155646"></a>

## UBTCompositeNode::NotifyNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 234 · prototype

```
void UBTCompositeNode::NotifyNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158512)

Комментарий исходника

```
called when start leaves this node 
bUseNodeDeactivationNotify must be set to true for this function to be called  
Calling INIT_COMPOSITE_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155647"></a>

## UBTCompositeNode::CanNotifyDecoratorsOnActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 239 · prototype

```
bool UBTCompositeNode::CanNotifyDecoratorsOnActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158527)

Комментарий исходника

```
check if NotifyDecoratorsOnActivation is allowed, requires bUseDecoratorsActivationCheck flag 
bUseDecoratorsActivationCheck must be set to true for this function to be called  
Calling INIT_COMPOSITE_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155648"></a>

## UBTCompositeNode::CanNotifyDecoratorsOnDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 244 · prototype

```
bool UBTCompositeNode::CanNotifyDecoratorsOnDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158528)

Комментарий исходника

```
check if NotifyDecoratorsOnDeactivation is allowed, requires bUseDecoratorsDeactivationCheck flag   
bUseDecoratorsDeactivationCheck must be set to true for this function to be called 
Calling INIT_COMPOSITE_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155649"></a>

## UBTCompositeNode::CanNotifyDecoratorsOnFailedActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 249 · prototype

```
bool UBTCompositeNode::CanNotifyDecoratorsOnFailedActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158529)

Комментарий исходника

```
check if NotifyDecoratorsOnFailedActivation is allowed, requires bUseDecoratorsActivationCheck flag  
bUseDecoratorsFailedActivationCheck must be set to true for this function to be called 
Calling INIT_COMPOSITE_NODE_NOTIFY_FLAGS in the constructor of the node will set this flag automatically
```

<a id="sym-1155650"></a>

## UBTCompositeNode::NotifyDecoratorsOnActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 252 · prototype

```
void UBTCompositeNode::NotifyDecoratorsOnActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158507)

Комментарий исходника

```
runs through decorators on given child node and notify them about activation
```

<a id="sym-1155651"></a>

## UBTCompositeNode::NotifyDecoratorsOnDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 255 · prototype

```
void UBTCompositeNode::NotifyDecoratorsOnDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult,const bool bIsInSameActiveInstance) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158508)

Комментарий исходника

```
runs through decorators on given child node and notify them about deactivation
```

<a id="sym-1155652"></a>

## UBTCompositeNode::NotifyDecoratorsOnFailedActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 258 · prototype

```
void UBTCompositeNode::NotifyDecoratorsOnFailedActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158509)

Комментарий исходника

```
runs through decorators on given child node and notify them about failed activation
```

<a id="sym-1155653"></a>

## UBTCompositeNode::GetNextChild

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 261 · prototype

```
int32 UBTCompositeNode::GetNextChild(FBehaviorTreeSearchData & SearchData,int32 LastChildIdx,EBTNodeResult::Type LastResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158522)

Комментарий исходника

```
get next child to process and store it in CurrentChild
```

<a id="sym-1155654"></a>

## UBTCompositeNode::RequestDelayedExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 264 · prototype

```
void UBTCompositeNode::RequestDelayedExecution(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type LastResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158524)

Комментарий исходника

```
store delayed execution request
```

<a id="sym-1155655"></a>

## UBTCompositeNode::GetNextChildHandler

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 267 · function

```
int32 UBTCompositeNode::GetNextChildHandler(struct FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

AST · строки 267–267

```
267 Возвращает BTSpecialChild::ReturnToParent
```

<a id="sym-1155656"></a>

## UBTCompositeNode::InitNotifyFlags

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 271 · function

```
void UBTCompositeNode::InitNotifyFlags(NotifyChildExecution,NotifyNodeActivation,NotifyNodeDeactivation,CanNotifyDecoratorsOnActivation,CanNotifyDecoratorsOnDeactivation,CanNotifyDecoratorsOnFailedActivation)
```

AST · строки 271–280

```
274 Записывает в bUseChildExecutionNotify значение !std::is_same_v<decltype(&UBTCompositeNode::NotifyChildExecution), NotifyChildExecution>
275 Записывает в bUseNodeActivationNotify значение !std::is_same_v<decltype(&UBTCompositeNode::NotifyNodeActivation), NotifyNodeActivation>
276 Записывает в bUseNodeDeactivationNotify значение !std::is_same_v<decltype(&UBTCompositeNode::NotifyNodeDeactivation), NotifyNodeDeactivation>
277 Записывает в bUseDecoratorsActivationCheck значение !std::is_same_v<decltype(&UBTCompositeNode::CanNotifyDecoratorsOnActivation), CanNotifyDecoratorsOnActivation>
278 Записывает в bUseDecoratorsDeactivationCheck значение !std::is_same_v<decltype(&UBTCompositeNode::CanNotifyDecoratorsOnDeactivation), CanNotifyDecoratorsOnDeactivation>
279 Записывает в bUseDecoratorsFailedActivationCheck значение !std::is_same_v<decltype(&UBTCompositeNode::CanNotifyDecoratorsOnFailedActivation), CanNotifyDecoratorsOnFailedActivation>
```

<a id="sym-1155657"></a>

## UBTCompositeNode::GetChildNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 297 · function

```
UBTNode * UBTCompositeNode::GetChildNode(int32 Index) const
```

AST · строки 297–304

```
299 Возвращает Children.IsValidIndex(Index) ? (Children[Index].ChildComposite ? static_cast<UBTNode*>(Children[Index].ChildComposite) : static_cast<UBTNode*>(Children[Index].ChildTask)) : nullptr
```

<a id="sym-1155658"></a>

## UBTCompositeNode::GetChildrenNum

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 306 · function

```
int32 UBTCompositeNode::GetChildrenNum() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает Children.Num()
```

<a id="sym-1155659"></a>

## UBTCompositeNode::GetLastExecutionIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 311 · function

```
uint16 UBTCompositeNode::GetLastExecutionIndex() const
```

AST · строки 311–314

```
313 Возвращает LastExecutionIndex
```

<a id="sym-1155660"></a>

## UBTCompositeNode::IsApplyingDecoratorScope

Source/Runtime/AIModule/Classes/BehaviorTree/BTCompositeNode.h, строка 316 · function

```
bool UBTCompositeNode::IsApplyingDecoratorScope() const
```

AST · строки 316–319

```
318 Возвращает bApplyDecoratorScope
```

<a id="sym-1155661"></a>

## UBTDecorator::WrappedCanExecute

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 42 · prototype

```
bool UBTDecorator::WrappedCanExecute(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158542)

Комментарий исходника

```
wrapper for node instancing: CalculateRawConditionValue
```

<a id="sym-1155662"></a>

## UBTDecorator::WrappedOnNodeActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 45 · prototype

```
void UBTDecorator::WrappedOnNodeActivation(FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158543)

Комментарий исходника

```
wrapper for node instancing: OnNodeActivation
```

<a id="sym-1155663"></a>

## UBTDecorator::WrappedOnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 48 · prototype

```
void UBTDecorator::WrappedOnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158544)

Комментарий исходника

```
wrapper for node instancing: OnNodeDeactivation
```

<a id="sym-1155664"></a>

## UBTDecorator::WrappedOnNodeProcessed

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 51 · prototype

```
void UBTDecorator::WrappedOnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158545)

Комментарий исходника

```
wrapper for node instancing: OnNodeProcessed
```

<a id="sym-1155665"></a>

## UBTDecorator::GetFlowAbortMode

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 54 · prototype

```
EBTFlowAbortMode::Type UBTDecorator::GetFlowAbortMode() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155677)

Комментарий исходника

```
@return flow controller's abort mode
```

<a id="sym-1155666"></a>

## UBTDecorator::IsInversed

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 57 · prototype

```
bool UBTDecorator::IsInversed() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155678)

Комментарий исходника

```
@return true if condition should be inversed
```

<a id="sym-1155667"></a>

## UBTDecorator::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 59 · prototype

```
FString UBTDecorator::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158547)

<a id="sym-1155668"></a>

## UBTDecorator::UpdateFlowAbortMode

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 62 · prototype

```
void UBTDecorator::UpdateFlowAbortMode()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158549)

Комментарий исходника

```
modify current flow abort mode, so it can be used with parent composite
```

<a id="sym-1155669"></a>

## UBTDecorator::IsFlowAbortModeValid

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 65 · prototype

```
bool UBTDecorator::IsFlowAbortModeValid() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158548)

Комментарий исходника

```
@return true if current abort mode can be used with parent composite
```

<a id="sym-1155670"></a>

## UBTDecorator::SetIsInversed

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 100 · prototype

```
void UBTDecorator::SetIsInversed(bool bShouldBeInversed)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158538)

<a id="sym-1155671"></a>

## UBTDecorator::OnNodeActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 106 · prototype

```
void UBTDecorator::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158539)

Комментарий исходника

```
called when underlying node is activated
this function should be considered as const (don't modify state of object) if node is not instanced! 
bNotifyActivation must be set to true for this function to be called
Calling INIT_DECORATOR_NODE_NOTIFY_FLAGS in the constructor of the decorator will set this flag automatically
```

<a id="sym-1155672"></a>

## UBTDecorator::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 112 · prototype

```
void UBTDecorator::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158540)

Комментарий исходника

```
called when underlying node has finished
this function should be considered as const (don't modify state of object) if node is not instanced! 
bNotifyDeactivation must be set to true for this function to be called
Calling INIT_DECORATOR_NODE_NOTIFY_FLAGS in the constructor of the decorator will set this flag automatically
```

<a id="sym-1155673"></a>

## UBTDecorator::OnNodeProcessed

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 118 · prototype

```
void UBTDecorator::OnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158541)

Комментарий исходника

```
called when underlying node was processed (deactivated or failed to activate)
this function should be considered as const (don't modify state of object) if node is not instanced! 
bNotifyProcessed must be set to true for this function to be called 
Calling INIT_DECORATOR_NODE_NOTIFY_FLAGS in the constructor of the decorator will set this flag automatically
```

<a id="sym-1155674"></a>

## UBTDecorator::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 121 · prototype

```
bool UBTDecorator::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158537)

Комментарий исходника

```
calculates raw, core value of decorator's condition. Should not include calling IsInversed
```

<a id="sym-1155675"></a>

## UBTDecorator::ConditionalFlowAbort

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 125 · prototype

```
void UBTDecorator::ConditionalFlowAbort(UBehaviorTreeComponent & OwnerComp,EBTDecoratorAbortRequest RequestMode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158546)

Комментарий исходника

```
more "flow aware" version of calling RequestExecution(this) on owning behavior tree component
 should be used in external events that may change result of CalculateRawConditionValue
```

<a id="sym-1155676"></a>

## UBTDecorator::InitNotifyFlags

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 131 · function

```
void UBTDecorator::InitNotifyFlags(TickNode,OnBecomeRelevant,OnCeaseRelevant,OnNodeActivation,OnNodeDeactivation,OnNodeProcessed)
```

AST · строки 131–140

```
134 Записывает в bNotifyTick значение !std::is_same_v<decltype(&UBTDecorator::TickNode), TickNode>
135 Записывает в bNotifyBecomeRelevant значение !std::is_same_v<decltype(&UBTDecorator::OnBecomeRelevant), OnBecomeRelevant>
136 Записывает в bNotifyCeaseRelevant значение !std::is_same_v<decltype(&UBTDecorator::OnCeaseRelevant), OnCeaseRelevant>
137 Записывает в bNotifyActivation значение !std::is_same_v<decltype(&UBTDecorator::OnNodeActivation), OnNodeActivation>
138 Записывает в bNotifyDeactivation значение !std::is_same_v<decltype(&UBTDecorator::OnNodeDeactivation), OnNodeDeactivation>
139 Записывает в bNotifyProcessed значение !std::is_same_v<decltype(&UBTDecorator::OnNodeProcessed), OnNodeProcessed>
```

<a id="sym-1155677"></a>

## UBTDecorator::GetFlowAbortMode

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 157 · function

```
EBTFlowAbortMode::Type UBTDecorator::GetFlowAbortMode() const
```

AST · строки 157–160

```
159 Возвращает FlowAbortMode
```

<a id="sym-1155678"></a>

## UBTDecorator::IsInversed

Source/Runtime/AIModule/Classes/BehaviorTree/BTDecorator.h, строка 162 · function

```
bool UBTDecorator::IsInversed() const
```

AST · строки 162–165

```
164 Возвращает bInverseCondition
```

<a id="sym-1155679"></a>

## FBTNodeBPImplementationHelper::CheckEventImplementationVersion

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 25 · prototype

```
int32 FBTNodeBPImplementationHelper::CheckEventImplementationVersion(FName GenericEventName,FName AIEventName,const UObject & Object,const UClass & StopAtClass)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158550)

Комментарий исходника

```
checks if given object implements GenericEventName and/or AIEventName BP events, and returns an result as flags set on return integer 
@return flags set in returned integer indicate kinds of events implemented by given object
```

<a id="sym-1155680"></a>

## UBTFunctionLibrary::GetOwnersBlackboard

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 35 · prototype

```
UBlackboardComponent * UBTFunctionLibrary::GetOwnersBlackboard(UBTNode * NodeOwner)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158552)

<a id="sym-1155681"></a>

## UBTFunctionLibrary::GetOwnerComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 38 · prototype

```
UBehaviorTreeComponent * UBTFunctionLibrary::GetOwnerComponent(UBTNode * NodeOwner)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158551)

<a id="sym-1155682"></a>

## UBTFunctionLibrary::GetBlackboardValueAsObject

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 41 · prototype

```
UObject * UBTFunctionLibrary::GetBlackboardValueAsObject(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158553)

<a id="sym-1155683"></a>

## UBTFunctionLibrary::GetBlackboardValueAsActor

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 44 · prototype

```
AActor * UBTFunctionLibrary::GetBlackboardValueAsActor(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158554)

<a id="sym-1155684"></a>

## UBTFunctionLibrary::GetBlackboardValueAsClass

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 47 · prototype

```
UClass * UBTFunctionLibrary::GetBlackboardValueAsClass(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158555)

<a id="sym-1155685"></a>

## UBTFunctionLibrary::GetBlackboardValueAsEnum

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 50 · prototype

```
uint8 UBTFunctionLibrary::GetBlackboardValueAsEnum(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158556)

<a id="sym-1155686"></a>

## UBTFunctionLibrary::GetBlackboardValueAsInt

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 53 · prototype

```
int32 UBTFunctionLibrary::GetBlackboardValueAsInt(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158557)

<a id="sym-1155687"></a>

## UBTFunctionLibrary::GetBlackboardValueAsFloat

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 56 · prototype

```
float UBTFunctionLibrary::GetBlackboardValueAsFloat(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158558)

<a id="sym-1155688"></a>

## UBTFunctionLibrary::GetBlackboardValueAsBool

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 59 · prototype

```
bool UBTFunctionLibrary::GetBlackboardValueAsBool(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158559)

<a id="sym-1155689"></a>

## UBTFunctionLibrary::GetBlackboardValueAsString

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 62 · prototype

```
FString UBTFunctionLibrary::GetBlackboardValueAsString(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158560)

<a id="sym-1155690"></a>

## UBTFunctionLibrary::GetBlackboardValueAsName

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 65 · prototype

```
FName UBTFunctionLibrary::GetBlackboardValueAsName(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158561)

<a id="sym-1155691"></a>

## UBTFunctionLibrary::GetBlackboardValueAsVector

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 68 · prototype

```
FVector UBTFunctionLibrary::GetBlackboardValueAsVector(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158562)

<a id="sym-1155692"></a>

## UBTFunctionLibrary::GetBlackboardValueAsRotator

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 71 · prototype

```
FRotator UBTFunctionLibrary::GetBlackboardValueAsRotator(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158563)

<a id="sym-1155693"></a>

## UBTFunctionLibrary::SetBlackboardValueAsObject

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 74 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsObject(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,UObject * Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158564)

<a id="sym-1155694"></a>

## UBTFunctionLibrary::SetBlackboardValueAsClass

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 77 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsClass(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,UClass * Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158565)

<a id="sym-1155695"></a>

## UBTFunctionLibrary::SetBlackboardValueAsEnum

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 80 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsEnum(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,uint8 Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158566)

<a id="sym-1155696"></a>

## UBTFunctionLibrary::SetBlackboardValueAsInt

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 83 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsInt(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,int32 Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158567)

<a id="sym-1155697"></a>

## UBTFunctionLibrary::SetBlackboardValueAsFloat

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 86 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsFloat(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,float Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158568)

<a id="sym-1155698"></a>

## UBTFunctionLibrary::SetBlackboardValueAsBool

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 89 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsBool(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,bool Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158569)

<a id="sym-1155699"></a>

## UBTFunctionLibrary::SetBlackboardValueAsString

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 92 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsString(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FString Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158570)

<a id="sym-1155700"></a>

## UBTFunctionLibrary::SetBlackboardValueAsName

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 95 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsName(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FName Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158571)

<a id="sym-1155701"></a>

## UBTFunctionLibrary::SetBlackboardValueAsVector

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 98 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsVector(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FVector Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158572)

<a id="sym-1155702"></a>

## UBTFunctionLibrary::ClearBlackboardValueAsVector

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 102 · prototype

```
void UBTFunctionLibrary::ClearBlackboardValueAsVector(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158573)

Комментарий исходника

```
(DEPRECATED) Use ClearBlackboardValue instead
```

<a id="sym-1155703"></a>

## UBTFunctionLibrary::SetBlackboardValueAsRotator

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 105 · prototype

```
void UBTFunctionLibrary::SetBlackboardValueAsRotator(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FRotator Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158574)

<a id="sym-1155704"></a>

## UBTFunctionLibrary::ClearBlackboardValue

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 109 · prototype

```
void UBTFunctionLibrary::ClearBlackboardValue(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158575)

Комментарий исходника

```
Resets indicated value to "not set" value, based on values type
```

<a id="sym-1155705"></a>

## UBTFunctionLibrary::StartUsingExternalEvent

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 113 · prototype

```
void UBTFunctionLibrary::StartUsingExternalEvent(UBTNode * NodeOwner,AActor * OwningActor)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158576)

Комментарий исходника

```
Initialize variables marked as "instance memory" and set owning actor for blackboard operations
```

<a id="sym-1155706"></a>

## UBTFunctionLibrary::StopUsingExternalEvent

Source/Runtime/AIModule/Classes/BehaviorTree/BTFunctionLibrary.h, строка 117 · prototype

```
void UBTFunctionLibrary::StopUsingExternalEvent(UBTNode * NodeOwner)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158577)

Комментарий исходника

```
Save variables marked as "instance memory" and clear owning actor
```

<a id="sym-1155707"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBehaviorTree,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1155708"></a>

## UBTNode::GetWorld

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 51 · prototype

```
UWorld * UBTNode::GetWorld() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158579)

<a id="sym-1155709"></a>

## UBTNode::InitializeNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 54 · prototype

```
void UBTNode::InitializeNode(UBTCompositeNode * InParentNode,uint16 InExecutionIndex,uint16 InMemoryOffset,uint8 InTreeDepth)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158580)

Комментарий исходника

```
fill in data about tree structure
```

<a id="sym-1155710"></a>

## UBTNode::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 57 · prototype

```
void UBTNode::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158588)

Комментарий исходника

```
initialize any asset related data
```

<a id="sym-1155711"></a>

## UBTNode::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 60 · prototype

```
void UBTNode::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158581)

Комментарий исходника

```
initialize memory block. InitializeNodeMemory template function is provided to help initialize the memory.
```

<a id="sym-1155712"></a>

## UBTNode::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 63 · prototype

```
void UBTNode::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158582)

Комментарий исходника

```
cleanup memory block. CleanupNodeMemory template function is provided to help cleanup the memory.
```

<a id="sym-1155713"></a>

## UBTNode::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 66 · prototype

```
void UBTNode::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158597)

Комментарий исходника

```
gathers description of all runtime parameters
```

<a id="sym-1155714"></a>

## UBTNode::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 69 · prototype

```
uint16 UBTNode::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158590)

Комментарий исходника

```
size of instance memory
```

<a id="sym-1155715"></a>

## UBTNode::OnInstanceCreated

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 72 · prototype

```
void UBTNode::OnInstanceCreated(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158583)

Комментарий исходника

```
called when node instance is added to tree
```

<a id="sym-1155716"></a>

## UBTNode::OnInstanceDestroyed

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 75 · prototype

```
void UBTNode::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158584)

Комментарий исходника

```
called when node instance is removed from tree
```

<a id="sym-1155717"></a>

## UBTNode::InitializeInSubtree

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 78 · prototype

```
void UBTNode::InitializeInSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 & NextInstancedIndex,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158585)

Комментарий исходника

```
called on creating subtree to set up memory and instancing
```

<a id="sym-1155718"></a>

## UBTNode::CleanupInSubtree

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 81 · prototype

```
void UBTNode::CleanupInSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158586)

Комментарий исходника

```
called on removing subtree to cleanup memory
```

<a id="sym-1155719"></a>

## UBTNode::GetSpecialMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 84 · prototype

```
uint16 UBTNode::GetSpecialMemorySize() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158591)

Комментарий исходника

```
size of special, hidden memory block for internal mechanics
```

<a id="sym-1155720"></a>

## UBTNode::InitializeExecutionOrder

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 88 · prototype

```
void UBTNode::InitializeExecutionOrder(UBTNode * NextNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158587)

Комментарий исходника

```
fill in data about execution order
```

<a id="sym-1155721"></a>

## UBTNode::GetNextNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 91 · prototype

```
UBTNode * UBTNode::GetNextNode() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155764)

Комментарий исходника

```
@return next node in execution order
```

<a id="sym-1155722"></a>

## UBTNode::InitializeNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 95 · prototype

```
T * UBTNode::InitializeNodeMemory(uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155773)

<a id="sym-1155723"></a>

## UBTNode::CleanupNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 98 · prototype

```
void UBTNode::CleanupNodeMemory(uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155774)

<a id="sym-1155724"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 101 · prototype

```
T * UBTNode::GetNodeMemory(FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155775)

<a id="sym-1155725"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 104 · prototype

```
const T * UBTNode::GetNodeMemory(const FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155776)

<a id="sym-1155726"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 107 · prototype

```
T * UBTNode::GetNodeMemory(FBehaviorTreeInstance & BTInstance) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155777)

<a id="sym-1155727"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 110 · prototype

```
const T * UBTNode::GetNodeMemory(const FBehaviorTreeInstance & BTInstance) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155778)

<a id="sym-1155728"></a>

## UBTNode::CastInstanceNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 113 · prototype

```
T * UBTNode::CastInstanceNodeMemory(uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155779)

<a id="sym-1155729"></a>

## UBTNode::GetSpecialNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 117 · prototype

```
T * UBTNode::GetSpecialNodeMemory(uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155780)

Комментарий исходника

```
get special memory block used for hidden shared data (e.g. node instancing)
```

<a id="sym-1155730"></a>

## UBTNode::GetParentNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 120 · prototype

```
UBTCompositeNode * UBTNode::GetParentNode() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155763)

Комментарий исходника

```
@return parent node
```

<a id="sym-1155731"></a>

## UBTNode::GetNodeName

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 123 · prototype

```
FString UBTNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158594)

Комментарий исходника

```
@return name of node
```

<a id="sym-1155732"></a>

## UBTNode::GetExecutionIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 126 · prototype

```
uint16 UBTNode::GetExecutionIndex() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155765)

Комментарий исходника

```
@return execution index
```

<a id="sym-1155733"></a>

## UBTNode::GetMemoryOffset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 129 · prototype

```
uint16 UBTNode::GetMemoryOffset() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155766)

Комментарий исходника

```
@return memory offset
```

<a id="sym-1155734"></a>

## UBTNode::GetTreeDepth

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 132 · prototype

```
uint8 UBTNode::GetTreeDepth() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155767)

Комментарий исходника

```
@return depth in tree
```

<a id="sym-1155735"></a>

## UBTNode::MarkInjectedNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 135 · prototype

```
void UBTNode::MarkInjectedNode()
```

[Разбор связанной реализации](symbols-1156.md#sym-1155768)

Комментарий исходника

```
sets bIsInjected flag, do NOT call this function unless you really know what you are doing!
```

<a id="sym-1155736"></a>

## UBTNode::IsInjected

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 138 · prototype

```
bool UBTNode::IsInjected() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155769)

Комментарий исходника

```
@return true if node was injected by subtree
```

<a id="sym-1155737"></a>

## UBTNode::ForceInstancing

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 141 · prototype

```
void UBTNode::ForceInstancing(bool bEnable)
```

[Разбор связанной реализации](symbols-1156.md#sym-1155770)

Комментарий исходника

```
sets bCreateNodeInstance flag, do NOT call this function on already pushed tree instance!
```

<a id="sym-1155738"></a>

## UBTNode::HasInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 144 · prototype

```
bool UBTNode::HasInstance() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155771)

Комментарий исходника

```
@return true if node wants to be instanced
```

<a id="sym-1155739"></a>

## UBTNode::IsInstanced

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 147 · prototype

```
bool UBTNode::IsInstanced() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155772)

Комментарий исходника

```
@return true if this object is instanced node
```

<a id="sym-1155740"></a>

## UBTNode::GetTreeAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 150 · prototype

```
UBehaviorTree * UBTNode::GetTreeAsset() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155762)

Комментарий исходника

```
@return tree asset
```

<a id="sym-1155741"></a>

## UBTNode::GetBlackboardAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 153 · prototype

```
UBlackboardData * UBTNode::GetBlackboardAsset() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158589)

Комментарий исходника

```
@return blackboard asset
```

<a id="sym-1155742"></a>

## UBTNode::GetNodeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 156 · prototype

```
UBTNode * UBTNode::GetNodeInstance(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158592)

Комментарий исходника

```
@return node instance if bCreateNodeInstance was set
```

<a id="sym-1155743"></a>

## UBTNode::GetNodeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 157 · prototype

```
UBTNode * UBTNode::GetNodeInstance(FBehaviorTreeSearchData & SearchData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158593)

<a id="sym-1155744"></a>

## UBTNode::GetRuntimeDescription

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 160 · prototype

```
FString UBTNode::GetRuntimeDescription(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158595)

Комментарий исходника

```
@return string containing description of this node instance with all relevant runtime values
```

<a id="sym-1155745"></a>

## UBTNode::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 163 · prototype

```
FString UBTNode::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158596)

Комментарий исходника

```
@return string containing description of this node with all setup values
```

<a id="sym-1155746"></a>

## UBTNode::GetNodeIconStyleSet

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 167 · prototype

```
const ISlateStyle & UBTNode::GetNodeIconStyleSet() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158598)

Комментарий исходника

```
Get the style set from which GetNodeIconName is queried
```

<a id="sym-1155747"></a>

## UBTNode::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 170 · prototype

```
FName UBTNode::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158599)

Комментарий исходника

```
Get the name of the icon used to display this node in the editor
```

<a id="sym-1155748"></a>

## UBTNode::UsesBlueprint

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 173 · prototype

```
bool UBTNode::UsesBlueprint() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158600)

Комментарий исходника

```
Get whether this node is using a blueprint for its logic
```

<a id="sym-1155749"></a>

## UBTNode::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 176 · prototype

```
FString UBTNode::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158601)

Комментарий исходника

```
Validates this node and returns the resulting error message. Empty means no error.
```

<a id="sym-1155750"></a>

## UBTNode::OnNodeCreated

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 179 · function

```
void UBTNode::OnNodeCreated()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1155751"></a>

## UBTNode::PreSave

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 181 · prototype

```
void UBTNode::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158602)

<a id="sym-1155752"></a>

## UBTNode::GetAssociatedAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 184 · prototype

```
const UObject * UBTNode::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158603)

Комментарий исходника

```
@return the external asset associated with this node that should be open on double click. If set, DebugContext contains the info of the node in the current debug step.
```

<a id="sym-1155753"></a>

## UBTNode::SetOwner

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 188 · function

```
void UBTNode::SetOwner(AActor * ActorOwner)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1155754"></a>

## UBTNode::GetGameplayTasksComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 191 · prototype

```
UGameplayTasksComponent * UBTNode::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158604)

Комментарий исходника

```
BEGIN IGameplayTaskOwnerInterface
```

<a id="sym-1155755"></a>

## UBTNode::GetGameplayTaskOwner

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 192 · prototype

```
AActor * UBTNode::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158605)

<a id="sym-1155756"></a>

## UBTNode::GetGameplayTaskAvatar

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 193 · prototype

```
AActor * UBTNode::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158606)

<a id="sym-1155757"></a>

## UBTNode::GetGameplayTaskDefaultPriority

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 194 · prototype

```
uint8 UBTNode::GetGameplayTaskDefaultPriority() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158607)

<a id="sym-1155758"></a>

## UBTNode::OnGameplayTaskInitialized

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 195 · prototype

```
void UBTNode::OnGameplayTaskInitialized(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158608)

<a id="sym-1155759"></a>

## UBTNode::GetBTComponentForTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 198 · prototype

```
UBehaviorTreeComponent * UBTNode::GetBTComponentForTask(UGameplayTask & Task) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158609)

<a id="sym-1155760"></a>

## UBTNode::NewBTAITask

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 201 · function

```
T * UBTNode::NewBTAITask(UBehaviorTreeComponent & BTComponent)
```

AST · строки 201–206

```
203 Вызывает check(BTComponent.GetAIOwner())
204 Записывает в bOwnsGameplayTasks значение true
205 Возвращает UAITask::NewAITask<T>(*BTComponent.GetAIOwner(), *this, TEXT("Behavior"))
```

<a id="sym-1155761"></a>

## UBTNode::NewBTAITask

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 209 · function

```
T * UBTNode::NewBTAITask(const UClass & Class,UBehaviorTreeComponent & BTComponent)
```

AST · строки 209–214

```
211 Вызывает check(BTComponent.GetAIOwner())
212 Записывает в bOwnsGameplayTasks значение true
213 Возвращает UAITask::NewAITask<T>(Class, *BTComponent.GetAIOwner(), *this, TEXT("Behavior"))
```

<a id="sym-1155762"></a>

## UBTNode::GetTreeAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 270 · function

```
UBehaviorTree * UBTNode::GetTreeAsset() const
```

AST · строки 270–273

```
272 Возвращает TreeAsset
```

<a id="sym-1155763"></a>

## UBTNode::GetParentNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 275 · function

```
UBTCompositeNode * UBTNode::GetParentNode() const
```

AST · строки 275–278

```
277 Возвращает ParentNode
```

<a id="sym-1155764"></a>

## UBTNode::GetNextNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 281 · function

```
UBTNode * UBTNode::GetNextNode() const
```

Возвращает результат NextExecutionNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает NextExecutionNode.Get()
```

<a id="sym-1155765"></a>

## UBTNode::GetExecutionIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 287 · function

```
uint16 UBTNode::GetExecutionIndex() const
```

AST · строки 287–290

```
289 Возвращает ExecutionIndex
```

<a id="sym-1155766"></a>

## UBTNode::GetMemoryOffset

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 292 · function

```
uint16 UBTNode::GetMemoryOffset() const
```

AST · строки 292–295

```
294 Возвращает MemoryOffset
```

<a id="sym-1155767"></a>

## UBTNode::GetTreeDepth

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 297 · function

```
uint8 UBTNode::GetTreeDepth() const
```

AST · строки 297–300

```
299 Возвращает TreeDepth
```

<a id="sym-1155768"></a>

## UBTNode::MarkInjectedNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 302 · function

```
void UBTNode::MarkInjectedNode()
```

Выполняет присваивание bIsInjected из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–305

```
304 Записывает в bIsInjected значение true
```

<a id="sym-1155769"></a>

## UBTNode::IsInjected

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 307 · function

```
bool UBTNode::IsInjected() const
```

AST · строки 307–310

```
309 Возвращает bIsInjected
```

<a id="sym-1155770"></a>

## UBTNode::ForceInstancing

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 312 · function

```
void UBTNode::ForceInstancing(bool bEnable)
```

AST · строки 312–318

```
315 Вызывает check(ParentNode == NULL)
317 Записывает в bCreateNodeInstance значение bEnable
```

<a id="sym-1155771"></a>

## UBTNode::HasInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 320 · function

```
bool UBTNode::HasInstance() const
```

AST · строки 320–323

```
322 Возвращает bCreateNodeInstance
```

<a id="sym-1155772"></a>

## UBTNode::IsInstanced

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 325 · function

```
bool UBTNode::IsInstanced() const
```

AST · строки 325–328

```
327 Возвращает bIsInstanced
```

<a id="sym-1155773"></a>

## UBTNode::InitializeNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 331 · function

```
T * UBTNode::InitializeNodeMemory(uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 331–338

```
333 Если (InitType == EBTMemoryInit::Initialize)
335   Операция — new(NodeMemory) T()
337 Возвращает CastInstanceNodeMemory<T>(NodeMemory)
```

<a id="sym-1155774"></a>

## UBTNode::CleanupNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 341 · function

```
void UBTNode::CleanupNodeMemory(uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 341–350

```
343 Если (!std::is_trivially_destructible_v<T>)
345   Если (CleanupType == EBTMemoryClear::Destroy)
347     Вызывает CastInstanceNodeMemory<T>(NodeMemory)->~T()
```

<a id="sym-1155775"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 353 · function

```
T * UBTNode::GetNodeMemory(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 353–356

```
355 Возвращает GetNodeMemory<T>(SearchData.OwnerComp.InstanceStack[SearchData.OwnerComp.GetActiveInstanceIdx()])
```

<a id="sym-1155776"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 359 · function

```
const T * UBTNode::GetNodeMemory(const FBehaviorTreeSearchData & SearchData) const
```

AST · строки 359–362

```
361 Возвращает GetNodeMemory<T>(SearchData.OwnerComp.InstanceStack[SearchData.OwnerComp.GetActiveInstanceIdx()])
```

<a id="sym-1155777"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 365 · function

```
T * UBTNode::GetNodeMemory(FBehaviorTreeInstance & BTInstance) const
```

AST · строки 365–368

```
367 Возвращает (T*)(BTInstance.GetInstanceMemory().GetData() + MemoryOffset)
```

<a id="sym-1155778"></a>

## UBTNode::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 371 · function

```
const T * UBTNode::GetNodeMemory(const FBehaviorTreeInstance & BTInstance) const
```

AST · строки 371–374

```
373 Возвращает (const T*)(BTInstance.GetInstanceMemory().GetData() + MemoryOffset)
```

<a id="sym-1155779"></a>

## UBTNode::CastInstanceNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 377 · function

```
T * UBTNode::CastInstanceNodeMemory(uint8 * NodeMemory) const
```

AST · строки 377–384

```
382 Вызывает checkf(sizeof(T) <= GetInstanceMemorySize(), TEXT("Requesting type of %zu bytes but GetInstanceMemorySize returns %u. Make sure GetInstanceMemorySize is implemented properly in %s class hierarchy."), sizeof(T), GetInstanceMemorySize(), *GetFName().ToString())
383 Возвращает reinterpret_cast<T*>(NodeMemory)
```

<a id="sym-1155780"></a>

## UBTNode::GetSpecialNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BTNode.h, строка 387 · function

```
T * UBTNode::GetSpecialNodeMemory(uint8 * NodeMemory) const
```

AST · строки 387–391

```
389 Объявляет — const int32 SpecialMemorySize = GetSpecialMemorySize();
390 Возвращает SpecialMemorySize ? (T*)(NodeMemory - ((SpecialMemorySize + 3) & ~3)) : nullptr
```

<a id="sym-1155781"></a>

## UBTService::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 38 · prototype

```
FString UBTService::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158616)

<a id="sym-1155782"></a>

## UBTService::NotifyParentActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 40 · prototype

```
void UBTService::NotifyParentActivation(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158613)

<a id="sym-1155783"></a>

## UBTService::GetStaticTickIntervalDescription

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 45 · prototype

```
FString UBTService::GetStaticTickIntervalDescription() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158614)

Комментарий исходника

```
Gets the description of our tick interval
```

<a id="sym-1155784"></a>

## UBTService::GetStaticServiceDescription

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 48 · prototype

```
FString UBTService::GetStaticServiceDescription() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158615)

Комментарий исходника

```
Gets the description for our service
```

<a id="sym-1155785"></a>

## UBTService::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 79 · prototype

```
void UBTService::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158611)

Комментарий исходника

```
update next tick interval
this function should be considered as const (don't modify state of object) if node is not instanced!
bNotifyTick must be set to true for this function to be called 
Calling INIT_SERVICE_NODE_NOTIFY_FLAGS in the constructor of the service will set this flag automatically
```

<a id="sym-1155786"></a>

## UBTService::OnSearchStart

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 85 · prototype

```
void UBTService::OnSearchStart(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158612)

Комментарий исходника

```
called when search enters underlying branch
this function should be considered as const (don't modify state of object) if node is not instanced! 
bNotifyOnSearch must be set to true for this function to be called  
Calling INIT_SERVICE_NODE_NOTIFY_FLAGS in the constructor of the service will set this flag automatically
```

<a id="sym-1155787"></a>

## UBTService::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 88 · prototype

```
FName UBTService::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158617)

<a id="sym-1155788"></a>

## UBTService::ScheduleNextTick

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 92 · prototype

```
void UBTService::ScheduleNextTick(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158618)

Комментарий исходника

```
set next tick time
```

<a id="sym-1155789"></a>

## UBTService::InitNotifyFlags

Source/Runtime/AIModule/Classes/BehaviorTree/BTService.h, строка 95 · function

```
void UBTService::InitNotifyFlags(TickNode,OnBecomeRelevant,OnCeaseRelevant,OnSearchStart)
```

AST · строки 95–101

```
97 Записывает в bNotifyTick значение !std::is_same_v<decltype(&UBTService::TickNode), TickNode>
98 Записывает в bNotifyBecomeRelevant значение !std::is_same_v<decltype(&UBTService::OnBecomeRelevant), OnBecomeRelevant>
99 Записывает в bNotifyCeaseRelevant значение !std::is_same_v<decltype(&UBTService::OnCeaseRelevant), OnCeaseRelevant>
100 Записывает в bNotifyOnSearch значение !std::is_same_v<decltype(&UBTService::OnSearchStart), OnSearchStart>
```

<a id="sym-1155790"></a>

## UBTTaskNode::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 40 · prototype

```
EBTNodeResult::Type UBTTaskNode::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158620)

Комментарий исходника

```
starts this task, should return Succeeded, Failed or InProgress
 (use FinishLatentTask() when returning InProgress)
this function should be considered as const (don't modify state of object) if node is not instanced!
```

<a id="sym-1155791"></a>

## UBTTaskNode::GetSpecialMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 42 · prototype

```
uint16 UBTTaskNode::GetSpecialMemorySize() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158636)

<a id="sym-1155792"></a>

## UBTTaskNode::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 48 · prototype

```
EBTNodeResult::Type UBTTaskNode::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158621)

Комментарий исходника

```
aborts this task, should return Aborted or InProgress
 (use FinishLatentAbort() when returning InProgress)
this function should be considered as const (don't modify state of object) if node is not instanced!
```

<a id="sym-1155793"></a>

## UBTTaskNode::SetNextTickTime

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 51 · prototype

```
void UBTTaskNode::SetNextTickTime(uint8 * NodeMemory,float RemainingTime) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158622)

Комментарий исходника

```
sets next tick time
```

<a id="sym-1155794"></a>

## UBTTaskNode::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 55 · prototype

```
FName UBTTaskNode::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158637)

<a id="sym-1155795"></a>

## UBTTaskNode::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 57 · prototype

```
void UBTTaskNode::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158638)

<a id="sym-1155796"></a>

## UBTTaskNode::ReceivedMessage

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 60 · prototype

```
void UBTTaskNode::ReceivedMessage(UBrainComponent * BrainComp,const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158627)

Комментарий исходника

```
message observer's hook
```

<a id="sym-1155797"></a>

## UBTTaskNode::WrappedExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 63 · prototype

```
EBTNodeResult::Type UBTTaskNode::WrappedExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158623)

Комментарий исходника

```
wrapper for node instancing: ExecuteTask
```

<a id="sym-1155798"></a>

## UBTTaskNode::WrappedAbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 66 · prototype

```
EBTNodeResult::Type UBTTaskNode::WrappedAbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158624)

Комментарий исходника

```
wrapper for node instancing: AbortTask
```

<a id="sym-1155799"></a>

## UBTTaskNode::WrappedTickTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 74 · prototype

```
bool UBTTaskNode::WrappedTickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds,float & NextNeededDeltaTime) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158625)

Комментарий исходника

```
wrapper for node instancing: TickTask
@param OwnerComp	The behavior tree owner of this node
@param NodeMemory	The instance memory of the current node
@param DeltaSeconds		DeltaTime since last call
@param NextNeededDeltaTime		In out parameter, if this node needs a smaller DeltaTime it is the node's responsibility to change it
@returns	True if it actually done some processing or false if it was skipped because of not ticking or in between time interval
```

<a id="sym-1155800"></a>

## UBTTaskNode::WrappedOnTaskFinished

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 77 · prototype

```
void UBTTaskNode::WrappedOnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158626)

Комментарий исходника

```
wrapper for node instancing: OnTaskFinished
```

<a id="sym-1155801"></a>

## UBTTaskNode::FinishLatentTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 80 · prototype

```
void UBTTaskNode::FinishLatentTask(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type TaskResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158631)

Комментарий исходника

```
helper function: finish latent executing
```

<a id="sym-1155802"></a>

## UBTTaskNode::FinishLatentAbort

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 83 · prototype

```
void UBTTaskNode::FinishLatentAbort(UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158632)

Комментарий исходника

```
helper function: finishes latent aborting
```

<a id="sym-1155803"></a>

## UBTTaskNode::ShouldIgnoreRestartSelf

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 86 · prototype

```
bool UBTTaskNode::ShouldIgnoreRestartSelf() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155811)

Комментарий исходника

```
@return true if task search should be discarded when this task is selected to execute but is already running
```

<a id="sym-1155804"></a>

## UBTTaskNode::TickTask

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 108 · prototype

```
void UBTTaskNode::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158628)

Комментарий исходника

```
ticks this task 
this function should be considered as const (don't modify state of object) if node is not instanced! 
bNotifyTick must be set to true for this function to be called
Calling INIT_TASK_NODE_NOTIFY_FLAGS in the constructor of the task will set this flag automatically
```

<a id="sym-1155805"></a>

## UBTTaskNode::OnMessage

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 112 · prototype

```
void UBTTaskNode::OnMessage(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,FName Message,int32 RequestID,bool bSuccess)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158630)

Комментарий исходника

```
message handler, default implementation will finish latent execution/abortion
this function should be considered as const (don't modify state of object) if node is not instanced!
```

<a id="sym-1155806"></a>

## UBTTaskNode::OnTaskFinished

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 118 · prototype

```
void UBTTaskNode::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158629)

Комментарий исходника

```
called when task execution is finished
this function should be considered as const (don't modify state of object) if node is not instanced! 
bNotifyTaskFinished must be set to true for this function to be called 
Calling INIT_TASK_NODE_NOTIFY_FLAGS in the constructor of the task will set this flag automatically
```

<a id="sym-1155807"></a>

## UBTTaskNode::WaitForMessage

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 121 · prototype

```
void UBTTaskNode::WaitForMessage(UBehaviorTreeComponent & OwnerComp,FName MessageType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158633)

Комментарий исходника

```
register message observer
```

<a id="sym-1155808"></a>

## UBTTaskNode::WaitForMessage

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 122 · prototype

```
void UBTTaskNode::WaitForMessage(UBehaviorTreeComponent & OwnerComp,FName MessageType,int32 RequestID) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158634)

<a id="sym-1155809"></a>

## UBTTaskNode::StopWaitingForMessages

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 125 · prototype

```
void UBTTaskNode::StopWaitingForMessages(UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158635)

Комментарий исходника

```
unregister message observers
```

<a id="sym-1155810"></a>

## UBTTaskNode::InitNotifyFlags

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 128 · function

```
void UBTTaskNode::InitNotifyFlags(TickTask,OnTaskFinished)
```

AST · строки 128–132

```
130 Записывает в bNotifyTick значение !std::is_same_v<decltype(&UBTTaskNode::TickTask), TickTask>
131 Записывает в bNotifyTaskFinished значение !std::is_same_v<decltype(&UBTTaskNode::OnTaskFinished), OnTaskFinished>
```

<a id="sym-1155811"></a>

## UBTTaskNode::ShouldIgnoreRestartSelf

Source/Runtime/AIModule/Classes/BehaviorTree/BTTaskNode.h, строка 144 · function

```
bool UBTTaskNode::ShouldIgnoreRestartSelf() const
```

AST · строки 144–147

```
146 Возвращает bIgnoreRestartSelf
```

<a id="sym-1155812"></a>

## UBehaviorTree::GetBlackboardAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTree.h, строка 37 · prototype

```
UBlackboardData * UBehaviorTree::GetBlackboardAsset() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158641)

Комментарий исходника

```
@return blackboard asset
```

<a id="sym-1155813"></a>

## FBTNodeExecutionInfo::FBTNodeExecutionInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 48 · function

```
FBTNodeExecutionInfo::FBTNodeExecutionInfo()
```

AST · строки 48–48

```
48 Инициализирует — : ExecuteNode(NULL), bTryNextChild(false), bIsRestart(false)
48 Пустое тело функции.
```

<a id="sym-1155814"></a>

## FBTPendingExecutionInfo::FBTPendingExecutionInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 62 · function

```
FBTPendingExecutionInfo::FBTPendingExecutionInfo()
```

AST · строки 62–62

```
62 Инициализирует — : NextTask(NULL), bOutOfNodes(false), bLocked(false)
62 Пустое тело функции.
```

<a id="sym-1155815"></a>

## FBTPendingExecutionInfo::IsSet

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 63 · function

```
bool FBTPendingExecutionInfo::IsSet() const
```

AST · строки 63–63

```
63 Возвращает (NextTask || bOutOfNodes) && !bLocked
```

<a id="sym-1155816"></a>

## FBTPendingExecutionInfo::IsLocked

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 64 · function

```
bool FBTPendingExecutionInfo::IsLocked() const
```

AST · строки 64–64

```
64 Возвращает bLocked
```

<a id="sym-1155817"></a>

## FBTPendingExecutionInfo::Lock

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 66 · function

```
void FBTPendingExecutionInfo::Lock()
```

Выполняет присваивание bLocked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в bLocked значение true
```

<a id="sym-1155818"></a>

## FBTPendingExecutionInfo::Unlock

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 67 · function

```
void FBTPendingExecutionInfo::Unlock()
```

Выполняет присваивание bLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в bLocked значение false
```

<a id="sym-1155819"></a>

## FBTTreeStartInfo::FBTTreeStartInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 76 · function

```
FBTTreeStartInfo::FBTTreeStartInfo()
```

AST · строки 76–76

```
76 Инициализирует — : Asset(nullptr), ExecuteMode(EBTExecutionMode::Looped), bPendingInitialize(0)
76 Пустое тело функции.
```

<a id="sym-1155820"></a>

## FBTTreeStartInfo::IsSet

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 77 · function

```
bool FBTTreeStartInfo::IsSet() const
```

Результат определяет оператор != для левого операнда Asset и правого операнда nullptr.

AST · строки 77–77

```
77 Возвращает Asset != nullptr
```

<a id="sym-1155821"></a>

## FBTTreeStartInfo::HasPendingInitialize

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 78 · function

```
bool FBTTreeStartInfo::HasPendingInitialize() const
```

AST · строки 78–78

```
78 Возвращает bPendingInitialize && IsSet()
```

<a id="sym-1155822"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 101 · prototype

```
ENUM_CLASS_FLAGS(EBTBranchAction)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1155823"></a>

## UBehaviorTreeComponent::RegisterComponentTickFunctions

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 109 · prototype

```
void UBehaviorTreeComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158645)

Комментарий исходника

```
UActorComponent overrides
```

<a id="sym-1155824"></a>

## UBehaviorTreeComponent::SetComponentTickEnabled

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 110 · prototype

```
void UBehaviorTreeComponent::SetComponentTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158646)

<a id="sym-1155825"></a>

## UBehaviorTreeComponent::StartLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 113 · prototype

```
void UBehaviorTreeComponent::StartLogic()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158647)

Комментарий исходника

```
Begin UBrainComponent overrides
```

<a id="sym-1155826"></a>

## UBehaviorTreeComponent::RestartLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 114 · prototype

```
void UBehaviorTreeComponent::RestartLogic()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158648)

<a id="sym-1155827"></a>

## UBehaviorTreeComponent::StopLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 115 · prototype

```
void UBehaviorTreeComponent::StopLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158649)

<a id="sym-1155828"></a>

## UBehaviorTreeComponent::PauseLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 116 · prototype

```
void UBehaviorTreeComponent::PauseLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158650)

<a id="sym-1155829"></a>

## UBehaviorTreeComponent::ResumeLogic

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 117 · prototype

```
EAILogicResuming::Type UBehaviorTreeComponent::ResumeLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158651)

<a id="sym-1155830"></a>

## UBehaviorTreeComponent::TreeHasBeenStarted

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 120 · prototype

```
bool UBehaviorTreeComponent::TreeHasBeenStarted() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158652)

Комментарий исходника

```
indicates instance has been initialized to work with specific BT asset
```

<a id="sym-1155831"></a>

## UBehaviorTreeComponent::UBehaviorTreeComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 124 · prototype

```
UBehaviorTreeComponent::UBehaviorTreeComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158643)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1155832"></a>

## UBehaviorTreeComponent::IsRunning

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 126 · prototype

```
bool UBehaviorTreeComponent::IsRunning() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158653)

<a id="sym-1155833"></a>

## UBehaviorTreeComponent::IsPaused

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 127 · prototype

```
bool UBehaviorTreeComponent::IsPaused() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158654)

<a id="sym-1155834"></a>

## UBehaviorTreeComponent::Cleanup

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 128 · prototype

```
void UBehaviorTreeComponent::Cleanup()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158661)

<a id="sym-1155835"></a>

## UBehaviorTreeComponent::HandleMessage

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 129 · prototype

```
void UBehaviorTreeComponent::HandleMessage(const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158662)

<a id="sym-1155836"></a>

## UBehaviorTreeComponent::UninitializeComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 133 · prototype

```
void UBehaviorTreeComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158644)

Комментарий исходника

```
Begin UActorComponent overrides
```

<a id="sym-1155837"></a>

## UBehaviorTreeComponent::StartTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 137 · prototype

```
void UBehaviorTreeComponent::StartTree(UBehaviorTree & Asset,EBTExecutionMode::Type ExecuteMode=EBTExecutionMode::Looped)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158655)

Комментарий исходника

```
starts execution from root
```

<a id="sym-1155838"></a>

## UBehaviorTreeComponent::StopTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 140 · prototype

```
void UBehaviorTreeComponent::StopTree(EBTStopMode::Type StopMode=EBTStopMode::Safe)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158657)

Комментарий исходника

```
stops execution
```

<a id="sym-1155839"></a>

## UBehaviorTreeComponent::RestartTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 146 · prototype

```
void UBehaviorTreeComponent::RestartTree(EBTRestartMode RestartMode=EBTRestartMode::ForceReevaluateRootNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158660)

Комментарий исходника

```
restarts execution from root
@param RestartMode to force the reevaluation of the root node, which could skip active nodes that are removed and then readded (default)
       or a complete restart from scratch of the tree (equivalent of StopTree then StartTree)
```

<a id="sym-1155840"></a>

## UBehaviorTreeComponent::RequestExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 149 · prototype

```
void UBehaviorTreeComponent::RequestExecution(const UBTCompositeNode * RequestedOn,const int32 InstanceIdx,const UBTNode * RequestedBy,const int32 RequestedByChildIndex,const EBTNodeResult::Type ContinueWithResult,bool bStoreForDebugger=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158683)

Комментарий исходника

```
request execution change
```

<a id="sym-1155841"></a>

## UBehaviorTreeComponent::RequestExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 154 · function

```
void UBehaviorTreeComponent::RequestExecution(const UBTDecorator * RequestedBy)
```

AST · строки 154–154

```
154 Вызывает check(RequestedBy)
154 Вызывает RequestBranchEvaluation(*RequestedBy)
```

<a id="sym-1155842"></a>

## UBehaviorTreeComponent::RequestExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 157 · function

```
void UBehaviorTreeComponent::RequestExecution(EBTNodeResult::Type ContinueWithResult)
```

Передаёт управление RequestBranchEvaluation с аргументами ContinueWithResult. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает RequestBranchEvaluation(ContinueWithResult)
```

<a id="sym-1155843"></a>

## UBehaviorTreeComponent::RequestUnregisterAuxNodesInBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 161 · prototype

```
void UBehaviorTreeComponent::RequestUnregisterAuxNodesInBranch(const UBTCompositeNode * Node)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158669)

Комментарий исходника

```
request unregistration of aux nodes in the specified branch
```

<a id="sym-1155844"></a>

## UBehaviorTreeComponent::RequestBranchEvaluation

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 164 · prototype

```
void UBehaviorTreeComponent::RequestBranchEvaluation(EBTNodeResult::Type ContinueWithResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158679)

Комментарий исходника

```
request branch evaluation: helper for active node (ex: tasks)
```

<a id="sym-1155845"></a>

## UBehaviorTreeComponent::RequestBranchEvaluation

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 167 · prototype

```
void UBehaviorTreeComponent::RequestBranchEvaluation(const UBTDecorator & RequestedBy)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158674)

Комментарий исходника

```
request branch evaluation: helper for decorator
```

<a id="sym-1155846"></a>

## UBehaviorTreeComponent::RequestBranchActivation

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 170 · prototype

```
void UBehaviorTreeComponent::RequestBranchActivation(const UBTDecorator & RequestedBy,const bool bRequestEvenIfExecuting)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158676)

Комментарий исходника

```
request branch activation: helper for decorator
```

<a id="sym-1155847"></a>

## UBehaviorTreeComponent::RequestBranchDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 173 · prototype

```
void UBehaviorTreeComponent::RequestBranchDeactivation(const UBTDecorator & RequestedBy)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158671)

Комментарий исходника

```
request branch deactivation: helper for decorator
```

<a id="sym-1155848"></a>

## UBehaviorTreeComponent::OnTaskFinished

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 176 · prototype

```
void UBehaviorTreeComponent::OnTaskFinished(const UBTTaskNode * TaskNode,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158663)

Комментарий исходника

```
finish latent execution or abort
```

<a id="sym-1155849"></a>

## UBehaviorTreeComponent::RegisterMessageObserver

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 179 · prototype

```
void UBehaviorTreeComponent::RegisterMessageObserver(const UBTTaskNode * TaskNode,FName MessageType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158705)

Комментарий исходника

```
setup message observer for given task
```

<a id="sym-1155850"></a>

## UBehaviorTreeComponent::RegisterMessageObserver

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 180 · prototype

```
void UBehaviorTreeComponent::RegisterMessageObserver(const UBTTaskNode * TaskNode,FName MessageType,FAIRequestID MessageID)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158706)

<a id="sym-1155851"></a>

## UBehaviorTreeComponent::UnregisterMessageObserversFrom

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 183 · prototype

```
void UBehaviorTreeComponent::UnregisterMessageObserversFrom(const UBTTaskNode * TaskNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158708)

Комментарий исходника

```
remove message observers registered with task
```

<a id="sym-1155852"></a>

## UBehaviorTreeComponent::UnregisterMessageObserversFrom

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 184 · prototype

```
void UBehaviorTreeComponent::UnregisterMessageObserversFrom(const FBTNodeIndex & TaskIdx)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158707)

<a id="sym-1155853"></a>

## UBehaviorTreeComponent::RegisterParallelTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 187 · prototype

```
void UBehaviorTreeComponent::RegisterParallelTask(const UBTTaskNode * TaskNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158709)

Комментарий исходника

```
add active parallel task
```

<a id="sym-1155854"></a>

## UBehaviorTreeComponent::UnregisterParallelTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 190 · prototype

```
void UBehaviorTreeComponent::UnregisterParallelTask(const UBTTaskNode * TaskNode,uint16 InstanceIdx)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158710)

Комментарий исходника

```
remove parallel task
```

<a id="sym-1155855"></a>

## UBehaviorTreeComponent::UnregisterAuxNodesUpTo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 193 · prototype

```
void UBehaviorTreeComponent::UnregisterAuxNodesUpTo(const FBTNodeIndex & Index)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158700)

Комментарий исходника

```
unregister all aux nodes less important than given index
```

<a id="sym-1155856"></a>

## UBehaviorTreeComponent::UnregisterAuxNodesInRange

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 196 · prototype

```
void UBehaviorTreeComponent::UnregisterAuxNodesInRange(const FBTNodeIndex & FromIndex,const FBTNodeIndex & ToIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158701)

Комментарий исходника

```
unregister all aux nodes between given execution index range: FromIndex < AuxIndex < ToIndex
```

<a id="sym-1155857"></a>

## UBehaviorTreeComponent::UnregisterAuxNodesInBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 199 · prototype

```
void UBehaviorTreeComponent::UnregisterAuxNodesInBranch(const UBTCompositeNode * Node,bool bApplyImmediately=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158702)

Комментарий исходника

```
unregister all aux nodes in branch of tree
```

<a id="sym-1155858"></a>

## UBehaviorTreeComponent::TickComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 202 · prototype

```
void UBehaviorTreeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158692)

Комментарий исходника

```
BEGIN UActorComponent overrides
```

<a id="sym-1155859"></a>

## UBehaviorTreeComponent::ScheduleNextTick

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 206 · prototype

```
void UBehaviorTreeComponent::ScheduleNextTick(float NextDeltaTime)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158695)

Комментарий исходника

```
Schedule when will be the next tick, 0.0f means next frame, FLT_MAX means never
```

<a id="sym-1155860"></a>

## UBehaviorTreeComponent::ProcessExecutionRequest

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 209 · prototype

```
void UBehaviorTreeComponent::ProcessExecutionRequest()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158696)

Комментарий исходника

```
process execution flow
```

<a id="sym-1155861"></a>

## UBehaviorTreeComponent::ScheduleExecutionUpdate

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 212 · prototype

```
void UBehaviorTreeComponent::ScheduleExecutionUpdate()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158682)

Комментарий исходника

```
schedule execution flow update in next tick
```

<a id="sym-1155862"></a>

## UBehaviorTreeComponent::FindInstanceContainingNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 215 · prototype

```
int32 UBehaviorTreeComponent::FindInstanceContainingNode(const UBTNode * Node) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158716)

Комментарий исходника

```
tries to find behavior tree instance in context
```

<a id="sym-1155863"></a>

## UBehaviorTreeComponent::FindTemplateNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 218 · prototype

```
UBTNode * UBehaviorTreeComponent::FindTemplateNode(const UBTNode * Node) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158717)

Комментарий исходника

```
tries to find template node for given instanced node
```

<a id="sym-1155864"></a>

## UBehaviorTreeComponent::GetCurrentTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 221 · prototype

```
UBehaviorTree * UBehaviorTreeComponent::GetCurrentTree() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155936)

Комментарий исходника

```
@return current tree
```

<a id="sym-1155865"></a>

## UBehaviorTreeComponent::GetRootTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 224 · prototype

```
UBehaviorTree * UBehaviorTreeComponent::GetRootTree() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155937)

Комментарий исходника

```
@return tree from top of instance stack
```

<a id="sym-1155866"></a>

## UBehaviorTreeComponent::GetActiveNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 227 · prototype

```
const UBTNode * UBehaviorTreeComponent::GetActiveNode() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155938)

Комментарий исходника

```
@return active node
```

<a id="sym-1155867"></a>

## UBehaviorTreeComponent::GetActiveInstanceIdx

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 230 · prototype

```
uint16 UBehaviorTreeComponent::GetActiveInstanceIdx() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155939)

Комментарий исходника

```
get index of active instance on stack
```

<a id="sym-1155868"></a>

## UBehaviorTreeComponent::GetNodeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 233 · prototype

```
uint8 * UBehaviorTreeComponent::GetNodeMemory(const UBTNode * Node,int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158718)

Комментарий исходника

```
@return node memory
```

<a id="sym-1155869"></a>

## UBehaviorTreeComponent::GetNodeMemoryAux

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 236 · prototype

```
uint8 * UBehaviorTreeComponent::GetNodeMemoryAux(const UBTNode * Node,int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158719)

Комментарий исходника

```
@return node memory. Virtual override for when GetNodeMemory fails to find NodeMemory
```

<a id="sym-1155870"></a>

## UBehaviorTreeComponent::IsRestartPending

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 239 · prototype

```
bool UBehaviorTreeComponent::IsRestartPending() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155940)

Комментарий исходника

```
@return true if ExecutionRequest is switching to higher priority node
```

<a id="sym-1155871"></a>

## UBehaviorTreeComponent::IsAbortPending

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 242 · prototype

```
bool UBehaviorTreeComponent::IsAbortPending() const
```

[Разбор связанной реализации](symbols-1156.md#sym-1155941)

Комментарий исходника

```
@return true if waiting for abort to finish
```

<a id="sym-1155872"></a>

## UBehaviorTreeComponent::IsExecutingBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 245 · prototype

```
bool UBehaviorTreeComponent::IsExecutingBranch(const UBTNode * Node,int32 ChildIndex=-1) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158665)

Комментарий исходника

```
@return true if active node is one of child nodes of given one
```

<a id="sym-1155873"></a>

## UBehaviorTreeComponent::IsAuxNodeActive

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 248 · prototype

```
bool UBehaviorTreeComponent::IsAuxNodeActive(const UBTAuxiliaryNode * AuxNode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158666)

Комментарий исходника

```
@return true if aux node is currently active
```

<a id="sym-1155874"></a>

## UBehaviorTreeComponent::IsAuxNodeActive

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 249 · prototype

```
bool UBehaviorTreeComponent::IsAuxNodeActive(const UBTAuxiliaryNode * AuxNodeTemplate,int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158667)

<a id="sym-1155875"></a>

## UBehaviorTreeComponent::IsInstanceStackEmpty

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 252 · function

```
bool UBehaviorTreeComponent::IsInstanceStackEmpty() const
```

AST · строки 252–255

```
254 Возвращает (InstanceStack.Num() == 0)
```

<a id="sym-1155876"></a>

## UBehaviorTreeComponent::GetAccumulatedTickDeltaTime

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 258 · function

```
float UBehaviorTreeComponent::GetAccumulatedTickDeltaTime() const
```

AST · строки 258–261

```
260 Возвращает AccumulatedTickDeltaTime
```

<a id="sym-1155877"></a>

## UBehaviorTreeComponent::GetTaskStatus

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 264 · prototype

```
EBTTaskStatus::Type UBehaviorTreeComponent::GetTaskStatus(const UBTTaskNode * TaskNode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158668)

Комментарий исходника

```
@return status of speficied task
```

<a id="sym-1155878"></a>

## UBehaviorTreeComponent::GetDebugInfoString

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 266 · prototype

```
FString UBehaviorTreeComponent::GetDebugInfoString() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158723)

<a id="sym-1155879"></a>

## UBehaviorTreeComponent::DescribeActiveTasks

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 267 · prototype

```
FString UBehaviorTreeComponent::DescribeActiveTasks() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158724)

<a id="sym-1155880"></a>

## UBehaviorTreeComponent::DescribeActiveTrees

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 268 · prototype

```
FString UBehaviorTreeComponent::DescribeActiveTrees() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158725)

<a id="sym-1155881"></a>

## UBehaviorTreeComponent::GetTagCooldownEndTime

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 272 · prototype

```
double UBehaviorTreeComponent::GetTagCooldownEndTime(FGameplayTag CooldownTag) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158726)

Комментарий исходника

```
@return the cooldown tag end time, 0.0f if CooldownTag is not found
```

<a id="sym-1155882"></a>

## UBehaviorTreeComponent::AddCooldownTagDuration

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 276 · prototype

```
void UBehaviorTreeComponent::AddCooldownTagDuration(FGameplayTag CooldownTag,float CooldownDuration,bool bAddToExistingDuration)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158727)

Комментарий исходника

```
add to the cooldown tag's duration
```

<a id="sym-1155883"></a>

## UBehaviorTreeComponent::SetDynamicSubtree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 280 · prototype

```
void UBehaviorTreeComponent::SetDynamicSubtree(FGameplayTag InjectTag,UBehaviorTree * BehaviorAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158728)

Комментарий исходника

```
assign subtree to RunBehaviorDynamic task specified by tag.
```

<a id="sym-1155884"></a>

## UBehaviorTreeComponent::SetDynamicSubtree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 283 · prototype

```
void UBehaviorTreeComponent::SetDynamicSubtree(FGameplayTag InjectTag,UBehaviorTree * BehaviorAsset,UBTCompositeNode * OptionalStartingNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158729)

Комментарий исходника

```
assign subtree to RunBehaviorDynamic task specified by tag. Optional Starting Node can be given if the location in the tree is known to avoid parsing the whole tree.
```

<a id="sym-1155885"></a>

## UBehaviorTreeComponent::ForEachChildTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 286 · prototype

```
void UBehaviorTreeComponent::ForEachChildTask(TFunctionRef<void (UBTTaskNode &,const FBehaviorTreeInstance &,int32 InstanceIndex)> Functor)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158731)

Комментарий исходника

```
Will call the given functor on each task node in the current instance stacks.
```

<a id="sym-1155886"></a>

## UBehaviorTreeComponent::ForEachChildTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 289 · prototype

```
void UBehaviorTreeComponent::ForEachChildTask(UBTCompositeNode & StartNode,int32 InstanceIndex,TFunctionRef<void (UBTTaskNode &,const FBehaviorTreeInstance &,int32 InstanceIndex)> Functor)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158732)

Комментарий исходника

```
Will call the given functor on each child node from the given start node. InstanceIndex can be found using FindInstanceContainingNode.
```

<a id="sym-1155887"></a>

## UBehaviorTreeComponent::EndFrame

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 292 · prototype

```
void UBehaviorTreeComponent::EndFrame()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158744)

<a id="sym-1155888"></a>

## UBehaviorTreeComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 296 · prototype

```
void UBehaviorTreeComponent::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158733)

<a id="sym-1155889"></a>

## UBehaviorTreeComponent::SetCSVTickStatName

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 301 · function

```
void UBehaviorTreeComponent::SetCSVTickStatName(const char * InCSVTickStatName)
```

Выполняет присваивание CSVTickStatName из InCSVTickStatName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в CSVTickStatName значение InCSVTickStatName
```

<a id="sym-1155890"></a>

## UBehaviorTreeComponent::AddReferencedObjects

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 304 · prototype

```
void UBehaviorTreeComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158734)

<a id="sym-1155891"></a>

## UBehaviorTreeComponent::FBranchActionInfo::FBranchActionInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 328 · function

```
UBehaviorTreeComponent::FBranchActionInfo::FBranchActionInfo(const EBTBranchAction InAction)
```

AST · строки 328–330

```
329 Инициализирует — : Action(InAction)
330 Пустое тело функции.
```

<a id="sym-1155892"></a>

## UBehaviorTreeComponent::FBranchActionInfo::FBranchActionInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 331 · function

```
UBehaviorTreeComponent::FBranchActionInfo::FBranchActionInfo(const UBTNode * InNode,const EBTBranchAction InAction)
```

AST · строки 331–334

```
332 Инициализирует — : Node(InNode) , Action(InAction)
334 Пустое тело функции.
```

<a id="sym-1155893"></a>

## UBehaviorTreeComponent::FBranchActionInfo::FBranchActionInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 335 · function

```
UBehaviorTreeComponent::FBranchActionInfo::FBranchActionInfo(const UBTNode * InNode,EBTNodeResult::Type InContinueWithResult,const EBTBranchAction InAction)
```

AST · строки 335–339

```
336 Инициализирует — : Node(InNode) , ContinueWithResult(InContinueWithResult) , Action(InAction)
339 Пустое тело функции.
```

<a id="sym-1155894"></a>

## UBehaviorTreeComponent::PushInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 404 · prototype

```
bool UBehaviorTreeComponent::PushInstance(UBehaviorTree & TreeAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158714)

Комментарий исходника

```
push behavior tree instance on execution stack
@NOTE: should never be called out-side of BT execution, meaning only BT tasks can push another BT instance!
```

<a id="sym-1155895"></a>

## UBehaviorTreeComponent::UpdateInstanceId

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 407 · prototype

```
uint8 UBehaviorTreeComponent::UpdateInstanceId(UBehaviorTree * TreeAsset,const UBTNode * OriginNode,int32 OriginInstanceIdx)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158715)

Комментарий исходника

```
add unique Id of newly created subtree to KnownInstances list and return its index
```

<a id="sym-1155896"></a>

## UBehaviorTreeComponent::RemoveAllInstances

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 410 · prototype

```
void UBehaviorTreeComponent::RemoveAllInstances()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158720)

Комментарий исходника

```
remove instanced nodes, known subtree instances and safely clears their persistent memory
```

<a id="sym-1155897"></a>

## UBehaviorTreeComponent::CopyInstanceMemoryToPersistent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 413 · prototype

```
void UBehaviorTreeComponent::CopyInstanceMemoryToPersistent()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158721)

Комментарий исходника

```
copy memory block from running instances to persistent memory
```

<a id="sym-1155898"></a>

## UBehaviorTreeComponent::CopyInstanceMemoryFromPersistent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 416 · prototype

```
void UBehaviorTreeComponent::CopyInstanceMemoryFromPersistent()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158722)

Комментарий исходника

```
copy memory block from persistent memory to running instances (rollback)
```

<a id="sym-1155899"></a>

## UBehaviorTreeComponent::OnTreeFinished

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 419 · prototype

```
void UBehaviorTreeComponent::OnTreeFinished()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158664)

Комментарий исходника

```
called when tree runs out of nodes to execute
```

<a id="sym-1155900"></a>

## UBehaviorTreeComponent::ApplySearchData

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 422 · prototype

```
void UBehaviorTreeComponent::ApplySearchData(UBTNode * NewActiveNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158690)

Комментарий исходника

```
apply pending node updates from SearchData
```

<a id="sym-1155901"></a>

## UBehaviorTreeComponent::ApplyDiscardedSearch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 425 · prototype

```
void UBehaviorTreeComponent::ApplyDiscardedSearch()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158691)

Комментарий исходника

```
apply pending node updates required for discarded search
```

<a id="sym-1155902"></a>

## UBehaviorTreeComponent::ApplySearchUpdates

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 429 · prototype

```
void UBehaviorTreeComponent::ApplySearchUpdates(const TArray<FBehaviorTreeSearchUpdate> & UpdateList,int32 NewNodeExecutionIndex,bool bPostUpdate=false)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158685)

Комментарий исходника

```
apply updates from specific list
```

<a id="sym-1155903"></a>

## UBehaviorTreeComponent::ApplyAllSearchUpdates

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 436 · prototype

```
void UBehaviorTreeComponent::ApplyAllSearchUpdates(const TArray<FBehaviorTreeSearchUpdate> & UpdateList,int32 NewNodeExecutionIndex,bool bDoPostUpdate=true,bool bAllowTaskUpdates=true)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158686)

Комментарий исходника

```
Apply updates and post update from specified UpdateList.
@param bDoPostUpdate if true the post updates will also be processed.
@param bAllowTaskUpdates If false Task node updates will not be processed from the UpdateList.
```

<a id="sym-1155904"></a>

## UBehaviorTreeComponent::AbortCurrentTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 439 · prototype

```
void UBehaviorTreeComponent::AbortCurrentTask()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158704)

Комментарий исходника

```
abort currently executed task
```

<a id="sym-1155905"></a>

## UBehaviorTreeComponent::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 442 · prototype

```
void UBehaviorTreeComponent::ExecuteTask(UBTTaskNode * TaskNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158703)

Комментарий исходника

```
execute new task
```

<a id="sym-1155906"></a>

## UBehaviorTreeComponent::DeactivateUpTo

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 445 · prototype

```
bool UBehaviorTreeComponent::DeactivateUpTo(const UBTCompositeNode * Node,uint16 NodeInstanceIdx,EBTNodeResult::Type & NodeResult,int32 & OutLastDeactivatedChildIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158699)

Комментарий исходника

```
deactivate all nodes up to requested one
```

<a id="sym-1155907"></a>

## UBehaviorTreeComponent::TrackPendingLatentAborts

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 448 · prototype

```
bool UBehaviorTreeComponent::TrackPendingLatentAborts()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158711)

Комментарий исходника

```
returns true if execution was waiting on latent aborts and they are all finished;
```

<a id="sym-1155908"></a>

## UBehaviorTreeComponent::TrackNewLatentAborts

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 451 · prototype

```
void UBehaviorTreeComponent::TrackNewLatentAborts()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158712)

Комментарий исходника

```
tracks if there are new tasks using latent abort in progress
```

<a id="sym-1155909"></a>

## UBehaviorTreeComponent::HasActiveLatentAborts

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 454 · prototype

```
bool UBehaviorTreeComponent::HasActiveLatentAborts() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158713)

Комментарий исходника

```
return true if the current or any parallel task has a latent abort in progress
```

<a id="sym-1155910"></a>

## UBehaviorTreeComponent::ProcessPendingExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 457 · prototype

```
void UBehaviorTreeComponent::ProcessPendingExecution()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158697)

Комментарий исходника

```
apply pending execution from last task search
```

<a id="sym-1155911"></a>

## UBehaviorTreeComponent::ProcessPendingInitialize

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 460 · prototype

```
void UBehaviorTreeComponent::ProcessPendingInitialize()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158656)

Комментарий исходника

```
apply pending tree initialization
```

<a id="sym-1155912"></a>

## UBehaviorTreeComponent::RollbackSearchChanges

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 463 · prototype

```
void UBehaviorTreeComponent::RollbackSearchChanges()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158698)

Комментарий исходника

```
restore state of tree to state before search
```

<a id="sym-1155913"></a>

## UBehaviorTreeComponent::StoreDebuggerExecutionStep

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 466 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerExecutionStep(EBTExecutionSnap::Type SnapType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158735)

Комментарий исходника

```
make a snapshot for debugger
```

<a id="sym-1155914"></a>

## UBehaviorTreeComponent::StoreDebuggerInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 469 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerInstance(FBehaviorTreeDebuggerInstance & InstanceInfo,uint16 InstanceIdx,EBTExecutionSnap::Type SnapType) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158736)

Комментарий исходника

```
make a snapshot for debugger from given subtree instance
```

<a id="sym-1155915"></a>

## UBehaviorTreeComponent::StoreDebuggerRemovedInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 470 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerRemovedInstance(uint16 InstanceIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158737)

<a id="sym-1155916"></a>

## UBehaviorTreeComponent::StoreDebuggerSearchStep

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 473 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerSearchStep(const UBTNode * Node,uint16 InstanceIdx,EBTNodeResult::Type NodeResult) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158738)

Комментарий исходника

```
store search step for debugger
```

<a id="sym-1155917"></a>

## UBehaviorTreeComponent::StoreDebuggerSearchStep

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 474 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerSearchStep(const UBTNode * Node,uint16 InstanceIdx,bool bPassed) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158739)

<a id="sym-1155918"></a>

## UBehaviorTreeComponent::StoreDebuggerRestart

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 477 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerRestart(const UBTNode * Node,uint16 InstanceIdx,bool bAllowed)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158740)

Комментарий исходника

```
store restarting node for debugger
```

<a id="sym-1155919"></a>

## UBehaviorTreeComponent::StoreDebuggerBlackboard

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 480 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerBlackboard(TMap<FName,FString> & BlackboardValueDesc) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158743)

Комментарий исходника

```
describe blackboard's key values
```

<a id="sym-1155920"></a>

## UBehaviorTreeComponent::StoreDebuggerRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 483 · prototype

```
void UBehaviorTreeComponent::StoreDebuggerRuntimeValues(TArray<FString> & RuntimeDescriptions,UBTNode * RootNode,uint16 InstanceIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158741)

Комментарий исходника

```
gather nodes runtime descriptions
```

<a id="sym-1155921"></a>

## UBehaviorTreeComponent::UpdateDebuggerAfterExecution

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 486 · prototype

```
void UBehaviorTreeComponent::UpdateDebuggerAfterExecution(const UBTTaskNode * TaskNode,uint16 InstanceIdx) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158742)

Комментарий исходника

```
update runtime description of given task node in latest debugger's snapshot
```

<a id="sym-1155922"></a>

## UBehaviorTreeComponent::IsDebuggerActive

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 489 · prototype

```
bool UBehaviorTreeComponent::IsDebuggerActive()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158745)

Комментарий исходника

```
check if debugger is currently running and can gather data
```

<a id="sym-1155923"></a>

## UBehaviorTreeComponent::CalculateRelativePriority

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 492 · prototype

```
EBTNodeRelativePriority UBehaviorTreeComponent::CalculateRelativePriority(const UBTNode * NodeA,const UBTNode * NodeB) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158678)

Комментарий исходника

```
Return NodeA's relative priority in regards to NodeB
```

<a id="sym-1155924"></a>

## UBehaviorTreeComponent::EvaluateBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 495 · prototype

```
void UBehaviorTreeComponent::EvaluateBranch(EBTNodeResult::Type LastResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158680)

Комментарий исходника

```
Evaluate a branch as current active node is finished
```

<a id="sym-1155925"></a>

## UBehaviorTreeComponent::EvaluateBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 498 · prototype

```
void UBehaviorTreeComponent::EvaluateBranch(const UBTDecorator & RequestedBy)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158675)

Комментарий исходника

```
Evaluate a branch as the decorator conditions have changed
```

<a id="sym-1155926"></a>

## UBehaviorTreeComponent::ActivateBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 501 · prototype

```
void UBehaviorTreeComponent::ActivateBranch(const UBTDecorator & RequestedBy,bool bRequestEvenIfNotExecuting)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158677)

Комментарий исходника

```
Activate a branch as the decorator conditions are now passing
```

<a id="sym-1155927"></a>

## UBehaviorTreeComponent::DeactivateBranch

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 504 · prototype

```
void UBehaviorTreeComponent::DeactivateBranch(const UBTDecorator & RequestedBy)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158670)

Комментарий исходника

```
Deactivate a branch as the decorator conditions are not passing anymore
```

<a id="sym-1155928"></a>

## UBehaviorTreeComponent::SuspendBranchActions

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 507 · prototype

```
void UBehaviorTreeComponent::SuspendBranchActions(EBTBranchAction BranchActions=EBTBranchAction::All)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158672)

Комментарий исходника

```
Suspend any branch actions and queue them to be processed later by ResumeBranchActions()
```

<a id="sym-1155929"></a>

## UBehaviorTreeComponent::ResumeBranchActions

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 510 · prototype

```
void UBehaviorTreeComponent::ResumeBranchActions()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158673)

Комментарий исходника

```
Resume branch actions and execute all the queued up ones
```

<a id="sym-1155930"></a>

## UBehaviorTreeComponent::SuspendBranchDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 513 · function

```
void UBehaviorTreeComponent::SuspendBranchDeactivation()
```

Передаёт управление SuspendBranchActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–513

```
513 Вызывает SuspendBranchActions()
```

<a id="sym-1155931"></a>

## UBehaviorTreeComponent::ResumeBranchDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 516 · function

```
void UBehaviorTreeComponent::ResumeBranchDeactivation()
```

Передаёт управление ResumeBranchActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–516

```
516 Вызывает ResumeBranchActions()
```

<a id="sym-1155932"></a>

## UBehaviorTreeComponent::FBTSuspendBranchActionsScoped::FBTSuspendBranchActionsScoped

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 520 · function

```
UBehaviorTreeComponent::FBTSuspendBranchActionsScoped::FBTSuspendBranchActionsScoped(UBehaviorTreeComponent & InBTComp,EBTBranchAction BranchActions=EBTBranchAction::All)
```

AST · строки 520–524

```
521 Инициализирует — : BTComp(InBTComp)
523 Вызывает BTComp.SuspendBranchActions(BranchActions)
```

<a id="sym-1155933"></a>

## UBehaviorTreeComponent::FBTSuspendBranchActionsScoped::~FBTSuspendBranchActionsScoped

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 525 · function

```
UBehaviorTreeComponent::FBTSuspendBranchActionsScoped::~FBTSuspendBranchActionsScoped()
```

Передаёт управление BTComp.ResumeBranchActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает BTComp.ResumeBranchActions()
```

<a id="sym-1155934"></a>

## UBehaviorTreeComponent::TickNewlyAddedAuxNodesHelper

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 532 · prototype

```
void UBehaviorTreeComponent::TickNewlyAddedAuxNodesHelper()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158689)

<a id="sym-1155935"></a>

## UBehaviorTreeComponent::ApplySearchUpdatesImpl

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 547 · prototype

```
void UBehaviorTreeComponent::ApplySearchUpdatesImpl(const TArray<FBehaviorTreeSearchUpdate> & UpdateList,int32 NewNodeExecutionIndex,bool bPostUpdate,bool bAllowTaskUpdates)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158684)

Комментарий исходника

```
Please don't call this function directly instead call ApplyAllSearchUpdates
```

<a id="sym-1155936"></a>

## UBehaviorTreeComponent::GetCurrentTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 578 · function

```
UBehaviorTree * UBehaviorTreeComponent::GetCurrentTree() const
```

AST · строки 578–581

```
580 Возвращает InstanceStack.Num() ? KnownInstances[InstanceStack[ActiveInstanceIdx].InstanceIdIndex].TreeAsset : NULL
```

<a id="sym-1155937"></a>

## UBehaviorTreeComponent::GetRootTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 583 · function

```
UBehaviorTree * UBehaviorTreeComponent::GetRootTree() const
```

AST · строки 583–586

```
585 Возвращает InstanceStack.Num() ? KnownInstances[InstanceStack[0].InstanceIdIndex].TreeAsset : NULL
```

<a id="sym-1155938"></a>

## UBehaviorTreeComponent::GetActiveNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 588 · function

```
const UBTNode * UBehaviorTreeComponent::GetActiveNode() const
```

AST · строки 588–591

```
590 Возвращает InstanceStack.Num() ? InstanceStack[ActiveInstanceIdx].ActiveNode : NULL
```

<a id="sym-1155939"></a>

## UBehaviorTreeComponent::GetActiveInstanceIdx

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 593 · function

```
uint16 UBehaviorTreeComponent::GetActiveInstanceIdx() const
```

AST · строки 593–596

```
595 Возвращает ActiveInstanceIdx
```

<a id="sym-1155940"></a>

## UBehaviorTreeComponent::IsRestartPending

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 598 · function

```
bool UBehaviorTreeComponent::IsRestartPending() const
```

AST · строки 598–601

```
600 Возвращает ExecutionRequest.ExecuteNode && !ExecutionRequest.bTryNextChild
```

<a id="sym-1155941"></a>

## UBehaviorTreeComponent::IsAbortPending

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeComponent.h, строка 603 · function

```
bool UBehaviorTreeComponent::IsAbortPending() const
```

AST · строки 603–606

```
605 Возвращает bWaitingForLatentAborts || PendingExecution.IsSet()
```

<a id="sym-1155942"></a>

## FBehaviorTreeTemplateInfo::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 18 · prototype

```
FBehaviorTreeTemplateInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1155943"></a>

## UBehaviorTreeManager::LoadTree

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 42 · prototype

```
bool UBehaviorTreeManager::LoadTree(UBehaviorTree & Asset,UBTCompositeNode * & Root,uint16 & InstanceMemorySize)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158761)

Комментарий исходника

```
get behavior tree template for given blueprint
```

<a id="sym-1155944"></a>

## UBehaviorTreeManager::GetAlignedDataSize

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 45 · prototype

```
uint16 UBehaviorTreeManager::GetAlignedDataSize(uint16 Size)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158758)

Комментарий исходника

```
get aligned memory size
```

<a id="sym-1155945"></a>

## UBehaviorTreeManager::InitializeMemoryHelper

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 48 · prototype

```
void UBehaviorTreeManager::InitializeMemoryHelper(const TArray<UBTDecorator * > & Nodes,TArray<uint16> & MemoryOffsets,int32 & MemorySize,bool bForceInstancing=false)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158762)

Комментарий исходника

```
helper function for sorting and aligning node memory
```

<a id="sym-1155946"></a>

## UBehaviorTreeManager::FinishDestroy

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 51 · prototype

```
void UBehaviorTreeManager::FinishDestroy()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158757)

Комментарий исходника

```
cleanup hooks for map loading
```

<a id="sym-1155947"></a>

## UBehaviorTreeManager::DumpUsageStats

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 53 · prototype

```
void UBehaviorTreeManager::DumpUsageStats() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158769)

<a id="sym-1155948"></a>

## UBehaviorTreeManager::AddActiveComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 56 · prototype

```
void UBehaviorTreeManager::AddActiveComponent(UBehaviorTreeComponent & Component)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158770)

Комментарий исходника

```
register new behavior tree component for tracking
```

<a id="sym-1155949"></a>

## UBehaviorTreeManager::RemoveActiveComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 59 · prototype

```
void UBehaviorTreeManager::RemoveActiveComponent(UBehaviorTreeComponent & Component)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158771)

Комментарий исходника

```
unregister behavior tree component from tracking
```

<a id="sym-1155950"></a>

## UBehaviorTreeManager::GetCurrent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 61 · prototype

```
UBehaviorTreeManager * UBehaviorTreeManager::GetCurrent(UWorld * World)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158772)

<a id="sym-1155951"></a>

## UBehaviorTreeManager::GetCurrent

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 62 · prototype

```
UBehaviorTreeManager * UBehaviorTreeManager::GetCurrent(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158773)

<a id="sym-1155952"></a>

## UBehaviorTreeManager::GetActiveComponents

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeManager.h, строка 64 · function

```
TConstArrayView<TObjectPtr<UBehaviorTreeComponent>> UBehaviorTreeManager::GetActiveComponents() const
```

AST · строки 64–67

```
66 Возвращает ActiveComponents
```

<a id="sym-1155953"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 68 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnBlackboardChange,const UBlackboardComponent &,FBlackboard::FKey)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlackboardChange,const UBlackboardComponent &,FBlackboard::FKey). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1155954"></a>

## FBehaviorTreeParallelTask::FBehaviorTreeParallelTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 198 · function

```
FBehaviorTreeParallelTask::FBehaviorTreeParallelTask()
```

AST · строки 198–198

```
198 Инициализирует — : TaskNode(nullptr)
198 Пустое тело функции.
```

<a id="sym-1155955"></a>

## FBehaviorTreeParallelTask::FBehaviorTreeParallelTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 199 · function

```
FBehaviorTreeParallelTask::FBehaviorTreeParallelTask(const UBTTaskNode * InTaskNode,EBTTaskStatus::Type InStatus)
```

AST · строки 199–199

```
199 Инициализирует — : TaskNode(InTaskNode), Status(InStatus)
199 Пустое тело функции.
```

<a id="sym-1155956"></a>

## FBehaviorTreeParallelTask::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 201 · function

```
bool FBehaviorTreeParallelTask::operator ==(const FBehaviorTreeParallelTask & Other) const
```

Результат определяет оператор == для левого операнда TaskNode и правого операнда Other.TaskNode.

AST · строки 201–201

```
201 Возвращает TaskNode == Other.TaskNode
```

<a id="sym-1155957"></a>

## FBehaviorTreeParallelTask::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 202 · function

```
bool FBehaviorTreeParallelTask::operator ==(const UBTTaskNode * OtherTask) const
```

Результат определяет оператор == для левого операнда TaskNode и правого операнда OtherTask.

AST · строки 202–202

```
202 Возвращает TaskNode == OtherTask
```

<a id="sym-1155958"></a>

## FBehaviorTreeDebuggerInstance::FNodeFlowData::FNodeFlowData

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 240 · function

```
FBehaviorTreeDebuggerInstance::FNodeFlowData::FNodeFlowData()
```

AST · строки 240–240

```
240 Инициализирует — : ExecutionIndex(INDEX_NONE), bPassed(0), bTrigger(0), bDiscardedTrigger(0)
240 Пустое тело функции.
```

<a id="sym-1155959"></a>

## FBehaviorTreeDebuggerInstance::FBehaviorTreeDebuggerInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 243 · function

```
FBehaviorTreeDebuggerInstance::FBehaviorTreeDebuggerInstance()
```

AST · строки 243–243

```
243 Инициализирует — : TreeAsset(nullptr), RootNode(nullptr)
243 Пустое тело функции.
```

<a id="sym-1155960"></a>

## FBehaviorTreeDebuggerInstance::IsValid

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 263 · function

```
bool FBehaviorTreeDebuggerInstance::IsValid() const
```

AST · строки 263–263

```
263 Возвращает ActivePath.Num() != 0
```

<a id="sym-1155961"></a>

## FBehaviorTreeExecutionStep::FBehaviorTreeExecutionStep

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 269 · function

```
FBehaviorTreeExecutionStep::FBehaviorTreeExecutionStep()
```

AST · строки 269–269

```
269 Инициализирует — : TimeStamp(0.), ExecutionStepId(InvalidExecutionId)
269 Пустое тело функции.
```

<a id="sym-1155962"></a>

## FBehaviorTreeInstanceId::FBehaviorTreeInstanceId

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 307 · function

```
FBehaviorTreeInstanceId::FBehaviorTreeInstanceId()
```

AST · строки 307–307

```
307 Инициализирует — : TreeAsset(0), RootNode(0), FirstNodeInstance(-1)
307 Пустое тело функции.
```

<a id="sym-1155963"></a>

## FBehaviorTreeInstanceId::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 309 · function

```
bool FBehaviorTreeInstanceId::operator ==(const FBehaviorTreeInstanceId & Other) const
```

AST · строки 309–312

```
311 Возвращает (TreeAsset == Other.TreeAsset) && (Path == Other.Path)
```

<a id="sym-1155964"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 316 · prototype

```
DECLARE_DELEGATE_TwoParams(FBTInstanceDeactivation,UBehaviorTreeComponent &,EBTNodeResult::Type)
```

Явное объявление · строки 316–316

```
Объявляет одноадресный делегат. Аргументы объявления — (FBTInstanceDeactivation,UBehaviorTreeComponent &,EBTNodeResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1155965"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 345 · prototype

```
FBehaviorTreeInstance::FBehaviorTreeInstance()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158780)

<a id="sym-1155966"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 348 · prototype

```
FBehaviorTreeInstance::FBehaviorTreeInstance(const FBehaviorTreeInstance & Other)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158781)

<a id="sym-1155967"></a>

## FBehaviorTreeInstance::operator =

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 351 · prototype

```
FBehaviorTreeInstance & FBehaviorTreeInstance::operator =(const FBehaviorTreeInstance & Other)
```

Явное объявление · строки 351–351

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1155968"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 353 · prototype

```
FBehaviorTreeInstance::FBehaviorTreeInstance(FBehaviorTreeInstance && Other)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158783)

<a id="sym-1155969"></a>

## FBehaviorTreeInstance::operator =

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 354 · prototype

```
FBehaviorTreeInstance & FBehaviorTreeInstance::operator =(FBehaviorTreeInstance && Other)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158784)

<a id="sym-1155970"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 356 · prototype

```
FBehaviorTreeInstance::FBehaviorTreeInstance(int32 MemorySize)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158782)

<a id="sym-1155971"></a>

## FBehaviorTreeInstance::~FBehaviorTreeInstance

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 357 · prototype

```
FBehaviorTreeInstance::~FBehaviorTreeInstance()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158785)

<a id="sym-1155972"></a>

## FBehaviorTreeInstance::IncMemoryStats

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 360 · prototype

```
void FBehaviorTreeInstance::IncMemoryStats() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158777)

<a id="sym-1155973"></a>

## FBehaviorTreeInstance::DecMemoryStats

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 361 · prototype

```
void FBehaviorTreeInstance::DecMemoryStats() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158778)

<a id="sym-1155974"></a>

## FBehaviorTreeInstance::GetAllocatedSize

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 362 · prototype

```
uint32 FBehaviorTreeInstance::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158779)

<a id="sym-1155975"></a>

## FBehaviorTreeInstance::GetAllocatedSize

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 364 · function

```
uint32 FBehaviorTreeInstance::GetAllocatedSize() const
```

AST · строки 364–364

```
364 Возвращает 0
```

<a id="sym-1155976"></a>

## FBehaviorTreeInstance::IncMemoryStats

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 365 · function

```
void FBehaviorTreeInstance::IncMemoryStats() const
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-1155977"></a>

## FBehaviorTreeInstance::DecMemoryStats

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 366 · function

```
void FBehaviorTreeInstance::DecMemoryStats() const
```

AST · строки 366–366

```
366 Пустое тело функции.
```

<a id="sym-1155978"></a>

## FBehaviorTreeInstance::Initialize

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 370 · prototype

```
void FBehaviorTreeInstance::Initialize(UBehaviorTreeComponent & OwnerComp,UBTCompositeNode & Node,int32 & InstancedIndex,EBTMemoryInit::Type InitType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158774)

Комментарий исходника

```
initialize memory and create node instances
```

<a id="sym-1155979"></a>

## FBehaviorTreeInstance::Cleanup

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 373 · prototype

```
void FBehaviorTreeInstance::Cleanup(UBehaviorTreeComponent & OwnerComp,EBTMemoryClear::Type CleanupType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158775)

Комментарий исходника

```
cleanup node instances
```

<a id="sym-1155980"></a>

## FBehaviorTreeInstance::HasActiveNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 376 · prototype

```
bool FBehaviorTreeInstance::HasActiveNode(uint16 TestExecutionIndex) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158799)

Комментарий исходника

```
check if instance has active node with given execution index
```

<a id="sym-1155981"></a>

## FBehaviorTreeInstance::DeactivateNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 379 · prototype

```
void FBehaviorTreeInstance::DeactivateNodes(FBehaviorTreeSearchData & SearchData,uint16 InstanceIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158800)

Комментарий исходника

```
deactivate all active aux nodes and remove their requests from SearchData
```

<a id="sym-1155982"></a>

## FBehaviorTreeInstance::GetActiveAuxNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 382 · function

```
TArrayView<UBTAuxiliaryNode * const> FBehaviorTreeInstance::GetActiveAuxNodes() const
```

AST · строки 382–382

```
382 Возвращает ActiveAuxNodes
```

<a id="sym-1155983"></a>

## FBehaviorTreeInstance::AddToActiveAuxNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 385 · prototype

```
void FBehaviorTreeInstance::AddToActiveAuxNodes(UBTAuxiliaryNode * AuxNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158786)

<a id="sym-1155984"></a>

## FBehaviorTreeInstance::AddToActiveAuxNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 388 · prototype

```
void FBehaviorTreeInstance::AddToActiveAuxNodes(UBehaviorTreeComponent & OwnerComp,UBTAuxiliaryNode * AuxNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158788)

Комментарий исходника

```
add specified node to the active nodes list
```

<a id="sym-1155985"></a>

## FBehaviorTreeInstance::RemoveFromActiveAuxNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 391 · prototype

```
void FBehaviorTreeInstance::RemoveFromActiveAuxNodes(UBTAuxiliaryNode * AuxNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158789)

<a id="sym-1155986"></a>

## FBehaviorTreeInstance::RemoveFromActiveAuxNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 394 · prototype

```
void FBehaviorTreeInstance::RemoveFromActiveAuxNodes(UBehaviorTreeComponent & OwnerComp,UBTAuxiliaryNode * AuxNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158791)

Комментарий исходника

```
remove specified node from the active nodes list
```

<a id="sym-1155987"></a>

## FBehaviorTreeInstance::ResetActiveAuxNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 397 · prototype

```
void FBehaviorTreeInstance::ResetActiveAuxNodes()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158792)

Комментарий исходника

```
remove all auxiliary nodes from active nodes list
```

<a id="sym-1155988"></a>

## FBehaviorTreeInstance::ExecuteOnEachAuxNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 400 · prototype

```
void FBehaviorTreeInstance::ExecuteOnEachAuxNode(TFunctionRef<void (const UBTAuxiliaryNode &)> ExecFunc)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158797)

Комментарий исходника

```
iterate on auxiliary nodes and call ExecFunc on each of them. Nodes can not be added or removed during the iteration
```

<a id="sym-1155989"></a>

## FBehaviorTreeInstance::GetParallelTasks

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 403 · function

```
TArrayView<const FBehaviorTreeParallelTask> FBehaviorTreeInstance::GetParallelTasks() const
```

AST · строки 403–403

```
403 Возвращает ParallelTasks
```

<a id="sym-1155990"></a>

## FBehaviorTreeInstance::AddToParallelTasks

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 406 · prototype

```
void FBehaviorTreeInstance::AddToParallelTasks(FBehaviorTreeParallelTask && ParallelTask)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158793)

Комментарий исходника

```
add new parallel task
```

<a id="sym-1155991"></a>

## FBehaviorTreeInstance::RemoveParallelTaskAt

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 409 · prototype

```
void FBehaviorTreeInstance::RemoveParallelTaskAt(int32 TaskIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158794)

Комментарий исходника

```
remove parallel task at given index
```

<a id="sym-1155992"></a>

## FBehaviorTreeInstance::MarkParallelTaskAsAbortingAt

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 412 · prototype

```
void FBehaviorTreeInstance::MarkParallelTaskAsAbortingAt(int32 TaskIndex)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158795)

Комментарий исходника

```
mark parallel task at given index as pending abort
```

<a id="sym-1155993"></a>

## FBehaviorTreeInstance::IsValidParallelTaskIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 415 · function

```
bool FBehaviorTreeInstance::IsValidParallelTaskIndex(const int32 Index) const
```

Возвращает результат ParallelTasks.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает ParallelTasks.IsValidIndex(Index)
```

<a id="sym-1155994"></a>

## FBehaviorTreeInstance::ExecuteOnEachParallelTask

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 418 · prototype

```
void FBehaviorTreeInstance::ExecuteOnEachParallelTask(TFunctionRef<void (const FBehaviorTreeParallelTask &,const int32)> ExecFunc)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158798)

Комментарий исходника

```
iterate on parallel tasks and call ExecFunc on each of them. Supports removing the iterated task while processed
```

<a id="sym-1155995"></a>

## FBehaviorTreeInstance::SetInstanceMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 421 · prototype

```
void FBehaviorTreeInstance::SetInstanceMemory(const TArray<uint8> & Memory)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158796)

Комментарий исходника

```
set instance memory
```

<a id="sym-1155996"></a>

## FBehaviorTreeInstance::GetInstanceMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 424 · function

```
TArrayView<const uint8> FBehaviorTreeInstance::GetInstanceMemory() const
```

AST · строки 424–424

```
424 Возвращает InstanceMemory
```

<a id="sym-1155997"></a>

## FBehaviorTreeInstance::CleanupNodes

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 429 · prototype

```
void FBehaviorTreeInstance::CleanupNodes(UBehaviorTreeComponent & OwnerComp,UBTCompositeNode & Node,EBTMemoryClear::Type CleanupType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158776)

Комментарий исходника

```
worker for updating all nodes
```

<a id="sym-1155998"></a>

## FBehaviorTreeInstance::AddToActiveAuxNodesImpl

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 432 · prototype

```
void FBehaviorTreeInstance::AddToActiveAuxNodesImpl(UBTAuxiliaryNode * AuxNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158787)

<a id="sym-1155999"></a>

## FBehaviorTreeInstance::RemoveFromActiveAuxNodesImpl

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 433 · prototype

```
void FBehaviorTreeInstance::RemoveFromActiveAuxNodesImpl(UBTAuxiliaryNode * AuxNode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158790)

<a id="sym-1156000"></a>

## FBTNodeIndex::FBTNodeIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 459 · function

```
FBTNodeIndex::FBTNodeIndex()
```

AST · строки 459–459

```
459 Инициализирует — : InstanceIndex(InvalidIndex), ExecutionIndex(InvalidIndex)
459 Пустое тело функции.
```

