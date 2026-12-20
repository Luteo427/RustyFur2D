# Записи 1929001–1930000

[По модулям](README.md) · [Предыдущий том](symbols-1929.md) · [Следующий том](symbols-1931.md)

<a id="sym-1929001"></a>

## llvm::libDriverMain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LibDriver/LibDriver.h, строка 22 · prototype

```
int llvm::libDriverMain(llvm::ArrayRef<const char * > ARgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929002"></a>

## llvm::LineEditor::LineEditor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 33 · prototype

```
llvm::LineEditor::LineEditor(StringRef ProgName,StringRef HistoryPath="",FILE * In=stdin,FILE * Out=stdout,FILE * Err=stderr)
```

Комментарий исходника

```
Create a LineEditor object.

\param ProgName The name of the current program. Used to form a default
prompt.
\param HistoryPath Path to the file in which to store history data, if
possible.
\param In The input stream used by the editor.
\param Out The output stream used by the editor.
\param Err The error stream used by the editor.
```

<a id="sym-1929003"></a>

## llvm::LineEditor::~LineEditor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 35 · prototype

```
llvm::LineEditor::~LineEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929004"></a>

## llvm::LineEditor::readLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 40 · prototype

```
llvm::Optional<std::string> llvm::LineEditor::readLine() const
```

Комментарий исходника

```
Reads a line.

\return The line, or llvm::Optional<std::string>() on EOF.
```

<a id="sym-1929005"></a>

## llvm::LineEditor::saveHistory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 42 · prototype

```
void llvm::LineEditor::saveHistory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929006"></a>

## llvm::LineEditor::loadHistory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 43 · prototype

```
void llvm::LineEditor::loadHistory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929007"></a>

## llvm::LineEditor::getDefaultHistoryPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 45 · prototype

```
std::string llvm::LineEditor::getDefaultHistoryPath(StringRef ProgName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929008"></a>

## llvm::LineEditor::Completion::Completion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 67 · function

```
llvm::LineEditor::Completion::Completion()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1929009"></a>

## llvm::LineEditor::Completion::Completion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 68 · function

```
llvm::LineEditor::Completion::Completion(const std::string & TypedText,const std::string & DisplayText)
```

AST · строки 68–69

```
69 Инициализирует — : TypedText(TypedText), DisplayText(DisplayText)
69 Пустое тело функции.
```

<a id="sym-1929010"></a>

## llvm::LineEditor::setCompleter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 84 · function

```
void llvm::LineEditor::setCompleter(T Comp)
```

AST · строки 84–86

```
85 Вызывает Completer.reset(new CompleterModel<T>(Comp))
```

<a id="sym-1929011"></a>

## llvm::LineEditor::setListCompleter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 92 · function

```
void llvm::LineEditor::setListCompleter(T Comp)
```

AST · строки 92–94

```
93 Вызывает Completer.reset(new ListCompleterModel<T>(Comp))
```

<a id="sym-1929012"></a>

## llvm::LineEditor::getCompletionAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 103 · prototype

```
CompletionAction llvm::LineEditor::getCompletionAction(StringRef Buffer,size_t Pos) const
```

Комментарий исходника

```
Use the current completer to produce a CompletionAction for the given
completion request. If the current completer is a list completer, this
will return an AK_Insert CompletionAction if each completion has a common
prefix, or an AK_ShowCompletions CompletionAction otherwise.

\param Buffer The string to complete
\param Pos The zero-based cursor position in the StringRef
```

<a id="sym-1929013"></a>

## llvm::LineEditor::getPrompt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 105 · function

```
const std::string & llvm::LineEditor::getPrompt() const
```

Границы Ctags · строки 105–105

```
105 Возвращает Prompt
```

<a id="sym-1929014"></a>

## llvm::LineEditor::setPrompt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 106 · function

```
void llvm::LineEditor::setPrompt(const std::string & P)
```

Выполняет присваивание Prompt из P. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в Prompt значение P
```

<a id="sym-1929015"></a>

## llvm::LineEditor::CompleterConcept::~CompleterConcept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 117 · prototype

```
llvm::LineEditor::CompleterConcept::~CompleterConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929016"></a>

## llvm::LineEditor::CompleterConcept::complete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 118 · prototype

```
CompletionAction llvm::LineEditor::CompleterConcept::complete(StringRef Buffer,size_t Pos) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929017"></a>

## llvm::LineEditor::ListCompleterConcept::complete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 123 · prototype

```
CompletionAction llvm::LineEditor::ListCompleterConcept::complete(StringRef Buffer,size_t Pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929018"></a>

## llvm::LineEditor::ListCompleterConcept::getCommonPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 124 · prototype

```
std::string llvm::LineEditor::ListCompleterConcept::getCommonPrefix(const std::vector<Completion> & Comps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929019"></a>

## llvm::LineEditor::ListCompleterConcept::getCompletions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 125 · prototype

```
std::vector<Completion> llvm::LineEditor::ListCompleterConcept::getCompletions(StringRef Buffer,size_t Pos) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929020"></a>

## llvm::LineEditor::CompleterModel::CompleterModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 131 · function

```
llvm::LineEditor::CompleterModel::CompleterModel(T Value)
```

AST · строки 131–131

```
131 Инициализирует — : Value(Value)
131 Пустое тело функции.
```

<a id="sym-1929021"></a>

## llvm::LineEditor::CompleterModel::complete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 132 · function

```
CompletionAction llvm::LineEditor::CompleterModel::complete(StringRef Buffer,size_t Pos) const
```

Возвращает результат Value с аргументами Buffer, Pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает Value(Buffer, Pos)
```

<a id="sym-1929022"></a>

## llvm::LineEditor::ListCompleterModel::ListCompleterModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 140 · function

```
llvm::LineEditor::ListCompleterModel::ListCompleterModel(T Value)
```

AST · строки 140–140

```
140 Инициализирует — : Value(Value)
140 Пустое тело функции.
```

<a id="sym-1929023"></a>

## llvm::LineEditor::ListCompleterModel::getCompletions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LineEditor/LineEditor.h, строка 141 · function

```
std::vector<Completion> llvm::LineEditor::ListCompleterModel::getCompletions(StringRef Buffer,size_t Pos) const
```

Возвращает результат Value с аргументами Buffer, Pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Value(Buffer, Pos)
```

<a id="sym-1929024"></a>

## __anonb4e0a1a80111::ForceVMCoreLinking::ForceVMCoreLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LinkAllIR.h, строка 39 · function

```
__anonb4e0a1a80111::ForceVMCoreLinking::ForceVMCoreLinking()
```

AST · строки 39–49

```
44 Если (std::getenv("bar") != (char*) -1)
45   Завершает вызов без значения
46 Операция — (void)new llvm::Module("", llvm::getGlobalContext())
47 Операция — (void)new llvm::UnreachableInst(llvm::getGlobalContext())
48 Операция — (void) llvm::createVerifierPass()
```

<a id="sym-1929025"></a>

## __anon2c93e9dc0111::ForcePassLinking::ForcePassLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LinkAllPasses.h, строка 45 · function

```
__anon2c93e9dc0111::ForcePassLinking::ForcePassLinking()
```

AST · строки 45–196

```
50 Если (std::getenv("bar") != (char*) -1)
51   Завершает вызов без значения
53 Операция — (void) llvm::createAAEvalPass()
54 Операция — (void) llvm::createAggressiveDCEPass()
55 Операция — (void) llvm::createBitTrackingDCEPass()
56 Операция — (void) llvm::createAliasAnalysisCounterPass()
57 Операция — (void) llvm::createAliasDebugger()
59 Операция — (void) llvm::createAlignmentFromAssumptionsPass()
60 Операция — (void) llvm::createBasicAliasAnalysisPass()
61 Операция — (void) llvm::createLibCallAliasAnalysisPass(nullptr)
62 Операция — (void) llvm::createScalarEvolutionAliasAnalysisPass()
63 Операция — (void) llvm::createTypeBasedAliasAnalysisPass()
64 Операция — (void) llvm::createScopedNoAliasAAPass()
66 Операция — (void) llvm::createBreakCriticalEdgesPass()
67 Операция — (void) llvm::createCallGraphPrinterPass()
68 Операция — (void) llvm::createCallGraphViewerPass()
69 Операция — (void) llvm::createCFGSimplificationPass()
70 Операция — (void) llvm::createCFLAliasAnalysisPass()
71 Операция — (void) llvm::createStructurizeCFGPass()
72 Операция — (void) llvm::createConstantMergePass()
73 Операция — (void) llvm::createConstantPropagationPass()
74 Операция — (void) llvm::createCostModelAnalysisPass()
75 Операция — (void) llvm::createDeadArgEliminationPass()
76 Операция — (void) llvm::createDeadCodeEliminationPass()
77 Операция — (void) llvm::createDeadInstEliminationPass()
78 Операция — (void) llvm::createDeadStoreEliminationPass()
79 Операция — (void) llvm::createDependenceAnalysisPass()
80 Операция — (void) llvm::createDivergenceAnalysisPass()
81 Операция — (void) llvm::createDomOnlyPrinterPass()
82 Операция — (void) llvm::createDomPrinterPass()
83 Операция — (void) llvm::createDomOnlyViewerPass()
84 Операция — (void) llvm::createDomViewerPass()
87 Операция — (void) llvm::createFunctionInliningPass()
88 Операция — (void) llvm::createAlwaysInlinerPass()
89 Операция — (void) llvm::createGlobalDCEPass()
90 Операция — (void) llvm::createGlobalOptimizerPass()
91 Операция — (void) llvm::createGlobalsModRefPass()
92 Операция — (void) llvm::createIPConstantPropagationPass()
93 Операция — (void) llvm::createIPSCCPPass()
94 Операция — (void) llvm::createInductiveRangeCheckEliminationPass()
95 Операция — (void) llvm::createIndVarSimplifyPass()
96 Операция — (void) llvm::createInstructionCombiningPass()
97 Операция — (void) llvm::createInternalizePass()
98 Операция — (void) llvm::createLCSSAPass()
99 Операция — (void) llvm::createLICMPass()
100 Операция — (void) llvm::createLazyValueInfoPass()
101 Операция — (void) llvm::createLoopExtractorPass()
102 Операция — (void) llvm::createLoopInterchangePass()
103 Операция — (void) llvm::createLoopSimplifyPass()
104 Операция — (void) llvm::createLoopStrengthReducePass()
105 Операция — (void) llvm::createLoopRerollPass()
106 Операция — (void) llvm::createLoopUnrollPass()
107 Операция — (void) llvm::createLoopUnswitchPass()
108 Операция — (void) llvm::createLoopIdiomPass()
109 Операция — (void) llvm::createLoopRotatePass()
110 Операция — (void) llvm::createLowerExpectIntrinsicPass()
111 Операция — (void) llvm::createLowerInvokePass()
112 Операция — (void) llvm::createLowerSwitchPass()
113 Операция — (void) llvm::createNaryReassociatePass()
114 Операция — (void) llvm::createNoAAPass()
121 Операция — (void) llvm::createPromoteMemoryToRegisterPass()
122 Операция — (void) llvm::createDemoteRegisterToMemoryPass()
124 Операция — (void) llvm::createPostDomOnlyPrinterPass()
125 Операция — (void) llvm::createPostDomPrinterPass()
126 Операция — (void) llvm::createPostDomOnlyViewerPass()
127 Операция — (void) llvm::createPostDomViewerPass()
128 Операция — (void) llvm::createReassociatePass()
129 Операция — (void) llvm::createRegionInfoPass()
130 Операция — (void) llvm::createRegionOnlyPrinterPass()
131 Операция — (void) llvm::createRegionOnlyViewerPass()
132 Операция — (void) llvm::createRegionPrinterPass()
133 Операция — (void) llvm::createRegionViewerPass()
134 Операция — (void) llvm::createSCCPPass()
136 Операция — (void) llvm::createScalarReplAggregatesPass()
137 Операция — (void) llvm::createSingleLoopExtractorPass()
138 Операция — (void) llvm::createStripSymbolsPass()
139 Операция — (void) llvm::createStripNonDebugSymbolsPass()
140 Операция — (void) llvm::createStripDeadDebugInfoPass()
141 Операция — (void) llvm::createStripDeadPrototypesPass()
142 Операция — (void) llvm::createTailCallEliminationPass()
143 Операция — (void) llvm::createJumpThreadingPass()
144 Операция — (void) llvm::createUnifyFunctionExitNodesPass()
145 Операция — (void) llvm::createInstCountPass()
146 Операция — (void) llvm::createConstantHoistingPass()
148 Операция — (void) llvm::createEarlyCSEPass()
149 Операция — (void) llvm::createMergedLoadStoreMotionPass()
150 Операция — (void) llvm::createGVNPass()
151 Операция — (void) llvm::createMemCpyOptPass()
152 Операция — (void) llvm::createLoopDeletionPass()
153 Операция — (void) llvm::createPostDomTree()
154 Операция — (void) llvm::createInstructionNamerPass()
155 Операция — (void) llvm::createMetaRenamerPass()
156 Операция — (void) llvm::createFunctionAttrsPass()
157 Операция — (void) llvm::createMergeFunctionsPass()
159 Объявляет — std::string buf;
160 Объявляет — llvm::raw_string_ostream os(buf);
161 Операция — (void) llvm::createPrintModulePass(os)
162 Операция — (void) llvm::createPrintFunctionPass(os)
163 Операция — (void) llvm::createPrintBasicBlockPass(os)
165 Операция — (void) llvm::createModuleDebugInfoPrinterPass()
166 Операция — (void) llvm::createPartialInliningPass()
167 Операция — (void) llvm::createLintPass()
168 Операция — (void) llvm::createSinkingPass()
169 Операция — (void) llvm::createLowerAtomicPass()
170 Операция — (void) llvm::createCorrelatedValuePropagationPass()
171 Операция — (void) llvm::createMemDepPrinter()
172 Операция — (void) llvm::createInstructionSimplifierPass()
176 Операция — (void) llvm::createPartiallyInlineLibCallsPass()
177 Операция — (void) llvm::createScalarizerPass()
178 Операция — (void) llvm::createSeparateConstOffsetFromGEPPass()
179 Операция — (void) llvm::createSpeculativeExecutionPass()
180 Операция — (void) llvm::createRewriteSymbolsPass()
181 Операция — (void) llvm::createStraightLineStrengthReducePass()
182 Операция — (void) llvm::createMemDerefPrinter()
183 Операция — (void) llvm::createFloat2IntPass()
184 Операция — (void) llvm::createEliminateAvailableExternallyPass()
186 Операция — (void)new llvm::IntervalPartition()
187 Операция — (void)new llvm::ScalarEvolution()
189 Вызывает llvm::Function::Create(nullptr, llvm::GlobalValue::ExternalLinkage)->viewCFGOnly()
190 Объявляет — llvm::AliasAnalysis AA;
191 Объявляет — llvm::AliasSetTracker X(AA);
193 Вызывает X.add(nullptr, 0, llvm::AAMDNodes())
194 Операция — (void) llvm::AreStatisticsEnabled()
195 Операция — (void) llvm::sys::RunningOnValgrind()
```

<a id="sym-1929026"></a>

## llvm::Linker::StructTypeKeyInfo::KeyTy::KeyTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 33 · prototype

```
llvm::Linker::StructTypeKeyInfo::KeyTy::KeyTy(ArrayRef<Type * > E,bool P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929027"></a>

## llvm::Linker::StructTypeKeyInfo::KeyTy::KeyTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 34 · prototype

```
llvm::Linker::StructTypeKeyInfo::KeyTy::KeyTy(const StructType * ST)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929028"></a>

## llvm::Linker::StructTypeKeyInfo::KeyTy::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 35 · prototype

```
bool llvm::Linker::StructTypeKeyInfo::KeyTy::operator ==(const KeyTy & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929029"></a>

## llvm::Linker::StructTypeKeyInfo::KeyTy::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 36 · prototype

```
bool llvm::Linker::StructTypeKeyInfo::KeyTy::operator !=(const KeyTy & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929030"></a>

## llvm::Linker::StructTypeKeyInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 38 · prototype

```
StructType * llvm::Linker::StructTypeKeyInfo::getEmptyKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929031"></a>

## llvm::Linker::StructTypeKeyInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 39 · prototype

```
StructType * llvm::Linker::StructTypeKeyInfo::getTombstoneKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929032"></a>

## llvm::Linker::StructTypeKeyInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 40 · prototype

```
unsigned llvm::Linker::StructTypeKeyInfo::getHashValue(const KeyTy & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929033"></a>

## llvm::Linker::StructTypeKeyInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 41 · prototype

```
unsigned llvm::Linker::StructTypeKeyInfo::getHashValue(const StructType * ST)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929034"></a>

## llvm::Linker::StructTypeKeyInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 42 · prototype

```
bool llvm::Linker::StructTypeKeyInfo::isEqual(const KeyTy & LHS,const StructType * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929035"></a>

## llvm::Linker::StructTypeKeyInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 43 · prototype

```
bool llvm::Linker::StructTypeKeyInfo::isEqual(const StructType * LHS,const StructType * RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929036"></a>

## llvm::Linker::IdentifiedStructTypeSet::addNonOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 56 · prototype

```
void llvm::Linker::IdentifiedStructTypeSet::addNonOpaque(StructType * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929037"></a>

## llvm::Linker::IdentifiedStructTypeSet::switchToNonOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 57 · prototype

```
void llvm::Linker::IdentifiedStructTypeSet::switchToNonOpaque(StructType * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929038"></a>

## llvm::Linker::IdentifiedStructTypeSet::addOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 58 · prototype

```
void llvm::Linker::IdentifiedStructTypeSet::addOpaque(StructType * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929039"></a>

## llvm::Linker::IdentifiedStructTypeSet::findNonOpaque

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 59 · prototype

```
StructType * llvm::Linker::IdentifiedStructTypeSet::findNonOpaque(ArrayRef<Type * > ETypes,bool IsPacked)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929040"></a>

## llvm::Linker::IdentifiedStructTypeSet::hasType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 60 · prototype

```
bool llvm::Linker::IdentifiedStructTypeSet::hasType(StructType * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929041"></a>

## llvm::Linker::Linker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 63 · prototype

```
llvm::Linker::Linker(Module * M,DiagnosticHandlerFunction DiagnosticHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929042"></a>

## llvm::Linker::Linker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 64 · prototype

```
llvm::Linker::Linker(Module * M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929043"></a>

## llvm::Linker::~Linker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 65 · prototype

```
llvm::Linker::~Linker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929044"></a>

## llvm::Linker::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 67 · function

```
Module * llvm::Linker::getModule() const
```

AST · строки 67–67

```
67 Возвращает Composite
```

<a id="sym-1929045"></a>

## llvm::Linker::deleteModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 68 · prototype

```
void llvm::Linker::deleteModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929046"></a>

## llvm::Linker::linkInModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 74 · prototype

```
bool llvm::Linker::linkInModule(Module * Src,bool OverrideSymbols=false)
```

Комментарий исходника

```
\brief Link \p Src into the composite. The source is destroyed.
Passing OverrideSymbols as true will have symbols from Src
shadow those in the Dest.
Returns true on error.
```

<a id="sym-1929047"></a>

## llvm::Linker::setModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 77 · prototype

```
void llvm::Linker::setModule(Module * Dst)
```

Комментарий исходника

```
\brief Set the composite to the passed-in module.
```

<a id="sym-1929048"></a>

## llvm::Linker::LinkModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 79 · prototype

```
bool llvm::Linker::LinkModules(Module * Dest,Module * Src,DiagnosticHandlerFunction DiagnosticHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929049"></a>

## llvm::Linker::LinkModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 82 · prototype

```
bool llvm::Linker::LinkModules(Module * Dest,Module * Src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929050"></a>

## llvm::Linker::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Linker/Linker.h, строка 85 · prototype

```
void llvm::Linker::init(Module * M,DiagnosticHandlerFunction DiagnosticHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929051"></a>

## llvm::ConstantPoolEntry::ConstantPoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 29 · function

```
llvm::ConstantPoolEntry::ConstantPoolEntry(MCSymbol * L,const MCExpr * Val,unsigned Sz)
```

AST · строки 29–30

```
30 Инициализирует — : Label(L), Value(Val), Size(Sz)
30 Пустое тело функции.
```

<a id="sym-1929052"></a>

## llvm::ConstantPool::ConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 44 · function

```
llvm::ConstantPool::ConstantPool()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1929053"></a>

## llvm::ConstantPool::addEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 51 · prototype

```
const MCExpr * llvm::ConstantPool::addEntry(const MCExpr * Value,MCContext & Context,unsigned Size)
```

Комментарий исходника

```
Add a new entry to the constant pool in the next slot.
\param Value is the new entry to put in the constant pool.
\param Size is the size in bytes of the entry

\returns a MCExpr that references the newly inserted value
```

<a id="sym-1929054"></a>

## llvm::ConstantPool::emitEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 55 · prototype

```
void llvm::ConstantPool::emitEntries(MCStreamer & Streamer)
```

Комментарий исходника

```
Emit the contents of the constant pool using the provided streamer.
```

<a id="sym-1929055"></a>

## llvm::ConstantPool::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 58 · prototype

```
bool llvm::ConstantPool::empty()
```

Комментарий исходника

```
Return true if the constant pool is empty
```

<a id="sym-1929056"></a>

## llvm::AssemblerConstantPools::emitAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 80 · prototype

```
void llvm::AssemblerConstantPools::emitAll(MCStreamer & Streamer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929057"></a>

## llvm::AssemblerConstantPools::emitForCurrentSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 81 · prototype

```
void llvm::AssemblerConstantPools::emitForCurrentSection(MCStreamer & Streamer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929058"></a>

## llvm::AssemblerConstantPools::addEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 82 · prototype

```
const MCExpr * llvm::AssemblerConstantPools::addEntry(MCStreamer & Streamer,const MCExpr * Expr,unsigned Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929059"></a>

## llvm::AssemblerConstantPools::getConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 86 · prototype

```
ConstantPool * llvm::AssemblerConstantPools::getConstantPool(MCSection * Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929060"></a>

## llvm::AssemblerConstantPools::getOrCreateConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/ConstantPools.h, строка 87 · prototype

```
ConstantPool & llvm::AssemblerConstantPools::getOrCreateConstantPool(MCSection * Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929061"></a>

## llvm::MCAsmBackend::MCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 35 · prototype

```
llvm::MCAsmBackend::MCAsmBackend(const MCAsmBackend &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929062"></a>

## llvm::MCAsmBackend::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 36 · prototype

```
void llvm::MCAsmBackend::operator =(const MCAsmBackend &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929063"></a>

## llvm::MCAsmBackend::MCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 39 · prototype

```
llvm::MCAsmBackend::MCAsmBackend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929064"></a>

## llvm::MCAsmBackend::~MCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 44 · prototype

```
llvm::MCAsmBackend::~MCAsmBackend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929065"></a>

## llvm::MCAsmBackend::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 47 · function

```
void llvm::MCAsmBackend::reset()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1929066"></a>

## llvm::MCAsmBackend::createObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 51 · prototype

```
MCObjectWriter * llvm::MCAsmBackend::createObjectWriter(raw_pwrite_stream & OS) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929067"></a>

## llvm::MCAsmBackend::createELFObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 55 · function

```
MCELFObjectTargetWriter * llvm::MCAsmBackend::createELFObjectTargetWriter() const
```

Передаёт управление llvm_unreachable с аргументами "createELFObjectTargetWriter is not supported by asm " "backend". Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
56 Вызывает llvm_unreachable("createELFObjectTargetWriter is not supported by asm " "backend")
```

<a id="sym-1929068"></a>

## llvm::MCAsmBackend::hasDataInCodeSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 62 · function

```
bool llvm::MCAsmBackend::hasDataInCodeSupport() const
```

AST · строки 62–62

```
62 Возвращает HasDataInCodeSupport
```

<a id="sym-1929069"></a>

## llvm::MCAsmBackend::getNumFixupKinds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 68 · prototype

```
unsigned llvm::MCAsmBackend::getNumFixupKinds() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929070"></a>

## llvm::MCAsmBackend::getFixupKindInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 71 · prototype

```
const MCFixupKindInfo & llvm::MCAsmBackend::getFixupKindInfo(MCFixupKind Kind) const
```

Комментарий исходника

```
Get information on a fixup kind.
```

<a id="sym-1929071"></a>

## llvm::MCAsmBackend::processFixupValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 76 · function

```
void llvm::MCAsmBackend::processFixupValue(const MCAssembler & Asm,const MCAsmLayout & Layout,const MCFixup & Fixup,const MCFragment * DF,const MCValue & Target,uint64_t & Value,bool & IsResolved)
```

AST · строки 76–80

```
80 Пустое тело функции.
```

<a id="sym-1929072"></a>

## llvm::MCAsmBackend::applyFixup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 85 · prototype

```
void llvm::MCAsmBackend::applyFixup(const MCFixup & Fixup,char * Data,unsigned DataSize,uint64_t Value,bool IsPCRel) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929073"></a>

## llvm::MCAsmBackend::mayNeedRelaxation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 96 · prototype

```
bool llvm::MCAsmBackend::mayNeedRelaxation(const MCInst & Inst) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929074"></a>

## llvm::MCAsmBackend::fixupNeedsRelaxationAdvanced

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 100 · prototype

```
bool llvm::MCAsmBackend::fixupNeedsRelaxationAdvanced(const MCFixup & Fixup,bool Resolved,uint64_t Value,const MCRelaxableFragment * DF,const MCAsmLayout & Layout) const
```

Комментарий исходника

```
Target specific predicate for whether a given fixup requires the
associated instruction to be relaxed.
```

<a id="sym-1929075"></a>

## llvm::MCAsmBackend::fixupNeedsRelaxation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 106 · prototype

```
bool llvm::MCAsmBackend::fixupNeedsRelaxation(const MCFixup & Fixup,uint64_t Value,const MCRelaxableFragment * DF,const MCAsmLayout & Layout) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929076"></a>

## llvm::MCAsmBackend::relaxInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 115 · prototype

```
void llvm::MCAsmBackend::relaxInstruction(const MCInst & Inst,MCInst & Res) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929077"></a>

## llvm::MCAsmBackend::getMinimumNopSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 123 · function

```
unsigned llvm::MCAsmBackend::getMinimumNopSize() const
```

AST · строки 123–123

```
123 Возвращает 1
```

<a id="sym-1929078"></a>

## llvm::MCAsmBackend::writeNopData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 129 · prototype

```
bool llvm::MCAsmBackend::writeNopData(uint64_t Count,MCObjectWriter * OW) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929079"></a>

## llvm::MCAsmBackend::handleAssemblerFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 132 · function

```
void llvm::MCAsmBackend::handleAssemblerFlag(MCAssemblerFlag Flag)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1929080"></a>

## llvm::MCAsmBackend::generateCompactUnwindEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmBackend.h, строка 136 · function

```
uint32_t llvm::MCAsmBackend::generateCompactUnwindEncoding(ArrayRef<MCCFIInstruction>) const
```

AST · строки 136–138

```
137 Возвращает 0
```

<a id="sym-1929081"></a>

## llvm::MCAsmInfo::MCAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 363 · prototype

```
llvm::MCAsmInfo::MCAsmInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929082"></a>

## llvm::MCAsmInfo::~MCAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 364 · prototype

```
llvm::MCAsmInfo::~MCAsmInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929083"></a>

## llvm::MCAsmInfo::getPointerSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 367 · function

```
unsigned llvm::MCAsmInfo::getPointerSize() const
```

AST · строки 367–367

```
367 Возвращает PointerSize
```

<a id="sym-1929084"></a>

## llvm::MCAsmInfo::getCalleeSaveStackSlotSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 371 · function

```
unsigned llvm::MCAsmInfo::getCalleeSaveStackSlotSize() const
```

AST · строки 371–373

```
372 Возвращает CalleeSaveStackSlotSize
```

<a id="sym-1929085"></a>

## llvm::MCAsmInfo::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 376 · function

```
bool llvm::MCAsmInfo::isLittleEndian() const
```

AST · строки 376–376

```
376 Возвращает IsLittleEndian
```

<a id="sym-1929086"></a>

## llvm::MCAsmInfo::isStackGrowthDirectionUp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 379 · function

```
bool llvm::MCAsmInfo::isStackGrowthDirectionUp() const
```

AST · строки 379–379

```
379 Возвращает StackGrowsUp
```

<a id="sym-1929087"></a>

## llvm::MCAsmInfo::hasSubsectionsViaSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 381 · function

```
bool llvm::MCAsmInfo::hasSubsectionsViaSymbols() const
```

AST · строки 381–381

```
381 Возвращает HasSubsectionsViaSymbols
```

<a id="sym-1929088"></a>

## llvm::MCAsmInfo::getData8bitsDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 385 · function

```
const char * llvm::MCAsmInfo::getData8bitsDirective() const
```

AST · строки 385–385

```
385 Возвращает Data8bitsDirective
```

<a id="sym-1929089"></a>

## llvm::MCAsmInfo::getData16bitsDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 386 · function

```
const char * llvm::MCAsmInfo::getData16bitsDirective() const
```

AST · строки 386–386

```
386 Возвращает Data16bitsDirective
```

<a id="sym-1929090"></a>

## llvm::MCAsmInfo::getData32bitsDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 387 · function

```
const char * llvm::MCAsmInfo::getData32bitsDirective() const
```

AST · строки 387–387

```
387 Возвращает Data32bitsDirective
```

<a id="sym-1929091"></a>

## llvm::MCAsmInfo::getData64bitsDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 388 · function

```
const char * llvm::MCAsmInfo::getData64bitsDirective() const
```

AST · строки 388–388

```
388 Возвращает Data64bitsDirective
```

<a id="sym-1929092"></a>

## llvm::MCAsmInfo::getGPRel64Directive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 389 · function

```
const char * llvm::MCAsmInfo::getGPRel64Directive() const
```

AST · строки 389–389

```
389 Возвращает GPRel64Directive
```

<a id="sym-1929093"></a>

## llvm::MCAsmInfo::getGPRel32Directive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 390 · function

```
const char * llvm::MCAsmInfo::getGPRel32Directive() const
```

AST · строки 390–390

```
390 Возвращает GPRel32Directive
```

<a id="sym-1929094"></a>

## llvm::MCAsmInfo::getNonexecutableStackSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 395 · function

```
MCSection * llvm::MCAsmInfo::getNonexecutableStackSection(MCContext & Ctx) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 395–397

```
396 Возвращает nullptr
```

<a id="sym-1929095"></a>

## llvm::MCAsmInfo::isSectionAtomizableBySymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 403 · prototype

```
bool llvm::MCAsmInfo::isSectionAtomizableBySymbols(const MCSection & Section) const
```

Комментарий исходника

```
\brief True if the section is atomized using the symbols in it.
This is false if the section is not atomized at all (most ELF sections) or
if it is atomized based on its contents (MachO' __TEXT,__cstring for
example).
```

<a id="sym-1929096"></a>

## llvm::MCAsmInfo::getExprForPersonalitySymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 405 · prototype

```
const MCExpr * llvm::MCAsmInfo::getExprForPersonalitySymbol(const MCSymbol * Sym,unsigned Encoding,MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929097"></a>

## llvm::MCAsmInfo::getExprForFDESymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 409 · prototype

```
const MCExpr * llvm::MCAsmInfo::getExprForFDESymbol(const MCSymbol * Sym,unsigned Encoding,MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929098"></a>

## llvm::MCAsmInfo::isValidUnquotedName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 415 · prototype

```
bool llvm::MCAsmInfo::isValidUnquotedName(StringRef Name) const
```

Комментарий исходника

```
Return true if the identifier \p Name does not need quotes to be
syntactically correct.
```

<a id="sym-1929099"></a>

## llvm::MCAsmInfo::usesSunStyleELFSectionSwitchSyntax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 417 · function

```
bool llvm::MCAsmInfo::usesSunStyleELFSectionSwitchSyntax() const
```

AST · строки 417–419

```
418 Возвращает SunStyleELFSectionSwitchSyntax
```

<a id="sym-1929100"></a>

## llvm::MCAsmInfo::usesELFSectionDirectiveForBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 421 · function

```
bool llvm::MCAsmInfo::usesELFSectionDirectiveForBSS() const
```

AST · строки 421–423

```
422 Возвращает UsesELFSectionDirectiveForBSS
```

<a id="sym-1929101"></a>

## llvm::MCAsmInfo::needsDwarfSectionOffsetDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 425 · function

```
bool llvm::MCAsmInfo::needsDwarfSectionOffsetDirective() const
```

AST · строки 425–427

```
426 Возвращает NeedsDwarfSectionOffsetDirective
```

<a id="sym-1929102"></a>

## llvm::MCAsmInfo::hasMachoZeroFillDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 431 · function

```
bool llvm::MCAsmInfo::hasMachoZeroFillDirective() const
```

AST · строки 431–431

```
431 Возвращает HasMachoZeroFillDirective
```

<a id="sym-1929103"></a>

## llvm::MCAsmInfo::hasMachoTBSSDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 432 · function

```
bool llvm::MCAsmInfo::hasMachoTBSSDirective() const
```

AST · строки 432–432

```
432 Возвращает HasMachoTBSSDirective
```

<a id="sym-1929104"></a>

## llvm::MCAsmInfo::hasStaticCtorDtorReferenceInStaticMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 433 · function

```
bool llvm::MCAsmInfo::hasStaticCtorDtorReferenceInStaticMode() const
```

AST · строки 433–435

```
434 Возвращает HasStaticCtorDtorReferenceInStaticMode
```

<a id="sym-1929105"></a>

## llvm::MCAsmInfo::getMaxInstLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 436 · function

```
unsigned llvm::MCAsmInfo::getMaxInstLength() const
```

AST · строки 436–436

```
436 Возвращает MaxInstLength
```

<a id="sym-1929106"></a>

## llvm::MCAsmInfo::getMinInstAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 437 · function

```
unsigned llvm::MCAsmInfo::getMinInstAlignment() const
```

AST · строки 437–437

```
437 Возвращает MinInstAlignment
```

<a id="sym-1929107"></a>

## llvm::MCAsmInfo::getDollarIsPC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 438 · function

```
bool llvm::MCAsmInfo::getDollarIsPC() const
```

AST · строки 438–438

```
438 Возвращает DollarIsPC
```

<a id="sym-1929108"></a>

## llvm::MCAsmInfo::getSeparatorString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 439 · function

```
const char * llvm::MCAsmInfo::getSeparatorString() const
```

AST · строки 439–439

```
439 Возвращает SeparatorString
```

<a id="sym-1929109"></a>

## llvm::MCAsmInfo::getCommentColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 443 · function

```
unsigned llvm::MCAsmInfo::getCommentColumn() const
```

AST · строки 443–443

```
443 Возвращает 40
```

<a id="sym-1929110"></a>

## llvm::MCAsmInfo::getCommentString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 445 · function

```
const char * llvm::MCAsmInfo::getCommentString() const
```

AST · строки 445–445

```
445 Возвращает CommentString
```

<a id="sym-1929111"></a>

## llvm::MCAsmInfo::getLabelSuffix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 446 · function

```
const char * llvm::MCAsmInfo::getLabelSuffix() const
```

AST · строки 446–446

```
446 Возвращает LabelSuffix
```

<a id="sym-1929112"></a>

## llvm::MCAsmInfo::useAssignmentForEHBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 448 · function

```
bool llvm::MCAsmInfo::useAssignmentForEHBegin() const
```

AST · строки 448–448

```
448 Возвращает UseAssignmentForEHBegin
```

<a id="sym-1929113"></a>

## llvm::MCAsmInfo::needsLocalForSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 449 · function

```
bool llvm::MCAsmInfo::needsLocalForSize() const
```

AST · строки 449–449

```
449 Возвращает NeedsLocalForSize
```

<a id="sym-1929114"></a>

## llvm::MCAsmInfo::getPrivateGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 450 · function

```
const char * llvm::MCAsmInfo::getPrivateGlobalPrefix() const
```

AST · строки 450–450

```
450 Возвращает PrivateGlobalPrefix
```

<a id="sym-1929115"></a>

## llvm::MCAsmInfo::getPrivateLabelPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 451 · function

```
const char * llvm::MCAsmInfo::getPrivateLabelPrefix() const
```

AST · строки 451–451

```
451 Возвращает PrivateLabelPrefix
```

<a id="sym-1929116"></a>

## llvm::MCAsmInfo::hasLinkerPrivateGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 452 · function

```
bool llvm::MCAsmInfo::hasLinkerPrivateGlobalPrefix() const
```

AST · строки 452–454

```
453 Возвращает LinkerPrivateGlobalPrefix[0] != '\0'
```

<a id="sym-1929117"></a>

## llvm::MCAsmInfo::getLinkerPrivateGlobalPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 455 · function

```
const char * llvm::MCAsmInfo::getLinkerPrivateGlobalPrefix() const
```

AST · строки 455–459

```
456 Если (hasLinkerPrivateGlobalPrefix())
457   Возвращает LinkerPrivateGlobalPrefix
458 Возвращает getPrivateGlobalPrefix()
```

<a id="sym-1929118"></a>

## llvm::MCAsmInfo::getInlineAsmStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 460 · function

```
const char * llvm::MCAsmInfo::getInlineAsmStart() const
```

AST · строки 460–460

```
460 Возвращает InlineAsmStart
```

<a id="sym-1929119"></a>

## llvm::MCAsmInfo::getInlineAsmEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 461 · function

```
const char * llvm::MCAsmInfo::getInlineAsmEnd() const
```

AST · строки 461–461

```
461 Возвращает InlineAsmEnd
```

<a id="sym-1929120"></a>

## llvm::MCAsmInfo::getCode16Directive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 462 · function

```
const char * llvm::MCAsmInfo::getCode16Directive() const
```

AST · строки 462–462

```
462 Возвращает Code16Directive
```

<a id="sym-1929121"></a>

## llvm::MCAsmInfo::getCode32Directive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 463 · function

```
const char * llvm::MCAsmInfo::getCode32Directive() const
```

AST · строки 463–463

```
463 Возвращает Code32Directive
```

<a id="sym-1929122"></a>

## llvm::MCAsmInfo::getCode64Directive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 464 · function

```
const char * llvm::MCAsmInfo::getCode64Directive() const
```

AST · строки 464–464

```
464 Возвращает Code64Directive
```

<a id="sym-1929123"></a>

## llvm::MCAsmInfo::getAssemblerDialect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 465 · function

```
unsigned llvm::MCAsmInfo::getAssemblerDialect() const
```

AST · строки 465–465

```
465 Возвращает AssemblerDialect
```

<a id="sym-1929124"></a>

## llvm::MCAsmInfo::doesAllowAtInName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 466 · function

```
bool llvm::MCAsmInfo::doesAllowAtInName() const
```

AST · строки 466–466

```
466 Возвращает AllowAtInName
```

<a id="sym-1929125"></a>

## llvm::MCAsmInfo::supportsNameQuoting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 467 · function

```
bool llvm::MCAsmInfo::supportsNameQuoting() const
```

AST · строки 467–467

```
467 Возвращает SupportsQuotedNames
```

<a id="sym-1929126"></a>

## llvm::MCAsmInfo::doesSupportDataRegionDirectives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 468 · function

```
bool llvm::MCAsmInfo::doesSupportDataRegionDirectives() const
```

AST · строки 468–470

```
469 Возвращает UseDataRegionDirectives
```

<a id="sym-1929127"></a>

## llvm::MCAsmInfo::getZeroDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 471 · function

```
const char * llvm::MCAsmInfo::getZeroDirective() const
```

AST · строки 471–471

```
471 Возвращает ZeroDirective
```

<a id="sym-1929128"></a>

## llvm::MCAsmInfo::getAsciiDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 472 · function

```
const char * llvm::MCAsmInfo::getAsciiDirective() const
```

AST · строки 472–472

```
472 Возвращает AsciiDirective
```

<a id="sym-1929129"></a>

## llvm::MCAsmInfo::getAscizDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 473 · function

```
const char * llvm::MCAsmInfo::getAscizDirective() const
```

AST · строки 473–473

```
473 Возвращает AscizDirective
```

<a id="sym-1929130"></a>

## llvm::MCAsmInfo::getAlignmentIsInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 474 · function

```
bool llvm::MCAsmInfo::getAlignmentIsInBytes() const
```

AST · строки 474–474

```
474 Возвращает AlignmentIsInBytes
```

<a id="sym-1929131"></a>

## llvm::MCAsmInfo::getTextAlignFillValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 475 · function

```
unsigned llvm::MCAsmInfo::getTextAlignFillValue() const
```

AST · строки 475–475

```
475 Возвращает TextAlignFillValue
```

<a id="sym-1929132"></a>

## llvm::MCAsmInfo::getGlobalDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 476 · function

```
const char * llvm::MCAsmInfo::getGlobalDirective() const
```

AST · строки 476–476

```
476 Возвращает GlobalDirective
```

<a id="sym-1929133"></a>

## llvm::MCAsmInfo::doesSetDirectiveSuppressesReloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 477 · function

```
bool llvm::MCAsmInfo::doesSetDirectiveSuppressesReloc() const
```

AST · строки 477–479

```
478 Возвращает SetDirectiveSuppressesReloc
```

<a id="sym-1929134"></a>

## llvm::MCAsmInfo::hasAggressiveSymbolFolding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 480 · function

```
bool llvm::MCAsmInfo::hasAggressiveSymbolFolding() const
```

AST · строки 480–480

```
480 Возвращает HasAggressiveSymbolFolding
```

<a id="sym-1929135"></a>

## llvm::MCAsmInfo::getCOMMDirectiveAlignmentIsInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 481 · function

```
bool llvm::MCAsmInfo::getCOMMDirectiveAlignmentIsInBytes() const
```

AST · строки 481–483

```
482 Возвращает COMMDirectiveAlignmentIsInBytes
```

<a id="sym-1929136"></a>

## llvm::MCAsmInfo::getLCOMMDirectiveAlignmentType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 484 · function

```
LCOMM::LCOMMType llvm::MCAsmInfo::getLCOMMDirectiveAlignmentType() const
```

AST · строки 484–486

```
485 Возвращает LCOMMDirectiveAlignmentType
```

<a id="sym-1929137"></a>

## llvm::MCAsmInfo::hasFunctionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 487 · function

```
bool llvm::MCAsmInfo::hasFunctionAlignment() const
```

AST · строки 487–487

```
487 Возвращает HasFunctionAlignment
```

<a id="sym-1929138"></a>

## llvm::MCAsmInfo::hasDotTypeDotSizeDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 488 · function

```
bool llvm::MCAsmInfo::hasDotTypeDotSizeDirective() const
```

AST · строки 488–488

```
488 Возвращает HasDotTypeDotSizeDirective
```

<a id="sym-1929139"></a>

## llvm::MCAsmInfo::hasSingleParameterDotFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 489 · function

```
bool llvm::MCAsmInfo::hasSingleParameterDotFile() const
```

AST · строки 489–489

```
489 Возвращает HasSingleParameterDotFile
```

<a id="sym-1929140"></a>

## llvm::MCAsmInfo::hasIdentDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 490 · function

```
bool llvm::MCAsmInfo::hasIdentDirective() const
```

AST · строки 490–490

```
490 Возвращает HasIdentDirective
```

<a id="sym-1929141"></a>

## llvm::MCAsmInfo::hasNoDeadStrip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 491 · function

```
bool llvm::MCAsmInfo::hasNoDeadStrip() const
```

AST · строки 491–491

```
491 Возвращает HasNoDeadStrip
```

<a id="sym-1929142"></a>

## llvm::MCAsmInfo::getWeakDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 492 · function

```
const char * llvm::MCAsmInfo::getWeakDirective() const
```

AST · строки 492–492

```
492 Возвращает WeakDirective
```

<a id="sym-1929143"></a>

## llvm::MCAsmInfo::getWeakRefDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 493 · function

```
const char * llvm::MCAsmInfo::getWeakRefDirective() const
```

AST · строки 493–493

```
493 Возвращает WeakRefDirective
```

<a id="sym-1929144"></a>

## llvm::MCAsmInfo::hasWeakDefDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 494 · function

```
bool llvm::MCAsmInfo::hasWeakDefDirective() const
```

AST · строки 494–494

```
494 Возвращает HasWeakDefDirective
```

<a id="sym-1929145"></a>

## llvm::MCAsmInfo::hasWeakDefCanBeHiddenDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 495 · function

```
bool llvm::MCAsmInfo::hasWeakDefCanBeHiddenDirective() const
```

AST · строки 495–497

```
496 Возвращает HasWeakDefCanBeHiddenDirective
```

<a id="sym-1929146"></a>

## llvm::MCAsmInfo::hasLinkOnceDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 498 · function

```
bool llvm::MCAsmInfo::hasLinkOnceDirective() const
```

AST · строки 498–498

```
498 Возвращает HasLinkOnceDirective
```

<a id="sym-1929147"></a>

## llvm::MCAsmInfo::getHiddenVisibilityAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 500 · function

```
MCSymbolAttr llvm::MCAsmInfo::getHiddenVisibilityAttr() const
```

AST · строки 500–500

```
500 Возвращает HiddenVisibilityAttr
```

<a id="sym-1929148"></a>

## llvm::MCAsmInfo::getHiddenDeclarationVisibilityAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 501 · function

```
MCSymbolAttr llvm::MCAsmInfo::getHiddenDeclarationVisibilityAttr() const
```

AST · строки 501–503

```
502 Возвращает HiddenDeclarationVisibilityAttr
```

<a id="sym-1929149"></a>

## llvm::MCAsmInfo::getProtectedVisibilityAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 504 · function

```
MCSymbolAttr llvm::MCAsmInfo::getProtectedVisibilityAttr() const
```

AST · строки 504–506

```
505 Возвращает ProtectedVisibilityAttr
```

<a id="sym-1929150"></a>

## llvm::MCAsmInfo::doesSupportDebugInformation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 507 · function

```
bool llvm::MCAsmInfo::doesSupportDebugInformation() const
```

AST · строки 507–507

```
507 Возвращает SupportsDebugInformation
```

<a id="sym-1929151"></a>

## llvm::MCAsmInfo::doesSupportExceptionHandling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 508 · function

```
bool llvm::MCAsmInfo::doesSupportExceptionHandling() const
```

Результат определяет оператор != для левого операнда ExceptionsType и правого операнда ExceptionHandling::None.

AST · строки 508–510

```
509 Возвращает ExceptionsType != ExceptionHandling::None
```

<a id="sym-1929152"></a>

## llvm::MCAsmInfo::getExceptionHandlingType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 511 · function

```
ExceptionHandling llvm::MCAsmInfo::getExceptionHandlingType() const
```

AST · строки 511–511

```
511 Возвращает ExceptionsType
```

<a id="sym-1929153"></a>

## llvm::MCAsmInfo::getWinEHEncodingType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 512 · function

```
WinEH::EncodingType llvm::MCAsmInfo::getWinEHEncodingType() const
```

AST · строки 512–512

```
512 Возвращает WinEHEncodingType
```

<a id="sym-1929154"></a>

## llvm::MCAsmInfo::usesCFIForEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 516 · function

```
bool llvm::MCAsmInfo::usesCFIForEH() const
```

AST · строки 516–519

```
517 Возвращает (ExceptionsType == ExceptionHandling::DwarfCFI || ExceptionsType == ExceptionHandling::ARM || usesWindowsCFI())
```

<a id="sym-1929155"></a>

## llvm::MCAsmInfo::usesWindowsCFI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 521 · function

```
bool llvm::MCAsmInfo::usesWindowsCFI() const
```

AST · строки 521–525

```
522 Возвращает ExceptionsType == ExceptionHandling::WinEH && (WinEHEncodingType != WinEH::EncodingType::Invalid && WinEHEncodingType != WinEH::EncodingType::X86)
```

<a id="sym-1929156"></a>

## llvm::MCAsmInfo::doesDwarfUseRelocationsAcrossSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 527 · function

```
bool llvm::MCAsmInfo::doesDwarfUseRelocationsAcrossSections() const
```

AST · строки 527–529

```
528 Возвращает DwarfUsesRelocationsAcrossSections
```

<a id="sym-1929157"></a>

## llvm::MCAsmInfo::doDwarfFDESymbolsUseAbsDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 530 · function

```
bool llvm::MCAsmInfo::doDwarfFDESymbolsUseAbsDiff() const
```

AST · строки 530–530

```
530 Возвращает DwarfFDESymbolsUseAbsDiff
```

<a id="sym-1929158"></a>

## llvm::MCAsmInfo::useDwarfRegNumForCFI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 531 · function

```
bool llvm::MCAsmInfo::useDwarfRegNumForCFI() const
```

AST · строки 531–531

```
531 Возвращает DwarfRegNumForCFI
```

<a id="sym-1929159"></a>

## llvm::MCAsmInfo::useParensForSymbolVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 532 · function

```
bool llvm::MCAsmInfo::useParensForSymbolVariant() const
```

AST · строки 532–532

```
532 Возвращает UseParensForSymbolVariant
```

<a id="sym-1929160"></a>

## llvm::MCAsmInfo::addInitialFrameState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 534 · function

```
void llvm::MCAsmInfo::addInitialFrameState(const MCCFIInstruction & Inst)
```

Передаёт управление InitialFrameState.push_back с аргументами Inst. Сам вызов записан как отдельная инструкция.

AST · строки 534–536

```
535 Вызывает InitialFrameState.push_back(Inst)
```

<a id="sym-1929161"></a>

## llvm::MCAsmInfo::getInitialFrameState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 538 · function

```
const std::vector<MCCFIInstruction> & llvm::MCAsmInfo::getInitialFrameState() const
```

Границы Ctags · строки 538–540

```
539 Возвращает InitialFrameState
```

<a id="sym-1929162"></a>

## llvm::MCAsmInfo::useIntegratedAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 543 · function

```
bool llvm::MCAsmInfo::useIntegratedAssembler() const
```

AST · строки 543–543

```
543 Возвращает UseIntegratedAssembler
```

<a id="sym-1929163"></a>

## llvm::MCAsmInfo::setUseIntegratedAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 546 · function

```
void llvm::MCAsmInfo::setUseIntegratedAssembler(bool Value)
```

Выполняет присваивание UseIntegratedAssembler из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 546–548

```
547 Записывает в UseIntegratedAssembler значение Value
```

<a id="sym-1929164"></a>

## llvm::MCAsmInfo::compressDebugSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 550 · function

```
bool llvm::MCAsmInfo::compressDebugSections() const
```

AST · строки 550–550

```
550 Возвращает CompressDebugSections
```

<a id="sym-1929165"></a>

## llvm::MCAsmInfo::setCompressDebugSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 552 · function

```
void llvm::MCAsmInfo::setCompressDebugSections(bool CompressDebugSections)
```

Выполняет присваивание this->CompressDebugSections из CompressDebugSections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 552–554

```
553 Записывает в this->CompressDebugSections значение CompressDebugSections
```

<a id="sym-1929166"></a>

## llvm::MCAsmInfo::shouldUseLogicalShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfo.h, строка 556 · function

```
bool llvm::MCAsmInfo::shouldUseLogicalShr() const
```

AST · строки 556–556

```
556 Возвращает UseLogicalShr
```

<a id="sym-1929167"></a>

## llvm::MCAsmInfoCOFF::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoCOFF.h, строка 17 · prototype

```
void llvm::MCAsmInfoCOFF::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929168"></a>

## llvm::MCAsmInfoCOFF::MCAsmInfoCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoCOFF.h, строка 19 · prototype

```
llvm::MCAsmInfoCOFF::MCAsmInfoCOFF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929169"></a>

## llvm::MCAsmInfoMicrosoft::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoCOFF.h, строка 23 · prototype

```
void llvm::MCAsmInfoMicrosoft::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929170"></a>

## llvm::MCAsmInfoMicrosoft::MCAsmInfoMicrosoft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoCOFF.h, строка 25 · prototype

```
llvm::MCAsmInfoMicrosoft::MCAsmInfoMicrosoft()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929171"></a>

## llvm::MCAsmInfoGNUCOFF::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoCOFF.h, строка 29 · prototype

```
void llvm::MCAsmInfoGNUCOFF::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929172"></a>

## llvm::MCAsmInfoGNUCOFF::MCAsmInfoGNUCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoCOFF.h, строка 31 · prototype

```
llvm::MCAsmInfoGNUCOFF::MCAsmInfoGNUCOFF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929173"></a>

## llvm::MCAsmInfoDarwin::MCAsmInfoDarwin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoDarwin.h, строка 23 · prototype

```
llvm::MCAsmInfoDarwin::MCAsmInfoDarwin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929174"></a>

## llvm::MCAsmInfoDarwin::isSectionAtomizableBySymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoDarwin.h, строка 24 · prototype

```
bool llvm::MCAsmInfoDarwin::isSectionAtomizableBySymbols(const MCSection & Section) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929175"></a>

## llvm::MCAsmInfoELF::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoELF.h, строка 17 · prototype

```
void llvm::MCAsmInfoELF::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929176"></a>

## llvm::MCAsmInfoELF::getNonexecutableStackSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoELF.h, строка 18 · prototype

```
MCSection * llvm::MCAsmInfoELF::getNonexecutableStackSection(MCContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929177"></a>

## llvm::MCAsmInfoELF::MCAsmInfoELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmInfoELF.h, строка 21 · prototype

```
llvm::MCAsmInfoELF::MCAsmInfoELF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929178"></a>

## llvm::MCAsmLayout::ensureValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 42 · prototype

```
void llvm::MCAsmLayout::ensureValid(const MCFragment * F) const
```

Комментарий исходника

```
\brief Make sure that the layout for the given fragment is valid, lazily
computing it if necessary.
```

<a id="sym-1929179"></a>

## llvm::MCAsmLayout::isFragmentValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 45 · prototype

```
bool llvm::MCAsmLayout::isFragmentValid(const MCFragment * F) const
```

Комментарий исходника

```
\brief Is the layout for this fragment valid?
```

<a id="sym-1929180"></a>

## llvm::MCAsmLayout::MCAsmLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 48 · prototype

```
llvm::MCAsmLayout::MCAsmLayout(MCAssembler & Assembler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929181"></a>

## llvm::MCAsmLayout::getAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 51 · function

```
MCAssembler & llvm::MCAsmLayout::getAssembler() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Assembler
```

<a id="sym-1929182"></a>

## llvm::MCAsmLayout::invalidateFragmentsFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 56 · prototype

```
void llvm::MCAsmLayout::invalidateFragmentsFrom(MCFragment * F)
```

Комментарий исходника

```
\brief Invalidate the fragments starting with F because it has been
resized. The fragment's size should have already been updated, but
its bundle padding will be recomputed.
```

<a id="sym-1929183"></a>

## llvm::MCAsmLayout::layoutFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 61 · prototype

```
void llvm::MCAsmLayout::layoutFragment(MCFragment * Fragment)
```

Комментарий исходника

```
\brief Perform layout for a single fragment, assuming that the previous
fragment has already been laid out correctly, and the parent section has
been initialized.
```

<a id="sym-1929184"></a>

## llvm::MCAsmLayout::getSectionOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 66 · function

```
llvm::SmallVectorImpl<MCSection * > & llvm::MCAsmLayout::getSectionOrder()
```

Границы Ctags · строки 66–66

```
66 Возвращает SectionOrder
```

<a id="sym-1929185"></a>

## llvm::MCAsmLayout::getSectionOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 67 · function

```
const llvm::SmallVectorImpl<MCSection * > & llvm::MCAsmLayout::getSectionOrder() const
```

Границы Ctags · строки 67–69

```
68 Возвращает SectionOrder
```

<a id="sym-1929186"></a>

## llvm::MCAsmLayout::getFragmentOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 76 · prototype

```
uint64_t llvm::MCAsmLayout::getFragmentOffset(const MCFragment * F) const
```

Комментарий исходника

```
\brief Get the offset of the given fragment inside its containing section.
```

<a id="sym-1929187"></a>

## llvm::MCAsmLayout::getSectionAddressSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 85 · prototype

```
uint64_t llvm::MCAsmLayout::getSectionAddressSize(const MCSection * Sec) const
```

Комментарий исходника

```
\brief Get the address space size of the given section, as it effects
layout. This may differ from the size reported by \see getSectionSize() by
not including section tail padding.
```

<a id="sym-1929188"></a>

## llvm::MCAsmLayout::getSectionFileSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 89 · prototype

```
uint64_t llvm::MCAsmLayout::getSectionFileSize(const MCSection * Sec) const
```

Комментарий исходника

```
\brief Get the data size of the given section, as emitted to the object
file. This may include additional padding, or be 0 for virtual sections.
```

<a id="sym-1929189"></a>

## llvm::MCAsmLayout::getSymbolOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 94 · prototype

```
bool llvm::MCAsmLayout::getSymbolOffset(const MCSymbol & S,uint64_t & Val) const
```

Комментарий исходника

```
\brief Get the offset of the given symbol, as computed in the current
layout.
\return True on success.
```

<a id="sym-1929190"></a>

## llvm::MCAsmLayout::getSymbolOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 97 · prototype

```
uint64_t llvm::MCAsmLayout::getSymbolOffset(const MCSymbol & S) const
```

Комментарий исходника

```
\brief Variant that reports a fatal error if the offset is not computable.
```

<a id="sym-1929191"></a>

## llvm::MCAsmLayout::getBaseSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAsmLayout.h, строка 100 · prototype

```
const MCSymbol * llvm::MCAsmLayout::getBaseSymbol(const MCSymbol & Symbol) const
```

Комментарий исходника

```
\brief If this symbol is equivalent to A + Constant, return A.
```

<a id="sym-1929192"></a>

## llvm::MCFragment::MCFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 48 · prototype

```
llvm::MCFragment::MCFragment(const MCFragment &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929193"></a>

## llvm::MCFragment::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 49 · prototype

```
void llvm::MCFragment::operator =(const MCFragment &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929194"></a>

## llvm::MCFragment::MCFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 99 · prototype

```
llvm::MCFragment::MCFragment(FragmentType Kind,bool HasInstructions,uint8_t BundlePadding,MCSection * Parent=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929195"></a>

## llvm::MCFragment::~MCFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 102 · prototype

```
llvm::MCFragment::~MCFragment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929196"></a>

## llvm::MCFragment::MCFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 107 · prototype

```
llvm::MCFragment::MCFragment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929197"></a>

## llvm::MCFragment::destroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 114 · prototype

```
void llvm::MCFragment::destroy()
```

Комментарий исходника

```
Destroys the current fragment.

This must be used instead of delete as MCFragment is non-virtual.
This method will dispatch to the appropriate subclass.
```

<a id="sym-1929198"></a>

## llvm::MCFragment::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 116 · function

```
FragmentType llvm::MCFragment::getKind() const
```

AST · строки 116–116

```
116 Возвращает Kind
```

<a id="sym-1929199"></a>

## llvm::MCFragment::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 118 · function

```
MCSection * llvm::MCFragment::getParent() const
```

AST · строки 118–118

```
118 Возвращает Parent
```

<a id="sym-1929200"></a>

## llvm::MCFragment::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 119 · function

```
void llvm::MCFragment::setParent(MCSection * Value)
```

Выполняет присваивание Parent из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в Parent значение Value
```

<a id="sym-1929201"></a>

## llvm::MCFragment::getAtom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 121 · function

```
const MCSymbol * llvm::MCFragment::getAtom() const
```

AST · строки 121–121

```
121 Возвращает Atom
```

<a id="sym-1929202"></a>

## llvm::MCFragment::setAtom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 122 · function

```
void llvm::MCFragment::setAtom(const MCSymbol * Value)
```

Выполняет присваивание Atom из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в Atom значение Value
```

<a id="sym-1929203"></a>

## llvm::MCFragment::getLayoutOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 124 · function

```
unsigned llvm::MCFragment::getLayoutOrder() const
```

AST · строки 124–124

```
124 Возвращает LayoutOrder
```

<a id="sym-1929204"></a>

## llvm::MCFragment::setLayoutOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 125 · function

```
void llvm::MCFragment::setLayoutOrder(unsigned Value)
```

Выполняет присваивание LayoutOrder из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в LayoutOrder значение Value
```

<a id="sym-1929205"></a>

## llvm::MCFragment::hasInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 129 · function

```
bool llvm::MCFragment::hasInstructions() const
```

AST · строки 129–129

```
129 Возвращает HasInstructions
```

<a id="sym-1929206"></a>

## llvm::MCFragment::alignToBundleEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 132 · function

```
bool llvm::MCFragment::alignToBundleEnd() const
```

AST · строки 132–132

```
132 Возвращает AlignToBundleEnd
```

<a id="sym-1929207"></a>

## llvm::MCFragment::setAlignToBundleEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 133 · function

```
void llvm::MCFragment::setAlignToBundleEnd(bool V)
```

Выполняет присваивание AlignToBundleEnd из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в AlignToBundleEnd значение V
```

<a id="sym-1929208"></a>

## llvm::MCFragment::getBundlePadding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 140 · function

```
uint8_t llvm::MCFragment::getBundlePadding() const
```

AST · строки 140–140

```
140 Возвращает BundlePadding
```

<a id="sym-1929209"></a>

## llvm::MCFragment::setBundlePadding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 144 · function

```
void llvm::MCFragment::setBundlePadding(uint8_t N)
```

Выполняет присваивание BundlePadding из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в BundlePadding значение N
```

<a id="sym-1929210"></a>

## llvm::MCFragment::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 146 · prototype

```
void llvm::MCFragment::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929211"></a>

## llvm::MCEncodedFragment::MCEncodedFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 154 · function

```
llvm::MCEncodedFragment::MCEncodedFragment(MCFragment::FragmentType FType,bool HasInstructions,MCSection * Sec)
```

AST · строки 154–156

```
156 Инициализирует — : MCFragment(FType, HasInstructions, 0, Sec)
156 Пустое тело функции.
```

<a id="sym-1929212"></a>

## llvm::MCEncodedFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 159 · function

```
bool llvm::MCEncodedFragment::classof(const MCFragment * F)
```

AST · строки 159–169

```
160 Объявляет — MCFragment::FragmentType Kind = F->getKind();
161 Выбор ветви — switch (Kind)
162   Ветка default
163     Возвращает false
164   Ветка MCFragment::FT_Relaxable
165   Ветка MCFragment::FT_CompactEncodedInst
166   Ветка MCFragment::FT_Data
167     Возвращает true
```

<a id="sym-1929213"></a>

## llvm::MCEncodedFragmentWithContents::MCEncodedFragmentWithContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 180 · function

```
llvm::MCEncodedFragmentWithContents::MCEncodedFragmentWithContents(MCFragment::FragmentType FType,bool HasInstructions,MCSection * Sec)
```

AST · строки 180–183

```
183 Инициализирует — : MCEncodedFragment(FType, HasInstructions, Sec)
183 Пустое тело функции.
```

<a id="sym-1929214"></a>

## llvm::MCEncodedFragmentWithContents::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 186 · function

```
SmallVectorImpl<char> & llvm::MCEncodedFragmentWithContents::getContents()
```

Границы Ctags · строки 186–186

```
186 Возвращает Contents
```

<a id="sym-1929215"></a>

## llvm::MCEncodedFragmentWithContents::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 187 · function

```
const SmallVectorImpl<char> & llvm::MCEncodedFragmentWithContents::getContents() const
```

Границы Ctags · строки 187–187

```
187 Возвращает Contents
```

<a id="sym-1929216"></a>

## llvm::MCEncodedFragmentWithFixups::MCEncodedFragmentWithFixups

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 201 · function

```
llvm::MCEncodedFragmentWithFixups::MCEncodedFragmentWithFixups(MCFragment::FragmentType FType,bool HasInstructions,MCSection * Sec)
```

AST · строки 201–205

```
204 Инициализирует — : MCEncodedFragmentWithContents<ContentsSize>(FType, HasInstructions, Sec)
205 Пустое тело функции.
```

<a id="sym-1929217"></a>

## llvm::MCEncodedFragmentWithFixups::getFixups

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 211 · function

```
SmallVectorImpl<MCFixup> & llvm::MCEncodedFragmentWithFixups::getFixups()
```

Границы Ctags · строки 211–211

```
211 Возвращает Fixups
```

<a id="sym-1929218"></a>

## llvm::MCEncodedFragmentWithFixups::getFixups

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 212 · function

```
const SmallVectorImpl<MCFixup> & llvm::MCEncodedFragmentWithFixups::getFixups() const
```

Границы Ctags · строки 212–212

```
212 Возвращает Fixups
```

<a id="sym-1929219"></a>

## llvm::MCEncodedFragmentWithFixups::fixup_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 214 · function

```
fixup_iterator llvm::MCEncodedFragmentWithFixups::fixup_begin()
```

Возвращает результат Fixups.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает Fixups.begin()
```

<a id="sym-1929220"></a>

## llvm::MCEncodedFragmentWithFixups::fixup_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 215 · function

```
const_fixup_iterator llvm::MCEncodedFragmentWithFixups::fixup_begin() const
```

Возвращает результат Fixups.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает Fixups.begin()
```

<a id="sym-1929221"></a>

## llvm::MCEncodedFragmentWithFixups::fixup_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 217 · function

```
fixup_iterator llvm::MCEncodedFragmentWithFixups::fixup_end()
```

Возвращает результат Fixups.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает Fixups.end()
```

<a id="sym-1929222"></a>

## llvm::MCEncodedFragmentWithFixups::fixup_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 218 · function

```
const_fixup_iterator llvm::MCEncodedFragmentWithFixups::fixup_end() const
```

Возвращает результат Fixups.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает Fixups.end()
```

<a id="sym-1929223"></a>

## llvm::MCEncodedFragmentWithFixups::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 220 · function

```
bool llvm::MCEncodedFragmentWithFixups::classof(const MCFragment * F)
```

AST · строки 220–223

```
221 Объявляет — MCFragment::FragmentType Kind = F->getKind();
222 Возвращает Kind == MCFragment::FT_Relaxable || Kind == MCFragment::FT_Data
```

<a id="sym-1929224"></a>

## llvm::MCDataFragment::MCDataFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 230 · function

```
llvm::MCDataFragment::MCDataFragment(MCSection * Sec=nullptr)
```

AST · строки 230–231

```
231 Инициализирует — : MCEncodedFragmentWithFixups<32, 4>(FT_Data, false, Sec)
231 Пустое тело функции.
```

<a id="sym-1929225"></a>

## llvm::MCDataFragment::setHasInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 233 · function

```
void llvm::MCDataFragment::setHasInstructions(bool V)
```

Выполняет присваивание HasInstructions из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–233

```
233 Записывает в HasInstructions значение V
```

<a id="sym-1929226"></a>

## llvm::MCDataFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 235 · function

```
bool llvm::MCDataFragment::classof(const MCFragment * F)
```

AST · строки 235–237

```
236 Возвращает F->getKind() == MCFragment::FT_Data
```

<a id="sym-1929227"></a>

## llvm::MCCompactEncodedInstFragment::MCCompactEncodedInstFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 247 · function

```
llvm::MCCompactEncodedInstFragment::MCCompactEncodedInstFragment(MCSection * Sec=nullptr)
```

AST · строки 247–249

```
248 Инициализирует — : MCEncodedFragmentWithContents(FT_CompactEncodedInst, true, Sec)
248 Пустое тело функции.
```

<a id="sym-1929228"></a>

## llvm::MCCompactEncodedInstFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 251 · function

```
bool llvm::MCCompactEncodedInstFragment::classof(const MCFragment * F)
```

AST · строки 251–253

```
252 Возвращает F->getKind() == MCFragment::FT_CompactEncodedInst
```

<a id="sym-1929229"></a>

## llvm::MCRelaxableFragment::MCRelaxableFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 270 · function

```
llvm::MCRelaxableFragment::MCRelaxableFragment(const MCInst & Inst,const MCSubtargetInfo & STI,MCSection * Sec=nullptr)
```

AST · строки 270–273

```
272 Инициализирует — : MCEncodedFragmentWithFixups(FT_Relaxable, true, Sec), Inst(Inst), STI(STI)
273 Пустое тело функции.
```

<a id="sym-1929230"></a>

## llvm::MCRelaxableFragment::getInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 275 · function

```
const MCInst & llvm::MCRelaxableFragment::getInst() const
```

Границы Ctags · строки 275–275

```
275 Возвращает Inst
```

<a id="sym-1929231"></a>

## llvm::MCRelaxableFragment::setInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 276 · function

```
void llvm::MCRelaxableFragment::setInst(const MCInst & Value)
```

Выполняет присваивание Inst из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в Inst значение Value
```

<a id="sym-1929232"></a>

## llvm::MCRelaxableFragment::getSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 278 · function

```
const MCSubtargetInfo & llvm::MCRelaxableFragment::getSubtargetInfo()
```

Границы Ctags · строки 278–278

```
278 Возвращает STI
```

<a id="sym-1929233"></a>

## llvm::MCRelaxableFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 280 · function

```
bool llvm::MCRelaxableFragment::classof(const MCFragment * F)
```

AST · строки 280–282

```
281 Возвращает F->getKind() == MCFragment::FT_Relaxable
```

<a id="sym-1929234"></a>

## llvm::MCAlignFragment::MCAlignFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 306 · function

```
llvm::MCAlignFragment::MCAlignFragment(unsigned Alignment,int64_t Value,unsigned ValueSize,unsigned MaxBytesToEmit,MCSection * Sec=nullptr)
```

AST · строки 306–310

```
308 Инициализирует — : MCFragment(FT_Align, false, 0, Sec), Alignment(Alignment), EmitNops(false), Value(Value), ValueSize(ValueSize), MaxBytesToEmit(MaxBytesToEmit)
310 Пустое тело функции.
```

<a id="sym-1929235"></a>

## llvm::MCAlignFragment::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 315 · function

```
unsigned llvm::MCAlignFragment::getAlignment() const
```

AST · строки 315–315

```
315 Возвращает Alignment
```

<a id="sym-1929236"></a>

## llvm::MCAlignFragment::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 317 · function

```
int64_t llvm::MCAlignFragment::getValue() const
```

AST · строки 317–317

```
317 Возвращает Value
```

<a id="sym-1929237"></a>

## llvm::MCAlignFragment::getValueSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 319 · function

```
unsigned llvm::MCAlignFragment::getValueSize() const
```

AST · строки 319–319

```
319 Возвращает ValueSize
```

<a id="sym-1929238"></a>

## llvm::MCAlignFragment::getMaxBytesToEmit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 321 · function

```
unsigned llvm::MCAlignFragment::getMaxBytesToEmit() const
```

AST · строки 321–321

```
321 Возвращает MaxBytesToEmit
```

<a id="sym-1929239"></a>

## llvm::MCAlignFragment::hasEmitNops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 323 · function

```
bool llvm::MCAlignFragment::hasEmitNops() const
```

AST · строки 323–323

```
323 Возвращает EmitNops
```

<a id="sym-1929240"></a>

## llvm::MCAlignFragment::setEmitNops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 324 · function

```
void llvm::MCAlignFragment::setEmitNops(bool Value)
```

Выполняет присваивание EmitNops из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–324

```
324 Записывает в EmitNops значение Value
```

<a id="sym-1929241"></a>

## llvm::MCAlignFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 328 · function

```
bool llvm::MCAlignFragment::classof(const MCFragment * F)
```

AST · строки 328–330

```
329 Возвращает F->getKind() == MCFragment::FT_Align
```

<a id="sym-1929242"></a>

## llvm::MCFillFragment::MCFillFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 346 · function

```
llvm::MCFillFragment::MCFillFragment(int64_t Value,unsigned ValueSize,uint64_t Size,MCSection * Sec=nullptr)
```

AST · строки 346–352

```
348 Инициализирует — : MCFragment(FT_Fill, false, 0, Sec), Value(Value), ValueSize(ValueSize), Size(Size)
350 Вызывает assert((!ValueSize || (Size % ValueSize) == 0) && "Fill size must be a multiple of the value size!")
```

<a id="sym-1929243"></a>

## llvm::MCFillFragment::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 357 · function

```
int64_t llvm::MCFillFragment::getValue() const
```

AST · строки 357–357

```
357 Возвращает Value
```

<a id="sym-1929244"></a>

## llvm::MCFillFragment::getValueSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 359 · function

```
unsigned llvm::MCFillFragment::getValueSize() const
```

AST · строки 359–359

```
359 Возвращает ValueSize
```

<a id="sym-1929245"></a>

## llvm::MCFillFragment::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 361 · function

```
uint64_t llvm::MCFillFragment::getSize() const
```

AST · строки 361–361

```
361 Возвращает Size
```

<a id="sym-1929246"></a>

## llvm::MCFillFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 365 · function

```
bool llvm::MCFillFragment::classof(const MCFragment * F)
```

AST · строки 365–367

```
366 Возвращает F->getKind() == MCFragment::FT_Fill
```

<a id="sym-1929247"></a>

## llvm::MCOrgFragment::MCOrgFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 379 · function

```
llvm::MCOrgFragment::MCOrgFragment(const MCExpr & Offset,int8_t Value,MCSection * Sec=nullptr)
```

AST · строки 379–380

```
380 Инициализирует — : MCFragment(FT_Org, false, 0, Sec), Offset(&Offset), Value(Value)
380 Пустое тело функции.
```

<a id="sym-1929248"></a>

## llvm::MCOrgFragment::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 385 · function

```
const MCExpr & llvm::MCOrgFragment::getOffset() const
```

Границы Ctags · строки 385–385

```
385 Возвращает *Offset
```

<a id="sym-1929249"></a>

## llvm::MCOrgFragment::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 387 · function

```
uint8_t llvm::MCOrgFragment::getValue() const
```

AST · строки 387–387

```
387 Возвращает Value
```

<a id="sym-1929250"></a>

## llvm::MCOrgFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 391 · function

```
bool llvm::MCOrgFragment::classof(const MCFragment * F)
```

AST · строки 391–393

```
392 Возвращает F->getKind() == MCFragment::FT_Org
```

<a id="sym-1929251"></a>

## llvm::MCLEBFragment::MCLEBFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 407 · function

```
llvm::MCLEBFragment::MCLEBFragment(const MCExpr & Value_,bool IsSigned_,MCSection * Sec=nullptr)
```

AST · строки 407–410

```
408 Инициализирует — : MCFragment(FT_LEB, false, 0, Sec), Value(&Value_), IsSigned(IsSigned_)
409 Вызывает Contents.push_back(0)
```

<a id="sym-1929252"></a>

## llvm::MCLEBFragment::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 415 · function

```
const MCExpr & llvm::MCLEBFragment::getValue() const
```

Границы Ctags · строки 415–415

```
415 Возвращает *Value
```

<a id="sym-1929253"></a>

## llvm::MCLEBFragment::isSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 417 · function

```
bool llvm::MCLEBFragment::isSigned() const
```

AST · строки 417–417

```
417 Возвращает IsSigned
```

<a id="sym-1929254"></a>

## llvm::MCLEBFragment::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 419 · function

```
SmallString<8> & llvm::MCLEBFragment::getContents()
```

Границы Ctags · строки 419–419

```
419 Возвращает Contents
```

<a id="sym-1929255"></a>

## llvm::MCLEBFragment::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 420 · function

```
const SmallString<8> & llvm::MCLEBFragment::getContents() const
```

Границы Ctags · строки 420–420

```
420 Возвращает Contents
```

<a id="sym-1929256"></a>

## llvm::MCLEBFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 424 · function

```
bool llvm::MCLEBFragment::classof(const MCFragment * F)
```

AST · строки 424–426

```
425 Возвращает F->getKind() == MCFragment::FT_LEB
```

<a id="sym-1929257"></a>

## llvm::MCDwarfLineAddrFragment::MCDwarfLineAddrFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 442 · function

```
llvm::MCDwarfLineAddrFragment::MCDwarfLineAddrFragment(int64_t LineDelta,const MCExpr & AddrDelta,MCSection * Sec=nullptr)
```

AST · строки 442–447

```
444 Инициализирует — : MCFragment(FT_Dwarf, false, 0, Sec), LineDelta(LineDelta), AddrDelta(&AddrDelta)
446 Вызывает Contents.push_back(0)
```

<a id="sym-1929258"></a>

## llvm::MCDwarfLineAddrFragment::getLineDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 452 · function

```
int64_t llvm::MCDwarfLineAddrFragment::getLineDelta() const
```

AST · строки 452–452

```
452 Возвращает LineDelta
```

<a id="sym-1929259"></a>

## llvm::MCDwarfLineAddrFragment::getAddrDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 454 · function

```
const MCExpr & llvm::MCDwarfLineAddrFragment::getAddrDelta() const
```

Границы Ctags · строки 454–454

```
454 Возвращает *AddrDelta
```

<a id="sym-1929260"></a>

## llvm::MCDwarfLineAddrFragment::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 456 · function

```
SmallString<8> & llvm::MCDwarfLineAddrFragment::getContents()
```

Границы Ctags · строки 456–456

```
456 Возвращает Contents
```

<a id="sym-1929261"></a>

## llvm::MCDwarfLineAddrFragment::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 457 · function

```
const SmallString<8> & llvm::MCDwarfLineAddrFragment::getContents() const
```

Границы Ctags · строки 457–457

```
457 Возвращает Contents
```

<a id="sym-1929262"></a>

## llvm::MCDwarfLineAddrFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 461 · function

```
bool llvm::MCDwarfLineAddrFragment::classof(const MCFragment * F)
```

AST · строки 461–463

```
462 Возвращает F->getKind() == MCFragment::FT_Dwarf
```

<a id="sym-1929263"></a>

## llvm::MCDwarfCallFrameFragment::MCDwarfCallFrameFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 475 · function

```
llvm::MCDwarfCallFrameFragment::MCDwarfCallFrameFragment(const MCExpr & AddrDelta,MCSection * Sec=nullptr)
```

AST · строки 475–478

```
476 Инициализирует — : MCFragment(FT_DwarfFrame, false, 0, Sec), AddrDelta(&AddrDelta)
477 Вызывает Contents.push_back(0)
```

<a id="sym-1929264"></a>

## llvm::MCDwarfCallFrameFragment::getAddrDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 483 · function

```
const MCExpr & llvm::MCDwarfCallFrameFragment::getAddrDelta() const
```

Границы Ctags · строки 483–483

```
483 Возвращает *AddrDelta
```

<a id="sym-1929265"></a>

## llvm::MCDwarfCallFrameFragment::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 485 · function

```
SmallString<8> & llvm::MCDwarfCallFrameFragment::getContents()
```

Границы Ctags · строки 485–485

```
485 Возвращает Contents
```

<a id="sym-1929266"></a>

## llvm::MCDwarfCallFrameFragment::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 486 · function

```
const SmallString<8> & llvm::MCDwarfCallFrameFragment::getContents() const
```

Границы Ctags · строки 486–486

```
486 Возвращает Contents
```

<a id="sym-1929267"></a>

## llvm::MCDwarfCallFrameFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 490 · function

```
bool llvm::MCDwarfCallFrameFragment::classof(const MCFragment * F)
```

AST · строки 490–492

```
491 Возвращает F->getKind() == MCFragment::FT_DwarfFrame
```

<a id="sym-1929268"></a>

## llvm::MCSafeSEHFragment::MCSafeSEHFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 499 · function

```
llvm::MCSafeSEHFragment::MCSafeSEHFragment(const MCSymbol * Sym,MCSection * Sec=nullptr)
```

AST · строки 499–500

```
500 Инициализирует — : MCFragment(FT_SafeSEH, false, 0, Sec), Sym(Sym)
500 Пустое тело функции.
```

<a id="sym-1929269"></a>

## llvm::MCSafeSEHFragment::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 505 · function

```
const MCSymbol * llvm::MCSafeSEHFragment::getSymbol()
```

AST · строки 505–505

```
505 Возвращает Sym
```

<a id="sym-1929270"></a>

## llvm::MCSafeSEHFragment::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 506 · function

```
const MCSymbol * llvm::MCSafeSEHFragment::getSymbol() const
```

AST · строки 506–506

```
506 Возвращает Sym
```

<a id="sym-1929271"></a>

## llvm::MCSafeSEHFragment::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 510 · function

```
bool llvm::MCSafeSEHFragment::classof(const MCFragment * F)
```

AST · строки 510–512

```
511 Возвращает F->getKind() == MCFragment::FT_SafeSEH
```

<a id="sym-1929272"></a>

## llvm::MCAssembler::MCAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 567 · prototype

```
llvm::MCAssembler::MCAssembler(const MCAssembler &)
```

Явное объявление · строки 567–567

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929273"></a>

## llvm::MCAssembler::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 568 · prototype

```
void llvm::MCAssembler::operator =(const MCAssembler &)
```

Явное объявление · строки 568–568

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929274"></a>

## llvm::MCAssembler::evaluateFixup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 638 · prototype

```
bool llvm::MCAssembler::evaluateFixup(const MCAsmLayout & Layout,const MCFixup & Fixup,const MCFragment * DF,MCValue & Target,uint64_t & Value) const
```

Комментарий исходника

```
Evaluate a fixup to a relocatable expression and the value which should be
placed into the fixup.

\param Layout The layout to use for evaluation.
\param Fixup The fixup to evaluate.
\param DF The fragment the fixup is inside.
\param Target [out] On return, the relocatable expression the fixup
evaluates to.
\param Value [out] On return, the value of the fixup as currently laid
out.
\return Whether the fixup value was fully resolved. This is true if the
\p Value result is fixed, otherwise the value may change due to
relocation.
```

<a id="sym-1929275"></a>

## llvm::MCAssembler::fixupNeedsRelaxation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 644 · prototype

```
bool llvm::MCAssembler::fixupNeedsRelaxation(const MCFixup & Fixup,const MCRelaxableFragment * DF,const MCAsmLayout & Layout) const
```

Комментарий исходника

```
Check whether a fixup can be satisfied, or whether it needs to be relaxed
(increased in size, in order to hold its value correctly).
```

<a id="sym-1929276"></a>

## llvm::MCAssembler::fragmentNeedsRelaxation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 648 · prototype

```
bool llvm::MCAssembler::fragmentNeedsRelaxation(const MCRelaxableFragment * IF,const MCAsmLayout & Layout) const
```

Комментарий исходника

```
Check whether the given fragment needs relaxation.
```

<a id="sym-1929277"></a>

## llvm::MCAssembler::layoutOnce

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 653 · prototype

```
bool llvm::MCAssembler::layoutOnce(MCAsmLayout & Layout)
```

Комментарий исходника

```
\brief Perform one layout iteration and return true if any offsets
were adjusted.
```

<a id="sym-1929278"></a>

## llvm::MCAssembler::layoutSectionOnce

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 657 · prototype

```
bool llvm::MCAssembler::layoutSectionOnce(MCAsmLayout & Layout,MCSection & Sec)
```

Комментарий исходника

```
\brief Perform one layout iteration of the given section and return true
if any offsets were adjusted.
```

<a id="sym-1929279"></a>

## llvm::MCAssembler::relaxInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 659 · prototype

```
bool llvm::MCAssembler::relaxInstruction(MCAsmLayout & Layout,MCRelaxableFragment & IF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929280"></a>

## llvm::MCAssembler::relaxLEB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 661 · prototype

```
bool llvm::MCAssembler::relaxLEB(MCAsmLayout & Layout,MCLEBFragment & IF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929281"></a>

## llvm::MCAssembler::relaxDwarfLineAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 663 · prototype

```
bool llvm::MCAssembler::relaxDwarfLineAddr(MCAsmLayout & Layout,MCDwarfLineAddrFragment & DF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929282"></a>

## llvm::MCAssembler::relaxDwarfCallFrameFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 664 · prototype

```
bool llvm::MCAssembler::relaxDwarfCallFrameFragment(MCAsmLayout & Layout,MCDwarfCallFrameFragment & DF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929283"></a>

## llvm::MCAssembler::finishLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 668 · prototype

```
void llvm::MCAssembler::finishLayout(MCAsmLayout & Layout)
```

Комментарий исходника

```
finishLayout - Finalize a layout, including fragment lowering.
```

<a id="sym-1929284"></a>

## llvm::MCAssembler::handleFixup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 670 · prototype

```
std::pair<uint64_t,bool> llvm::MCAssembler::handleFixup(const MCAsmLayout & Layout,MCFragment & F,const MCFixup & Fixup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929285"></a>

## llvm::MCAssembler::computeFragmentSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 676 · prototype

```
uint64_t llvm::MCAssembler::computeFragmentSize(const MCAsmLayout & Layout,const MCFragment & F) const
```

Комментарий исходника

```
Compute the effective fragment size assuming it is laid out at the given
\p SectionAddress and \p FragmentOffset.
```

<a id="sym-1929286"></a>

## llvm::MCAssembler::getAtom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 681 · prototype

```
const MCSymbol * llvm::MCAssembler::getAtom(const MCSymbol & S) const
```

Комментарий исходника

```
Find the symbol which defines the atom containing the given symbol, or
null if there is no such symbol.
```

<a id="sym-1929287"></a>

## llvm::MCAssembler::isSymbolLinkerVisible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 687 · prototype

```
bool llvm::MCAssembler::isSymbolLinkerVisible(const MCSymbol & SD) const
```

Комментарий исходника

```
Check whether a particular symbol is visible to the linker and is required
in the symbol table, or whether it can be discarded by the assembler. This
also effects whether the assembler treats the label as potentially
defining a separate atom.
```

<a id="sym-1929288"></a>

## llvm::MCAssembler::writeSectionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 690 · prototype

```
void llvm::MCAssembler::writeSectionData(const MCSection * Section,const MCAsmLayout & Layout) const
```

Комментарий исходника

```
Emit the section contents using the given object writer.
```

<a id="sym-1929289"></a>

## llvm::MCAssembler::isThumbFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 694 · prototype

```
bool llvm::MCAssembler::isThumbFunc(const MCSymbol * Func) const
```

Комментарий исходника

```
Check whether a given symbol has been flagged with .thumb_func.
```

<a id="sym-1929290"></a>

## llvm::MCAssembler::setIsThumbFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 697 · function

```
void llvm::MCAssembler::setIsThumbFunc(const MCSymbol * Func)
```

Передаёт управление ThumbFuncs.insert с аргументами Func. Сам вызов записан как отдельная инструкция.

AST · строки 697–697

```
697 Вызывает ThumbFuncs.insert(Func)
```

<a id="sym-1929291"></a>

## llvm::MCAssembler::getELFHeaderEFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 700 · function

```
unsigned llvm::MCAssembler::getELFHeaderEFlags() const
```

AST · строки 700–700

```
700 Возвращает ELFHeaderEFlags
```

<a id="sym-1929292"></a>

## llvm::MCAssembler::setELFHeaderEFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 701 · function

```
void llvm::MCAssembler::setELFHeaderEFlags(unsigned Flags)
```

Выполняет присваивание ELFHeaderEFlags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 701–701

```
701 Записывает в ELFHeaderEFlags значение Flags
```

<a id="sym-1929293"></a>

## llvm::MCAssembler::getVersionMinInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 704 · function

```
const VersionMinInfoType & llvm::MCAssembler::getVersionMinInfo() const
```

Границы Ctags · строки 704–704

```
704 Возвращает VersionMinInfo
```

<a id="sym-1929294"></a>

## llvm::MCAssembler::setVersionMinInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 705 · function

```
void llvm::MCAssembler::setVersionMinInfo(MCVersionMinType Kind,unsigned Major,unsigned Minor,unsigned Update)
```

AST · строки 705–711

```
707 Записывает в VersionMinInfo.Kind значение Kind
708 Записывает в VersionMinInfo.Major значение Major
709 Записывает в VersionMinInfo.Minor значение Minor
710 Записывает в VersionMinInfo.Update значение Update
```

<a id="sym-1929295"></a>

## llvm::MCAssembler::MCAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 722 · prototype

```
llvm::MCAssembler::MCAssembler(MCContext & Context_,MCAsmBackend & Backend_,MCCodeEmitter & Emitter_,MCObjectWriter & Writer_,raw_ostream & OS)
```

Комментарий исходника

```
Construct a new assembler instance.

\param OS The stream to output to.

FIXME: How are we going to parameterize this? Two obvious options are stay
concrete and require clients to pass in a target like object. The other
option is to make this abstract, and have targets provide concrete
implementations as we do with AsmParser.
```

<a id="sym-1929296"></a>

## llvm::MCAssembler::~MCAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 725 · prototype

```
llvm::MCAssembler::~MCAssembler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929297"></a>

## llvm::MCAssembler::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 729 · prototype

```
void llvm::MCAssembler::reset()
```

Комментарий исходника

```
Reuse an assembler instance
```

<a id="sym-1929298"></a>

## llvm::MCAssembler::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 731 · function

```
MCContext & llvm::MCAssembler::getContext() const
```

Границы Ctags · строки 731–731

```
731 Возвращает Context
```

<a id="sym-1929299"></a>

## llvm::MCAssembler::getBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 733 · function

```
MCAsmBackend & llvm::MCAssembler::getBackend() const
```

Границы Ctags · строки 733–733

```
733 Возвращает Backend
```

<a id="sym-1929300"></a>

## llvm::MCAssembler::getEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 735 · function

```
MCCodeEmitter & llvm::MCAssembler::getEmitter() const
```

Границы Ctags · строки 735–735

```
735 Возвращает Emitter
```

<a id="sym-1929301"></a>

## llvm::MCAssembler::getWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 737 · function

```
MCObjectWriter & llvm::MCAssembler::getWriter() const
```

Границы Ctags · строки 737–737

```
737 Возвращает Writer
```

<a id="sym-1929302"></a>

## llvm::MCAssembler::Finish

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 742 · prototype

```
void llvm::MCAssembler::Finish()
```

Комментарий исходника

```
Finish - Do final processing and write the object to the output stream.
\p Writer is used for custom object writer (as the MCJIT does),
if not specified it is automatically created from backend.
```

<a id="sym-1929303"></a>

## llvm::MCAssembler::getSubsectionsViaSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 745 · function

```
bool llvm::MCAssembler::getSubsectionsViaSymbols() const
```

AST · строки 745–745

```
745 Возвращает SubsectionsViaSymbols
```

<a id="sym-1929304"></a>

## llvm::MCAssembler::setSubsectionsViaSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 746 · function

```
void llvm::MCAssembler::setSubsectionsViaSymbols(bool Value)
```

Выполняет присваивание SubsectionsViaSymbols из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 746–746

```
746 Записывает в SubsectionsViaSymbols значение Value
```

<a id="sym-1929305"></a>

## llvm::MCAssembler::getRelaxAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 748 · function

```
bool llvm::MCAssembler::getRelaxAll() const
```

AST · строки 748–748

```
748 Возвращает RelaxAll
```

<a id="sym-1929306"></a>

## llvm::MCAssembler::setRelaxAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 749 · function

```
void llvm::MCAssembler::setRelaxAll(bool Value)
```

Выполняет присваивание RelaxAll из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 749–749

```
749 Записывает в RelaxAll значение Value
```

<a id="sym-1929307"></a>

## llvm::MCAssembler::isBundlingEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 751 · function

```
bool llvm::MCAssembler::isBundlingEnabled() const
```

Результат определяет оператор != для левого операнда BundleAlignSize и правого операнда 0.

AST · строки 751–751

```
751 Возвращает BundleAlignSize != 0
```

<a id="sym-1929308"></a>

## llvm::MCAssembler::getBundleAlignSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 753 · function

```
unsigned llvm::MCAssembler::getBundleAlignSize() const
```

AST · строки 753–753

```
753 Возвращает BundleAlignSize
```

<a id="sym-1929309"></a>

## llvm::MCAssembler::setBundleAlignSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 755 · function

```
void llvm::MCAssembler::setBundleAlignSize(unsigned Size)
```

AST · строки 755–759

```
756 Вызывает assert((Size == 0 || !(Size & (Size - 1))) && "Expect a power-of-two bundle align size")
758 Записывает в BundleAlignSize значение Size
```

<a id="sym-1929310"></a>

## llvm::MCAssembler::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 764 · function

```
iterator llvm::MCAssembler::begin()
```

Возвращает результат Sections.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–764

```
764 Возвращает Sections.begin()
```

<a id="sym-1929311"></a>

## llvm::MCAssembler::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 765 · function

```
const_iterator llvm::MCAssembler::begin() const
```

Возвращает результат Sections.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–765

```
765 Возвращает Sections.begin()
```

<a id="sym-1929312"></a>

## llvm::MCAssembler::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 767 · function

```
iterator llvm::MCAssembler::end()
```

Возвращает результат Sections.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–767

```
767 Возвращает Sections.end()
```

<a id="sym-1929313"></a>

## llvm::MCAssembler::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 768 · function

```
const_iterator llvm::MCAssembler::end() const
```

Возвращает результат Sections.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–768

```
768 Возвращает Sections.end()
```

<a id="sym-1929314"></a>

## llvm::MCAssembler::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 770 · function

```
size_t llvm::MCAssembler::size() const
```

Возвращает результат Sections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–770

```
770 Возвращает Sections.size()
```

<a id="sym-1929315"></a>

## llvm::MCAssembler::symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 775 · function

```
symbol_iterator llvm::MCAssembler::symbol_begin()
```

Возвращает результат Symbols.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–775

```
775 Возвращает Symbols.begin()
```

<a id="sym-1929316"></a>

## llvm::MCAssembler::symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 776 · function

```
const_symbol_iterator llvm::MCAssembler::symbol_begin() const
```

Возвращает результат Symbols.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–776

```
776 Возвращает Symbols.begin()
```

<a id="sym-1929317"></a>

## llvm::MCAssembler::symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 778 · function

```
symbol_iterator llvm::MCAssembler::symbol_end()
```

Возвращает результат Symbols.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–778

```
778 Возвращает Symbols.end()
```

<a id="sym-1929318"></a>

## llvm::MCAssembler::symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 779 · function

```
const_symbol_iterator llvm::MCAssembler::symbol_end() const
```

Возвращает результат Symbols.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает Symbols.end()
```

<a id="sym-1929319"></a>

## llvm::MCAssembler::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 781 · function

```
symbol_range llvm::MCAssembler::symbols()
```

AST · строки 781–781

```
781 Возвращает make_range(symbol_begin(), symbol_end())
```

<a id="sym-1929320"></a>

## llvm::MCAssembler::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 782 · function

```
const_symbol_range llvm::MCAssembler::symbols() const
```

AST · строки 782–784

```
783 Возвращает make_range(symbol_begin(), symbol_end())
```

<a id="sym-1929321"></a>

## llvm::MCAssembler::symbol_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 786 · function

```
size_t llvm::MCAssembler::symbol_size() const
```

Возвращает результат Symbols.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–786

```
786 Возвращает Symbols.size()
```

<a id="sym-1929322"></a>

## llvm::MCAssembler::getIndirectSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 795 · function

```
std::vector<IndirectSymbolData> & llvm::MCAssembler::getIndirectSymbols()
```

Границы Ctags · строки 795–797

```
796 Возвращает IndirectSymbols
```

<a id="sym-1929323"></a>

## llvm::MCAssembler::indirect_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 799 · function

```
indirect_symbol_iterator llvm::MCAssembler::indirect_symbol_begin()
```

Возвращает результат IndirectSymbols.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–801

```
800 Возвращает IndirectSymbols.begin()
```

<a id="sym-1929324"></a>

## llvm::MCAssembler::indirect_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 802 · function

```
const_indirect_symbol_iterator llvm::MCAssembler::indirect_symbol_begin() const
```

Возвращает результат IndirectSymbols.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–804

```
803 Возвращает IndirectSymbols.begin()
```

<a id="sym-1929325"></a>

## llvm::MCAssembler::indirect_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 806 · function

```
indirect_symbol_iterator llvm::MCAssembler::indirect_symbol_end()
```

Возвращает результат IndirectSymbols.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–808

```
807 Возвращает IndirectSymbols.end()
```

<a id="sym-1929326"></a>

## llvm::MCAssembler::indirect_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 809 · function

```
const_indirect_symbol_iterator llvm::MCAssembler::indirect_symbol_end() const
```

Возвращает результат IndirectSymbols.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–811

```
810 Возвращает IndirectSymbols.end()
```

<a id="sym-1929327"></a>

## llvm::MCAssembler::indirect_symbol_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 813 · function

```
size_t llvm::MCAssembler::indirect_symbol_size() const
```

Возвращает результат IndirectSymbols.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–813

```
813 Возвращает IndirectSymbols.size()
```

<a id="sym-1929328"></a>

## llvm::MCAssembler::getLinkerOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 819 · function

```
std::vector<std::vector<std::string>> & llvm::MCAssembler::getLinkerOptions()
```

Границы Ctags · строки 819–821

```
820 Возвращает LinkerOptions
```

<a id="sym-1929329"></a>

## llvm::MCAssembler::getDataRegions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 830 · function

```
std::vector<DataRegionData> & llvm::MCAssembler::getDataRegions()
```

Границы Ctags · строки 830–830

```
830 Возвращает DataRegions
```

<a id="sym-1929330"></a>

## llvm::MCAssembler::data_region_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 832 · function

```
data_region_iterator llvm::MCAssembler::data_region_begin()
```

Возвращает результат DataRegions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–832

```
832 Возвращает DataRegions.begin()
```

<a id="sym-1929331"></a>

## llvm::MCAssembler::data_region_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 833 · function

```
const_data_region_iterator llvm::MCAssembler::data_region_begin() const
```

Возвращает результат DataRegions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–835

```
834 Возвращает DataRegions.begin()
```

<a id="sym-1929332"></a>

## llvm::MCAssembler::data_region_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 837 · function

```
data_region_iterator llvm::MCAssembler::data_region_end()
```

Возвращает результат DataRegions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–837

```
837 Возвращает DataRegions.end()
```

<a id="sym-1929333"></a>

## llvm::MCAssembler::data_region_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 838 · function

```
const_data_region_iterator llvm::MCAssembler::data_region_end() const
```

Возвращает результат DataRegions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–840

```
839 Возвращает DataRegions.end()
```

<a id="sym-1929334"></a>

## llvm::MCAssembler::data_region_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 842 · function

```
size_t llvm::MCAssembler::data_region_size() const
```

Возвращает результат DataRegions.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–842

```
842 Возвращает DataRegions.size()
```

<a id="sym-1929335"></a>

## llvm::MCAssembler::getLOHContainer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 851 · function

```
MCLOHContainer & llvm::MCAssembler::getLOHContainer()
```

Границы Ctags · строки 851–851

```
851 Возвращает LOHContainer
```

<a id="sym-1929336"></a>

## llvm::MCAssembler::getLOHContainer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 852 · function

```
const MCLOHContainer & llvm::MCAssembler::getLOHContainer() const
```

Границы Ctags · строки 852–854

```
853 Возвращает const_cast<MCAssembler *>(this)->getLOHContainer()
```

<a id="sym-1929337"></a>

## llvm::MCAssembler::registerSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 859 · function

```
bool llvm::MCAssembler::registerSection(MCSection & Section)
```

AST · строки 859–865

```
860 Если (Section.isRegistered())
861   Возвращает false
862 Вызывает Sections.push_back(&Section)
863 Вызывает Section.setIsRegistered(true)
864 Возвращает true
```

<a id="sym-1929338"></a>

## llvm::MCAssembler::registerSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 867 · prototype

```
void llvm::MCAssembler::registerSymbol(const MCSymbol & Symbol,bool * Created=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929339"></a>

## llvm::MCAssembler::getFileNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 869 · function

```
ArrayRef<std::string> llvm::MCAssembler::getFileNames()
```

AST · строки 869–869

```
869 Возвращает FileNames
```

<a id="sym-1929340"></a>

## llvm::MCAssembler::addFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 871 · function

```
void llvm::MCAssembler::addFileName(StringRef FileName)
```

AST · строки 871–875

```
872 Если (std::find(FileNames.begin(), FileNames.end(), FileName) == FileNames.end())
874   Вызывает FileNames.push_back(FileName)
```

<a id="sym-1929341"></a>

## llvm::MCAssembler::writeFragmentPadding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 879 · prototype

```
void llvm::MCAssembler::writeFragmentPadding(const MCFragment & F,uint64_t FSize,MCObjectWriter * OW) const
```

Комментарий исходника

```
\brief Write the necessary bundle padding to the given object writer.
Expects a fragment \p F containing instructions and its size \p FSize.
```

<a id="sym-1929342"></a>

## llvm::MCAssembler::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 884 · prototype

```
void llvm::MCAssembler::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929343"></a>

## llvm::computeBundlePadding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCAssembler.h, строка 890 · prototype

```
uint64_t llvm::computeBundlePadding(const MCAssembler & Assembler,const MCFragment * F,uint64_t FOffset,uint64_t FSize)
```

Комментарий исходника

```
\brief Compute the amount of padding required before the fragment \p F to
obey bundling restrictions, where \p FOffset is the fragment's offset in
its section and \p FSize is the fragment's size.
```

<a id="sym-1929344"></a>

## llvm::MCCodeEmitter::MCCodeEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeEmitter.h, строка 25 · prototype

```
llvm::MCCodeEmitter::MCCodeEmitter(const MCCodeEmitter &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929345"></a>

## llvm::MCCodeEmitter::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeEmitter.h, строка 26 · prototype

```
void llvm::MCCodeEmitter::operator =(const MCCodeEmitter &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929346"></a>

## llvm::MCCodeEmitter::MCCodeEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeEmitter.h, строка 29 · prototype

```
llvm::MCCodeEmitter::MCCodeEmitter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929347"></a>

## llvm::MCCodeEmitter::~MCCodeEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeEmitter.h, строка 32 · prototype

```
llvm::MCCodeEmitter::~MCCodeEmitter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929348"></a>

## llvm::MCCodeEmitter::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeEmitter.h, строка 35 · function

```
void llvm::MCCodeEmitter::reset()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1929349"></a>

## llvm::MCCodeEmitter::encodeInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeEmitter.h, строка 39 · prototype

```
void llvm::MCCodeEmitter::encodeInstruction(const MCInst & Inst,raw_ostream & OS,SmallVectorImpl<MCFixup> & Fixups,const MCSubtargetInfo & STI) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929350"></a>

## llvm::MCCodeGenInfo::initMCCodeGenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeGenInfo.h, строка 36 · prototype

```
void llvm::MCCodeGenInfo::initMCCodeGenInfo(Reloc::Model RM=Reloc::Default,CodeModel::Model CM=CodeModel::Default,CodeGenOpt::Level OL=CodeGenOpt::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929351"></a>

## llvm::MCCodeGenInfo::getRelocationModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeGenInfo.h, строка 40 · function

```
Reloc::Model llvm::MCCodeGenInfo::getRelocationModel() const
```

AST · строки 40–40

```
40 Возвращает RelocationModel
```

<a id="sym-1929352"></a>

## llvm::MCCodeGenInfo::getCodeModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeGenInfo.h, строка 42 · function

```
CodeModel::Model llvm::MCCodeGenInfo::getCodeModel() const
```

AST · строки 42–42

```
42 Возвращает CMModel
```

<a id="sym-1929353"></a>

## llvm::MCCodeGenInfo::getOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeGenInfo.h, строка 44 · function

```
CodeGenOpt::Level llvm::MCCodeGenInfo::getOptLevel() const
```

AST · строки 44–44

```
44 Возвращает OptLevel
```

<a id="sym-1929354"></a>

## llvm::MCCodeGenInfo::setOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCCodeGenInfo.h, строка 47 · function

```
void llvm::MCCodeGenInfo::setOptLevel(CodeGenOpt::Level Level)
```

Выполняет присваивание OptLevel из Level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в OptLevel значение Level
```

<a id="sym-1929355"></a>

## llvm::MCContext::MCContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 49 · prototype

```
llvm::MCContext::MCContext(const MCContext &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929356"></a>

## llvm::MCContext::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 50 · prototype

```
MCContext & llvm::MCContext::operator =(const MCContext &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929357"></a>

## llvm::MCContext::NextInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 101 · prototype

```
unsigned llvm::MCContext::NextInstance(unsigned LocalLabelVal)
```

Комментарий исходника

```
NextInstance() creates the next instance of the directional local label
for the LocalLabelVal and adds it to the map if needed.
```

<a id="sym-1929358"></a>

## llvm::MCContext::GetInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 104 · prototype

```
unsigned llvm::MCContext::GetInstance(unsigned LocalLabelVal)
```

Комментарий исходника

```
GetInstance() gets the current instance of the directional local label
for the LocalLabelVal and adds it to the map if needed.
```

<a id="sym-1929359"></a>

## llvm::MCContext::ELFSectionKey::ELFSectionKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 171 · function

```
llvm::MCContext::ELFSectionKey::ELFSectionKey(StringRef SectionName,StringRef GroupName,unsigned UniqueID)
```

AST · строки 171–174

```
173 Инициализирует — : SectionName(SectionName), GroupName(GroupName), UniqueID(UniqueID)
173 Пустое тело функции.
```

<a id="sym-1929360"></a>

## llvm::MCContext::ELFSectionKey::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 175 · function

```
bool llvm::MCContext::ELFSectionKey::operator <(const ELFSectionKey & Other) const
```

AST · строки 175–181

```
176 Если (SectionName != Other.SectionName)
177   Возвращает SectionName < Other.SectionName
178 Если (GroupName != Other.GroupName)
179   Возвращает GroupName < Other.GroupName
180 Возвращает UniqueID < Other.UniqueID
```

<a id="sym-1929361"></a>

## llvm::MCContext::COFFSectionKey::COFFSectionKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 188 · function

```
llvm::MCContext::COFFSectionKey::COFFSectionKey(StringRef SectionName,StringRef GroupName,int SelectionKey)
```

AST · строки 188–191

```
190 Инициализирует — : SectionName(SectionName), GroupName(GroupName), SelectionKey(SelectionKey)
191 Пустое тело функции.
```

<a id="sym-1929362"></a>

## llvm::MCContext::COFFSectionKey::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 192 · function

```
bool llvm::MCContext::COFFSectionKey::operator <(const COFFSectionKey & Other) const
```

AST · строки 192–198

```
193 Если (SectionName != Other.SectionName)
194   Возвращает SectionName < Other.SectionName
195 Если (GroupName != Other.GroupName)
196   Возвращает GroupName < Other.GroupName
197 Возвращает SelectionKey < Other.SelectionKey
```

<a id="sym-1929363"></a>

## llvm::MCContext::createSymbolImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 209 · prototype

```
MCSymbol * llvm::MCContext::createSymbolImpl(const StringMapEntry<bool> * Name,bool CanBeUnnamed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929364"></a>

## llvm::MCContext::createSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 211 · prototype

```
MCSymbol * llvm::MCContext::createSymbol(StringRef Name,bool AlwaysAddSuffix,bool IsTemporary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929365"></a>

## llvm::MCContext::getOrCreateDirectionalLocalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 214 · prototype

```
MCSymbol * llvm::MCContext::getOrCreateDirectionalLocalSymbol(unsigned LocalLabelVal,unsigned Instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929366"></a>

## llvm::MCContext::MCContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 218 · prototype

```
llvm::MCContext::MCContext(const MCAsmInfo * MAI,const MCRegisterInfo * MRI,const MCObjectFileInfo * MOFI,const SourceMgr * Mgr=nullptr,bool DoAutoReset=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929367"></a>

## llvm::MCContext::~MCContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 221 · prototype

```
llvm::MCContext::~MCContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929368"></a>

## llvm::MCContext::getSourceManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 223 · function

```
const SourceMgr * llvm::MCContext::getSourceManager() const
```

AST · строки 223–223

```
223 Возвращает SrcMgr
```

<a id="sym-1929369"></a>

## llvm::MCContext::getAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 225 · function

```
const MCAsmInfo * llvm::MCContext::getAsmInfo() const
```

AST · строки 225–225

```
225 Возвращает MAI
```

<a id="sym-1929370"></a>

## llvm::MCContext::getRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 227 · function

```
const MCRegisterInfo * llvm::MCContext::getRegisterInfo() const
```

AST · строки 227–227

```
227 Возвращает MRI
```

<a id="sym-1929371"></a>

## llvm::MCContext::getObjectFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 229 · function

```
const MCObjectFileInfo * llvm::MCContext::getObjectFileInfo() const
```

AST · строки 229–229

```
229 Возвращает MOFI
```

<a id="sym-1929372"></a>

## llvm::MCContext::setAllowTemporaryLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 231 · function

```
void llvm::MCContext::setAllowTemporaryLabels(bool Value)
```

Выполняет присваивание AllowTemporaryLabels из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в AllowTemporaryLabels значение Value
```

<a id="sym-1929373"></a>

## llvm::MCContext::setUseNamesOnTempLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 232 · function

```
void llvm::MCContext::setUseNamesOnTempLabels(bool Value)
```

Выполняет присваивание UseNamesOnTempLabels из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в UseNamesOnTempLabels значение Value
```

<a id="sym-1929374"></a>

## llvm::MCContext::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 239 · prototype

```
void llvm::MCContext::reset()
```

Комментарий исходника

```
reset - return object to right after construction state to prepare
to process a new module
```

<a id="sym-1929375"></a>

## llvm::MCContext::createLinkerPrivateTempSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 248 · prototype

```
MCSymbol * llvm::MCContext::createLinkerPrivateTempSymbol()
```

Комментарий исходника

```
Create and return a new linker temporary symbol with a unique but
unspecified name.
```

<a id="sym-1929376"></a>

## llvm::MCContext::createTempSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 252 · prototype

```
MCSymbol * llvm::MCContext::createTempSymbol(bool CanBeUnnamed=true)
```

Комментарий исходника

```
Create and return a new assembler temporary symbol with a unique but
unspecified name.
```

<a id="sym-1929377"></a>

## llvm::MCContext::createTempSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 254 · prototype

```
MCSymbol * llvm::MCContext::createTempSymbol(const Twine & Name,bool AlwaysAddSuffix,bool CanBeUnnamed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929378"></a>

## llvm::MCContext::createDirectionalLocalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 259 · prototype

```
MCSymbol * llvm::MCContext::createDirectionalLocalSymbol(unsigned LocalLabelVal)
```

Комментарий исходника

```
Create the definition of a directional local symbol for numbered label
(used for "1:" definitions).
```

<a id="sym-1929379"></a>

## llvm::MCContext::getDirectionalLocalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 263 · prototype

```
MCSymbol * llvm::MCContext::getDirectionalLocalSymbol(unsigned LocalLabelVal,bool Before)
```

Комментарий исходника

```
Create and return a directional local symbol for numbered label (used
for "1b" or 1f" references).
```

<a id="sym-1929380"></a>

## llvm::MCContext::getOrCreateSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 269 · prototype

```
MCSymbol * llvm::MCContext::getOrCreateSymbol(const Twine & Name)
```

Комментарий исходника

```
Lookup the symbol inside with the specified \p Name.  If it exists,
return it.  If not, create a forward reference and return it.

\param Name - The symbol name, which must be unique across all symbols.
```

<a id="sym-1929381"></a>

## llvm::MCContext::getOrCreateSectionSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 271 · prototype

```
MCSymbolELF * llvm::MCContext::getOrCreateSectionSymbol(const MCSectionELF & Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929382"></a>

## llvm::MCContext::getOrCreateFrameAllocSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 277 · prototype

```
MCSymbol * llvm::MCContext::getOrCreateFrameAllocSymbol(StringRef FuncName,unsigned Idx)
```

Комментарий исходника

```
Gets a symbol that will be defined to the final stack offset of a local
variable after codegen.

\param Idx - The index of a local variable passed to @llvm.localescape.
```

<a id="sym-1929383"></a>

## llvm::MCContext::getOrCreateParentFrameOffsetSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 279 · prototype

```
MCSymbol * llvm::MCContext::getOrCreateParentFrameOffsetSymbol(StringRef FuncName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929384"></a>

## llvm::MCContext::getOrCreateLSDASymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 281 · prototype

```
MCSymbol * llvm::MCContext::getOrCreateLSDASymbol(StringRef FuncName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929385"></a>

## llvm::MCContext::lookupSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 284 · prototype

```
MCSymbol * llvm::MCContext::lookupSymbol(const Twine & Name) const
```

Комментарий исходника

```
Get the symbol for \p Name, or null.
```

<a id="sym-1929386"></a>

## llvm::MCContext::getSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 290 · function

```
const SymbolTable & llvm::MCContext::getSymbols() const
```

Границы Ctags · строки 290–290

```
290 Возвращает Symbols
```

<a id="sym-1929387"></a>

## llvm::MCContext::getMachOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 299 · prototype

```
MCSectionMachO * llvm::MCContext::getMachOSection(StringRef Segment,StringRef Section,unsigned TypeAndAttributes,unsigned Reserved2,SectionKind K,const char * BeginSymName=nullptr)
```

Комментарий исходника

```
Return the MCSection for the specified mach-o section.  This requires
the operands to be valid.
```

<a id="sym-1929388"></a>

## llvm::MCContext::getMachOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 304 · function

```
MCSectionMachO * llvm::MCContext::getMachOSection(StringRef Segment,StringRef Section,unsigned TypeAndAttributes,SectionKind K,const char * BeginSymName=nullptr)
```

Возвращает результат getMachOSection с аргументами Segment, Section, TypeAndAttributes, 0, K, BeginSymName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–309

```
307 Возвращает getMachOSection(Segment, Section, TypeAndAttributes, 0, K, BeginSymName)
```

<a id="sym-1929389"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 311 · function

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags)
```

Возвращает результат getELFSection с аргументами Section, Type, Flags, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает getELFSection(Section, Type, Flags, nullptr)
```

<a id="sym-1929390"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 316 · function

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags,const char * BeginSymName)
```

Возвращает результат getELFSection с аргументами Section, Type, Flags, 0, "", BeginSymName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает getELFSection(Section, Type, Flags, 0, "", BeginSymName)
```

<a id="sym-1929391"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 321 · function

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags,unsigned EntrySize,StringRef Group)
```

Возвращает результат getELFSection с аргументами Section, Type, Flags, EntrySize, Group, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–325

```
324 Возвращает getELFSection(Section, Type, Flags, EntrySize, Group, nullptr)
```

<a id="sym-1929392"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 327 · function

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags,unsigned EntrySize,StringRef Group,const char * BeginSymName)
```

Возвращает результат getELFSection с аргументами Section, Type, Flags, EntrySize, Group, ~0, BeginSymName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–332

```
330 Возвращает getELFSection(Section, Type, Flags, EntrySize, Group, ~0, BeginSymName)
```

<a id="sym-1929393"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 334 · function

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags,unsigned EntrySize,StringRef Group,unsigned UniqueID)
```

Возвращает результат getELFSection с аргументами Section, Type, Flags, EntrySize, Group, UniqueID, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–339

```
337 Возвращает getELFSection(Section, Type, Flags, EntrySize, Group, UniqueID, nullptr)
```

<a id="sym-1929394"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 341 · prototype

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags,unsigned EntrySize,StringRef Group,unsigned UniqueID,const char * BeginSymName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929395"></a>

## llvm::MCContext::getELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 346 · prototype

```
MCSectionELF * llvm::MCContext::getELFSection(StringRef Section,unsigned Type,unsigned Flags,unsigned EntrySize,const MCSymbolELF * Group,unsigned UniqueID,const char * BeginSymName,const MCSectionELF * Associated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929396"></a>

## llvm::MCContext::createELFRelSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 352 · prototype

```
MCSectionELF * llvm::MCContext::createELFRelSection(StringRef Name,unsigned Type,unsigned Flags,unsigned EntrySize,const MCSymbolELF * Group,const MCSectionELF * Associated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929397"></a>

## llvm::MCContext::renameELFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 357 · prototype

```
void llvm::MCContext::renameELFSection(MCSectionELF * Section,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929398"></a>

## llvm::MCContext::createELFGroupSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 359 · prototype

```
MCSectionELF * llvm::MCContext::createELFGroupSection(const MCSymbolELF * Group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929399"></a>

## llvm::MCContext::getCOFFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 361 · prototype

```
MCSectionCOFF * llvm::MCContext::getCOFFSection(StringRef Section,unsigned Characteristics,SectionKind Kind,StringRef COMDATSymName,int Selection,const char * BeginSymName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929400"></a>

## llvm::MCContext::getCOFFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 366 · prototype

```
MCSectionCOFF * llvm::MCContext::getCOFFSection(StringRef Section,unsigned Characteristics,SectionKind Kind,const char * BeginSymName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929401"></a>

## llvm::MCContext::getCOFFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 370 · prototype

```
MCSectionCOFF * llvm::MCContext::getCOFFSection(StringRef Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929402"></a>

## llvm::MCContext::getAssociativeCOFFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 376 · prototype

```
MCSectionCOFF * llvm::MCContext::getAssociativeCOFFSection(MCSectionCOFF * Sec,const MCSymbol * KeySym)
```

Комментарий исходника

```
Gets or creates a section equivalent to Sec that is associated with the
section containing KeySym. For example, to create a debug info section
associated with an inline function, pass the normal debug info section
as Sec and the function symbol as KeySym.
```

<a id="sym-1929403"></a>

## llvm::MCContext::getCompilationDir

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 389 · function

```
StringRef llvm::MCContext::getCompilationDir() const
```

AST · строки 389–389

```
389 Возвращает CompilationDir
```

<a id="sym-1929404"></a>

## llvm::MCContext::setCompilationDir

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 393 · function

```
void llvm::MCContext::setCompilationDir(StringRef S)
```

AST · строки 393–393

```
393 Записывает в CompilationDir значение S.str()
```

<a id="sym-1929405"></a>

## llvm::MCContext::getMainFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 398 · function

```
const std::string & llvm::MCContext::getMainFileName() const
```

Границы Ctags · строки 398–398

```
398 Возвращает MainFileName
```

<a id="sym-1929406"></a>

## llvm::MCContext::setMainFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 401 · function

```
void llvm::MCContext::setMainFileName(StringRef S)
```

Выполняет присваивание MainFileName из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–401

```
401 Записывает в MainFileName значение S
```

<a id="sym-1929407"></a>

## llvm::MCContext::getDwarfFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 404 · prototype

```
unsigned llvm::MCContext::getDwarfFile(StringRef Directory,StringRef FileName,unsigned FileNumber,unsigned CUID)
```

Комментарий исходника

```
Creates an entry in the dwarf file and directory tables.
```

<a id="sym-1929408"></a>

## llvm::MCContext::isValidDwarfFileNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 407 · prototype

```
bool llvm::MCContext::isValidDwarfFileNumber(unsigned FileNumber,unsigned CUID=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929409"></a>

## llvm::MCContext::getMCDwarfLineTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 409 · function

```
const std::map<unsigned,MCDwarfLineTable> & llvm::MCContext::getMCDwarfLineTables() const
```

Границы Ctags · строки 409–411

```
410 Возвращает MCDwarfLineTablesCUMap
```

<a id="sym-1929410"></a>

## llvm::MCContext::getMCDwarfLineTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 413 · function

```
MCDwarfLineTable & llvm::MCContext::getMCDwarfLineTable(unsigned CUID)
```

Возвращает результат индексирования MCDwarfLineTablesCUMap значением CUID. Проверка допустимости индекса внутри оператора [] зависит от типа MCDwarfLineTablesCUMap.

Границы Ctags · строки 413–415

```
414 Возвращает MCDwarfLineTablesCUMap[CUID]
```

<a id="sym-1929411"></a>

## llvm::MCContext::getMCDwarfLineTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 417 · function

```
const MCDwarfLineTable & llvm::MCContext::getMCDwarfLineTable(unsigned CUID) const
```

Границы Ctags · строки 417–421

```
418 Объявляет — auto I = MCDwarfLineTablesCUMap.find(CUID);
419 Вызывает assert(I != MCDwarfLineTablesCUMap.end())
420 Возвращает I->second
```

<a id="sym-1929412"></a>

## llvm::MCContext::getMCDwarfFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 423 · function

```
const SmallVectorImpl<MCDwarfFile> & llvm::MCContext::getMCDwarfFiles(unsigned CUID=0)
```

Границы Ctags · строки 423–425

```
424 Возвращает getMCDwarfLineTable(CUID).getMCDwarfFiles()
```

<a id="sym-1929413"></a>

## llvm::MCContext::getMCDwarfDirs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 426 · function

```
const SmallVectorImpl<std::string> & llvm::MCContext::getMCDwarfDirs(unsigned CUID=0)
```

Границы Ctags · строки 426–428

```
427 Возвращает getMCDwarfLineTable(CUID).getMCDwarfDirs()
```

<a id="sym-1929414"></a>

## llvm::MCContext::hasMCLineSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 430 · function

```
bool llvm::MCContext::hasMCLineSections() const
```

AST · строки 430–435

```
431 Перебор — for (const auto &Table : MCDwarfLineTablesCUMap)
432   Если (!Table.second.getMCDwarfFiles().empty() || Table.second.getLabel())
433     Возвращает true
434 Возвращает false
```

<a id="sym-1929415"></a>

## llvm::MCContext::getDwarfCompileUnitID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 436 · function

```
unsigned llvm::MCContext::getDwarfCompileUnitID()
```

AST · строки 436–436

```
436 Возвращает DwarfCompileUnitID
```

<a id="sym-1929416"></a>

## llvm::MCContext::setDwarfCompileUnitID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 437 · function

```
void llvm::MCContext::setDwarfCompileUnitID(unsigned CUIndex)
```

Выполняет присваивание DwarfCompileUnitID из CUIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 437–439

```
438 Записывает в DwarfCompileUnitID значение CUIndex
```

<a id="sym-1929417"></a>

## llvm::MCContext::setMCLineTableCompilationDir

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 440 · function

```
void llvm::MCContext::setMCLineTableCompilationDir(unsigned CUID,StringRef CompilationDir)
```

AST · строки 440–442

```
441 Вызывает getMCDwarfLineTable(CUID).setCompilationDir(CompilationDir)
```

<a id="sym-1929418"></a>

## llvm::MCContext::setCurrentDwarfLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 448 · function

```
void llvm::MCContext::setCurrentDwarfLoc(unsigned FileNum,unsigned Line,unsigned Column,unsigned Flags,unsigned Isa,unsigned Discriminator)
```

AST · строки 448–458

```
451 Вызывает CurrentDwarfLoc.setFileNum(FileNum)
452 Вызывает CurrentDwarfLoc.setLine(Line)
453 Вызывает CurrentDwarfLoc.setColumn(Column)
454 Вызывает CurrentDwarfLoc.setFlags(Flags)
455 Вызывает CurrentDwarfLoc.setIsa(Isa)
456 Вызывает CurrentDwarfLoc.setDiscriminator(Discriminator)
457 Записывает в DwarfLocSeen значение true
```

<a id="sym-1929419"></a>

## llvm::MCContext::clearDwarfLocSeen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 459 · function

```
void llvm::MCContext::clearDwarfLocSeen()
```

Выполняет присваивание DwarfLocSeen из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 459–459

```
459 Записывает в DwarfLocSeen значение false
```

<a id="sym-1929420"></a>

## llvm::MCContext::getDwarfLocSeen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 461 · function

```
bool llvm::MCContext::getDwarfLocSeen()
```

AST · строки 461–461

```
461 Возвращает DwarfLocSeen
```

<a id="sym-1929421"></a>

## llvm::MCContext::getCurrentDwarfLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 462 · function

```
const MCDwarfLoc & llvm::MCContext::getCurrentDwarfLoc()
```

Границы Ctags · строки 462–462

```
462 Возвращает CurrentDwarfLoc
```

<a id="sym-1929422"></a>

## llvm::MCContext::getGenDwarfForAssembly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 464 · function

```
bool llvm::MCContext::getGenDwarfForAssembly()
```

AST · строки 464–464

```
464 Возвращает GenDwarfForAssembly
```

<a id="sym-1929423"></a>

## llvm::MCContext::setGenDwarfForAssembly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 465 · function

```
void llvm::MCContext::setGenDwarfForAssembly(bool Value)
```

Выполняет присваивание GenDwarfForAssembly из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в GenDwarfForAssembly значение Value
```

<a id="sym-1929424"></a>

## llvm::MCContext::getGenDwarfFileNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 466 · function

```
unsigned llvm::MCContext::getGenDwarfFileNumber()
```

AST · строки 466–466

```
466 Возвращает GenDwarfFileNumber
```

<a id="sym-1929425"></a>

## llvm::MCContext::setGenDwarfFileNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 467 · function

```
void llvm::MCContext::setGenDwarfFileNumber(unsigned FileNumber)
```

Выполняет присваивание GenDwarfFileNumber из FileNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–469

```
468 Записывает в GenDwarfFileNumber значение FileNumber
```

<a id="sym-1929426"></a>

## llvm::MCContext::getGenDwarfSectionSyms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 470 · function

```
const SetVector<MCSection * > & llvm::MCContext::getGenDwarfSectionSyms()
```

Границы Ctags · строки 470–472

```
471 Возвращает SectionsForRanges
```

<a id="sym-1929427"></a>

## llvm::MCContext::addGenDwarfSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 473 · function

```
bool llvm::MCContext::addGenDwarfSection(MCSection * Sec)
```

Возвращает результат SectionsForRanges.insert с аргументами Sec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–475

```
474 Возвращает SectionsForRanges.insert(Sec)
```

<a id="sym-1929428"></a>

## llvm::MCContext::finalizeDwarfSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 477 · prototype

```
void llvm::MCContext::finalizeDwarfSections(MCStreamer & MCOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929429"></a>

## llvm::MCContext::getMCGenDwarfLabelEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 478 · function

```
const std::vector<MCGenDwarfLabelEntry> & llvm::MCContext::getMCGenDwarfLabelEntries() const
```

Границы Ctags · строки 478–480

```
479 Возвращает MCGenDwarfLabelEntries
```

<a id="sym-1929430"></a>

## llvm::MCContext::addMCGenDwarfLabelEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 481 · function

```
void llvm::MCContext::addMCGenDwarfLabelEntry(const MCGenDwarfLabelEntry & E)
```

Передаёт управление MCGenDwarfLabelEntries.push_back с аргументами E. Сам вызов записан как отдельная инструкция.

AST · строки 481–483

```
482 Вызывает MCGenDwarfLabelEntries.push_back(E)
```

<a id="sym-1929431"></a>

## llvm::MCContext::setDwarfDebugFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 485 · function

```
void llvm::MCContext::setDwarfDebugFlags(StringRef S)
```

Выполняет присваивание DwarfDebugFlags из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–485

```
485 Записывает в DwarfDebugFlags значение S
```

<a id="sym-1929432"></a>

## llvm::MCContext::getDwarfDebugFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 486 · function

```
StringRef llvm::MCContext::getDwarfDebugFlags()
```

AST · строки 486–486

```
486 Возвращает DwarfDebugFlags
```

<a id="sym-1929433"></a>

## llvm::MCContext::setDwarfDebugProducer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 488 · function

```
void llvm::MCContext::setDwarfDebugProducer(StringRef S)
```

Выполняет присваивание DwarfDebugProducer из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 488–488

```
488 Записывает в DwarfDebugProducer значение S
```

<a id="sym-1929434"></a>

## llvm::MCContext::getDwarfDebugProducer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 489 · function

```
StringRef llvm::MCContext::getDwarfDebugProducer()
```

AST · строки 489–489

```
489 Возвращает DwarfDebugProducer
```

<a id="sym-1929435"></a>

## llvm::MCContext::setDwarfVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 491 · function

```
void llvm::MCContext::setDwarfVersion(uint16_t v)
```

Выполняет присваивание DwarfVersion из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–491

```
491 Записывает в DwarfVersion значение v
```

<a id="sym-1929436"></a>

## llvm::MCContext::getDwarfVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 492 · function

```
uint16_t llvm::MCContext::getDwarfVersion() const
```

AST · строки 492–492

```
492 Возвращает DwarfVersion
```

<a id="sym-1929437"></a>

## llvm::MCContext::getSecureLogFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 496 · function

```
char * llvm::MCContext::getSecureLogFile()
```

AST · строки 496–496

```
496 Возвращает SecureLogFile
```

<a id="sym-1929438"></a>

## llvm::MCContext::getSecureLog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 497 · function

```
raw_ostream * llvm::MCContext::getSecureLog()
```

AST · строки 497–497

```
497 Возвращает SecureLog
```

<a id="sym-1929439"></a>

## llvm::MCContext::getSecureLogUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 498 · function

```
bool llvm::MCContext::getSecureLogUsed()
```

AST · строки 498–498

```
498 Возвращает SecureLogUsed
```

<a id="sym-1929440"></a>

## llvm::MCContext::setSecureLog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 499 · function

```
void llvm::MCContext::setSecureLog(raw_ostream * Value)
```

Выполняет присваивание SecureLog из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 499–499

```
499 Записывает в SecureLog значение Value
```

<a id="sym-1929441"></a>

## llvm::MCContext::setSecureLogUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 500 · function

```
void llvm::MCContext::setSecureLogUsed(bool Value)
```

Выполняет присваивание SecureLogUsed из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 500–500

```
500 Записывает в SecureLogUsed значение Value
```

<a id="sym-1929442"></a>

## llvm::MCContext::allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 502 · function

```
void * llvm::MCContext::allocate(unsigned Size,unsigned Align=8)
```

Возвращает результат Allocator.Allocate с аргументами Size, Align. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–504

```
503 Возвращает Allocator.Allocate(Size, Align)
```

<a id="sym-1929443"></a>

## llvm::MCContext::deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 505 · function

```
void llvm::MCContext::deallocate(void * Ptr)
```

AST · строки 505–505

```
505 Пустое тело функции.
```

<a id="sym-1929444"></a>

## llvm::MCContext::reportFatalError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 510 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::MCContext::reportFatalError(SMLoc L,const Twine & Msg) const
```

Комментарий исходника

```
Unrecoverable error has occurred. Display the best diagnostic we can
and bail via exit(1). For now, most MC backend errors are unrecoverable.
FIXME: We should really do something about that.
```

<a id="sym-1929445"></a>

## operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 540 · function

```
void * operator new(size_t Bytes,llvm::MCContext & C,size_t Alignment=8)
```

Возвращает результат C.allocate с аргументами Bytes, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает C.allocate(Bytes, Alignment)
```

<a id="sym-1929446"></a>

## operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 550 · function

```
void operator delete(void * Ptr,llvm::MCContext & C,size_t)
```

Передаёт управление C.deallocate с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает C.deallocate(Ptr)
```

<a id="sym-1929447"></a>

## operator new[]

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 574 · function

```
void * operator new[](size_t Bytes,llvm::MCContext & C,size_t Alignment=8)
```

Возвращает результат C.allocate с аргументами Bytes, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает C.allocate(Bytes, Alignment)
```

<a id="sym-1929448"></a>

## operator delete[]

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCContext.h, строка 585 · function

```
void operator delete[](void * Ptr,llvm::MCContext & C)
```

Передаёт управление C.deallocate с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 585–587

```
586 Вызывает C.deallocate(Ptr)
```

<a id="sym-1929449"></a>

## llvm::MCDisassembler::MCDisassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 56 · function

```
llvm::MCDisassembler::MCDisassembler(const MCSubtargetInfo & STI,MCContext & Ctx)
```

AST · строки 56–57

```
57 Инициализирует — : Ctx(Ctx), STI(STI), Symbolizer(), CommentStream(nullptr)
57 Пустое тело функции.
```

<a id="sym-1929450"></a>

## llvm::MCDisassembler::~MCDisassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 59 · prototype

```
llvm::MCDisassembler::~MCDisassembler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929451"></a>

## llvm::MCDisassembler::getInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 76 · prototype

```
DecodeStatus llvm::MCDisassembler::getInstruction(MCInst & Instr,uint64_t & Size,ArrayRef<uint8_t> Bytes,uint64_t Address,raw_ostream & VStream,raw_ostream & CStream) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929452"></a>

## llvm::MCDisassembler::tryAddingSymbolicOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 91 · prototype

```
bool llvm::MCDisassembler::tryAddingSymbolicOperand(MCInst & Inst,int64_t Value,uint64_t Address,bool IsBranch,uint64_t Offset,uint64_t InstSize) const
```

Комментарий исходника

```
Helpers around MCSymbolizer
```

<a id="sym-1929453"></a>

## llvm::MCDisassembler::tryAddingPcLoadReferenceComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 96 · prototype

```
void llvm::MCDisassembler::tryAddingPcLoadReferenceComment(int64_t Value,uint64_t Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929454"></a>

## llvm::MCDisassembler::setSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 100 · prototype

```
void llvm::MCDisassembler::setSymbolizer(std::unique_ptr<MCSymbolizer> Symzer)
```

Комментарий исходника

```
Set \p Symzer as the current symbolizer.
This takes ownership of \p Symzer, and deletes the previously set one.
```

<a id="sym-1929455"></a>

## llvm::MCDisassembler::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 102 · function

```
MCContext & llvm::MCDisassembler::getContext() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Ctx
```

<a id="sym-1929456"></a>

## llvm::MCDisassembler::getSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDisassembler.h, строка 104 · function

```
const MCSubtargetInfo & llvm::MCDisassembler::getSubtargetInfo() const
```

Границы Ctags · строки 104–104

```
104 Возвращает STI
```

<a id="sym-1929457"></a>

## llvm::MCDwarfLoc::MCDwarfLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 76 · function

```
llvm::MCDwarfLoc::MCDwarfLoc(unsigned fileNum,unsigned line,unsigned column,unsigned flags,unsigned isa,unsigned discriminator)
```

AST · строки 76–79

```
78 Инициализирует — : FileNum(fileNum), Line(line), Column(column), Flags(flags), Isa(isa), Discriminator(discriminator)
79 Пустое тело функции.
```

<a id="sym-1929458"></a>

## llvm::MCDwarfLoc::getFileNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 86 · function

```
unsigned llvm::MCDwarfLoc::getFileNum() const
```

AST · строки 86–86

```
86 Возвращает FileNum
```

<a id="sym-1929459"></a>

## llvm::MCDwarfLoc::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 89 · function

```
unsigned llvm::MCDwarfLoc::getLine() const
```

AST · строки 89–89

```
89 Возвращает Line
```

<a id="sym-1929460"></a>

## llvm::MCDwarfLoc::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 92 · function

```
unsigned llvm::MCDwarfLoc::getColumn() const
```

AST · строки 92–92

```
92 Возвращает Column
```

<a id="sym-1929461"></a>

## llvm::MCDwarfLoc::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 95 · function

```
unsigned llvm::MCDwarfLoc::getFlags() const
```

AST · строки 95–95

```
95 Возвращает Flags
```

<a id="sym-1929462"></a>

## llvm::MCDwarfLoc::getIsa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 98 · function

```
unsigned llvm::MCDwarfLoc::getIsa() const
```

AST · строки 98–98

```
98 Возвращает Isa
```

<a id="sym-1929463"></a>

## llvm::MCDwarfLoc::getDiscriminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 101 · function

```
unsigned llvm::MCDwarfLoc::getDiscriminator() const
```

AST · строки 101–101

```
101 Возвращает Discriminator
```

<a id="sym-1929464"></a>

## llvm::MCDwarfLoc::setFileNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 104 · function

```
void llvm::MCDwarfLoc::setFileNum(unsigned fileNum)
```

Выполняет присваивание FileNum из fileNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в FileNum значение fileNum
```

<a id="sym-1929465"></a>

## llvm::MCDwarfLoc::setLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 107 · function

```
void llvm::MCDwarfLoc::setLine(unsigned line)
```

Выполняет присваивание Line из line. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в Line значение line
```

<a id="sym-1929466"></a>

## llvm::MCDwarfLoc::setColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 110 · function

```
void llvm::MCDwarfLoc::setColumn(unsigned column)
```

AST · строки 110–113

```
111 Вызывает assert(column <= UINT16_MAX)
112 Записывает в Column значение column
```

<a id="sym-1929467"></a>

## llvm::MCDwarfLoc::setFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 116 · function

```
void llvm::MCDwarfLoc::setFlags(unsigned flags)
```

AST · строки 116–119

```
117 Вызывает assert(flags <= UINT8_MAX)
118 Записывает в Flags значение flags
```

<a id="sym-1929468"></a>

## llvm::MCDwarfLoc::setIsa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 122 · function

```
void llvm::MCDwarfLoc::setIsa(unsigned isa)
```

AST · строки 122–125

```
123 Вызывает assert(isa <= UINT8_MAX)
124 Записывает в Isa значение isa
```

<a id="sym-1929469"></a>

## llvm::MCDwarfLoc::setDiscriminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 128 · function

```
void llvm::MCDwarfLoc::setDiscriminator(unsigned discriminator)
```

Выполняет присваивание Discriminator из discriminator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–130

```
129 Записывает в Discriminator значение discriminator
```

<a id="sym-1929470"></a>

## llvm::MCLineEntry::MCLineEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 147 · function

```
llvm::MCLineEntry::MCLineEntry(MCSymbol * label,const MCDwarfLoc loc)
```

AST · строки 147–148

```
148 Инициализирует — : MCDwarfLoc(loc), Label(label)
148 Пустое тело функции.
```

<a id="sym-1929471"></a>

## llvm::MCLineEntry::getLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 150 · function

```
MCSymbol * llvm::MCLineEntry::getLabel() const
```

AST · строки 150–150

```
150 Возвращает Label
```

<a id="sym-1929472"></a>

## llvm::MCLineEntry::Make

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 155 · prototype

```
void llvm::MCLineEntry::Make(MCObjectStreamer * MCOS,MCSection * Section)
```

Комментарий исходника

```
This is called when an instruction is assembled into the specified
section and if there is information from the last .loc directive that
has yet to have a line entry made for it is made.
```

<a id="sym-1929473"></a>

## llvm::MCLineSection::addLineEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 165 · function

```
void llvm::MCLineSection::addLineEntry(const MCLineEntry & LineEntry,MCSection * Sec)
```

AST · строки 165–167

```
166 Вызывает MCLineDivisions[Sec].push_back(LineEntry)
```

<a id="sym-1929474"></a>

## llvm::MCLineSection::getMCLineEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 180 · function

```
const MCLineDivisionMap & llvm::MCLineSection::getMCLineEntries() const
```

Границы Ctags · строки 180–182

```
181 Возвращает MCLineDivisions
```

<a id="sym-1929475"></a>

## llvm::MCDwarfLineTableHeader::MCDwarfLineTableHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 192 · function

```
llvm::MCDwarfLineTableHeader::MCDwarfLineTableHeader()
```

AST · строки 192–192

```
192 Инициализирует — : Label(nullptr)
192 Пустое тело функции.
```

<a id="sym-1929476"></a>

## llvm::MCDwarfLineTableHeader::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 193 · prototype

```
unsigned llvm::MCDwarfLineTableHeader::getFile(StringRef & Directory,StringRef & FileName,unsigned FileNumber=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929477"></a>

## llvm::MCDwarfLineTableHeader::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 195 · prototype

```
std::pair<MCSymbol *,MCSymbol * > llvm::MCDwarfLineTableHeader::Emit(MCStreamer * MCOS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929478"></a>

## llvm::MCDwarfLineTableHeader::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 197 · prototype

```
std::pair<MCSymbol *,MCSymbol * > llvm::MCDwarfLineTableHeader::Emit(MCStreamer * MCOS,ArrayRef<char> SpecialOpcodeLengths) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929479"></a>

## llvm::MCDwarfDwoLineTable::setCompilationDir

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 203 · function

```
void llvm::MCDwarfDwoLineTable::setCompilationDir(StringRef CompilationDir)
```

Выполняет присваивание Header.CompilationDir из CompilationDir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–205

```
204 Записывает в Header.CompilationDir значение CompilationDir
```

<a id="sym-1929480"></a>

## llvm::MCDwarfDwoLineTable::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 206 · function

```
unsigned llvm::MCDwarfDwoLineTable::getFile(StringRef Directory,StringRef FileName)
```

Возвращает результат Header.getFile с аргументами Directory, FileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает Header.getFile(Directory, FileName)
```

<a id="sym-1929481"></a>

## llvm::MCDwarfDwoLineTable::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 209 · prototype

```
void llvm::MCDwarfDwoLineTable::Emit(MCStreamer & MCOS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929482"></a>

## llvm::MCDwarfLineTable::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 218 · prototype

```
void llvm::MCDwarfLineTable::Emit(MCObjectStreamer * MCOS)
```

Комментарий исходника

```
This emits the Dwarf file and the line tables for all Compile Units.
```

<a id="sym-1929483"></a>

## llvm::MCDwarfLineTable::EmitCU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 221 · prototype

```
void llvm::MCDwarfLineTable::EmitCU(MCObjectStreamer * MCOS) const
```

Комментарий исходника

```
This emits the Dwarf file and the line tables for a given Compile Unit.
```

<a id="sym-1929484"></a>

## llvm::MCDwarfLineTable::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 223 · prototype

```
unsigned llvm::MCDwarfLineTable::getFile(StringRef & Directory,StringRef & FileName,unsigned FileNumber=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929485"></a>

## llvm::MCDwarfLineTable::getLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 226 · function

```
MCSymbol * llvm::MCDwarfLineTable::getLabel() const
```

AST · строки 226–228

```
227 Возвращает Header.Label
```

<a id="sym-1929486"></a>

## llvm::MCDwarfLineTable::setLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 230 · function

```
void llvm::MCDwarfLineTable::setLabel(MCSymbol * Label)
```

Выполняет присваивание Header.Label из Label. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–232

```
231 Записывает в Header.Label значение Label
```

<a id="sym-1929487"></a>

## llvm::MCDwarfLineTable::setCompilationDir

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 234 · function

```
void llvm::MCDwarfLineTable::setCompilationDir(StringRef CompilationDir)
```

Выполняет присваивание Header.CompilationDir из CompilationDir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–236

```
235 Записывает в Header.CompilationDir значение CompilationDir
```

<a id="sym-1929488"></a>

## llvm::MCDwarfLineTable::getMCDwarfDirs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 238 · function

```
const SmallVectorImpl<std::string> & llvm::MCDwarfLineTable::getMCDwarfDirs() const
```

Границы Ctags · строки 238–240

```
239 Возвращает Header.MCDwarfDirs
```

<a id="sym-1929489"></a>

## llvm::MCDwarfLineTable::getMCDwarfDirs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 242 · function

```
SmallVectorImpl<std::string> & llvm::MCDwarfLineTable::getMCDwarfDirs()
```

Границы Ctags · строки 242–244

```
243 Возвращает Header.MCDwarfDirs
```

<a id="sym-1929490"></a>

## llvm::MCDwarfLineTable::getMCDwarfFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 246 · function

```
const SmallVectorImpl<MCDwarfFile> & llvm::MCDwarfLineTable::getMCDwarfFiles() const
```

Границы Ctags · строки 246–248

```
247 Возвращает Header.MCDwarfFiles
```

<a id="sym-1929491"></a>

## llvm::MCDwarfLineTable::getMCDwarfFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 250 · function

```
SmallVectorImpl<MCDwarfFile> & llvm::MCDwarfLineTable::getMCDwarfFiles()
```

Границы Ctags · строки 250–252

```
251 Возвращает Header.MCDwarfFiles
```

<a id="sym-1929492"></a>

## llvm::MCDwarfLineTable::getMCLineSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 254 · function

```
const MCLineSection & llvm::MCDwarfLineTable::getMCLineSections() const
```

Границы Ctags · строки 254–256

```
255 Возвращает MCLineSections
```

<a id="sym-1929493"></a>

## llvm::MCDwarfLineTable::getMCLineSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 257 · function

```
MCLineSection & llvm::MCDwarfLineTable::getMCLineSections()
```

Границы Ctags · строки 257–259

```
258 Возвращает MCLineSections
```

<a id="sym-1929494"></a>

## llvm::MCDwarfLineAddr::Encode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 265 · prototype

```
void llvm::MCDwarfLineAddr::Encode(MCContext & Context,int64_t LineDelta,uint64_t AddrDelta,raw_ostream & OS)
```

Комментарий исходника

```
Utility function to encode a Dwarf pair of LineDelta and AddrDeltas.
```

<a id="sym-1929495"></a>

## llvm::MCDwarfLineAddr::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 269 · prototype

```
void llvm::MCDwarfLineAddr::Emit(MCStreamer * MCOS,int64_t LineDelta,uint64_t AddrDelta)
```

Комментарий исходника

```
Utility function to emit the encoding to a streamer.
```

<a id="sym-1929496"></a>

## llvm::MCGenDwarfInfo::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 278 · prototype

```
void llvm::MCGenDwarfInfo::Emit(MCStreamer * MCOS)
```

Комментарий исходника

```

When generating dwarf for assembly source files this emits the Dwarf
sections.
```

<a id="sym-1929497"></a>

## llvm::MCGenDwarfLabelEntry::MCGenDwarfLabelEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 295 · function

```
llvm::MCGenDwarfLabelEntry::MCGenDwarfLabelEntry(StringRef name,unsigned fileNumber,unsigned lineNumber,MCSymbol * label)
```

AST · строки 295–298

```
297 Инициализирует — : Name(name), FileNumber(fileNumber), LineNumber(lineNumber), Label(label)
298 Пустое тело функции.
```

<a id="sym-1929498"></a>

## llvm::MCGenDwarfLabelEntry::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 300 · function

```
StringRef llvm::MCGenDwarfLabelEntry::getName() const
```

AST · строки 300–300

```
300 Возвращает Name
```

<a id="sym-1929499"></a>

## llvm::MCGenDwarfLabelEntry::getFileNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 301 · function

```
unsigned llvm::MCGenDwarfLabelEntry::getFileNumber() const
```

AST · строки 301–301

```
301 Возвращает FileNumber
```

<a id="sym-1929500"></a>

## llvm::MCGenDwarfLabelEntry::getLineNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 302 · function

```
unsigned llvm::MCGenDwarfLabelEntry::getLineNumber() const
```

AST · строки 302–302

```
302 Возвращает LineNumber
```

<a id="sym-1929501"></a>

## llvm::MCGenDwarfLabelEntry::getLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 303 · function

```
MCSymbol * llvm::MCGenDwarfLabelEntry::getLabel() const
```

AST · строки 303–303

```
303 Возвращает Label
```

<a id="sym-1929502"></a>

## llvm::MCGenDwarfLabelEntry::Make

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 307 · prototype

```
void llvm::MCGenDwarfLabelEntry::Make(MCSymbol * Symbol,MCStreamer * MCOS,SourceMgr & SrcMgr,SMLoc & Loc)
```

Комментарий исходника

```
This is called when label is created when we are generating dwarf for
assembly source files.
```

<a id="sym-1929503"></a>

## llvm::MCCFIInstruction::MCCFIInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 340 · function

```
llvm::MCCFIInstruction::MCCFIInstruction(OpType Op,MCSymbol * L,unsigned R,int O,StringRef V)
```

AST · строки 340–344

```
341 Инициализирует — : Operation(Op), Label(L), Register(R), Offset(O), Values(V.begin(), V.end())
343 Вызывает assert(Op != OpRegister)
```

<a id="sym-1929504"></a>

## llvm::MCCFIInstruction::MCCFIInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 346 · function

```
llvm::MCCFIInstruction::MCCFIInstruction(OpType Op,MCSymbol * L,unsigned R1,unsigned R2)
```

AST · строки 346–349

```
347 Инициализирует — : Operation(Op), Label(L), Register(R1), Register2(R2)
348 Вызывает assert(Op == OpRegister)
```

<a id="sym-1929505"></a>

## llvm::MCCFIInstruction::createDefCfa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 354 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createDefCfa(MCSymbol * L,unsigned Register,int Offset)
```

Возвращает результат MCCFIInstruction с аргументами OpDefCfa, L, Register, -Offset, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает MCCFIInstruction(OpDefCfa, L, Register, -Offset, "")
```

<a id="sym-1929506"></a>

## llvm::MCCFIInstruction::createDefCfaRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 361 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createDefCfaRegister(MCSymbol * L,unsigned Register)
```

Возвращает результат MCCFIInstruction с аргументами OpDefCfaRegister, L, Register, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–363

```
362 Возвращает MCCFIInstruction(OpDefCfaRegister, L, Register, 0, "")
```

<a id="sym-1929507"></a>

## llvm::MCCFIInstruction::createDefCfaOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 368 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createDefCfaOffset(MCSymbol * L,int Offset)
```

Возвращает результат MCCFIInstruction с аргументами OpDefCfaOffset, L, 0, -Offset, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–370

```
369 Возвращает MCCFIInstruction(OpDefCfaOffset, L, 0, -Offset, "")
```

<a id="sym-1929508"></a>

## llvm::MCCFIInstruction::createAdjustCfaOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 375 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createAdjustCfaOffset(MCSymbol * L,int Adjustment)
```

Возвращает результат MCCFIInstruction с аргументами OpAdjustCfaOffset, L, 0, Adjustment, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–377

```
376 Возвращает MCCFIInstruction(OpAdjustCfaOffset, L, 0, Adjustment, "")
```

<a id="sym-1929509"></a>

## llvm::MCCFIInstruction::createOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 381 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createOffset(MCSymbol * L,unsigned Register,int Offset)
```

Возвращает результат MCCFIInstruction с аргументами OpOffset, L, Register, Offset, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает MCCFIInstruction(OpOffset, L, Register, Offset, "")
```

<a id="sym-1929510"></a>

## llvm::MCCFIInstruction::createRelOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 389 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createRelOffset(MCSymbol * L,unsigned Register,int Offset)
```

Возвращает результат MCCFIInstruction с аргументами OpRelOffset, L, Register, Offset, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает MCCFIInstruction(OpRelOffset, L, Register, Offset, "")
```

<a id="sym-1929511"></a>

## llvm::MCCFIInstruction::createRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 396 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createRegister(MCSymbol * L,unsigned Register1,unsigned Register2)
```

Возвращает результат MCCFIInstruction с аргументами OpRegister, L, Register1, Register2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает MCCFIInstruction(OpRegister, L, Register1, Register2)
```

<a id="sym-1929512"></a>

## llvm::MCCFIInstruction::createWindowSave

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 402 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createWindowSave(MCSymbol * L)
```

Возвращает результат MCCFIInstruction с аргументами OpWindowSave, L, 0, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–404

```
403 Возвращает MCCFIInstruction(OpWindowSave, L, 0, 0, "")
```

<a id="sym-1929513"></a>

## llvm::MCCFIInstruction::createRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 409 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createRestore(MCSymbol * L,unsigned Register)
```

Возвращает результат MCCFIInstruction с аргументами OpRestore, L, Register, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–411

```
410 Возвращает MCCFIInstruction(OpRestore, L, Register, 0, "")
```

<a id="sym-1929514"></a>

## llvm::MCCFIInstruction::createUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 415 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createUndefined(MCSymbol * L,unsigned Register)
```

Возвращает результат MCCFIInstruction с аргументами OpUndefined, L, Register, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–417

```
416 Возвращает MCCFIInstruction(OpUndefined, L, Register, 0, "")
```

<a id="sym-1929515"></a>

## llvm::MCCFIInstruction::createSameValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 421 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createSameValue(MCSymbol * L,unsigned Register)
```

Возвращает результат MCCFIInstruction с аргументами OpSameValue, L, Register, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–423

```
422 Возвращает MCCFIInstruction(OpSameValue, L, Register, 0, "")
```

<a id="sym-1929516"></a>

## llvm::MCCFIInstruction::createRememberState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 426 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createRememberState(MCSymbol * L)
```

Возвращает результат MCCFIInstruction с аргументами OpRememberState, L, 0, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–428

```
427 Возвращает MCCFIInstruction(OpRememberState, L, 0, 0, "")
```

<a id="sym-1929517"></a>

## llvm::MCCFIInstruction::createRestoreState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 431 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createRestoreState(MCSymbol * L)
```

Возвращает результат MCCFIInstruction с аргументами OpRestoreState, L, 0, 0, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–433

```
432 Возвращает MCCFIInstruction(OpRestoreState, L, 0, 0, "")
```

<a id="sym-1929518"></a>

## llvm::MCCFIInstruction::createEscape

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 437 · function

```
MCCFIInstruction llvm::MCCFIInstruction::createEscape(MCSymbol * L,StringRef Vals)
```

Возвращает результат MCCFIInstruction с аргументами OpEscape, L, 0, 0, Vals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–439

```
438 Возвращает MCCFIInstruction(OpEscape, L, 0, 0, Vals)
```

<a id="sym-1929519"></a>

## llvm::MCCFIInstruction::getOperation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 441 · function

```
OpType llvm::MCCFIInstruction::getOperation() const
```

AST · строки 441–441

```
441 Возвращает Operation
```

<a id="sym-1929520"></a>

## llvm::MCCFIInstruction::getLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 442 · function

```
MCSymbol * llvm::MCCFIInstruction::getLabel() const
```

AST · строки 442–442

```
442 Возвращает Label
```

<a id="sym-1929521"></a>

## llvm::MCCFIInstruction::getRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 444 · function

```
unsigned llvm::MCCFIInstruction::getRegister() const
```

AST · строки 444–450

```
445 Вызывает assert(Operation == OpDefCfa || Operation == OpOffset || Operation == OpRestore || Operation == OpUndefined || Operation == OpSameValue || Operation == OpDefCfaRegister || Operation == OpRelOffset || Operation == OpRegister)
449 Возвращает Register
```

<a id="sym-1929522"></a>

## llvm::MCCFIInstruction::getRegister2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 452 · function

```
unsigned llvm::MCCFIInstruction::getRegister2() const
```

AST · строки 452–455

```
453 Вызывает assert(Operation == OpRegister)
454 Возвращает Register2
```

<a id="sym-1929523"></a>

## llvm::MCCFIInstruction::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 457 · function

```
int llvm::MCCFIInstruction::getOffset() const
```

AST · строки 457–462

```
458 Вызывает assert(Operation == OpDefCfa || Operation == OpOffset || Operation == OpRelOffset || Operation == OpDefCfaOffset || Operation == OpAdjustCfaOffset)
461 Возвращает Offset
```

<a id="sym-1929524"></a>

## llvm::MCCFIInstruction::getValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 464 · function

```
StringRef llvm::MCCFIInstruction::getValues() const
```

AST · строки 464–467

```
465 Вызывает assert(Operation == OpEscape)
466 Возвращает StringRef(&Values[0], Values.size())
```

<a id="sym-1929525"></a>

## llvm::MCDwarfFrameInfo::MCDwarfFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 471 · function

```
llvm::MCDwarfFrameInfo::MCDwarfFrameInfo()
```

AST · строки 471–475

```
472 Инициализирует — : Begin(nullptr), End(nullptr), Personality(nullptr), Lsda(nullptr), Instructions(), CurrentCfaRegister(0), PersonalityEncoding(), LsdaEncoding(0), CompactUnwindEncoding(0), IsSignalFrame(false), IsSimple(false)
475 Пустое тело функции.
```

<a id="sym-1929526"></a>

## llvm::MCDwarfFrameEmitter::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 494 · prototype

```
void llvm::MCDwarfFrameEmitter::Emit(MCObjectStreamer & streamer,MCAsmBackend * MAB,bool isEH)
```

Комментарий исходника

```

This emits the frame info section.
```

<a id="sym-1929527"></a>

## llvm::MCDwarfFrameEmitter::EmitAdvanceLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 495 · prototype

```
void llvm::MCDwarfFrameEmitter::EmitAdvanceLoc(MCObjectStreamer & Streamer,uint64_t AddrDelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929528"></a>

## llvm::MCDwarfFrameEmitter::EncodeAdvanceLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCDwarf.h, строка 496 · prototype

```
void llvm::MCDwarfFrameEmitter::EncodeAdvanceLoc(MCContext & Context,uint64_t AddrDelta,raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929529"></a>

## llvm::ELFRelocationEntry::ELFRelocationEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 34 · function

```
llvm::ELFRelocationEntry::ELFRelocationEntry(uint64_t Offset,const MCSymbolELF * Symbol,unsigned Type,uint64_t Addend)
```

AST · строки 34–36

```
36 Инициализирует — : Offset(Offset), Symbol(Symbol), Type(Type), Addend(Addend)
36 Пустое тело функции.
```

<a id="sym-1929530"></a>

## llvm::MCELFObjectTargetWriter::MCELFObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 48 · prototype

```
llvm::MCELFObjectTargetWriter::MCELFObjectTargetWriter(bool Is64Bit_,uint8_t OSABI_,uint16_t EMachine_,bool HasRelocationAddend,bool IsN64=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929531"></a>

## llvm::MCELFObjectTargetWriter::getOSABI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 53 · function

```
uint8_t llvm::MCELFObjectTargetWriter::getOSABI(Triple::OSType OSType)
```

AST · строки 53–65

```
54 Выбор ветви — switch (OSType)
55   Ветка Triple::CloudABI
56     Возвращает ELF::ELFOSABI_CLOUDABI
57   Ветка Triple::PS4
58   Ветка Triple::FreeBSD
59     Возвращает ELF::ELFOSABI_FREEBSD
60   Ветка Triple::Linux
61     Возвращает ELF::ELFOSABI_LINUX
62   Ветка default
63     Возвращает ELF::ELFOSABI_NONE
```

<a id="sym-1929532"></a>

## llvm::MCELFObjectTargetWriter::~MCELFObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 67 · function

```
llvm::MCELFObjectTargetWriter::~MCELFObjectTargetWriter()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1929533"></a>

## llvm::MCELFObjectTargetWriter::GetRelocType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 69 · prototype

```
unsigned llvm::MCELFObjectTargetWriter::GetRelocType(const MCValue & Target,const MCFixup & Fixup,bool IsPCRel) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929534"></a>

## llvm::MCELFObjectTargetWriter::needsRelocateWithSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 72 · prototype

```
bool llvm::MCELFObjectTargetWriter::needsRelocateWithSymbol(const MCSymbol & Sym,unsigned Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929535"></a>

## llvm::MCELFObjectTargetWriter::sortRelocs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 75 · prototype

```
void llvm::MCELFObjectTargetWriter::sortRelocs(const MCAssembler & Asm,std::vector<ELFRelocationEntry> & Relocs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929536"></a>

## llvm::MCELFObjectTargetWriter::getOSABI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 80 · function

```
uint8_t llvm::MCELFObjectTargetWriter::getOSABI() const
```

AST · строки 80–80

```
80 Возвращает OSABI
```

<a id="sym-1929537"></a>

## llvm::MCELFObjectTargetWriter::getEMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 81 · function

```
uint16_t llvm::MCELFObjectTargetWriter::getEMachine() const
```

AST · строки 81–81

```
81 Возвращает EMachine
```

<a id="sym-1929538"></a>

## llvm::MCELFObjectTargetWriter::hasRelocationAddend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 82 · function

```
bool llvm::MCELFObjectTargetWriter::hasRelocationAddend() const
```

AST · строки 82–82

```
82 Возвращает HasRelocationAddend
```

<a id="sym-1929539"></a>

## llvm::MCELFObjectTargetWriter::is64Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 83 · function

```
bool llvm::MCELFObjectTargetWriter::is64Bit() const
```

AST · строки 83–83

```
83 Возвращает Is64Bit
```

<a id="sym-1929540"></a>

## llvm::MCELFObjectTargetWriter::isN64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 84 · function

```
bool llvm::MCELFObjectTargetWriter::isN64() const
```

AST · строки 84–84

```
84 Возвращает IsN64
```

<a id="sym-1929541"></a>

## llvm::MCELFObjectTargetWriter::getRType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 99 · function

```
uint8_t llvm::MCELFObjectTargetWriter::getRType(uint32_t Type) const
```

AST · строки 99–101

```
100 Возвращает (unsigned)((Type >> R_TYPE_SHIFT) & 0xff)
```

<a id="sym-1929542"></a>

## llvm::MCELFObjectTargetWriter::getRType2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 102 · function

```
uint8_t llvm::MCELFObjectTargetWriter::getRType2(uint32_t Type) const
```

AST · строки 102–104

```
103 Возвращает (unsigned)((Type >> R_TYPE2_SHIFT) & 0xff)
```

<a id="sym-1929543"></a>

## llvm::MCELFObjectTargetWriter::getRType3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 105 · function

```
uint8_t llvm::MCELFObjectTargetWriter::getRType3(uint32_t Type) const
```

AST · строки 105–107

```
106 Возвращает (unsigned)((Type >> R_TYPE3_SHIFT) & 0xff)
```

<a id="sym-1929544"></a>

## llvm::MCELFObjectTargetWriter::getRSsym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 108 · function

```
uint8_t llvm::MCELFObjectTargetWriter::getRSsym(uint32_t Type) const
```

AST · строки 108–110

```
109 Возвращает (unsigned)((Type >> R_SSYM_SHIFT) & 0xff)
```

<a id="sym-1929545"></a>

## llvm::MCELFObjectTargetWriter::setRType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 113 · function

```
unsigned llvm::MCELFObjectTargetWriter::setRType(unsigned Value,unsigned Type) const
```

AST · строки 113–115

```
114 Возвращает ((Type & R_TYPE_MASK) | ((Value & 0xff) << R_TYPE_SHIFT))
```

<a id="sym-1929546"></a>

## llvm::MCELFObjectTargetWriter::setRType2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 116 · function

```
unsigned llvm::MCELFObjectTargetWriter::setRType2(unsigned Value,unsigned Type) const
```

AST · строки 116–118

```
117 Возвращает (Type & R_TYPE2_MASK) | ((Value & 0xff) << R_TYPE2_SHIFT)
```

<a id="sym-1929547"></a>

## llvm::MCELFObjectTargetWriter::setRType3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 119 · function

```
unsigned llvm::MCELFObjectTargetWriter::setRType3(unsigned Value,unsigned Type) const
```

AST · строки 119–121

```
120 Возвращает (Type & R_TYPE3_MASK) | ((Value & 0xff) << R_TYPE3_SHIFT)
```

<a id="sym-1929548"></a>

## llvm::MCELFObjectTargetWriter::setRSsym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 122 · function

```
unsigned llvm::MCELFObjectTargetWriter::setRSsym(unsigned Value,unsigned Type) const
```

AST · строки 122–124

```
123 Возвращает (Type & R_SSYM_MASK) | ((Value & 0xff) << R_SSYM_SHIFT)
```

<a id="sym-1929549"></a>

## llvm::createELFObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFObjectWriter.h, строка 132 · prototype

```
MCObjectWriter * llvm::createELFObjectWriter(MCELFObjectTargetWriter * MOTW,raw_pwrite_stream & OS,bool IsLittleEndian)
```

Комментарий исходника

```
\brief Construct a new ELF writer instance.

\param MOTW - The target specific ELF writer subclass.
\param OS - The stream to write to.
\returns The constructed object writer.
```

<a id="sym-1929550"></a>

## llvm::MCELFStreamer::MCELFStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 30 · function

```
llvm::MCELFStreamer::MCELFStreamer(MCContext & Context,MCAsmBackend & TAB,raw_pwrite_stream & OS,MCCodeEmitter * Emitter)
```

AST · строки 30–32

```
32 Инициализирует — : MCObjectStreamer(Context, TAB, OS, Emitter), SeenIdent(false)
32 Пустое тело функции.
```

<a id="sym-1929551"></a>

## llvm::MCELFStreamer::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 37 · function

```
void llvm::MCELFStreamer::reset()
```

AST · строки 37–42

```
38 Записывает в SeenIdent значение false
39 Вызывает LocalCommons.clear()
40 Вызывает BundleGroups.clear()
41 Вызывает MCObjectStreamer::reset()
```

<a id="sym-1929552"></a>

## llvm::MCELFStreamer::InitSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 47 · prototype

```
void llvm::MCELFStreamer::InitSections(bool NoExecStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929553"></a>

## llvm::MCELFStreamer::ChangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 48 · prototype

```
void llvm::MCELFStreamer::ChangeSection(MCSection * Section,const MCExpr * Subsection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929554"></a>

## llvm::MCELFStreamer::EmitLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 49 · prototype

```
void llvm::MCELFStreamer::EmitLabel(MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929555"></a>

## llvm::MCELFStreamer::EmitAssemblerFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 50 · prototype

```
void llvm::MCELFStreamer::EmitAssemblerFlag(MCAssemblerFlag Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929556"></a>

## llvm::MCELFStreamer::EmitThumbFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 51 · prototype

```
void llvm::MCELFStreamer::EmitThumbFunc(MCSymbol * Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929557"></a>

## llvm::MCELFStreamer::EmitWeakReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 52 · prototype

```
void llvm::MCELFStreamer::EmitWeakReference(MCSymbol * Alias,const MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929558"></a>

## llvm::MCELFStreamer::EmitSymbolAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 53 · prototype

```
bool llvm::MCELFStreamer::EmitSymbolAttribute(MCSymbol * Symbol,MCSymbolAttr Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929559"></a>

## llvm::MCELFStreamer::EmitSymbolDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 54 · prototype

```
void llvm::MCELFStreamer::EmitSymbolDesc(MCSymbol * Symbol,unsigned DescValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929560"></a>

## llvm::MCELFStreamer::EmitCommonSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 55 · prototype

```
void llvm::MCELFStreamer::EmitCommonSymbol(MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929561"></a>

## llvm::MCELFStreamer::BeginCOFFSymbolDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 57 · prototype

```
void llvm::MCELFStreamer::BeginCOFFSymbolDef(const MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929562"></a>

## llvm::MCELFStreamer::EmitCOFFSymbolStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 58 · prototype

```
void llvm::MCELFStreamer::EmitCOFFSymbolStorageClass(int StorageClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929563"></a>

## llvm::MCELFStreamer::EmitCOFFSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 59 · prototype

```
void llvm::MCELFStreamer::EmitCOFFSymbolType(int Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929564"></a>

## llvm::MCELFStreamer::EndCOFFSymbolDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 60 · prototype

```
void llvm::MCELFStreamer::EndCOFFSymbolDef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929565"></a>

## llvm::MCELFStreamer::emitELFSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 62 · prototype

```
void llvm::MCELFStreamer::emitELFSize(MCSymbolELF * Symbol,const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929566"></a>

## llvm::MCELFStreamer::EmitLocalCommonSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 64 · prototype

```
void llvm::MCELFStreamer::EmitLocalCommonSymbol(MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929567"></a>

## llvm::MCELFStreamer::EmitZerofill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 67 · prototype

```
void llvm::MCELFStreamer::EmitZerofill(MCSection * Section,MCSymbol * Symbol=nullptr,uint64_t Size=0,unsigned ByteAlignment=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929568"></a>

## llvm::MCELFStreamer::EmitTBSSSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 69 · prototype

```
void llvm::MCELFStreamer::EmitTBSSSymbol(MCSection * Section,MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929569"></a>

## llvm::MCELFStreamer::EmitValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 71 · prototype

```
void llvm::MCELFStreamer::EmitValueImpl(const MCExpr * Value,unsigned Size,const SMLoc & Loc=SMLoc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1929570"></a>

## llvm::MCELFStreamer::EmitFileDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 74 · prototype

```
void llvm::MCELFStreamer::EmitFileDirective(StringRef Filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929571"></a>

## llvm::MCELFStreamer::EmitIdent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 76 · prototype

```
void llvm::MCELFStreamer::EmitIdent(StringRef IdentString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929572"></a>

## llvm::MCELFStreamer::EmitValueToAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 78 · prototype

```
void llvm::MCELFStreamer::EmitValueToAlignment(unsigned,int64_t,unsigned,unsigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929573"></a>

## llvm::MCELFStreamer::Flush

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 80 · prototype

```
void llvm::MCELFStreamer::Flush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929574"></a>

## llvm::MCELFStreamer::FinishImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 82 · prototype

```
void llvm::MCELFStreamer::FinishImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929575"></a>

## llvm::MCELFStreamer::EmitBundleAlignMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 84 · prototype

```
void llvm::MCELFStreamer::EmitBundleAlignMode(unsigned AlignPow2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929576"></a>

## llvm::MCELFStreamer::EmitBundleLock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 85 · prototype

```
void llvm::MCELFStreamer::EmitBundleLock(bool AlignToEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929577"></a>

## llvm::MCELFStreamer::EmitBundleUnlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 86 · prototype

```
void llvm::MCELFStreamer::EmitBundleUnlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929578"></a>

## llvm::MCELFStreamer::isBundleLocked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 89 · prototype

```
bool llvm::MCELFStreamer::isBundleLocked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929579"></a>

## llvm::MCELFStreamer::EmitInstToFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 90 · prototype

```
void llvm::MCELFStreamer::EmitInstToFragment(const MCInst & Inst,const MCSubtargetInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929580"></a>

## llvm::MCELFStreamer::EmitInstToData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 91 · prototype

```
void llvm::MCELFStreamer::EmitInstToData(const MCInst & Inst,const MCSubtargetInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929581"></a>

## llvm::MCELFStreamer::fixSymbolsInTLSFixups

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 93 · prototype

```
void llvm::MCELFStreamer::fixSymbolsInTLSFixups(const MCExpr * expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929582"></a>

## llvm::MCELFStreamer::mergeFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 96 · prototype

```
void llvm::MCELFStreamer::mergeFragment(MCDataFragment *,MCDataFragment *)
```

Комментарий исходника

```
\brief Merge the content of the fragment \p EF into the fragment \p DF.
```

<a id="sym-1929583"></a>

## llvm::createARMELFStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCELFStreamer.h, строка 113 · prototype

```
MCELFStreamer * llvm::createARMELFStreamer(MCContext & Context,MCAsmBackend & TAB,raw_pwrite_stream & OS,MCCodeEmitter * Emitter,bool RelaxAll,bool IsThumb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929584"></a>

## llvm::MCExpr::MCExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 46 · prototype

```
llvm::MCExpr::MCExpr(const MCExpr &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929585"></a>

## llvm::MCExpr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 47 · prototype

```
void llvm::MCExpr::operator =(const MCExpr &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929586"></a>

## llvm::MCExpr::evaluateAsAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 49 · prototype

```
bool llvm::MCExpr::evaluateAsAbsolute(int64_t & Res,const MCAssembler * Asm,const MCAsmLayout * Layout,const SectionAddrMap * Addrs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929587"></a>

## llvm::MCExpr::evaluateAsAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 53 · prototype

```
bool llvm::MCExpr::evaluateAsAbsolute(int64_t & Res,const MCAssembler * Asm,const MCAsmLayout * Layout,const SectionAddrMap * Addrs,bool InSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929588"></a>

## llvm::MCExpr::MCExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 58 · function

```
llvm::MCExpr::MCExpr(ExprKind Kind)
```

AST · строки 58–58

```
58 Инициализирует — : Kind(Kind)
58 Пустое тело функции.
```

<a id="sym-1929589"></a>

## llvm::MCExpr::evaluateAsRelocatableImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 60 · prototype

```
bool llvm::MCExpr::evaluateAsRelocatableImpl(MCValue & Res,const MCAssembler * Asm,const MCAsmLayout * Layout,const MCFixup * Fixup,const SectionAddrMap * Addrs,bool InSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929590"></a>

## llvm::MCExpr::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 69 · function

```
ExprKind llvm::MCExpr::getKind() const
```

AST · строки 69–69

```
69 Возвращает Kind
```

<a id="sym-1929591"></a>

## llvm::MCExpr::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 75 · prototype

```
void llvm::MCExpr::print(raw_ostream & OS,const MCAsmInfo * MAI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929592"></a>

## llvm::MCExpr::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 76 · prototype

```
void llvm::MCExpr::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929593"></a>

## llvm::MCExpr::evaluateAsAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 89 · prototype

```
bool llvm::MCExpr::evaluateAsAbsolute(int64_t & Res,const MCAsmLayout & Layout,const SectionAddrMap & Addrs) const
```

Комментарий исходника

```
\brief Try to evaluate the expression to an absolute value.

\param Res - The absolute value, if evaluation succeeds.
\param Layout - The assembler layout object to use for evaluating symbol
values. If not given, then only non-symbolic expressions will be
evaluated.
\return - True on success.
```

<a id="sym-1929594"></a>

## llvm::MCExpr::evaluateAsAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 91 · prototype

```
bool llvm::MCExpr::evaluateAsAbsolute(int64_t & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929595"></a>

## llvm::MCExpr::evaluateAsAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 92 · prototype

```
bool llvm::MCExpr::evaluateAsAbsolute(int64_t & Res,const MCAssembler & Asm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929596"></a>

## llvm::MCExpr::evaluateAsAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 93 · prototype

```
bool llvm::MCExpr::evaluateAsAbsolute(int64_t & Res,const MCAsmLayout & Layout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929597"></a>

## llvm::MCExpr::evaluateKnownAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 95 · prototype

```
bool llvm::MCExpr::evaluateKnownAbsolute(int64_t & Res,const MCAsmLayout & Layout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929598"></a>

## llvm::MCExpr::evaluateAsRelocatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 104 · prototype

```
bool llvm::MCExpr::evaluateAsRelocatable(MCValue & Res,const MCAsmLayout * Layout,const MCFixup * Fixup) const
```

Комментарий исходника

```
\brief Try to evaluate the expression to a relocatable value, i.e. an
expression of the fixed form (a - b + constant).

\param Res - The relocatable value, if evaluation succeeds.
\param Layout - The assembler layout object to use for evaluating values.
\param Fixup - The Fixup object if available.
\return - True on success.
```

<a id="sym-1929599"></a>

## llvm::MCExpr::evaluateAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 112 · prototype

```
bool llvm::MCExpr::evaluateAsValue(MCValue & Res,const MCAsmLayout & Layout) const
```

Комментарий исходника

```
\brief Try to evaluate the expression to the form (a - b + constant) where
neither a nor b are variables.

This is a more aggressive variant of evaluateAsRelocatable. The intended
use is for when relocations are not available, like the .size directive.
```

<a id="sym-1929600"></a>

## llvm::MCExpr::findAssociatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 118 · prototype

```
MCSection * llvm::MCExpr::findAssociatedSection() const
```

Комментарий исходника

```
\brief Find the "associated section" for this expression, which is
currently defined as the absolute section for constants, or
otherwise the section associated with the first defined symbol in the
expression.
```

<a id="sym-1929601"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 123 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MCExpr & E)
```

Границы Ctags · строки 123–126

```
124 Вызывает E.print(OS, nullptr)
125 Возвращает OS
```

<a id="sym-1929602"></a>

## llvm::MCConstantExpr::MCConstantExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 132 · function

```
llvm::MCConstantExpr::MCConstantExpr(int64_t Value)
```

AST · строки 132–133

```
133 Инициализирует — : MCExpr(MCExpr::Constant), Value(Value)
133 Пустое тело функции.
```

<a id="sym-1929603"></a>

## llvm::MCConstantExpr::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 139 · prototype

```
const MCConstantExpr * llvm::MCConstantExpr::create(int64_t Value,MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929604"></a>

## llvm::MCConstantExpr::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 145 · function

```
int64_t llvm::MCConstantExpr::getValue() const
```

AST · строки 145–145

```
145 Возвращает Value
```

<a id="sym-1929605"></a>

## llvm::MCConstantExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 149 · function

```
bool llvm::MCConstantExpr::classof(const MCExpr * E)
```

AST · строки 149–151

```
150 Возвращает E->getKind() == MCExpr::Constant
```

<a id="sym-1929606"></a>

## llvm::MCSymbolRefExpr::MCSymbolRefExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 308 · prototype

```
llvm::MCSymbolRefExpr::MCSymbolRefExpr(const MCSymbol * Symbol,VariantKind Kind,const MCAsmInfo * MAI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929607"></a>

## llvm::MCSymbolRefExpr::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 315 · function

```
const MCSymbolRefExpr * llvm::MCSymbolRefExpr::create(const MCSymbol * Symbol,MCContext & Ctx)
```

Возвращает результат MCSymbolRefExpr::create с аргументами Symbol, VK_None, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–317

```
316 Возвращает MCSymbolRefExpr::create(Symbol, VK_None, Ctx)
```

<a id="sym-1929608"></a>

## llvm::MCSymbolRefExpr::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 319 · prototype

```
const MCSymbolRefExpr * llvm::MCSymbolRefExpr::create(const MCSymbol * Symbol,VariantKind Kind,MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929609"></a>

## llvm::MCSymbolRefExpr::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 321 · prototype

```
const MCSymbolRefExpr * llvm::MCSymbolRefExpr::create(StringRef Name,VariantKind Kind,MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929610"></a>

## llvm::MCSymbolRefExpr::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 328 · function

```
const MCSymbol & llvm::MCSymbolRefExpr::getSymbol() const
```

Границы Ctags · строки 328–328

```
328 Возвращает *Symbol
```

<a id="sym-1929611"></a>

## llvm::MCSymbolRefExpr::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 330 · function

```
VariantKind llvm::MCSymbolRefExpr::getKind() const
```

AST · строки 330–330

```
330 Возвращает Kind
```

<a id="sym-1929612"></a>

## llvm::MCSymbolRefExpr::printVariantKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 332 · prototype

```
void llvm::MCSymbolRefExpr::printVariantKind(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929613"></a>

## llvm::MCSymbolRefExpr::hasSubsectionsViaSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 334 · function

```
bool llvm::MCSymbolRefExpr::hasSubsectionsViaSymbols() const
```

AST · строки 334–334

```
334 Возвращает HasSubsectionsViaSymbols
```

<a id="sym-1929614"></a>

## llvm::MCSymbolRefExpr::getVariantKindName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 340 · prototype

```
StringRef llvm::MCSymbolRefExpr::getVariantKindName(VariantKind Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929615"></a>

## llvm::MCSymbolRefExpr::getVariantKindForName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 342 · prototype

```
VariantKind llvm::MCSymbolRefExpr::getVariantKindForName(StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929616"></a>

## llvm::MCSymbolRefExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 346 · function

```
bool llvm::MCSymbolRefExpr::classof(const MCExpr * E)
```

AST · строки 346–348

```
347 Возвращает E->getKind() == MCExpr::SymbolRef
```

<a id="sym-1929617"></a>

## llvm::MCUnaryExpr::MCUnaryExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 365 · function

```
llvm::MCUnaryExpr::MCUnaryExpr(Opcode Op,const MCExpr * Expr)
```

AST · строки 365–366

```
366 Инициализирует — : MCExpr(MCExpr::Unary), Op(Op), Expr(Expr)
366 Пустое тело функции.
```

<a id="sym-1929618"></a>

## llvm::MCUnaryExpr::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 372 · prototype

```
const MCUnaryExpr * llvm::MCUnaryExpr::create(Opcode Op,const MCExpr * Expr,MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 375](symbols-1930.md#sym-1929619) · [строка 378](symbols-1930.md#sym-1929620) · [строка 381](symbols-1930.md#sym-1929621) · [строка 384](symbols-1930.md#sym-1929622)

<a id="sym-1929619"></a>

## llvm::MCUnaryExpr::createLNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 374 · function

```
const MCUnaryExpr * llvm::MCUnaryExpr::createLNot(const MCExpr * Expr,MCContext & Ctx)
```

Возвращает результат create с аргументами LNot, Expr, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–376

```
375 Возвращает create(LNot, Expr, Ctx)
```

<a id="sym-1929620"></a>

## llvm::MCUnaryExpr::createMinus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 377 · function

```
const MCUnaryExpr * llvm::MCUnaryExpr::createMinus(const MCExpr * Expr,MCContext & Ctx)
```

Возвращает результат create с аргументами Minus, Expr, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–379

```
378 Возвращает create(Minus, Expr, Ctx)
```

<a id="sym-1929621"></a>

## llvm::MCUnaryExpr::createNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 380 · function

```
const MCUnaryExpr * llvm::MCUnaryExpr::createNot(const MCExpr * Expr,MCContext & Ctx)
```

Возвращает результат create с аргументами Not, Expr, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–382

```
381 Возвращает create(Not, Expr, Ctx)
```

<a id="sym-1929622"></a>

## llvm::MCUnaryExpr::createPlus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 383 · function

```
const MCUnaryExpr * llvm::MCUnaryExpr::createPlus(const MCExpr * Expr,MCContext & Ctx)
```

Возвращает результат create с аргументами Plus, Expr, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–385

```
384 Возвращает create(Plus, Expr, Ctx)
```

<a id="sym-1929623"></a>

## llvm::MCUnaryExpr::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 392 · function

```
Opcode llvm::MCUnaryExpr::getOpcode() const
```

AST · строки 392–392

```
392 Возвращает Op
```

<a id="sym-1929624"></a>

## llvm::MCUnaryExpr::getSubExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 395 · function

```
const MCExpr * llvm::MCUnaryExpr::getSubExpr() const
```

AST · строки 395–395

```
395 Возвращает Expr
```

<a id="sym-1929625"></a>

## llvm::MCUnaryExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 399 · function

```
bool llvm::MCUnaryExpr::classof(const MCExpr * E)
```

AST · строки 399–401

```
400 Возвращает E->getKind() == MCExpr::Unary
```

<a id="sym-1929626"></a>

## llvm::MCBinaryExpr::MCBinaryExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 437 · function

```
llvm::MCBinaryExpr::MCBinaryExpr(Opcode Op,const MCExpr * LHS,const MCExpr * RHS)
```

AST · строки 437–438

```
438 Инициализирует — : MCExpr(MCExpr::Binary), Op(Op), LHS(LHS), RHS(RHS)
438 Пустое тело функции.
```

<a id="sym-1929627"></a>

## llvm::MCBinaryExpr::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 444 · prototype

```
const MCBinaryExpr * llvm::MCBinaryExpr::create(Opcode Op,const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 448](symbols-1930.md#sym-1929628) · [строка 452](symbols-1930.md#sym-1929629) · [строка 456](symbols-1930.md#sym-1929630) · [строка 460](symbols-1930.md#sym-1929631)

<a id="sym-1929628"></a>

## llvm::MCBinaryExpr::createAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 446 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createAdd(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Add, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает create(Add, LHS, RHS, Ctx)
```

<a id="sym-1929629"></a>

## llvm::MCBinaryExpr::createAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 450 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createAnd(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами And, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает create(And, LHS, RHS, Ctx)
```

<a id="sym-1929630"></a>

## llvm::MCBinaryExpr::createDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 454 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createDiv(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Div, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает create(Div, LHS, RHS, Ctx)
```

<a id="sym-1929631"></a>

## llvm::MCBinaryExpr::createEQ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 458 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createEQ(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами EQ, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает create(EQ, LHS, RHS, Ctx)
```

<a id="sym-1929632"></a>

## llvm::MCBinaryExpr::createGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 462 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createGT(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами GT, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает create(GT, LHS, RHS, Ctx)
```

<a id="sym-1929633"></a>

## llvm::MCBinaryExpr::createGTE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 466 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createGTE(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами GTE, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает create(GTE, LHS, RHS, Ctx)
```

<a id="sym-1929634"></a>

## llvm::MCBinaryExpr::createLAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 470 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createLAnd(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами LAnd, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает create(LAnd, LHS, RHS, Ctx)
```

<a id="sym-1929635"></a>

## llvm::MCBinaryExpr::createLOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 474 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createLOr(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами LOr, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает create(LOr, LHS, RHS, Ctx)
```

<a id="sym-1929636"></a>

## llvm::MCBinaryExpr::createLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 478 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createLT(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами LT, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает create(LT, LHS, RHS, Ctx)
```

<a id="sym-1929637"></a>

## llvm::MCBinaryExpr::createLTE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 482 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createLTE(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами LTE, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает create(LTE, LHS, RHS, Ctx)
```

<a id="sym-1929638"></a>

## llvm::MCBinaryExpr::createMod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 486 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createMod(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Mod, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает create(Mod, LHS, RHS, Ctx)
```

<a id="sym-1929639"></a>

## llvm::MCBinaryExpr::createMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 490 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createMul(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Mul, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает create(Mul, LHS, RHS, Ctx)
```

<a id="sym-1929640"></a>

## llvm::MCBinaryExpr::createNE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 494 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createNE(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами NE, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает create(NE, LHS, RHS, Ctx)
```

<a id="sym-1929641"></a>

## llvm::MCBinaryExpr::createOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 498 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createOr(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Or, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает create(Or, LHS, RHS, Ctx)
```

<a id="sym-1929642"></a>

## llvm::MCBinaryExpr::createShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 502 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createShl(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Shl, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает create(Shl, LHS, RHS, Ctx)
```

<a id="sym-1929643"></a>

## llvm::MCBinaryExpr::createAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 506 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createAShr(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами AShr, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает create(AShr, LHS, RHS, Ctx)
```

<a id="sym-1929644"></a>

## llvm::MCBinaryExpr::createLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 510 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createLShr(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами LShr, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает create(LShr, LHS, RHS, Ctx)
```

<a id="sym-1929645"></a>

## llvm::MCBinaryExpr::createSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 514 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createSub(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Sub, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает create(Sub, LHS, RHS, Ctx)
```

<a id="sym-1929646"></a>

## llvm::MCBinaryExpr::createXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 518 · function

```
const MCBinaryExpr * llvm::MCBinaryExpr::createXor(const MCExpr * LHS,const MCExpr * RHS,MCContext & Ctx)
```

Возвращает результат create с аргументами Xor, LHS, RHS, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает create(Xor, LHS, RHS, Ctx)
```

<a id="sym-1929647"></a>

## llvm::MCBinaryExpr::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 528 · function

```
Opcode llvm::MCBinaryExpr::getOpcode() const
```

AST · строки 528–528

```
528 Возвращает Op
```

<a id="sym-1929648"></a>

## llvm::MCBinaryExpr::getLHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 531 · function

```
const MCExpr * llvm::MCBinaryExpr::getLHS() const
```

AST · строки 531–531

```
531 Возвращает LHS
```

<a id="sym-1929649"></a>

## llvm::MCBinaryExpr::getRHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 534 · function

```
const MCExpr * llvm::MCBinaryExpr::getRHS() const
```

AST · строки 534–534

```
534 Возвращает RHS
```

<a id="sym-1929650"></a>

## llvm::MCBinaryExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 538 · function

```
bool llvm::MCBinaryExpr::classof(const MCExpr * E)
```

AST · строки 538–540

```
539 Возвращает E->getKind() == MCExpr::Binary
```

<a id="sym-1929651"></a>

## llvm::MCTargetExpr::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 549 · prototype

```
void llvm::MCTargetExpr::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929652"></a>

## llvm::MCTargetExpr::MCTargetExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 551 · function

```
llvm::MCTargetExpr::MCTargetExpr()
```

AST · строки 551–551

```
551 Инициализирует — : MCExpr(Target)
551 Пустое тело функции.
```

<a id="sym-1929653"></a>

## llvm::MCTargetExpr::~MCTargetExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 552 · function

```
llvm::MCTargetExpr::~MCTargetExpr()
```

AST · строки 552–552

```
552 Пустое тело функции.
```

<a id="sym-1929654"></a>

## llvm::MCTargetExpr::printImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 554 · prototype

```
void llvm::MCTargetExpr::printImpl(raw_ostream & OS,const MCAsmInfo * MAI) const
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929655"></a>

## llvm::MCTargetExpr::evaluateAsRelocatableImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 555 · prototype

```
bool llvm::MCTargetExpr::evaluateAsRelocatableImpl(MCValue & Res,const MCAsmLayout * Layout,const MCFixup * Fixup) const
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929656"></a>

## llvm::MCTargetExpr::visitUsedExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 558 · prototype

```
void llvm::MCTargetExpr::visitUsedExpr(MCStreamer & Streamer) const
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929657"></a>

## llvm::MCTargetExpr::findAssociatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 559 · prototype

```
MCSection * llvm::MCTargetExpr::findAssociatedSection() const
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929658"></a>

## llvm::MCTargetExpr::fixELFSymbolsInTLSFixups

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 561 · prototype

```
void llvm::MCTargetExpr::fixELFSymbolsInTLSFixups(MCAssembler &) const
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929659"></a>

## llvm::MCTargetExpr::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExpr.h, строка 563 · function

```
bool llvm::MCTargetExpr::classof(const MCExpr * E)
```

AST · строки 563–565

```
564 Возвращает E->getKind() == MCExpr::Target
```

<a id="sym-1929660"></a>

## llvm::MCExternalSymbolizer::MCExternalSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExternalSymbolizer.h, строка 41 · function

```
llvm::MCExternalSymbolizer::MCExternalSymbolizer(MCContext & Ctx,std::unique_ptr<MCRelocationInfo> RelInfo,LLVMOpInfoCallback getOpInfo,LLVMSymbolLookupCallback symbolLookUp,void * disInfo)
```

AST · строки 41–46

```
45 Инициализирует — : MCSymbolizer(Ctx, std::move(RelInfo)), GetOpInfo(getOpInfo), SymbolLookUp(symbolLookUp), DisInfo(disInfo)
46 Пустое тело функции.
```

<a id="sym-1929661"></a>

## llvm::MCExternalSymbolizer::tryAddingSymbolicOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExternalSymbolizer.h, строка 48 · prototype

```
bool llvm::MCExternalSymbolizer::tryAddingSymbolicOperand(MCInst & MI,raw_ostream & CommentStream,int64_t Value,uint64_t Address,bool IsBranch,uint64_t Offset,uint64_t InstSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929662"></a>

## llvm::MCExternalSymbolizer::tryAddingPcLoadReferenceComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCExternalSymbolizer.h, строка 51 · prototype

```
void llvm::MCExternalSymbolizer::tryAddingPcLoadReferenceComment(raw_ostream & CommentStream,int64_t Value,uint64_t Address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929663"></a>

## llvm::MCFixup::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 78 · function

```
MCFixup llvm::MCFixup::create(uint32_t Offset,const MCExpr * Value,MCFixupKind Kind,SMLoc Loc=SMLoc ())
```

AST · строки 78–87

```
80 Вызывает assert(unsigned(Kind) < MaxTargetFixupKind && "Kind out of range!")
81 Объявляет — MCFixup FI;
82 Записывает в FI.Value значение Value
83 Записывает в FI.Offset значение Offset
84 Записывает в FI.Kind значение unsigned(Kind)
85 Записывает в FI.Loc значение Loc
86 Возвращает FI
```

<a id="sym-1929664"></a>

## llvm::MCFixup::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 89 · function

```
MCFixupKind llvm::MCFixup::getKind() const
```

Возвращает результат MCFixupKind с аргументами Kind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает MCFixupKind(Kind)
```

<a id="sym-1929665"></a>

## llvm::MCFixup::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 91 · function

```
uint32_t llvm::MCFixup::getOffset() const
```

AST · строки 91–91

```
91 Возвращает Offset
```

<a id="sym-1929666"></a>

## llvm::MCFixup::setOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 92 · function

```
void llvm::MCFixup::setOffset(uint32_t Value)
```

Выполняет присваивание Offset из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в Offset значение Value
```

<a id="sym-1929667"></a>

## llvm::MCFixup::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 94 · function

```
const MCExpr * llvm::MCFixup::getValue() const
```

AST · строки 94–94

```
94 Возвращает Value
```

<a id="sym-1929668"></a>

## llvm::MCFixup::getKindForSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 98 · function

```
MCFixupKind llvm::MCFixup::getKindForSize(unsigned Size,bool isPCRel)
```

AST · строки 98–106

```
99 Выбор ветви — switch (Size)
100   Ветка default
100     Вызывает llvm_unreachable("Invalid generic fixup size!")
101   Ветка 1
101     Возвращает isPCRel ? FK_PCRel_1 : FK_Data_1
102   Ветка 2
102     Возвращает isPCRel ? FK_PCRel_2 : FK_Data_2
103   Ветка 4
103     Возвращает isPCRel ? FK_PCRel_4 : FK_Data_4
104   Ветка 8
104     Возвращает isPCRel ? FK_PCRel_8 : FK_Data_8
```

<a id="sym-1929669"></a>

## llvm::MCFixup::getLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCFixup.h, строка 108 · function

```
SMLoc llvm::MCFixup::getLoc() const
```

AST · строки 108–108

```
108 Возвращает Loc
```

<a id="sym-1929670"></a>

## llvm::MCOperand::MCOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 53 · function

```
llvm::MCOperand::MCOperand()
```

AST · строки 53–53

```
53 Инициализирует — : Kind(kInvalid), FPImmVal(0.0)
53 Пустое тело функции.
```

<a id="sym-1929671"></a>

## llvm::MCOperand::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 55 · function

```
bool llvm::MCOperand::isValid() const
```

Результат определяет оператор != для левого операнда Kind и правого операнда kInvalid.

AST · строки 55–55

```
55 Возвращает Kind != kInvalid
```

<a id="sym-1929672"></a>

## llvm::MCOperand::isReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 56 · function

```
bool llvm::MCOperand::isReg() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда kRegister.

AST · строки 56–56

```
56 Возвращает Kind == kRegister
```

<a id="sym-1929673"></a>

## llvm::MCOperand::isImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 57 · function

```
bool llvm::MCOperand::isImm() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда kImmediate.

AST · строки 57–57

```
57 Возвращает Kind == kImmediate
```

<a id="sym-1929674"></a>

## llvm::MCOperand::isFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 58 · function

```
bool llvm::MCOperand::isFPImm() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда kFPImmediate.

AST · строки 58–58

```
58 Возвращает Kind == kFPImmediate
```

<a id="sym-1929675"></a>

## llvm::MCOperand::isExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 59 · function

```
bool llvm::MCOperand::isExpr() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда kExpr.

AST · строки 59–59

```
59 Возвращает Kind == kExpr
```

<a id="sym-1929676"></a>

## llvm::MCOperand::isInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 60 · function

```
bool llvm::MCOperand::isInst() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда kInst.

AST · строки 60–60

```
60 Возвращает Kind == kInst
```

<a id="sym-1929677"></a>

## llvm::MCOperand::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 63 · function

```
unsigned llvm::MCOperand::getReg() const
```

AST · строки 63–66

```
64 Вызывает assert(isReg() && "This is not a register operand!")
65 Возвращает RegVal
```

<a id="sym-1929678"></a>

## llvm::MCOperand::setReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 69 · function

```
void llvm::MCOperand::setReg(unsigned Reg)
```

AST · строки 69–72

```
70 Вызывает assert(isReg() && "This is not a register operand!")
71 Записывает в RegVal значение Reg
```

<a id="sym-1929679"></a>

## llvm::MCOperand::getImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 74 · function

```
int64_t llvm::MCOperand::getImm() const
```

AST · строки 74–77

```
75 Вызывает assert(isImm() && "This is not an immediate")
76 Возвращает ImmVal
```

<a id="sym-1929680"></a>

## llvm::MCOperand::setImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 78 · function

```
void llvm::MCOperand::setImm(int64_t Val)
```

AST · строки 78–81

```
79 Вызывает assert(isImm() && "This is not an immediate")
80 Записывает в ImmVal значение Val
```

<a id="sym-1929681"></a>

## llvm::MCOperand::getFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 83 · function

```
double llvm::MCOperand::getFPImm() const
```

AST · строки 83–86

```
84 Вызывает assert(isFPImm() && "This is not an FP immediate")
85 Возвращает FPImmVal
```

<a id="sym-1929682"></a>

## llvm::MCOperand::setFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 88 · function

```
void llvm::MCOperand::setFPImm(double Val)
```

AST · строки 88–91

```
89 Вызывает assert(isFPImm() && "This is not an FP immediate")
90 Записывает в FPImmVal значение Val
```

<a id="sym-1929683"></a>

## llvm::MCOperand::getExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 93 · function

```
const MCExpr * llvm::MCOperand::getExpr() const
```

AST · строки 93–96

```
94 Вызывает assert(isExpr() && "This is not an expression")
95 Возвращает ExprVal
```

<a id="sym-1929684"></a>

## llvm::MCOperand::setExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 97 · function

```
void llvm::MCOperand::setExpr(const MCExpr * Val)
```

AST · строки 97–100

```
98 Вызывает assert(isExpr() && "This is not an expression")
99 Записывает в ExprVal значение Val
```

<a id="sym-1929685"></a>

## llvm::MCOperand::getInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 102 · function

```
const MCInst * llvm::MCOperand::getInst() const
```

AST · строки 102–105

```
103 Вызывает assert(isInst() && "This is not a sub-instruction")
104 Возвращает InstVal
```

<a id="sym-1929686"></a>

## llvm::MCOperand::setInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 106 · function

```
void llvm::MCOperand::setInst(const MCInst * Val)
```

AST · строки 106–109

```
107 Вызывает assert(isInst() && "This is not a sub-instruction")
108 Записывает в InstVal значение Val
```

<a id="sym-1929687"></a>

## llvm::MCOperand::createReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 111 · function

```
MCOperand llvm::MCOperand::createReg(unsigned Reg)
```

AST · строки 111–116

```
112 Объявляет — MCOperand Op;
113 Записывает в Op.Kind значение kRegister
114 Записывает в Op.RegVal значение Reg
115 Возвращает Op
```

<a id="sym-1929688"></a>

## llvm::MCOperand::createImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 117 · function

```
MCOperand llvm::MCOperand::createImm(int64_t Val)
```

AST · строки 117–122

```
118 Объявляет — MCOperand Op;
119 Записывает в Op.Kind значение kImmediate
120 Записывает в Op.ImmVal значение Val
121 Возвращает Op
```

<a id="sym-1929689"></a>

## llvm::MCOperand::createFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 123 · function

```
MCOperand llvm::MCOperand::createFPImm(double Val)
```

AST · строки 123–128

```
124 Объявляет — MCOperand Op;
125 Записывает в Op.Kind значение kFPImmediate
126 Записывает в Op.FPImmVal значение Val
127 Возвращает Op
```

<a id="sym-1929690"></a>

## llvm::MCOperand::createExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 129 · function

```
MCOperand llvm::MCOperand::createExpr(const MCExpr * Val)
```

AST · строки 129–134

```
130 Объявляет — MCOperand Op;
131 Записывает в Op.Kind значение kExpr
132 Записывает в Op.ExprVal значение Val
133 Возвращает Op
```

<a id="sym-1929691"></a>

## llvm::MCOperand::createInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 135 · function

```
MCOperand llvm::MCOperand::createInst(const MCInst * Val)
```

AST · строки 135–140

```
136 Объявляет — MCOperand Op;
137 Записывает в Op.Kind значение kInst
138 Записывает в Op.InstVal значение Val
139 Возвращает Op
```

<a id="sym-1929692"></a>

## llvm::MCOperand::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 142 · prototype

```
void llvm::MCOperand::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929693"></a>

## llvm::MCOperand::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 143 · prototype

```
void llvm::MCOperand::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929694"></a>

## llvm::MCInst::MCInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 156 · function

```
llvm::MCInst::MCInst()
```

AST · строки 156–156

```
156 Инициализирует — : Opcode(0)
156 Пустое тело функции.
```

<a id="sym-1929695"></a>

## llvm::MCInst::setOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 158 · function

```
void llvm::MCInst::setOpcode(unsigned Op)
```

Выполняет присваивание Opcode из Op. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в Opcode значение Op
```

<a id="sym-1929696"></a>

## llvm::MCInst::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 159 · function

```
unsigned llvm::MCInst::getOpcode() const
```

AST · строки 159–159

```
159 Возвращает Opcode
```

<a id="sym-1929697"></a>

## llvm::MCInst::setLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 161 · function

```
void llvm::MCInst::setLoc(SMLoc loc)
```

Выполняет присваивание Loc из loc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в Loc значение loc
```

<a id="sym-1929698"></a>

## llvm::MCInst::getLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 162 · function

```
SMLoc llvm::MCInst::getLoc() const
```

AST · строки 162–162

```
162 Возвращает Loc
```

<a id="sym-1929699"></a>

## llvm::MCInst::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 164 · function

```
const MCOperand & llvm::MCInst::getOperand(unsigned i) const
```

Возвращает результат индексирования Operands значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Operands.

Границы Ctags · строки 164–164

```
164 Возвращает Operands[i]
```

<a id="sym-1929700"></a>

## llvm::MCInst::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 165 · function

```
MCOperand & llvm::MCInst::getOperand(unsigned i)
```

Возвращает результат индексирования Operands значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Operands.

Границы Ctags · строки 165–165

```
165 Возвращает Operands[i]
```

<a id="sym-1929701"></a>

## llvm::MCInst::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 166 · function

```
unsigned llvm::MCInst::getNumOperands() const
```

Возвращает результат Operands.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Operands.size()
```

<a id="sym-1929702"></a>

## llvm::MCInst::addOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 168 · function

```
void llvm::MCInst::addOperand(const MCOperand & Op)
```

Передаёт управление Operands.push_back с аргументами Op. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает Operands.push_back(Op)
```

<a id="sym-1929703"></a>

## llvm::MCInst::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 172 · function

```
void llvm::MCInst::clear()
```

Передаёт управление Operands.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает Operands.clear()
```

<a id="sym-1929704"></a>

## llvm::MCInst::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 173 · function

```
void llvm::MCInst::erase(iterator I)
```

Передаёт управление Operands.erase с аргументами I. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает Operands.erase(I)
```

<a id="sym-1929705"></a>

## llvm::MCInst::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 174 · function

```
size_t llvm::MCInst::size() const
```

Возвращает результат Operands.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает Operands.size()
```

<a id="sym-1929706"></a>

## llvm::MCInst::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 175 · function

```
iterator llvm::MCInst::begin()
```

Возвращает результат Operands.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Operands.begin()
```

<a id="sym-1929707"></a>

## llvm::MCInst::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 176 · function

```
const_iterator llvm::MCInst::begin() const
```

Возвращает результат Operands.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает Operands.begin()
```

<a id="sym-1929708"></a>

## llvm::MCInst::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 177 · function

```
iterator llvm::MCInst::end()
```

Возвращает результат Operands.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает Operands.end()
```

<a id="sym-1929709"></a>

## llvm::MCInst::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 178 · function

```
const_iterator llvm::MCInst::end() const
```

Возвращает результат Operands.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает Operands.end()
```

<a id="sym-1929710"></a>

## llvm::MCInst::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 179 · function

```
iterator llvm::MCInst::insert(iterator I,const MCOperand & Op)
```

Возвращает результат Operands.insert с аргументами I, Op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает Operands.insert(I, Op)
```

<a id="sym-1929711"></a>

## llvm::MCInst::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 183 · prototype

```
void llvm::MCInst::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929712"></a>

## llvm::MCInst::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 184 · prototype

```
void llvm::MCInst::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929713"></a>

## llvm::MCInst::dump_pretty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 189 · prototype

```
void llvm::MCInst::dump_pretty(raw_ostream & OS,const MCInstPrinter * Printer=nullptr,StringRef Separator=" ") const
```

Комментарий исходника

```
\brief Dump the MCInst as prettily as possible using the additional MC
structures, if given. Operators are separated by the \p Separator
string.
```

<a id="sym-1929714"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 193 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MCOperand & MO)
```

Границы Ctags · строки 193–196

```
194 Вызывает MO.print(OS)
195 Возвращает OS
```

<a id="sym-1929715"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInst.h, строка 198 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MCInst & MI)
```

Границы Ctags · строки 198–201

```
199 Вызывает MI.print(OS)
200 Возвращает OS
```

<a id="sym-1929716"></a>

## llvm::MCInstBuilder::MCInstBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 27 · function

```
llvm::MCInstBuilder::MCInstBuilder(unsigned Opcode)
```

Передаёт управление Inst.setOpcode с аргументами Opcode. Сам вызов записан как отдельная инструкция.

AST · строки 27–29

```
28 Вызывает Inst.setOpcode(Opcode)
```

<a id="sym-1929717"></a>

## llvm::MCInstBuilder::addReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 32 · function

```
MCInstBuilder & llvm::MCInstBuilder::addReg(unsigned Reg)
```

Границы Ctags · строки 32–35

```
33 Вызывает Inst.addOperand(MCOperand::createReg(Reg))
34 Возвращает *this
```

<a id="sym-1929718"></a>

## llvm::MCInstBuilder::addImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 38 · function

```
MCInstBuilder & llvm::MCInstBuilder::addImm(int64_t Val)
```

Границы Ctags · строки 38–41

```
39 Вызывает Inst.addOperand(MCOperand::createImm(Val))
40 Возвращает *this
```

<a id="sym-1929719"></a>

## llvm::MCInstBuilder::addFPImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 44 · function

```
MCInstBuilder & llvm::MCInstBuilder::addFPImm(double Val)
```

Границы Ctags · строки 44–47

```
45 Вызывает Inst.addOperand(MCOperand::createFPImm(Val))
46 Возвращает *this
```

<a id="sym-1929720"></a>

## llvm::MCInstBuilder::addExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 50 · function

```
MCInstBuilder & llvm::MCInstBuilder::addExpr(const MCExpr * Val)
```

Границы Ctags · строки 50–53

```
51 Вызывает Inst.addOperand(MCOperand::createExpr(Val))
52 Возвращает *this
```

<a id="sym-1929721"></a>

## llvm::MCInstBuilder::addInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 56 · function

```
MCInstBuilder & llvm::MCInstBuilder::addInst(const MCInst * Val)
```

Границы Ctags · строки 56–59

```
57 Вызывает Inst.addOperand(MCOperand::createInst(Val))
58 Возвращает *this
```

<a id="sym-1929722"></a>

## llvm::MCInstBuilder::addOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 62 · function

```
MCInstBuilder & llvm::MCInstBuilder::addOperand(const MCOperand & Op)
```

Границы Ctags · строки 62–65

```
63 Вызывает Inst.addOperand(Op)
64 Возвращает *this
```

<a id="sym-1929723"></a>

## llvm::MCInstBuilder::operator MCInst&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstBuilder.h, строка 67 · function

```
llvm::MCInstBuilder::operator MCInst&()
```

Границы Ctags · строки 67–69

```
68 Возвращает Inst
```

<a id="sym-1929724"></a>

## llvm::dumpBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 27 · prototype

```
void llvm::dumpBytes(ArrayRef<uint8_t> Bytes,raw_ostream & OS)
```

Комментарий исходника

```
Convert `Bytes' to a hex string and output to `OS'
```

<a id="sym-1929725"></a>

## llvm::MCInstPrinter::printAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 58 · prototype

```
void llvm::MCInstPrinter::printAnnotation(raw_ostream & OS,StringRef Annot)
```

Комментарий исходника

```
Utility function for printing annotations.
```

<a id="sym-1929726"></a>

## llvm::MCInstPrinter::MCInstPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 61 · function

```
llvm::MCInstPrinter::MCInstPrinter(const MCAsmInfo & mai,const MCInstrInfo & mii,const MCRegisterInfo & mri)
```

AST · строки 61–64

```
63 Инициализирует — : CommentStream(nullptr), MAI(mai), MII(mii), MRI(mri), UseMarkup(0), PrintImmHex(0), PrintHexStyle(HexStyle::C)
64 Пустое тело функции.
```

<a id="sym-1929727"></a>

## llvm::MCInstPrinter::~MCInstPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 66 · prototype

```
llvm::MCInstPrinter::~MCInstPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929728"></a>

## llvm::MCInstPrinter::setCommentStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 69 · function

```
void llvm::MCInstPrinter::setCommentStream(raw_ostream & OS)
```

AST · строки 69–69

```
69 Записывает в CommentStream значение &OS
```

<a id="sym-1929729"></a>

## llvm::MCInstPrinter::printInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 72 · prototype

```
void llvm::MCInstPrinter::printInst(const MCInst * MI,raw_ostream & OS,StringRef Annot,const MCSubtargetInfo & STI)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929730"></a>

## llvm::MCInstPrinter::getOpcodeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 77 · prototype

```
StringRef llvm::MCInstPrinter::getOpcodeName(unsigned Opcode) const
```

Комментарий исходника

```
\brief Return the name of the specified opcode enum (e.g. "MOV32ri") or
empty if we can't resolve it.
```

<a id="sym-1929731"></a>

## llvm::MCInstPrinter::printRegName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 80 · prototype

```
void llvm::MCInstPrinter::printRegName(raw_ostream & OS,unsigned RegNo) const
```

Комментарий исходника

```
\brief Print the assembler register name.
```

<a id="sym-1929732"></a>

## llvm::MCInstPrinter::getUseMarkup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 82 · function

```
bool llvm::MCInstPrinter::getUseMarkup() const
```

AST · строки 82–82

```
82 Возвращает UseMarkup
```

<a id="sym-1929733"></a>

## llvm::MCInstPrinter::setUseMarkup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 83 · function

```
void llvm::MCInstPrinter::setUseMarkup(bool Value)
```

Выполняет присваивание UseMarkup из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в UseMarkup значение Value
```

<a id="sym-1929734"></a>

## llvm::MCInstPrinter::markup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 86 · prototype

```
StringRef llvm::MCInstPrinter::markup(StringRef s) const
```

Комментарий исходника

```
Utility functions to make adding mark ups simpler.
```

<a id="sym-1929735"></a>

## llvm::MCInstPrinter::markup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 87 · prototype

```
StringRef llvm::MCInstPrinter::markup(StringRef a,StringRef b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929736"></a>

## llvm::MCInstPrinter::getPrintImmHex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 89 · function

```
bool llvm::MCInstPrinter::getPrintImmHex() const
```

AST · строки 89–89

```
89 Возвращает PrintImmHex
```

<a id="sym-1929737"></a>

## llvm::MCInstPrinter::setPrintImmHex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 90 · function

```
void llvm::MCInstPrinter::setPrintImmHex(bool Value)
```

Выполняет присваивание PrintImmHex из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в PrintImmHex значение Value
```

<a id="sym-1929738"></a>

## llvm::MCInstPrinter::getPrintHexStyle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 92 · function

```
HexStyle::Style llvm::MCInstPrinter::getPrintHexStyle() const
```

AST · строки 92–92

```
92 Возвращает PrintHexStyle
```

<a id="sym-1929739"></a>

## llvm::MCInstPrinter::setPrintHexStyle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 93 · function

```
void llvm::MCInstPrinter::setPrintHexStyle(HexStyle::Style Value)
```

Выполняет присваивание PrintHexStyle из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в PrintHexStyle значение Value
```

<a id="sym-1929740"></a>

## llvm::MCInstPrinter::formatImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 96 · function

```
format_object<int64_t> llvm::MCInstPrinter::formatImm(int64_t Value) const
```

AST · строки 96–98

```
97 Возвращает PrintImmHex ? formatHex(Value) : formatDec(Value)
```

<a id="sym-1929741"></a>

## llvm::MCInstPrinter::formatDec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 101 · prototype

```
format_object<int64_t> llvm::MCInstPrinter::formatDec(int64_t Value) const
```

Комментарий исходника

```
Utility functions to print decimal/hexadecimal values.
```

<a id="sym-1929742"></a>

## llvm::MCInstPrinter::formatHex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 102 · prototype

```
format_object<int64_t> llvm::MCInstPrinter::formatHex(int64_t Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929743"></a>

## llvm::MCInstPrinter::formatHex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstPrinter.h, строка 103 · prototype

```
format_object<uint64_t> llvm::MCInstPrinter::formatHex(uint64_t Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929744"></a>

## llvm::MCInstrAnalysis::MCInstrAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 30 · function

```
llvm::MCInstrAnalysis::MCInstrAnalysis(const MCInstrInfo * Info)
```

AST · строки 30–30

```
30 Инициализирует — : Info(Info)
30 Пустое тело функции.
```

<a id="sym-1929745"></a>

## llvm::MCInstrAnalysis::~MCInstrAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 32 · function

```
llvm::MCInstrAnalysis::~MCInstrAnalysis()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1929746"></a>

## llvm::MCInstrAnalysis::isBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 34 · function

```
bool llvm::MCInstrAnalysis::isBranch(const MCInst & Inst) const
```

AST · строки 34–36

```
35 Возвращает Info->get(Inst.getOpcode()).isBranch()
```

<a id="sym-1929747"></a>

## llvm::MCInstrAnalysis::isConditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 38 · function

```
bool llvm::MCInstrAnalysis::isConditionalBranch(const MCInst & Inst) const
```

AST · строки 38–40

```
39 Возвращает Info->get(Inst.getOpcode()).isConditionalBranch()
```

<a id="sym-1929748"></a>

## llvm::MCInstrAnalysis::isUnconditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 42 · function

```
bool llvm::MCInstrAnalysis::isUnconditionalBranch(const MCInst & Inst) const
```

AST · строки 42–44

```
43 Возвращает Info->get(Inst.getOpcode()).isUnconditionalBranch()
```

<a id="sym-1929749"></a>

## llvm::MCInstrAnalysis::isIndirectBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 46 · function

```
bool llvm::MCInstrAnalysis::isIndirectBranch(const MCInst & Inst) const
```

AST · строки 46–48

```
47 Возвращает Info->get(Inst.getOpcode()).isIndirectBranch()
```

<a id="sym-1929750"></a>

## llvm::MCInstrAnalysis::isCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 50 · function

```
bool llvm::MCInstrAnalysis::isCall(const MCInst & Inst) const
```

AST · строки 50–52

```
51 Возвращает Info->get(Inst.getOpcode()).isCall()
```

<a id="sym-1929751"></a>

## llvm::MCInstrAnalysis::isReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 54 · function

```
bool llvm::MCInstrAnalysis::isReturn(const MCInst & Inst) const
```

AST · строки 54–56

```
55 Возвращает Info->get(Inst.getOpcode()).isReturn()
```

<a id="sym-1929752"></a>

## llvm::MCInstrAnalysis::isTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 58 · function

```
bool llvm::MCInstrAnalysis::isTerminator(const MCInst & Inst) const
```

AST · строки 58–60

```
59 Возвращает Info->get(Inst.getOpcode()).isTerminator()
```

<a id="sym-1929753"></a>

## llvm::MCInstrAnalysis::evaluateBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrAnalysis.h, строка 65 · prototype

```
bool llvm::MCInstrAnalysis::evaluateBranch(const MCInst & Inst,uint64_t Addr,uint64_t Size,uint64_t & Target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929754"></a>

## llvm::MCOperandInfo::isLookupPtrRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 76 · function

```
bool llvm::MCOperandInfo::isLookupPtrRegClass() const
```

AST · строки 76–78

```
77 Возвращает Flags & (1 << MCOI::LookupPtrRegClass)
```

<a id="sym-1929755"></a>

## llvm::MCOperandInfo::isPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 82 · function

```
bool llvm::MCOperandInfo::isPredicate() const
```

AST · строки 82–82

```
82 Возвращает Flags & (1 << MCOI::Predicate)
```

<a id="sym-1929756"></a>

## llvm::MCOperandInfo::isOptionalDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 85 · function

```
bool llvm::MCOperandInfo::isOptionalDef() const
```

AST · строки 85–85

```
85 Возвращает Flags & (1 << MCOI::OptionalDef)
```

<a id="sym-1929757"></a>

## llvm::MCInstrDesc::getOperandConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 163 · function

```
int llvm::MCInstrDesc::getOperandConstraint(unsigned OpNum,MCOI::OperandConstraint Constraint) const
```

AST · строки 163–171

```
165 Если (OpNum < NumOperands && (OpInfo[OpNum].Constraints & (1 << Constraint)))
167   Объявляет — unsigned Pos = 16 + Constraint * 4;
168   Возвращает (int)(OpInfo[OpNum].Constraints >> Pos) & 0xf
170 Возвращает -1
```

<a id="sym-1929758"></a>

## llvm::MCInstrDesc::getDeprecatedInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 175 · prototype

```
bool llvm::MCInstrDesc::getDeprecatedInfo(MCInst & MI,const MCSubtargetInfo & STI,std::string & Info) const
```

Комментарий исходника

```
\brief Returns true if a certain instruction is deprecated and if so
returns the reason in \p Info.
```

<a id="sym-1929759"></a>

## llvm::MCInstrDesc::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 179 · function

```
unsigned llvm::MCInstrDesc::getOpcode() const
```

AST · строки 179–179

```
179 Возвращает Opcode
```

<a id="sym-1929760"></a>

## llvm::MCInstrDesc::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 186 · function

```
unsigned llvm::MCInstrDesc::getNumOperands() const
```

AST · строки 186–186

```
186 Возвращает NumOperands
```

<a id="sym-1929761"></a>

## llvm::MCInstrDesc::getNumDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 192 · function

```
unsigned llvm::MCInstrDesc::getNumDefs() const
```

AST · строки 192–192

```
192 Возвращает NumDefs
```

<a id="sym-1929762"></a>

## llvm::MCInstrDesc::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 195 · function

```
unsigned llvm::MCInstrDesc::getFlags() const
```

AST · строки 195–195

```
195 Возвращает Flags
```

<a id="sym-1929763"></a>

## llvm::MCInstrDesc::isVariadic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 201 · function

```
bool llvm::MCInstrDesc::isVariadic() const
```

AST · строки 201–201

```
201 Возвращает Flags & (1 << MCID::Variadic)
```

<a id="sym-1929764"></a>

## llvm::MCInstrDesc::hasOptionalDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 205 · function

```
bool llvm::MCInstrDesc::hasOptionalDef() const
```

AST · строки 205–205

```
205 Возвращает Flags & (1 << MCID::HasOptionalDef)
```

<a id="sym-1929765"></a>

## llvm::MCInstrDesc::isPseudo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 209 · function

```
bool llvm::MCInstrDesc::isPseudo() const
```

AST · строки 209–209

```
209 Возвращает Flags & (1 << MCID::Pseudo)
```

<a id="sym-1929766"></a>

## llvm::MCInstrDesc::isReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 212 · function

```
bool llvm::MCInstrDesc::isReturn() const
```

AST · строки 212–212

```
212 Возвращает Flags & (1 << MCID::Return)
```

<a id="sym-1929767"></a>

## llvm::MCInstrDesc::isCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 215 · function

```
bool llvm::MCInstrDesc::isCall() const
```

AST · строки 215–215

```
215 Возвращает Flags & (1 << MCID::Call)
```

<a id="sym-1929768"></a>

## llvm::MCInstrDesc::isBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 220 · function

```
bool llvm::MCInstrDesc::isBarrier() const
```

AST · строки 220–220

```
220 Возвращает Flags & (1 << MCID::Barrier)
```

<a id="sym-1929769"></a>

## llvm::MCInstrDesc::isTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 228 · function

```
bool llvm::MCInstrDesc::isTerminator() const
```

AST · строки 228–228

```
228 Возвращает Flags & (1 << MCID::Terminator)
```

<a id="sym-1929770"></a>

## llvm::MCInstrDesc::isBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 234 · function

```
bool llvm::MCInstrDesc::isBranch() const
```

AST · строки 234–234

```
234 Возвращает Flags & (1 << MCID::Branch)
```

<a id="sym-1929771"></a>

## llvm::MCInstrDesc::isIndirectBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 238 · function

```
bool llvm::MCInstrDesc::isIndirectBranch() const
```

AST · строки 238–238

```
238 Возвращает Flags & (1 << MCID::IndirectBranch)
```

<a id="sym-1929772"></a>

## llvm::MCInstrDesc::isConditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 244 · function

```
bool llvm::MCInstrDesc::isConditionalBranch() const
```

AST · строки 244–246

```
245 Возвращает isBranch() && !isBarrier() && !isIndirectBranch()
```

<a id="sym-1929773"></a>

## llvm::MCInstrDesc::isUnconditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 252 · function

```
bool llvm::MCInstrDesc::isUnconditionalBranch() const
```

AST · строки 252–254

```
253 Возвращает isBranch() && isBarrier() && !isIndirectBranch()
```

<a id="sym-1929774"></a>

## llvm::MCInstrDesc::mayAffectControlFlow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 259 · prototype

```
bool llvm::MCInstrDesc::mayAffectControlFlow(const MCInst & MI,const MCRegisterInfo & RI) const
```

Комментарий исходника

```
\brief Return true if this is a branch or an instruction which directly
writes to the program counter. Considered 'may' affect rather than
'does' affect as things like predication are not taken into account.
```

<a id="sym-1929775"></a>

## llvm::MCInstrDesc::isPredicable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 265 · function

```
bool llvm::MCInstrDesc::isPredicable() const
```

AST · строки 265–265

```
265 Возвращает Flags & (1 << MCID::Predicable)
```

<a id="sym-1929776"></a>

## llvm::MCInstrDesc::isCompare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 268 · function

```
bool llvm::MCInstrDesc::isCompare() const
```

AST · строки 268–268

```
268 Возвращает Flags & (1 << MCID::Compare)
```

<a id="sym-1929777"></a>

## llvm::MCInstrDesc::isMoveImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 272 · function

```
bool llvm::MCInstrDesc::isMoveImmediate() const
```

AST · строки 272–272

```
272 Возвращает Flags & (1 << MCID::MoveImm)
```

<a id="sym-1929778"></a>

## llvm::MCInstrDesc::isBitcast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 275 · function

```
bool llvm::MCInstrDesc::isBitcast() const
```

AST · строки 275–275

```
275 Возвращает Flags & (1 << MCID::Bitcast)
```

<a id="sym-1929779"></a>

## llvm::MCInstrDesc::isSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 278 · function

```
bool llvm::MCInstrDesc::isSelect() const
```

AST · строки 278–278

```
278 Возвращает Flags & (1 << MCID::Select)
```

<a id="sym-1929780"></a>

## llvm::MCInstrDesc::isNotDuplicable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 283 · function

```
bool llvm::MCInstrDesc::isNotDuplicable() const
```

AST · строки 283–283

```
283 Возвращает Flags & (1 << MCID::NotDuplicable)
```

<a id="sym-1929781"></a>

## llvm::MCInstrDesc::hasDelaySlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 287 · function

```
bool llvm::MCInstrDesc::hasDelaySlot() const
```

AST · строки 287–287

```
287 Возвращает Flags & (1 << MCID::DelaySlot)
```

<a id="sym-1929782"></a>

## llvm::MCInstrDesc::canFoldAsLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 296 · function

```
bool llvm::MCInstrDesc::canFoldAsLoad() const
```

AST · строки 296–296

```
296 Возвращает Flags & (1 << MCID::FoldableAsLoad)
```

<a id="sym-1929783"></a>

## llvm::MCInstrDesc::isRegSequenceLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 308 · function

```
bool llvm::MCInstrDesc::isRegSequenceLike() const
```

AST · строки 308–308

```
308 Возвращает Flags & (1 << MCID::RegSequence)
```

<a id="sym-1929784"></a>

## llvm::MCInstrDesc::isExtractSubregLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 321 · function

```
bool llvm::MCInstrDesc::isExtractSubregLike() const
```

AST · строки 321–323

```
322 Возвращает Flags & (1 << MCID::ExtractSubreg)
```

<a id="sym-1929785"></a>

## llvm::MCInstrDesc::isInsertSubregLike

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 335 · function

```
bool llvm::MCInstrDesc::isInsertSubregLike() const
```

AST · строки 335–335

```
335 Возвращает Flags & (1 << MCID::InsertSubreg)
```

<a id="sym-1929786"></a>

## llvm::MCInstrDesc::isConvergent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 342 · function

```
bool llvm::MCInstrDesc::isConvergent() const
```

AST · строки 342–342

```
342 Возвращает Flags & (1 << MCID::Convergent)
```

<a id="sym-1929787"></a>

## llvm::MCInstrDesc::mayLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 351 · function

```
bool llvm::MCInstrDesc::mayLoad() const
```

AST · строки 351–351

```
351 Возвращает Flags & (1 << MCID::MayLoad)
```

<a id="sym-1929788"></a>

## llvm::MCInstrDesc::mayStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 357 · function

```
bool llvm::MCInstrDesc::mayStore() const
```

AST · строки 357–357

```
357 Возвращает Flags & (1 << MCID::MayStore)
```

<a id="sym-1929789"></a>

## llvm::MCInstrDesc::hasUnmodeledSideEffects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 371 · function

```
bool llvm::MCInstrDesc::hasUnmodeledSideEffects() const
```

AST · строки 371–373

```
372 Возвращает Flags & (1 << MCID::UnmodeledSideEffects)
```

<a id="sym-1929790"></a>

## llvm::MCInstrDesc::isCommutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 389 · function

```
bool llvm::MCInstrDesc::isCommutable() const
```

AST · строки 389–389

```
389 Возвращает Flags & (1 << MCID::Commutable)
```

<a id="sym-1929791"></a>

## llvm::MCInstrDesc::isConvertibleTo3Addr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 405 · function

```
bool llvm::MCInstrDesc::isConvertibleTo3Addr() const
```

AST · строки 405–407

```
406 Возвращает Flags & (1 << MCID::ConvertibleTo3Addr)
```

<a id="sym-1929792"></a>

## llvm::MCInstrDesc::usesCustomInsertionHook

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 417 · function

```
bool llvm::MCInstrDesc::usesCustomInsertionHook() const
```

AST · строки 417–419

```
418 Возвращает Flags & (1 << MCID::UsesCustomInserter)
```

<a id="sym-1929793"></a>

## llvm::MCInstrDesc::hasPostISelHook

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 425 · function

```
bool llvm::MCInstrDesc::hasPostISelHook() const
```

AST · строки 425–425

```
425 Возвращает Flags & (1 << MCID::HasPostISelHook)
```

<a id="sym-1929794"></a>

## llvm::MCInstrDesc::isRematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 433 · function

```
bool llvm::MCInstrDesc::isRematerializable() const
```

AST · строки 433–435

```
434 Возвращает Flags & (1 << MCID::Rematerializable)
```

<a id="sym-1929795"></a>

## llvm::MCInstrDesc::isAsCheapAsAMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 446 · function

```
bool llvm::MCInstrDesc::isAsCheapAsAMove() const
```

AST · строки 446–446

```
446 Возвращает Flags & (1 << MCID::CheapAsAMove)
```

<a id="sym-1929796"></a>

## llvm::MCInstrDesc::hasExtraSrcRegAllocReq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 454 · function

```
bool llvm::MCInstrDesc::hasExtraSrcRegAllocReq() const
```

AST · строки 454–456

```
455 Возвращает Flags & (1 << MCID::ExtraSrcRegAllocReq)
```

<a id="sym-1929797"></a>

## llvm::MCInstrDesc::hasExtraDefRegAllocReq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 464 · function

```
bool llvm::MCInstrDesc::hasExtraDefRegAllocReq() const
```

AST · строки 464–466

```
465 Возвращает Flags & (1 << MCID::ExtraDefRegAllocReq)
```

<a id="sym-1929798"></a>

## llvm::MCInstrDesc::getImplicitUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 476 · function

```
const uint16_t * llvm::MCInstrDesc::getImplicitUses() const
```

AST · строки 476–476

```
476 Возвращает ImplicitUses
```

<a id="sym-1929799"></a>

## llvm::MCInstrDesc::getNumImplicitUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 479 · function

```
unsigned llvm::MCInstrDesc::getNumImplicitUses() const
```

AST · строки 479–486

```
480 Если (!ImplicitUses)
481   Возвращает 0
482 Объявляет — unsigned i = 0;
483 Цикл — for (; ImplicitUses[i]; ++i) /*empty*/
484   Операция — ;
485 Возвращает i
```

<a id="sym-1929800"></a>

## llvm::MCInstrDesc::getImplicitDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 498 · function

```
const uint16_t * llvm::MCInstrDesc::getImplicitDefs() const
```

AST · строки 498–498

```
498 Возвращает ImplicitDefs
```

<a id="sym-1929801"></a>

## llvm::MCInstrDesc::getNumImplicitDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 501 · function

```
unsigned llvm::MCInstrDesc::getNumImplicitDefs() const
```

AST · строки 501–508

```
502 Если (!ImplicitDefs)
503   Возвращает 0
504 Объявляет — unsigned i = 0;
505 Цикл — for (; ImplicitDefs[i]; ++i) /*empty*/
506   Операция — ;
507 Возвращает i
```

<a id="sym-1929802"></a>

## llvm::MCInstrDesc::hasImplicitUseOfPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 512 · function

```
bool llvm::MCInstrDesc::hasImplicitUseOfPhysReg(unsigned Reg) const
```

AST · строки 512–518

```
513 Если (const uint16_t *ImpUses = ImplicitUses)
514   Цикл — for (; *ImpUses; ++ImpUses)
515     Если (*ImpUses == Reg)
516       Возвращает true
517 Возвращает false
```

<a id="sym-1929803"></a>

## llvm::MCInstrDesc::hasImplicitDefOfPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 522 · prototype

```
bool llvm::MCInstrDesc::hasImplicitDefOfPhysReg(unsigned Reg,const MCRegisterInfo * MRI=nullptr) const
```

Комментарий исходника

```
\brief Return true if this instruction implicitly
defines the specified physical register.
```

<a id="sym-1929804"></a>

## llvm::MCInstrDesc::getSchedClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 529 · function

```
unsigned llvm::MCInstrDesc::getSchedClass() const
```

AST · строки 529–529

```
529 Возвращает SchedClass
```

<a id="sym-1929805"></a>

## llvm::MCInstrDesc::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 533 · function

```
unsigned llvm::MCInstrDesc::getSize() const
```

AST · строки 533–533

```
533 Возвращает Size
```

<a id="sym-1929806"></a>

## llvm::MCInstrDesc::findFirstPredOperandIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 538 · function

```
int llvm::MCInstrDesc::findFirstPredOperandIdx() const
```

AST · строки 538–545

```
539 Если (isPredicable())
540   Цикл — for (unsigned i = 0, e = getNumOperands(); i != e; ++i)
541     Если (OpInfo[i].isPredicate())
542       Возвращает i
544 Возвращает -1
```

<a id="sym-1929807"></a>

## llvm::MCInstrDesc::hasDefOfPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrDesc.h, строка 551 · prototype

```
bool llvm::MCInstrDesc::hasDefOfPhysReg(const MCInst & MI,unsigned Reg,const MCRegisterInfo & RI) const
```

Комментарий исходника

```
\brief Return true if this instruction defines the specified physical
register, either explicitly or implicitly.
```

<a id="sym-1929808"></a>

## llvm::MCInstrInfo::InitMCInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrInfo.h, строка 33 · function

```
void llvm::MCInstrInfo::InitMCInstrInfo(const MCInstrDesc * D,const unsigned * NI,const char * ND,unsigned NO)
```

AST · строки 33–39

```
35 Записывает в Desc значение D
36 Записывает в InstrNameIndices значение NI
37 Записывает в InstrNameData значение ND
38 Записывает в NumOpcodes значение NO
```

<a id="sym-1929809"></a>

## llvm::MCInstrInfo::getNumOpcodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrInfo.h, строка 41 · function

```
unsigned llvm::MCInstrInfo::getNumOpcodes() const
```

AST · строки 41–41

```
41 Возвращает NumOpcodes
```

<a id="sym-1929810"></a>

## llvm::MCInstrInfo::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrInfo.h, строка 45 · function

```
const MCInstrDesc & llvm::MCInstrInfo::get(unsigned Opcode) const
```

Границы Ctags · строки 45–48

```
46 Вызывает assert(Opcode < NumOpcodes && "Invalid opcode!")
47 Возвращает Desc[Opcode]
```

<a id="sym-1929811"></a>

## llvm::MCInstrInfo::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrInfo.h, строка 51 · function

```
const char * llvm::MCInstrInfo::getName(unsigned Opcode) const
```

AST · строки 51–54

```
52 Вызывает assert(Opcode < NumOpcodes && "Invalid opcode!")
53 Возвращает &InstrNameData[InstrNameIndices[Opcode]]
```

<a id="sym-1929812"></a>

## llvm::InstrStage::getCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 71 · function

```
unsigned llvm::InstrStage::getCycles() const
```

AST · строки 71–73

```
72 Возвращает Cycles_
```

<a id="sym-1929813"></a>

## llvm::InstrStage::getUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 76 · function

```
unsigned llvm::InstrStage::getUnits() const
```

AST · строки 76–78

```
77 Возвращает Units_
```

<a id="sym-1929814"></a>

## llvm::InstrStage::getReservationKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 80 · function

```
ReservationKinds llvm::InstrStage::getReservationKind() const
```

AST · строки 80–82

```
81 Возвращает Kind_
```

<a id="sym-1929815"></a>

## llvm::InstrStage::getNextCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 86 · function

```
unsigned llvm::InstrStage::getNextCycles() const
```

AST · строки 86–88

```
87 Возвращает (NextCycles_ >= 0) ? (unsigned)NextCycles_ : Cycles_
```

<a id="sym-1929816"></a>

## llvm::InstrItineraryData::InstrItineraryData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 117 · function

```
llvm::InstrItineraryData::InstrItineraryData()
```

AST · строки 117–119

```
117 Инициализирует — : SchedModel(MCSchedModel::GetDefaultSchedModel()), Stages(nullptr), OperandCycles(nullptr), Forwardings(nullptr), Itineraries(nullptr)
119 Пустое тело функции.
```

<a id="sym-1929817"></a>

## llvm::InstrItineraryData::InstrItineraryData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 121 · function

```
llvm::InstrItineraryData::InstrItineraryData(const MCSchedModel & SM,const InstrStage * S,const unsigned * OS,const unsigned * F)
```

AST · строки 121–124

```
123 Инициализирует — : SchedModel(SM), Stages(S), OperandCycles(OS), Forwardings(F), Itineraries(SchedModel.InstrItineraries)
124 Пустое тело функции.
```

<a id="sym-1929818"></a>

## llvm::InstrItineraryData::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 127 · function

```
bool llvm::InstrItineraryData::isEmpty() const
```

Результат определяет оператор == для левого операнда Itineraries и правого операнда nullptr.

AST · строки 127–127

```
127 Возвращает Itineraries == nullptr
```

<a id="sym-1929819"></a>

## llvm::InstrItineraryData::isEndMarker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 130 · function

```
bool llvm::InstrItineraryData::isEndMarker(unsigned ItinClassIndx) const
```

AST · строки 130–133

```
131 Возвращает ((Itineraries[ItinClassIndx].FirstStage == ~0U) && (Itineraries[ItinClassIndx].LastStage == ~0U))
```

<a id="sym-1929820"></a>

## llvm::InstrItineraryData::beginStage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 136 · function

```
const InstrStage * llvm::InstrItineraryData::beginStage(unsigned ItinClassIndx) const
```

AST · строки 136–139

```
137 Объявляет — unsigned StageIdx = Itineraries[ItinClassIndx].FirstStage;
138 Возвращает Stages + StageIdx
```

<a id="sym-1929821"></a>

## llvm::InstrItineraryData::endStage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 142 · function

```
const InstrStage * llvm::InstrItineraryData::endStage(unsigned ItinClassIndx) const
```

AST · строки 142–145

```
143 Объявляет — unsigned StageIdx = Itineraries[ItinClassIndx].LastStage;
144 Возвращает Stages + StageIdx
```

<a id="sym-1929822"></a>

## llvm::InstrItineraryData::getStageLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 150 · function

```
unsigned llvm::InstrItineraryData::getStageLatency(unsigned ItinClassIndx) const
```

AST · строки 150–164

```
153 Если (isEmpty())
154   Возвращает 1
157 Объявляет — unsigned Latency = 0, StartCycle = 0;
158 Цикл — for (const InstrStage *IS = beginStage(ItinClassIndx), *E = endStage(ItinClassIndx); IS != E; ++IS)
160   Записывает в Latency значение std::max(Latency, StartCycle + IS->getCycles())
161   Обновляет StartCycle операцией += с IS->getNextCycles()
163 Возвращает Latency
```

<a id="sym-1929823"></a>

## llvm::InstrItineraryData::getOperandCycle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 168 · function

```
int llvm::InstrItineraryData::getOperandCycle(unsigned ItinClassIndx,unsigned OperandIdx) const
```

AST · строки 168–178

```
169 Если (isEmpty())
170   Возвращает -1
172 Объявляет — unsigned FirstIdx = Itineraries[ItinClassIndx].FirstOperandCycle;
173 Объявляет — unsigned LastIdx = Itineraries[ItinClassIndx].LastOperandCycle;
174 Если ((FirstIdx + OperandIdx) >= LastIdx)
175   Возвращает -1
177 Возвращает (int)OperandCycles[FirstIdx + OperandIdx]
```

<a id="sym-1929824"></a>

## llvm::InstrItineraryData::hasPipelineForwarding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 185 · function

```
bool llvm::InstrItineraryData::hasPipelineForwarding(unsigned DefClass,unsigned DefIdx,unsigned UseClass,unsigned UseIdx) const
```

AST · строки 185–201

```
187 Объявляет — unsigned FirstDefIdx = Itineraries[DefClass].FirstOperandCycle;
188 Объявляет — unsigned LastDefIdx = Itineraries[DefClass].LastOperandCycle;
189 Если ((FirstDefIdx + DefIdx) >= LastDefIdx)
190   Возвращает false
191 Если (Forwardings[FirstDefIdx + DefIdx] == 0)
192   Возвращает false
194 Объявляет — unsigned FirstUseIdx = Itineraries[UseClass].FirstOperandCycle;
195 Объявляет — unsigned LastUseIdx = Itineraries[UseClass].LastOperandCycle;
196 Если ((FirstUseIdx + UseIdx) >= LastUseIdx)
197   Возвращает false
199 Возвращает Forwardings[FirstDefIdx + DefIdx] == Forwardings[FirstUseIdx + UseIdx]
```

<a id="sym-1929825"></a>

## llvm::InstrItineraryData::getOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 206 · function

```
int llvm::InstrItineraryData::getOperandLatency(unsigned DefClass,unsigned DefIdx,unsigned UseClass,unsigned UseIdx) const
```

AST · строки 206–225

```
208 Если (isEmpty())
209   Возвращает -1
211 Объявляет — int DefCycle = getOperandCycle(DefClass, DefIdx);
212 Если (DefCycle == -1)
213   Возвращает -1
215 Объявляет — int UseCycle = getOperandCycle(UseClass, UseIdx);
216 Если (UseCycle == -1)
217   Возвращает -1
219 Записывает в UseCycle значение DefCycle - UseCycle + 1
220 Если (UseCycle > 0 && hasPipelineForwarding(DefClass, DefIdx, UseClass, UseIdx))
223   Операция — --UseCycle
224 Возвращает UseCycle
```

<a id="sym-1929826"></a>

## llvm::InstrItineraryData::getNumMicroOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCInstrItineraries.h, строка 229 · function

```
int llvm::InstrItineraryData::getNumMicroOps(unsigned ItinClassIndx) const
```

AST · строки 229–233

```
230 Если (isEmpty())
231   Возвращает 1
232 Возвращает Itineraries[ItinClassIndx].NumMicroOps
```

<a id="sym-1929827"></a>

## llvm::MCLabel::MCLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 32 · function

```
llvm::MCLabel::MCLabel(unsigned instance)
```

AST · строки 32–32

```
32 Инициализирует — : Instance(instance)
32 Пустое тело функции.
```

<a id="sym-1929828"></a>

## llvm::MCLabel::MCLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 34 · prototype

```
llvm::MCLabel::MCLabel(const MCLabel &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1929829"></a>

## llvm::MCLabel::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 35 · prototype

```
void llvm::MCLabel::operator =(const MCLabel &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1929830"></a>

## llvm::MCLabel::getInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 39 · function

```
unsigned llvm::MCLabel::getInstance() const
```

AST · строки 39–39

```
39 Возвращает Instance
```

<a id="sym-1929831"></a>

## llvm::MCLabel::incInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 42 · function

```
unsigned llvm::MCLabel::incInstance()
```

AST · строки 42–42

```
42 Возвращает ++Instance
```

<a id="sym-1929832"></a>

## llvm::MCLabel::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 45 · prototype

```
void llvm::MCLabel::print(raw_ostream & OS) const
```

Комментарий исходника

```
\brief Print the value to the stream \p OS.
```

<a id="sym-1929833"></a>

## llvm::MCLabel::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 48 · prototype

```
void llvm::MCLabel::dump() const
```

Комментарий исходника

```
\brief Print the value to stderr.
```

<a id="sym-1929834"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLabel.h, строка 51 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MCLabel & Label)
```

Границы Ctags · строки 51–54

```
52 Вызывает Label.print(OS)
53 Возвращает OS
```

<a id="sym-1929835"></a>

## llvm::MCLOHDirectiveName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 44 · function

```
StringRef llvm::MCLOHDirectiveName()
```

Возвращает результат StringRef с аргументами ".loh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает StringRef(".loh")
```

<a id="sym-1929836"></a>

## llvm::isValidMCLOHType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 48 · function

```
bool llvm::isValidMCLOHType(unsigned Kind)
```

AST · строки 48–50

```
49 Возвращает Kind >= MCLOH_AdrpAdrp && Kind <= MCLOH_AdrpLdrGot
```

<a id="sym-1929837"></a>

## llvm::MCLOHNameToId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 52 · function

```
int llvm::MCLOHNameToId(StringRef Name)
```

AST с фрагментами · строки 52–64

```
53 Операция — #define MCLOHCaseNameToId(Name) .Case(#Name, MCLOH_ ## Name)
54 Возвращает StringSwitch<int>(Name)
55 Вызывает MCLOHCaseNameToId(AdrpAdrp)
56 Вызывает MCLOHCaseNameToId(AdrpLdr)
57 Вызывает MCLOHCaseNameToId(AdrpAddLdr)
58 Вызывает MCLOHCaseNameToId(AdrpLdrGotLdr)
59 Вызывает MCLOHCaseNameToId(AdrpAddStr)
60 Вызывает MCLOHCaseNameToId(AdrpLdrGotStr)
61 Вызывает MCLOHCaseNameToId(AdrpAdd)
62 Вызывает MCLOHCaseNameToId(AdrpLdrGot) .Default(-1)
```

<a id="sym-1929838"></a>

## llvm::MCLOHIdToName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 66 · function

```
StringRef llvm::MCLOHIdToName(MCLOHType Kind)
```

AST · строки 66–79

```
67 Операция — #define MCLOHCaseIdToName(Name) case MCLOH_ ## Name: return StringRef(#Name);
68 Выбор ветви — switch (Kind)
69   Вызывает MCLOHCaseIdToName(AdrpAdrp)
70   Вызывает MCLOHCaseIdToName(AdrpLdr)
71   Вызывает MCLOHCaseIdToName(AdrpAddLdr)
72   Вызывает MCLOHCaseIdToName(AdrpLdrGotLdr)
73   Вызывает MCLOHCaseIdToName(AdrpAddStr)
74   Вызывает MCLOHCaseIdToName(AdrpLdrGotStr)
75   Вызывает MCLOHCaseIdToName(AdrpAdd)
76   Вызывает MCLOHCaseIdToName(AdrpLdrGot)
78 Возвращает StringRef()
```

<a id="sym-1929839"></a>

## llvm::MCLOHIdToNbArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 81 · function

```
int llvm::MCLOHIdToNbArgs(MCLOHType Kind)
```

AST · строки 81–97

```
82 Выбор ветви — switch (Kind)
84   Ветка MCLOH_AdrpAdrp
85   Ветка MCLOH_AdrpLdr
86   Ветка MCLOH_AdrpAdd
87   Ветка MCLOH_AdrpLdrGot
88     Возвращает 2
90   Ветка MCLOH_AdrpAddLdr
91   Ветка MCLOH_AdrpLdrGotLdr
92   Ветка MCLOH_AdrpAddStr
93   Ветка MCLOH_AdrpLdrGotStr
94     Возвращает 3
96 Возвращает -1
```

<a id="sym-1929840"></a>

## llvm::MCLOHDirective::emit_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 109 · prototype

```
void llvm::MCLOHDirective::emit_impl(raw_ostream & OutStream,const MachObjectWriter & ObjWriter,const MCAsmLayout & Layout) const
```

Комментарий исходника

```
Emit this directive in \p OutStream using the information available
in the given \p ObjWriter and \p Layout to get the address of the
arguments within the object file.
```

<a id="sym-1929841"></a>

## llvm::MCLOHDirective::MCLOHDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 115 · function

```
llvm::MCLOHDirective::MCLOHDirective(MCLOHType Kind,const LOHArgs & Args)
```

AST · строки 115–118

```
116 Инициализирует — : Kind(Kind), Args(Args.begin(), Args.end())
117 Вызывает assert(isValidMCLOHType(Kind) && "Invalid LOH directive type!")
```

<a id="sym-1929842"></a>

## llvm::MCLOHDirective::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 120 · function

```
MCLOHType llvm::MCLOHDirective::getKind() const
```

AST · строки 120–120

```
120 Возвращает Kind
```

<a id="sym-1929843"></a>

## llvm::MCLOHDirective::getArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 122 · function

```
const LOHArgs & llvm::MCLOHDirective::getArgs() const
```

Границы Ctags · строки 122–122

```
122 Возвращает Args
```

<a id="sym-1929844"></a>

## llvm::MCLOHDirective::emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 126 · function

```
void llvm::MCLOHDirective::emit(MachObjectWriter & ObjWriter,const MCAsmLayout & Layout) const
```

AST · строки 126–129

```
127 Объявляет — raw_ostream &OutStream = ObjWriter.getStream();
128 Вызывает emit_impl(OutStream, ObjWriter, Layout)
```

<a id="sym-1929845"></a>

## llvm::MCLOHDirective::getEmitSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 133 · function

```
uint64_t llvm::MCLOHDirective::getEmitSize(const MachObjectWriter & ObjWriter,const MCAsmLayout & Layout) const
```

AST · строки 133–150

```
135 Операция — class raw_counting_ostream : public raw_ostream { uint64_t Count; void write_impl(const char *, size_t size) override { Count += size; } uint64_t current_pos() const override { return Count; } public: raw_counting_ostream() : Count(0) {} ~raw_counting_ostream() override { flush(); } }
147 Объявляет — raw_counting_ostream OutStream;
148 Вызывает emit_impl(OutStream, ObjWriter, Layout)
149 Возвращает OutStream.tell()
```

<a id="sym-1929846"></a>

## llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 138 · function

```
void llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::write_impl(const char *,size_t size)
```

AST · строки 138–138

```
138 Обновляет Count операцией += с size
```

<a id="sym-1929847"></a>

## llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 140 · function

```
uint64_t llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::current_pos() const
```

AST · строки 140–140

```
140 Возвращает Count
```

<a id="sym-1929848"></a>

## llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::raw_counting_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 143 · function

```
llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::raw_counting_ostream()
```

AST · строки 143–143

```
143 Инициализирует — : Count(0)
143 Пустое тело функции.
```

<a id="sym-1929849"></a>

## llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::~raw_counting_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 144 · function

```
llvm::MCLOHDirective::getEmitSize::raw_counting_ostream::~raw_counting_ostream()
```

Передаёт управление flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает flush()
```

<a id="sym-1929850"></a>

## llvm::MCLOHContainer::MCLOHContainer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 163 · function

```
llvm::MCLOHContainer::MCLOHContainer()
```

AST · строки 163–163

```
163 Инициализирует — : EmitSize(0)
163 Пустое тело функции.
```

<a id="sym-1929851"></a>

## llvm::MCLOHContainer::getDirectives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 166 · function

```
const LOHDirectives & llvm::MCLOHContainer::getDirectives() const
```

Границы Ctags · строки 166–168

```
167 Возвращает Directives
```

<a id="sym-1929852"></a>

## llvm::MCLOHContainer::addDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 172 · function

```
void llvm::MCLOHContainer::addDirective(MCLOHType Kind,const MCLOHDirective::LOHArgs & Args)
```

AST · строки 172–174

```
173 Вызывает Directives.push_back(MCLOHDirective(Kind, Args))
```

<a id="sym-1929853"></a>

## llvm::MCLOHContainer::getEmitSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 177 · function

```
uint64_t llvm::MCLOHContainer::getEmitSize(const MachObjectWriter & ObjWriter,const MCAsmLayout & Layout) const
```

AST · строки 177–184

```
179 Если (!EmitSize)
180   Перебор — for (const MCLOHDirective &D : Directives)
181     Обновляет EmitSize операцией += с D.getEmitSize(ObjWriter, Layout)
183 Возвращает EmitSize
```

<a id="sym-1929854"></a>

## llvm::MCLOHContainer::emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 188 · function

```
void llvm::MCLOHContainer::emit(MachObjectWriter & ObjWriter,const MCAsmLayout & Layout) const
```

AST · строки 188–191

```
189 Перебор — for (const MCLOHDirective &D : Directives)
190   Вызывает D.emit(ObjWriter, Layout)
```

<a id="sym-1929855"></a>

## llvm::MCLOHContainer::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCLinkerOptimizationHint.h, строка 193 · function

```
void llvm::MCLOHContainer::reset()
```

AST · строки 193–196

```
194 Вызывает Directives.clear()
195 Записывает в EmitSize значение 0
```

<a id="sym-1929856"></a>

## llvm::MCMachObjectTargetWriter::MCMachObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 33 · prototype

```
llvm::MCMachObjectTargetWriter::MCMachObjectTargetWriter(bool Is64Bit_,uint32_t CPUType_,uint32_t CPUSubtype_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929857"></a>

## llvm::MCMachObjectTargetWriter::setLocalDifferenceRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 36 · function

```
void llvm::MCMachObjectTargetWriter::setLocalDifferenceRelocationType(unsigned Type)
```

Выполняет присваивание LocalDifference_RIT из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–38

```
37 Записывает в LocalDifference_RIT значение Type
```

<a id="sym-1929858"></a>

## llvm::MCMachObjectTargetWriter::~MCMachObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 41 · prototype

```
llvm::MCMachObjectTargetWriter::~MCMachObjectTargetWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929859"></a>

## llvm::MCMachObjectTargetWriter::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 46 · function

```
void llvm::MCMachObjectTargetWriter::reset()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1929860"></a>

## llvm::MCMachObjectTargetWriter::is64Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 53 · function

```
bool llvm::MCMachObjectTargetWriter::is64Bit() const
```

AST · строки 53–53

```
53 Возвращает Is64Bit
```

<a id="sym-1929861"></a>

## llvm::MCMachObjectTargetWriter::getCPUType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 54 · function

```
uint32_t llvm::MCMachObjectTargetWriter::getCPUType() const
```

AST · строки 54–54

```
54 Возвращает CPUType
```

<a id="sym-1929862"></a>

## llvm::MCMachObjectTargetWriter::getCPUSubtype

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 55 · function

```
uint32_t llvm::MCMachObjectTargetWriter::getCPUSubtype() const
```

AST · строки 55–55

```
55 Возвращает CPUSubtype
```

<a id="sym-1929863"></a>

## llvm::MCMachObjectTargetWriter::getLocalDifferenceRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 56 · function

```
unsigned llvm::MCMachObjectTargetWriter::getLocalDifferenceRelocationType() const
```

AST · строки 56–58

```
57 Возвращает LocalDifference_RIT
```

<a id="sym-1929864"></a>

## llvm::MCMachObjectTargetWriter::recordRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 65 · prototype

```
void llvm::MCMachObjectTargetWriter::recordRelocation(MachObjectWriter * Writer,MCAssembler & Asm,const MCAsmLayout & Layout,const MCFragment * Fragment,const MCFixup & Fixup,MCValue Target,uint64_t & FixedValue)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929865"></a>

## llvm::MachObjectWriter::MachSymbolData::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 82 · prototype

```
bool llvm::MachObjectWriter::MachSymbolData::operator <(const MachSymbolData & RHS) const
```

Комментарий исходника

```
Support lexicographic sorting.
```

<a id="sym-1929866"></a>

## llvm::MachObjectWriter::RelAndSymbol::RelAndSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 94 · function

```
llvm::MachObjectWriter::RelAndSymbol::RelAndSymbol(const MCSymbol * Sym,const MachO::any_relocation_info & MRE)
```

AST · строки 94–95

```
95 Инициализирует — : Sym(Sym), MRE(MRE)
95 Пустое тело функции.
```

<a id="sym-1929867"></a>

## llvm::MachObjectWriter::findSymbolData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 114 · prototype

```
MachSymbolData * llvm::MachObjectWriter::findSymbolData(const MCSymbol & Sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929868"></a>

## llvm::MachObjectWriter::MachObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 117 · function

```
llvm::MachObjectWriter::MachObjectWriter(MCMachObjectTargetWriter * MOTW,raw_pwrite_stream & OS,bool IsLittleEndian)
```

AST · строки 117–119

```
119 Инициализирует — : MCObjectWriter(OS, IsLittleEndian), TargetObjectWriter(MOTW)
119 Пустое тело функции.
```

<a id="sym-1929869"></a>

## llvm::MachObjectWriter::findAliasedSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 121 · prototype

```
const MCSymbol & llvm::MachObjectWriter::findAliasedSymbol(const MCSymbol & Sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929870"></a>

## llvm::MachObjectWriter::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 126 · prototype

```
void llvm::MachObjectWriter::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1929871"></a>

## llvm::MachObjectWriter::isFixupKindPCRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 133 · prototype

```
bool llvm::MachObjectWriter::isFixupKindPCRel(const MCAssembler & Asm,unsigned Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929872"></a>

## llvm::MachObjectWriter::getSectionAddressMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 135 · function

```
SectionAddrMap & llvm::MachObjectWriter::getSectionAddressMap()
```

Границы Ctags · строки 135–135

```
135 Возвращает SectionAddress
```

<a id="sym-1929873"></a>

## llvm::MachObjectWriter::getSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 137 · function

```
uint64_t llvm::MachObjectWriter::getSectionAddress(const MCSection * Sec) const
```

Возвращает результат SectionAddress.lookup с аргументами Sec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает SectionAddress.lookup(Sec)
```

<a id="sym-1929874"></a>

## llvm::MachObjectWriter::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 140 · prototype

```
uint64_t llvm::MachObjectWriter::getSymbolAddress(const MCSymbol & S,const MCAsmLayout & Layout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929875"></a>

## llvm::MachObjectWriter::getFragmentAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 142 · prototype

```
uint64_t llvm::MachObjectWriter::getFragmentAddress(const MCFragment * Fragment,const MCAsmLayout & Layout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929876"></a>

## llvm::MachObjectWriter::getPaddingSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 145 · prototype

```
uint64_t llvm::MachObjectWriter::getPaddingSize(const MCSection * SD,const MCAsmLayout & Layout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929877"></a>

## llvm::MachObjectWriter::doesSymbolRequireExternRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 147 · prototype

```
bool llvm::MachObjectWriter::doesSymbolRequireExternRelocation(const MCSymbol & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929878"></a>

## llvm::MachObjectWriter::is64Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 154 · function

```
bool llvm::MachObjectWriter::is64Bit() const
```

Возвращает результат TargetObjectWriter->is64Bit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает TargetObjectWriter->is64Bit()
```

<a id="sym-1929879"></a>

## llvm::MachObjectWriter::isX86_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 155 · function

```
bool llvm::MachObjectWriter::isX86_64() const
```

AST · строки 155–158

```
156 Объявляет — uint32_t CPUType = TargetObjectWriter->getCPUType();
157 Возвращает CPUType == MachO::CPU_TYPE_X86_64
```

<a id="sym-1929880"></a>

## llvm::MachObjectWriter::writeHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 162 · prototype

```
void llvm::MachObjectWriter::writeHeader(unsigned NumLoadCommands,unsigned LoadCommandsSize,bool SubsectionsViaSymbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929881"></a>

## llvm::MachObjectWriter::writeSegmentLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 169 · prototype

```
void llvm::MachObjectWriter::writeSegmentLoadCommand(unsigned NumSections,uint64_t VMSize,uint64_t SectionDataStartOffset,uint64_t SectionDataSize)
```

Комментарий исходника

```
Write a segment load command.

\param NumSections The number of sections in this segment.
\param SectionDataSize The total size of the sections.
```

<a id="sym-1929882"></a>

## llvm::MachObjectWriter::writeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 173 · prototype

```
void llvm::MachObjectWriter::writeSection(const MCAssembler & Asm,const MCAsmLayout & Layout,const MCSection & Sec,uint64_t FileOffset,uint64_t RelocationsStart,unsigned NumRelocations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929883"></a>

## llvm::MachObjectWriter::writeSymtabLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 177 · prototype

```
void llvm::MachObjectWriter::writeSymtabLoadCommand(uint32_t SymbolOffset,uint32_t NumSymbols,uint32_t StringTableOffset,uint32_t StringTableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929884"></a>

## llvm::MachObjectWriter::writeDysymtabLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 181 · prototype

```
void llvm::MachObjectWriter::writeDysymtabLoadCommand(uint32_t FirstLocalSymbol,uint32_t NumLocalSymbols,uint32_t FirstExternalSymbol,uint32_t NumExternalSymbols,uint32_t FirstUndefinedSymbol,uint32_t NumUndefinedSymbols,uint32_t IndirectSymbolOffset,uint32_t NumIndirectSymbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929885"></a>

## llvm::MachObjectWriter::writeNlist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 187 · prototype

```
void llvm::MachObjectWriter::writeNlist(MachSymbolData & MSD,const MCAsmLayout & Layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929886"></a>

## llvm::MachObjectWriter::writeLinkeditLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 189 · prototype

```
void llvm::MachObjectWriter::writeLinkeditLoadCommand(uint32_t Type,uint32_t DataOffset,uint32_t DataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929887"></a>

## llvm::MachObjectWriter::writeLinkerOptionsLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 192 · prototype

```
void llvm::MachObjectWriter::writeLinkerOptionsLoadCommand(const std::vector<std::string> & Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929888"></a>

## llvm::MachObjectWriter::addRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 213 · function

```
void llvm::MachObjectWriter::addRelocation(const MCSymbol * RelSymbol,const MCSection * Sec,MachO::any_relocation_info & MRE)
```

AST · строки 213–217

```
215 Объявляет — RelAndSymbol P(RelSymbol, MRE);
216 Вызывает Relocations[Sec].push_back(P)
```

<a id="sym-1929889"></a>

## llvm::MachObjectWriter::recordScatteredRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 219 · prototype

```
void llvm::MachObjectWriter::recordScatteredRelocation(const MCAssembler & Asm,const MCAsmLayout & Layout,const MCFragment * Fragment,const MCFixup & Fixup,MCValue Target,unsigned Log2Size,uint64_t & FixedValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929890"></a>

## llvm::MachObjectWriter::recordTLVPRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 225 · prototype

```
void llvm::MachObjectWriter::recordTLVPRelocation(const MCAssembler & Asm,const MCAsmLayout & Layout,const MCFragment * Fragment,const MCFixup & Fixup,MCValue Target,uint64_t & FixedValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929891"></a>

## llvm::MachObjectWriter::recordRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 229 · prototype

```
void llvm::MachObjectWriter::recordRelocation(MCAssembler & Asm,const MCAsmLayout & Layout,const MCFragment * Fragment,const MCFixup & Fixup,MCValue Target,bool & IsPCRel,uint64_t & FixedValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929892"></a>

## llvm::MachObjectWriter::bindIndirectSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 234 · prototype

```
void llvm::MachObjectWriter::bindIndirectSymbols(MCAssembler & Asm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929893"></a>

## llvm::MachObjectWriter::computeSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 237 · prototype

```
void llvm::MachObjectWriter::computeSymbolTable(MCAssembler & Asm,std::vector<MachSymbolData> & LocalSymbolData,std::vector<MachSymbolData> & ExternalSymbolData,std::vector<MachSymbolData> & UndefinedSymbolData)
```

Комментарий исходника

```
Compute the symbol table data.
```

<a id="sym-1929894"></a>

## llvm::MachObjectWriter::computeSectionAddresses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 242 · prototype

```
void llvm::MachObjectWriter::computeSectionAddresses(const MCAssembler & Asm,const MCAsmLayout & Layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929895"></a>

## llvm::MachObjectWriter::executePostLayoutBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 245 · prototype

```
void llvm::MachObjectWriter::executePostLayoutBinding(MCAssembler & Asm,const MCAsmLayout & Layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929896"></a>

## llvm::MachObjectWriter::isSymbolRefDifferenceFullyResolvedImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 248 · prototype

```
bool llvm::MachObjectWriter::isSymbolRefDifferenceFullyResolvedImpl(const MCAssembler & Asm,const MCSymbol & SymA,const MCFragment & FB,bool InSet,bool IsPCRel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929897"></a>

## llvm::MachObjectWriter::writeObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 253 · prototype

```
void llvm::MachObjectWriter::writeObject(MCAssembler & Asm,const MCAsmLayout & Layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929898"></a>

## llvm::createMachObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCMachObjectWriter.h, строка 263 · prototype

```
MCObjectWriter * llvm::createMachObjectWriter(MCMachObjectTargetWriter * MOTW,raw_pwrite_stream & OS,bool IsLittleEndian)
```

Комментарий исходника

```
Construct a new Mach-O writer instance.

This routine takes ownership of the target writer subclass.

\param MOTW - The target specific Mach-O writer subclass.
\param OS - The stream to write to.
\returns The constructed object writer.
```

<a id="sym-1929899"></a>

## llvm::MCObjectFileInfo::InitMCObjectFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 190 · prototype

```
void llvm::MCObjectFileInfo::InitMCObjectFileInfo(const Triple & TT,Reloc::Model RM,CodeModel::Model CM,MCContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929900"></a>

## llvm::MCObjectFileInfo::InitMCObjectFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 193 · prototype

```
LLVM_ATTRIBUTE_DEPRECATED (void,"StringRef GNU Triple argument replaced by a llvm::Triple object") llvm::MCObjectFileInfo::InitMCObjectFileInfo(StringRef TT,Reloc::Model RM,CodeModel::Model CM,MCContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929901"></a>

## llvm::MCObjectFileInfo::getSupportsWeakOmittedEHFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 197 · function

```
bool llvm::MCObjectFileInfo::getSupportsWeakOmittedEHFrame() const
```

AST · строки 197–199

```
198 Возвращает SupportsWeakOmittedEHFrame
```

<a id="sym-1929902"></a>

## llvm::MCObjectFileInfo::getSupportsCompactUnwindWithoutEHFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 200 · function

```
bool llvm::MCObjectFileInfo::getSupportsCompactUnwindWithoutEHFrame() const
```

AST · строки 200–202

```
201 Возвращает SupportsCompactUnwindWithoutEHFrame
```

<a id="sym-1929903"></a>

## llvm::MCObjectFileInfo::getCommDirectiveSupportsAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 203 · function

```
bool llvm::MCObjectFileInfo::getCommDirectiveSupportsAlignment() const
```

AST · строки 203–205

```
204 Возвращает CommDirectiveSupportsAlignment
```

<a id="sym-1929904"></a>

## llvm::MCObjectFileInfo::getPersonalityEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 207 · function

```
unsigned llvm::MCObjectFileInfo::getPersonalityEncoding() const
```

AST · строки 207–207

```
207 Возвращает PersonalityEncoding
```

<a id="sym-1929905"></a>

## llvm::MCObjectFileInfo::getLSDAEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 208 · function

```
unsigned llvm::MCObjectFileInfo::getLSDAEncoding() const
```

AST · строки 208–208

```
208 Возвращает LSDAEncoding
```

<a id="sym-1929906"></a>

## llvm::MCObjectFileInfo::getFDEEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 209 · function

```
unsigned llvm::MCObjectFileInfo::getFDEEncoding() const
```

AST · строки 209–209

```
209 Возвращает FDECFIEncoding
```

<a id="sym-1929907"></a>

## llvm::MCObjectFileInfo::getTTypeEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 210 · function

```
unsigned llvm::MCObjectFileInfo::getTTypeEncoding() const
```

AST · строки 210–210

```
210 Возвращает TTypeEncoding
```

<a id="sym-1929908"></a>

## llvm::MCObjectFileInfo::getCompactUnwindDwarfEHFrameOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 212 · function

```
unsigned llvm::MCObjectFileInfo::getCompactUnwindDwarfEHFrameOnly() const
```

AST · строки 212–214

```
213 Возвращает CompactUnwindDwarfEHFrameOnly
```

<a id="sym-1929909"></a>

## llvm::MCObjectFileInfo::getTextSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 216 · function

```
MCSection * llvm::MCObjectFileInfo::getTextSection() const
```

AST · строки 216–216

```
216 Возвращает TextSection
```

<a id="sym-1929910"></a>

## llvm::MCObjectFileInfo::getDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 217 · function

```
MCSection * llvm::MCObjectFileInfo::getDataSection() const
```

AST · строки 217–217

```
217 Возвращает DataSection
```

<a id="sym-1929911"></a>

## llvm::MCObjectFileInfo::getBSSSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 218 · function

```
MCSection * llvm::MCObjectFileInfo::getBSSSection() const
```

AST · строки 218–218

```
218 Возвращает BSSSection
```

<a id="sym-1929912"></a>

## llvm::MCObjectFileInfo::getLSDASection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 219 · function

```
MCSection * llvm::MCObjectFileInfo::getLSDASection() const
```

AST · строки 219–219

```
219 Возвращает LSDASection
```

<a id="sym-1929913"></a>

## llvm::MCObjectFileInfo::getCompactUnwindSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 220 · function

```
MCSection * llvm::MCObjectFileInfo::getCompactUnwindSection() const
```

AST · строки 220–220

```
220 Возвращает CompactUnwindSection
```

<a id="sym-1929914"></a>

## llvm::MCObjectFileInfo::getDwarfAbbrevSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 221 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAbbrevSection() const
```

AST · строки 221–221

```
221 Возвращает DwarfAbbrevSection
```

<a id="sym-1929915"></a>

## llvm::MCObjectFileInfo::getDwarfInfoSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 222 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfInfoSection() const
```

AST · строки 222–222

```
222 Возвращает DwarfInfoSection
```

<a id="sym-1929916"></a>

## llvm::MCObjectFileInfo::getDwarfLineSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 223 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfLineSection() const
```

AST · строки 223–223

```
223 Возвращает DwarfLineSection
```

<a id="sym-1929917"></a>

## llvm::MCObjectFileInfo::getDwarfFrameSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 224 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfFrameSection() const
```

AST · строки 224–224

```
224 Возвращает DwarfFrameSection
```

<a id="sym-1929918"></a>

## llvm::MCObjectFileInfo::getDwarfPubNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 225 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfPubNamesSection() const
```

AST · строки 225–225

```
225 Возвращает DwarfPubNamesSection
```

<a id="sym-1929919"></a>

## llvm::MCObjectFileInfo::getDwarfPubTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 226 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfPubTypesSection() const
```

AST · строки 226–226

```
226 Возвращает DwarfPubTypesSection
```

<a id="sym-1929920"></a>

## llvm::MCObjectFileInfo::getDwarfGnuPubNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 227 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfGnuPubNamesSection() const
```

AST · строки 227–229

```
228 Возвращает DwarfGnuPubNamesSection
```

<a id="sym-1929921"></a>

## llvm::MCObjectFileInfo::getDwarfGnuPubTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 230 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfGnuPubTypesSection() const
```

AST · строки 230–232

```
231 Возвращает DwarfGnuPubTypesSection
```

<a id="sym-1929922"></a>

## llvm::MCObjectFileInfo::getDwarfDebugInlineSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 233 · function

```
const MCSection * llvm::MCObjectFileInfo::getDwarfDebugInlineSection() const
```

AST · строки 233–235

```
234 Возвращает DwarfDebugInlineSection
```

<a id="sym-1929923"></a>

## llvm::MCObjectFileInfo::getDwarfStrSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 236 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfStrSection() const
```

AST · строки 236–236

```
236 Возвращает DwarfStrSection
```

<a id="sym-1929924"></a>

## llvm::MCObjectFileInfo::getDwarfLocSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 237 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfLocSection() const
```

AST · строки 237–237

```
237 Возвращает DwarfLocSection
```

<a id="sym-1929925"></a>

## llvm::MCObjectFileInfo::getDwarfARangesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 238 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfARangesSection() const
```

AST · строки 238–238

```
238 Возвращает DwarfARangesSection
```

<a id="sym-1929926"></a>

## llvm::MCObjectFileInfo::getDwarfRangesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 239 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfRangesSection() const
```

AST · строки 239–239

```
239 Возвращает DwarfRangesSection
```

<a id="sym-1929927"></a>

## llvm::MCObjectFileInfo::getDwarfAccelNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 242 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAccelNamesSection() const
```

AST · строки 242–244

```
243 Возвращает DwarfAccelNamesSection
```

<a id="sym-1929928"></a>

## llvm::MCObjectFileInfo::getDwarfAccelObjCSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 245 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAccelObjCSection() const
```

AST · строки 245–245

```
245 Возвращает DwarfAccelObjCSection
```

<a id="sym-1929929"></a>

## llvm::MCObjectFileInfo::getDwarfAccelNamespaceSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 246 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAccelNamespaceSection() const
```

AST · строки 246–248

```
247 Возвращает DwarfAccelNamespaceSection
```

<a id="sym-1929930"></a>

## llvm::MCObjectFileInfo::getDwarfAccelTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 249 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAccelTypesSection() const
```

AST · строки 249–251

```
250 Возвращает DwarfAccelTypesSection
```

<a id="sym-1929931"></a>

## llvm::MCObjectFileInfo::getDwarfInfoDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 252 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfInfoDWOSection() const
```

AST · строки 252–252

```
252 Возвращает DwarfInfoDWOSection
```

<a id="sym-1929932"></a>

## llvm::MCObjectFileInfo::getDwarfTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 253 · prototype

```
MCSection * llvm::MCObjectFileInfo::getDwarfTypesSection(uint64_t Hash) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929933"></a>

## llvm::MCObjectFileInfo::getDwarfTypesDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 254 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfTypesDWOSection() const
```

AST · строки 254–254

```
254 Возвращает DwarfTypesDWOSection
```

<a id="sym-1929934"></a>

## llvm::MCObjectFileInfo::getDwarfAbbrevDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 255 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAbbrevDWOSection() const
```

AST · строки 255–255

```
255 Возвращает DwarfAbbrevDWOSection
```

<a id="sym-1929935"></a>

## llvm::MCObjectFileInfo::getDwarfStrDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 256 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfStrDWOSection() const
```

AST · строки 256–256

```
256 Возвращает DwarfStrDWOSection
```

<a id="sym-1929936"></a>

## llvm::MCObjectFileInfo::getDwarfLineDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 257 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfLineDWOSection() const
```

AST · строки 257–257

```
257 Возвращает DwarfLineDWOSection
```

<a id="sym-1929937"></a>

## llvm::MCObjectFileInfo::getDwarfLocDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 258 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfLocDWOSection() const
```

AST · строки 258–258

```
258 Возвращает DwarfLocDWOSection
```

<a id="sym-1929938"></a>

## llvm::MCObjectFileInfo::getDwarfStrOffDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 259 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfStrOffDWOSection() const
```

AST · строки 259–259

```
259 Возвращает DwarfStrOffDWOSection
```

<a id="sym-1929939"></a>

## llvm::MCObjectFileInfo::getDwarfAddrSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 260 · function

```
MCSection * llvm::MCObjectFileInfo::getDwarfAddrSection() const
```

AST · строки 260–260

```
260 Возвращает DwarfAddrSection
```

<a id="sym-1929940"></a>

## llvm::MCObjectFileInfo::getCOFFDebugSymbolsSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 262 · function

```
MCSection * llvm::MCObjectFileInfo::getCOFFDebugSymbolsSection() const
```

AST · строки 262–264

```
263 Возвращает COFFDebugSymbolsSection
```

<a id="sym-1929941"></a>

## llvm::MCObjectFileInfo::getTLSExtraDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 266 · function

```
MCSection * llvm::MCObjectFileInfo::getTLSExtraDataSection() const
```

AST · строки 266–266

```
266 Возвращает TLSExtraDataSection
```

<a id="sym-1929942"></a>

## llvm::MCObjectFileInfo::getTLSDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 267 · function

```
const MCSection * llvm::MCObjectFileInfo::getTLSDataSection() const
```

AST · строки 267–267

```
267 Возвращает TLSDataSection
```

<a id="sym-1929943"></a>

## llvm::MCObjectFileInfo::getTLSBSSSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 268 · function

```
MCSection * llvm::MCObjectFileInfo::getTLSBSSSection() const
```

AST · строки 268–268

```
268 Возвращает TLSBSSSection
```

<a id="sym-1929944"></a>

## llvm::MCObjectFileInfo::getStackMapSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 270 · function

```
MCSection * llvm::MCObjectFileInfo::getStackMapSection() const
```

AST · строки 270–270

```
270 Возвращает StackMapSection
```

<a id="sym-1929945"></a>

## llvm::MCObjectFileInfo::getFaultMapSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 271 · function

```
MCSection * llvm::MCObjectFileInfo::getFaultMapSection() const
```

AST · строки 271–271

```
271 Возвращает FaultMapSection
```

<a id="sym-1929946"></a>

## llvm::MCObjectFileInfo::getDataRelSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 274 · function

```
MCSection * llvm::MCObjectFileInfo::getDataRelSection() const
```

AST · строки 274–274

```
274 Возвращает DataRelSection
```

<a id="sym-1929947"></a>

## llvm::MCObjectFileInfo::getDataRelLocalSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 275 · function

```
const MCSection * llvm::MCObjectFileInfo::getDataRelLocalSection() const
```

AST · строки 275–277

```
276 Возвращает DataRelLocalSection
```

<a id="sym-1929948"></a>

## llvm::MCObjectFileInfo::getDataRelROSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 278 · function

```
MCSection * llvm::MCObjectFileInfo::getDataRelROSection() const
```

AST · строки 278–278

```
278 Возвращает DataRelROSection
```

<a id="sym-1929949"></a>

## llvm::MCObjectFileInfo::getDataRelROLocalSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 279 · function

```
MCSection * llvm::MCObjectFileInfo::getDataRelROLocalSection() const
```

AST · строки 279–279

```
279 Возвращает DataRelROLocalSection
```

<a id="sym-1929950"></a>

## llvm::MCObjectFileInfo::getMergeableConst4Section

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 280 · function

```
const MCSection * llvm::MCObjectFileInfo::getMergeableConst4Section() const
```

AST · строки 280–282

```
281 Возвращает MergeableConst4Section
```

<a id="sym-1929951"></a>

## llvm::MCObjectFileInfo::getMergeableConst8Section

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 283 · function

```
const MCSection * llvm::MCObjectFileInfo::getMergeableConst8Section() const
```

AST · строки 283–285

```
284 Возвращает MergeableConst8Section
```

<a id="sym-1929952"></a>

## llvm::MCObjectFileInfo::getMergeableConst16Section

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 286 · function

```
const MCSection * llvm::MCObjectFileInfo::getMergeableConst16Section() const
```

AST · строки 286–288

```
287 Возвращает MergeableConst16Section
```

<a id="sym-1929953"></a>

## llvm::MCObjectFileInfo::getTLSTLVSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 291 · function

```
const MCSection * llvm::MCObjectFileInfo::getTLSTLVSection() const
```

AST · строки 291–291

```
291 Возвращает TLSTLVSection
```

<a id="sym-1929954"></a>

## llvm::MCObjectFileInfo::getTLSThreadInitSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 292 · function

```
const MCSection * llvm::MCObjectFileInfo::getTLSThreadInitSection() const
```

AST · строки 292–294

```
293 Возвращает TLSThreadInitSection
```

<a id="sym-1929955"></a>

## llvm::MCObjectFileInfo::getCStringSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 295 · function

```
const MCSection * llvm::MCObjectFileInfo::getCStringSection() const
```

AST · строки 295–295

```
295 Возвращает CStringSection
```

<a id="sym-1929956"></a>

## llvm::MCObjectFileInfo::getUStringSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 296 · function

```
const MCSection * llvm::MCObjectFileInfo::getUStringSection() const
```

AST · строки 296–296

```
296 Возвращает UStringSection
```

<a id="sym-1929957"></a>

## llvm::MCObjectFileInfo::getTextCoalSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 297 · function

```
MCSection * llvm::MCObjectFileInfo::getTextCoalSection() const
```

AST · строки 297–297

```
297 Возвращает TextCoalSection
```

<a id="sym-1929958"></a>

## llvm::MCObjectFileInfo::getConstTextCoalSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 298 · function

```
const MCSection * llvm::MCObjectFileInfo::getConstTextCoalSection() const
```

AST · строки 298–300

```
299 Возвращает ConstTextCoalSection
```

<a id="sym-1929959"></a>

## llvm::MCObjectFileInfo::getConstDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 301 · function

```
const MCSection * llvm::MCObjectFileInfo::getConstDataSection() const
```

AST · строки 301–301

```
301 Возвращает ConstDataSection
```

<a id="sym-1929960"></a>

## llvm::MCObjectFileInfo::getDataCoalSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 302 · function

```
const MCSection * llvm::MCObjectFileInfo::getDataCoalSection() const
```

AST · строки 302–302

```
302 Возвращает DataCoalSection
```

<a id="sym-1929961"></a>

## llvm::MCObjectFileInfo::getDataCommonSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 303 · function

```
const MCSection * llvm::MCObjectFileInfo::getDataCommonSection() const
```

AST · строки 303–303

```
303 Возвращает DataCommonSection
```

<a id="sym-1929962"></a>

## llvm::MCObjectFileInfo::getDataBSSSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 304 · function

```
MCSection * llvm::MCObjectFileInfo::getDataBSSSection() const
```

AST · строки 304–304

```
304 Возвращает DataBSSSection
```

<a id="sym-1929963"></a>

## llvm::MCObjectFileInfo::getFourByteConstantSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 305 · function

```
const MCSection * llvm::MCObjectFileInfo::getFourByteConstantSection() const
```

AST · строки 305–307

```
306 Возвращает FourByteConstantSection
```

<a id="sym-1929964"></a>

## llvm::MCObjectFileInfo::getEightByteConstantSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 308 · function

```
const MCSection * llvm::MCObjectFileInfo::getEightByteConstantSection() const
```

AST · строки 308–310

```
309 Возвращает EightByteConstantSection
```

<a id="sym-1929965"></a>

## llvm::MCObjectFileInfo::getSixteenByteConstantSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 311 · function

```
const MCSection * llvm::MCObjectFileInfo::getSixteenByteConstantSection() const
```

AST · строки 311–313

```
312 Возвращает SixteenByteConstantSection
```

<a id="sym-1929966"></a>

## llvm::MCObjectFileInfo::getLazySymbolPointerSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 314 · function

```
MCSection * llvm::MCObjectFileInfo::getLazySymbolPointerSection() const
```

AST · строки 314–316

```
315 Возвращает LazySymbolPointerSection
```

<a id="sym-1929967"></a>

## llvm::MCObjectFileInfo::getNonLazySymbolPointerSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 317 · function

```
MCSection * llvm::MCObjectFileInfo::getNonLazySymbolPointerSection() const
```

AST · строки 317–319

```
318 Возвращает NonLazySymbolPointerSection
```

<a id="sym-1929968"></a>

## llvm::MCObjectFileInfo::getDrectveSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 322 · function

```
MCSection * llvm::MCObjectFileInfo::getDrectveSection() const
```

AST · строки 322–322

```
322 Возвращает DrectveSection
```

<a id="sym-1929969"></a>

## llvm::MCObjectFileInfo::getPDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 323 · function

```
MCSection * llvm::MCObjectFileInfo::getPDataSection() const
```

AST · строки 323–323

```
323 Возвращает PDataSection
```

<a id="sym-1929970"></a>

## llvm::MCObjectFileInfo::getXDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 324 · function

```
MCSection * llvm::MCObjectFileInfo::getXDataSection() const
```

AST · строки 324–324

```
324 Возвращает XDataSection
```

<a id="sym-1929971"></a>

## llvm::MCObjectFileInfo::getSXDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 325 · function

```
MCSection * llvm::MCObjectFileInfo::getSXDataSection() const
```

AST · строки 325–325

```
325 Возвращает SXDataSection
```

<a id="sym-1929972"></a>

## llvm::MCObjectFileInfo::getEHFrameSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 327 · function

```
MCSection * llvm::MCObjectFileInfo::getEHFrameSection()
```

AST · строки 327–331

```
328 Если (!EHFrameSection)
329   Вызывает InitEHFrameSection()
330 Возвращает EHFrameSection
```

<a id="sym-1929973"></a>

## llvm::MCObjectFileInfo::getObjectFileType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 334 · function

```
Environment llvm::MCObjectFileInfo::getObjectFileType() const
```

AST · строки 334–334

```
334 Возвращает Env
```

<a id="sym-1929974"></a>

## llvm::MCObjectFileInfo::getRelocM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 336 · function

```
Reloc::Model llvm::MCObjectFileInfo::getRelocM() const
```

AST · строки 336–336

```
336 Возвращает RelocM
```

<a id="sym-1929975"></a>

## llvm::MCObjectFileInfo::initMachOMCObjectFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 345 · prototype

```
void llvm::MCObjectFileInfo::initMachOMCObjectFileInfo(Triple T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929976"></a>

## llvm::MCObjectFileInfo::initELFMCObjectFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 346 · prototype

```
void llvm::MCObjectFileInfo::initELFMCObjectFileInfo(Triple T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929977"></a>

## llvm::MCObjectFileInfo::initCOFFMCObjectFileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 347 · prototype

```
void llvm::MCObjectFileInfo::initCOFFMCObjectFileInfo(Triple T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929978"></a>

## llvm::MCObjectFileInfo::InitEHFrameSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 350 · prototype

```
void llvm::MCObjectFileInfo::InitEHFrameSection()
```

Комментарий исходника

```
Initialize EHFrameSection on demand.
```

<a id="sym-1929979"></a>

## llvm::MCObjectFileInfo::getTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectFileInfo.h, строка 353 · function

```
const Triple & llvm::MCObjectFileInfo::getTargetTriple() const
```

Границы Ctags · строки 353–353

```
353 Возвращает TT
```

<a id="sym-1929980"></a>

## llvm::MCObjectStreamer::EmitInstToData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 43 · prototype

```
void llvm::MCObjectStreamer::EmitInstToData(const MCInst & Inst,const MCSubtargetInfo &)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1929981"></a>

## llvm::MCObjectStreamer::EmitCFIStartProcImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 44 · prototype

```
void llvm::MCObjectStreamer::EmitCFIStartProcImpl(MCDwarfFrameInfo & Frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929982"></a>

## llvm::MCObjectStreamer::EmitCFIEndProcImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 45 · prototype

```
void llvm::MCObjectStreamer::EmitCFIEndProcImpl(MCDwarfFrameInfo & Frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929983"></a>

## llvm::MCObjectStreamer::MCObjectStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 48 · prototype

```
llvm::MCObjectStreamer::MCObjectStreamer(MCContext & Context,MCAsmBackend & TAB,raw_pwrite_stream & OS,MCCodeEmitter * Emitter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929984"></a>

## llvm::MCObjectStreamer::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 54 · prototype

```
void llvm::MCObjectStreamer::reset()
```

Комментарий исходника

```
state management
```

<a id="sym-1929985"></a>

## llvm::MCObjectStreamer::isIntegratedAssemblerRequired

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 57 · function

```
bool llvm::MCObjectStreamer::isIntegratedAssemblerRequired() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1929986"></a>

## llvm::MCObjectStreamer::EmitFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 59 · prototype

```
void llvm::MCObjectStreamer::EmitFrames(MCAsmBackend * MAB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929987"></a>

## llvm::MCObjectStreamer::EmitCFISections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 60 · prototype

```
void llvm::MCObjectStreamer::EmitCFISections(bool EH,bool Debug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929988"></a>

## llvm::MCObjectStreamer::getCurrentFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 63 · prototype

```
MCFragment * llvm::MCObjectStreamer::getCurrentFragment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1929989"></a>

## llvm::MCObjectStreamer::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 65 · function

```
void llvm::MCObjectStreamer::insert(MCFragment * F)
```

AST · строки 65–70

```
66 Вызывает flushPendingLabels(F)
67 Объявляет — MCSection *CurSection = getCurrentSectionOnly();
68 Вызывает CurSection->getFragmentList().insert(CurInsertionPoint, F)
69 Вызывает F->setParent(CurSection)
```

<a id="sym-1929990"></a>

## llvm::MCObjectStreamer::getOrCreateDataFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 74 · prototype

```
MCDataFragment * llvm::MCObjectStreamer::getOrCreateDataFragment()
```

Комментарий исходника

```
Get a data fragment to write into, creating a new one if the current
fragment is not a data fragment.
```

<a id="sym-1929991"></a>

## llvm::MCObjectStreamer::changeSectionImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 76 · prototype

```
bool llvm::MCObjectStreamer::changeSectionImpl(MCSection * Section,const MCExpr * Subsection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929992"></a>

## llvm::MCObjectStreamer::flushPendingLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 82 · prototype

```
void llvm::MCObjectStreamer::flushPendingLabels(MCFragment * F,uint64_t FOffset=0)
```

Комментарий исходника

```
If any labels have been emitted but not assigned fragments, ensure that
they get assigned, either to F if possible or to a new data fragment.
Optionally, it is also possible to provide an offset \p FOffset, which
will be used as a symbol offset within the fragment.
```

<a id="sym-1929993"></a>

## llvm::MCObjectStreamer::visitUsedSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 85 · prototype

```
void llvm::MCObjectStreamer::visitUsedSymbol(const MCSymbol & Sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929994"></a>

## llvm::MCObjectStreamer::getAssembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 87 · function

```
MCAssembler & llvm::MCObjectStreamer::getAssembler()
```

Границы Ctags · строки 87–87

```
87 Возвращает *Assembler
```

<a id="sym-1929995"></a>

## llvm::MCObjectStreamer::EmitLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 92 · prototype

```
void llvm::MCObjectStreamer::EmitLabel(MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929996"></a>

## llvm::MCObjectStreamer::EmitAssignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 93 · prototype

```
void llvm::MCObjectStreamer::EmitAssignment(MCSymbol * Symbol,const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929997"></a>

## llvm::MCObjectStreamer::EmitValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 94 · prototype

```
void llvm::MCObjectStreamer::EmitValueImpl(const MCExpr * Value,unsigned Size,const SMLoc & Loc=SMLoc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1929998"></a>

## llvm::MCObjectStreamer::EmitULEB128Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 96 · prototype

```
void llvm::MCObjectStreamer::EmitULEB128Value(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1929999"></a>

## llvm::MCObjectStreamer::EmitSLEB128Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 97 · prototype

```
void llvm::MCObjectStreamer::EmitSLEB128Value(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930000"></a>

## llvm::MCObjectStreamer::EmitWeakReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 98 · prototype

```
void llvm::MCObjectStreamer::EmitWeakReference(MCSymbol * Alias,const MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

