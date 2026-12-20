# Записи 1916001–1917000

[По модулям](README.md) · [Предыдущий том](symbols-1916.md) · [Следующий том](symbols-1918.md)

<a id="sym-1916001"></a>

## llvm::DominanceFrontierBase::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 98 · prototype

```
bool llvm::DominanceFrontierBase::compare(DominanceFrontierBase<BlockT> & Other) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916034)

Комментарий исходника

```
compare - Return true if the other dominance frontier base matches
this dominance frontier base. Otherwise return false.
```

<a id="sym-1916002"></a>

## llvm::DominanceFrontierBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 102 · prototype

```
void llvm::DominanceFrontierBase::print(raw_ostream & OS) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916035)

Комментарий исходника

```
print - Convert to human readable form
```

<a id="sym-1916003"></a>

## llvm::DominanceFrontierBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 106 · prototype

```
void llvm::DominanceFrontierBase::dump() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916036)

<a id="sym-1916004"></a>

## llvm::ForwardDominanceFrontierBase::ForwardDominanceFrontierBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 124 · function

```
llvm::ForwardDominanceFrontierBase::ForwardDominanceFrontierBase()
```

AST · строки 124–124

```
124 Инициализирует — : DominanceFrontierBase<BlockT>(false)
124 Пустое тело функции.
```

<a id="sym-1916005"></a>

## llvm::ForwardDominanceFrontierBase::analyze

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 126 · function

```
void llvm::ForwardDominanceFrontierBase::analyze(DomTreeT & DT)
```

AST · строки 126–131

```
127 Записывает в this->Roots значение DT.getRoots()
128 Вызывает assert(this->Roots.size() == 1 && "Only one entry block for forward domfronts!")
130 Вызывает calculate(DT, DT[this->Roots[0]])
```

<a id="sym-1916006"></a>

## llvm::ForwardDominanceFrontierBase::calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 133 · prototype

```
const DomSetType & llvm::ForwardDominanceFrontierBase::calculate(const DomTreeT & DT,const DomTreeNodeT * Node)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 130](symbols-1917.md#sym-1916005)

<a id="sym-1916007"></a>

## llvm::DominanceFrontier::DominanceFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 148 · prototype

```
llvm::DominanceFrontier::DominanceFrontier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916008"></a>

## llvm::DominanceFrontier::getBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 150 · function

```
ForwardDominanceFrontierBase<BasicBlock> & llvm::DominanceFrontier::getBase()
```

Границы Ctags · строки 150–150

```
150 Возвращает Base
```

<a id="sym-1916009"></a>

## llvm::DominanceFrontier::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 152 · function

```
const std::vector<BasicBlock * > & llvm::DominanceFrontier::getRoots() const
```

Возвращает результат Base.getRoots без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–154

```
153 Возвращает Base.getRoots()
```

<a id="sym-1916010"></a>

## llvm::DominanceFrontier::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 156 · function

```
BasicBlock * llvm::DominanceFrontier::getRoot() const
```

Возвращает результат Base.getRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает Base.getRoot()
```

<a id="sym-1916011"></a>

## llvm::DominanceFrontier::isPostDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 158 · function

```
bool llvm::DominanceFrontier::isPostDominator() const
```

Возвращает результат Base.isPostDominator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает Base.isPostDominator()
```

<a id="sym-1916012"></a>

## llvm::DominanceFrontier::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 160 · function

```
iterator llvm::DominanceFrontier::begin()
```

Возвращает результат Base.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает Base.begin()
```

<a id="sym-1916013"></a>

## llvm::DominanceFrontier::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 162 · function

```
const_iterator llvm::DominanceFrontier::begin() const
```

Возвращает результат Base.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает Base.begin()
```

<a id="sym-1916014"></a>

## llvm::DominanceFrontier::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 164 · function

```
iterator llvm::DominanceFrontier::end()
```

Возвращает результат Base.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Base.end()
```

<a id="sym-1916015"></a>

## llvm::DominanceFrontier::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 166 · function

```
const_iterator llvm::DominanceFrontier::end() const
```

Возвращает результат Base.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Base.end()
```

<a id="sym-1916016"></a>

## llvm::DominanceFrontier::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 168 · function

```
iterator llvm::DominanceFrontier::find(BasicBlock * B)
```

Возвращает результат Base.find с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает Base.find(B)
```

<a id="sym-1916017"></a>

## llvm::DominanceFrontier::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 170 · function

```
const_iterator llvm::DominanceFrontier::find(BasicBlock * B) const
```

Возвращает результат Base.find с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает Base.find(B)
```

<a id="sym-1916018"></a>

## llvm::DominanceFrontier::addBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 172 · function

```
iterator llvm::DominanceFrontier::addBasicBlock(BasicBlock * BB,const DomSetType & frontier)
```

Возвращает результат Base.addBasicBlock с аргументами BB, frontier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает Base.addBasicBlock(BB, frontier)
```

<a id="sym-1916019"></a>

## llvm::DominanceFrontier::removeBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 176 · function

```
void llvm::DominanceFrontier::removeBlock(BasicBlock * BB)
```

Возвращает результат Base.removeBlock с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает Base.removeBlock(BB)
```

<a id="sym-1916020"></a>

## llvm::DominanceFrontier::addToFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 178 · function

```
void llvm::DominanceFrontier::addToFrontier(iterator I,BasicBlock * Node)
```

Возвращает результат Base.addToFrontier с аргументами I, Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает Base.addToFrontier(I, Node)
```

<a id="sym-1916021"></a>

## llvm::DominanceFrontier::removeFromFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 182 · function

```
void llvm::DominanceFrontier::removeFromFrontier(iterator I,BasicBlock * Node)
```

Возвращает результат Base.removeFromFrontier с аргументами I, Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–184

```
183 Возвращает Base.removeFromFrontier(I, Node)
```

<a id="sym-1916022"></a>

## llvm::DominanceFrontier::compareDomSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 186 · function

```
bool llvm::DominanceFrontier::compareDomSet(DomSetType & DS1,const DomSetType & DS2) const
```

Возвращает результат Base.compareDomSet с аргументами DS1, DS2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает Base.compareDomSet(DS1, DS2)
```

<a id="sym-1916023"></a>

## llvm::DominanceFrontier::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 190 · function

```
bool llvm::DominanceFrontier::compare(DominanceFrontierBase<BasicBlock> & Other) const
```

Возвращает результат Base.compare с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–192

```
191 Возвращает Base.compare(Other)
```

<a id="sym-1916024"></a>

## llvm::DominanceFrontier::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 194 · prototype

```
void llvm::DominanceFrontier::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916025"></a>

## llvm::DominanceFrontier::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 196 · prototype

```
bool llvm::DominanceFrontier::runOnFunction(Function &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916026"></a>

## llvm::DominanceFrontier::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 198 · prototype

```
void llvm::DominanceFrontier::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916027"></a>

## llvm::DominanceFrontier::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 200 · prototype

```
void llvm::DominanceFrontier::print(raw_ostream & OS,const Module * =nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916028"></a>

## llvm::DominanceFrontier::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 202 · prototype

```
void llvm::DominanceFrontier::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916029"></a>

## llvm::DFCalculateWorkObject::DFCalculateWorkObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 33 · function

```
llvm::DFCalculateWorkObject::DFCalculateWorkObject(BlockT * B,BlockT * P,const DomTreeNodeT * N,const DomTreeNodeT * PN)
```

AST · строки 33–35

```
35 Инициализирует — : currentBB(B), parentBB(P), Node(N), parentNode(PN)
35 Пустое тело функции.
```

<a id="sym-1916030"></a>

## llvm::DominanceFrontierBase::removeBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 43 · function

```
void llvm::DominanceFrontierBase::removeBlock(BlockT * BB)
```

AST · строки 43–48

```
44 Вызывает assert(find(BB) != end() && "Block is not in DominanceFrontier!")
45 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
46   Вызывает I->second.erase(BB)
47 Вызывает Frontiers.erase(BB)
```

<a id="sym-1916031"></a>

## llvm::DominanceFrontierBase::addToFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 51 · function

```
void llvm::DominanceFrontierBase::addToFrontier(iterator I,BlockT * Node)
```

AST · строки 51–56

```
53 Вызывает assert(I != end() && "BB is not in DominanceFrontier!")
54 Вызывает assert(I->second.count(Node) && "Node is not in DominanceFrontier of BB")
55 Вызывает I->second.erase(Node)
```

<a id="sym-1916032"></a>

## llvm::DominanceFrontierBase::removeFromFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 59 · function

```
void llvm::DominanceFrontierBase::removeFromFrontier(iterator I,BlockT * Node)
```

AST · строки 59–64

```
61 Вызывает assert(I != end() && "BB is not in DominanceFrontier!")
62 Вызывает assert(I->second.count(Node) && "Node is not in DominanceFrontier of BB")
63 Вызывает I->second.erase(Node)
```

<a id="sym-1916033"></a>

## llvm::DominanceFrontierBase::compareDomSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 67 · function

```
bool llvm::DominanceFrontierBase::compareDomSet(DomSetType & DS1,const DomSetType & DS2) const
```

AST · строки 67–89

```
69 Объявляет — std::set<BlockT *> tmpSet;
70 Перебор — for (BlockT *BB : DS2)
71   Вызывает tmpSet.insert(BB)
73 Цикл — for (typename DomSetType::const_iterator I = DS1.begin(), E = DS1.end(); I != E;)
75   Объявляет — BlockT *Node = *I++;
77   Если (tmpSet.erase(Node) == 0)
79     Возвращает true
82 Если (!tmpSet.empty())
84   Возвращает true
88 Возвращает false
```

<a id="sym-1916034"></a>

## llvm::DominanceFrontierBase::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 92 · function

```
bool llvm::DominanceFrontierBase::compare(DominanceFrontierBase<BlockT> & Other) const
```

AST · строки 92–119

```
94 Объявляет — DomSetMapType tmpFrontiers;
95 Цикл — for (typename DomSetMapType::const_iterator I = Other.begin(), E = Other.end(); I != E; ++I)
98   Вызывает tmpFrontiers.insert(std::make_pair(I->first, I->second))
100 Цикл — for (typename DomSetMapType::iterator I = tmpFrontiers.begin(), E = tmpFrontiers.end(); I != E;)
103   Объявляет — BlockT *Node = I->first;
104   Объявляет — const_iterator DFI = find(Node);
105   Если (DFI == end())
106     Возвращает true
108   Если (compareDomSet(I->second, DFI->second))
109     Возвращает true
111   Операция — ++I
112   Вызывает tmpFrontiers.erase(Node)
115 Если (!tmpFrontiers.empty())
116   Возвращает true
118 Возвращает false
```

<a id="sym-1916035"></a>

## llvm::DominanceFrontierBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 122 · function

```
void llvm::DominanceFrontierBase::print(raw_ostream & OS) const
```

AST · строки 122–142

```
123 Цикл — for (const_iterator I = begin(), E = end(); I != E; ++I)
124   Операция — OS << "  DomFrontier for BB "
125   Если (I->first)
126     Вызывает I->first->printAsOperand(OS, false)
127   Иначе
128     Операция — OS << " <<exit node>>"
129   Операция — OS << " is:\t"
131   Объявляет — const std::set<BlockT *> &BBs = I->second;
133   Перебор — for (const BlockT *BB : BBs)
134     Операция — OS << ' '
135     Если (BB)
136       Вызывает BB->printAsOperand(OS, false)
137     Иначе
138       Операция — OS << "<<exit node>>"
140   Операция — OS << '\n'
```

<a id="sym-1916036"></a>

## llvm::DominanceFrontierBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 146 · function

```
void llvm::DominanceFrontierBase::dump() const
```

AST · строки 146–148

```
147 Вызывает print(dbgs())
```

<a id="sym-1916037"></a>

## llvm::ForwardDominanceFrontierBase::calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontierImpl.h, строка 153 · function

```
const typename ForwardDominanceFrontierBase<BlockT>::DomSetType & llvm::ForwardDominanceFrontierBase::calculate(const DomTreeT & DT,const DomTreeNodeT * Node)
```

AST · строки 153–222

```
155 Объявляет — BlockT *BB = Node->getBlock();
156 Объявляет — DomSetType *Result = nullptr;
158 Объявляет — std::vector<DFCalculateWorkObject<BlockT>> workList;
159 Объявляет — SmallPtrSet<BlockT *, 32> visited;
161 Вызывает workList.push_back(DFCalculateWorkObject<BlockT>(BB, nullptr, Node, nullptr))
162 Тело цикла — do
163   Объявляет — DFCalculateWorkObject<BlockT> *currentW = &workList.back();
164   Вызывает assert(currentW && "Missing work object.")
166   Объявляет — BlockT *currentBB = currentW->currentBB;
167   Объявляет — BlockT *parentBB = currentW->parentBB;
168   Объявляет — const DomTreeNodeT *currentNode = currentW->Node;
169   Объявляет — const DomTreeNodeT *parentNode = currentW->parentNode;
170   Вызывает assert(currentBB && "Invalid work object. Missing current Basic Block")
171   Вызывает assert(currentNode && "Invalid work object. Missing current Node")
172   Объявляет — DomSetType &S = this->Frontiers[currentBB];
175   Если (visited.insert(currentBB).second)
177     Цикл — for (auto SI = BlockTraits::child_begin(currentBB), SE = BlockTraits::child_end(currentBB); SI != SE; ++SI)
181       Если (DT[*SI]->getIDom() != currentNode)
182         Вызывает S.insert(*SI)
189   Объявляет — bool visitChild = false;
190   Цикл — for (typename DomTreeNodeT::const_iterator NI = currentNode->begin(), NE = currentNode->end(); NI != NE; ++NI)
193     Объявляет — DomTreeNodeT *IDominee = *NI;
194     Объявляет — BlockT *childBB = IDominee->getBlock();
195     Если (visited.count(childBB) == 0)
196       Вызывает workList.push_back(DFCalculateWorkObject<BlockT>( childBB, currentBB, IDominee, currentNode))
198       Записывает в visitChild значение true
204   Если (!visitChild)
205     Если (!parentBB)
206       Записывает в Result значение &S
207       Выходит из ближайшего цикла или switch — break;
210     Объявляет — typename DomSetType::const_iterator CDFI = S.begin(), CDFE = S.end();
211     Объявляет — DomSetType &parentSet = this->Frontiers[parentBB];
212     Цикл — for (; CDFI != CDFE; ++CDFI)
213       Если (!DT.properlyDominates(parentNode, DT[*CDFI]))
214         Вызывает parentSet.insert(*CDFI)
216     Вызывает workList.pop_back()
162 Условие продолжения — (!workList.empty())
221 Возвращает *Result
```

<a id="sym-1916038"></a>

## hlsl::ConstantFoldScalarCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilConstantFolding.h, строка 34 · prototype

```
llvm::Constant * hlsl::ConstantFoldScalarCall(llvm::StringRef Name,llvm::Type * Ty,llvm::ArrayRef<llvm::Constant * > Operands)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916039"></a>

## hlsl::ConstantFoldScalarCallExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilConstantFolding.h, строка 40 · prototype

```
llvm::Constant * hlsl::ConstantFoldScalarCallExt(llvm::StringRef Name,llvm::Type * Ty,llvm::ArrayRef<llvm::Constant * > Operands)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916040"></a>

## hlsl::CanConstantFoldCallTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilConstantFolding.h, строка 45 · prototype

```
bool hlsl::CanConstantFoldCallTo(const llvm::Function * F)
```

Комментарий исходника

```
CanConstantFoldCallTo - Return true if we can potentially constant
fold a call to the given function.
```

<a id="sym-1916041"></a>

## hlsl::CanConstantFoldCallToExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilConstantFolding.h, строка 49 · prototype

```
bool hlsl::CanConstantFoldCallToExt(const llvm::Function * F)
```

Комментарий исходника

```
CanConstantFoldCallToExt
Hook point for constant folding of extensions.
```

<a id="sym-1916042"></a>

## hlsl::SimplifyDxilCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilSimplify.h, строка 35 · prototype

```
llvm::Value * hlsl::SimplifyDxilCall(llvm::Function * F,llvm::ArrayRef<llvm::Value * > Args,llvm::Instruction * I,bool MayInsert)
```

Комментарий исходника

```
\brief Given a function and set of arguments, see if we can fold the
result as dxil operation.

If this call could not be simplified returns null.
```

<a id="sym-1916043"></a>

## hlsl::CanSimplify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilSimplify.h, строка 41 · prototype

```
bool hlsl::CanSimplify(const llvm::Function * F)
```

Комментарий исходника

```
CanSimplify
Return true on dxil operation function which can be simplified.
```

<a id="sym-1916044"></a>

## llvm::DxilValueCache::WeakValueMap::ValueVH::ValueVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 30 · function

```
llvm::DxilValueCache::WeakValueMap::ValueVH::ValueVH(Value * V)
```

AST · строки 30–30

```
30 Инициализирует — : CallbackVH(V)
30 Пустое тело функции.
```

<a id="sym-1916045"></a>

## llvm::DxilValueCache::WeakValueMap::ValueVH::allUsesReplacedWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 31 · function

```
void llvm::DxilValueCache::WeakValueMap::ValueVH::allUsesReplacedWith(Value *)
```

Передаёт управление setValPtr с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает setValPtr(nullptr)
```

<a id="sym-1916046"></a>

## llvm::DxilValueCache::WeakValueMap::ValueEntry::ValueEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 36 · function

```
llvm::DxilValueCache::WeakValueMap::ValueEntry::ValueEntry()
```

AST · строки 36–36

```
36 Инициализирует — : Value(nullptr), Self(nullptr)
36 Пустое тело функции.
```

<a id="sym-1916047"></a>

## llvm::DxilValueCache::WeakValueMap::ValueEntry::Set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 37 · function

```
void llvm::DxilValueCache::WeakValueMap::ValueEntry::Set(llvm::Value * Key,llvm::Value * V)
```

AST · строки 37–40

```
38 Записывает в Self значение Key
39 Записывает в Value значение V
```

<a id="sym-1916048"></a>

## llvm::DxilValueCache::WeakValueMap::ValueEntry::IsStale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 41 · function

```
bool llvm::DxilValueCache::WeakValueMap::ValueEntry::IsStale() const
```

Результат определяет оператор == для левого операнда Self и правого операнда nullptr.

AST · строки 41–41

```
41 Возвращает Self == nullptr
```

<a id="sym-1916049"></a>

## llvm::DxilValueCache::WeakValueMap::Get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 44 · prototype

```
Value * llvm::DxilValueCache::WeakValueMap::Get(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916050"></a>

## llvm::DxilValueCache::WeakValueMap::Set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 45 · prototype

```
void llvm::DxilValueCache::WeakValueMap::Set(Value * Key,Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916051"></a>

## llvm::DxilValueCache::WeakValueMap::Seen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 46 · prototype

```
bool llvm::DxilValueCache::WeakValueMap::Seen(Value * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916052"></a>

## llvm::DxilValueCache::WeakValueMap::SetSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 47 · prototype

```
void llvm::DxilValueCache::WeakValueMap::SetSentinel(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916053"></a>

## llvm::DxilValueCache::WeakValueMap::ResetUnknowns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 48 · prototype

```
void llvm::DxilValueCache::WeakValueMap::ResetUnknowns()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916054"></a>

## llvm::DxilValueCache::WeakValueMap::ResetAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 49 · prototype

```
void llvm::DxilValueCache::WeakValueMap::ResetAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916055"></a>

## llvm::DxilValueCache::WeakValueMap::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 50 · prototype

```
void llvm::DxilValueCache::WeakValueMap::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916056"></a>

## llvm::DxilValueCache::WeakValueMap::GetSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 53 · prototype

```
Value * llvm::DxilValueCache::WeakValueMap::GetSentinel(LLVMContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916057"></a>

## llvm::DxilValueCache::MarkUnreachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 61 · prototype

```
void llvm::DxilValueCache::MarkUnreachable(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916058"></a>

## llvm::DxilValueCache::IsUnreachable_

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 62 · prototype

```
bool llvm::DxilValueCache::IsUnreachable_(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916059"></a>

## llvm::DxilValueCache::MayBranchTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 63 · prototype

```
bool llvm::DxilValueCache::MayBranchTo(BasicBlock * A,BasicBlock * B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916060"></a>

## llvm::DxilValueCache::TryGetCachedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 64 · prototype

```
Value * llvm::DxilValueCache::TryGetCachedValue(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916061"></a>

## llvm::DxilValueCache::ProcessValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 65 · prototype

```
Value * llvm::DxilValueCache::ProcessValue(Value * V,DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916062"></a>

## llvm::DxilValueCache::ProcessAndSimplify_PHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 67 · prototype

```
Value * llvm::DxilValueCache::ProcessAndSimplify_PHI(Instruction * I,DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916063"></a>

## llvm::DxilValueCache::ProcessAndSimplify_Br

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 68 · prototype

```
Value * llvm::DxilValueCache::ProcessAndSimplify_Br(Instruction * I,DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916064"></a>

## llvm::DxilValueCache::ProcessAndSimplify_Switch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 69 · prototype

```
Value * llvm::DxilValueCache::ProcessAndSimplify_Switch(Instruction * I,DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916065"></a>

## llvm::DxilValueCache::ProcessAndSimplify_Load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 70 · prototype

```
Value * llvm::DxilValueCache::ProcessAndSimplify_Load(Instruction * LI,DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916066"></a>

## llvm::DxilValueCache::SimplifyAndCacheResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 71 · prototype

```
Value * llvm::DxilValueCache::SimplifyAndCacheResult(Instruction * I,DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916067"></a>

## llvm::DxilValueCache::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 74 · prototype

```
StringRef llvm::DxilValueCache::getPassName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916068"></a>

## llvm::DxilValueCache::DxilValueCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 75 · prototype

```
llvm::DxilValueCache::DxilValueCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916069"></a>

## llvm::DxilValueCache::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 76 · prototype

```
void llvm::DxilValueCache::getAnalysisUsage(AnalysisUsage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916070"></a>

## llvm::DxilValueCache::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 78 · prototype

```
void llvm::DxilValueCache::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916071"></a>

## llvm::DxilValueCache::GetValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 79 · prototype

```
Value * llvm::DxilValueCache::GetValue(Value * V,DominatorTree * DT=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916072"></a>

## llvm::DxilValueCache::GetConstValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 80 · prototype

```
Constant * llvm::DxilValueCache::GetConstValue(Value * V,DominatorTree * DT=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916073"></a>

## llvm::DxilValueCache::GetConstInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 81 · prototype

```
ConstantInt * llvm::DxilValueCache::GetConstInt(Value * V,DominatorTree * DT=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916074"></a>

## llvm::DxilValueCache::ResetUnknowns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 82 · function

```
void llvm::DxilValueCache::ResetUnknowns()
```

Передаёт управление Map.ResetUnknowns без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает Map.ResetUnknowns()
```

<a id="sym-1916075"></a>

## llvm::DxilValueCache::ResetAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 83 · function

```
void llvm::DxilValueCache::ResetAll()
```

Передаёт управление Map.ResetAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает Map.ResetAll()
```

<a id="sym-1916076"></a>

## llvm::DxilValueCache::IsUnreachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 84 · prototype

```
bool llvm::DxilValueCache::IsUnreachable(BasicBlock * BB,DominatorTree * DT=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916077"></a>

## llvm::DxilValueCache::SetShouldSkipCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 85 · function

```
void llvm::DxilValueCache::SetShouldSkipCallback(bool (* Callback)(Value * V))
```

Выполняет присваивание ShouldSkipCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–87

```
86 Записывает в ShouldSkipCallback значение Callback
```

<a id="sym-1916078"></a>

## llvm::initializeDxilValueCachePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 90 · prototype

```
void llvm::initializeDxilValueCachePass(class llvm::PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916079"></a>

## llvm::createDxilValueCachePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DxilValueCache.h, строка 91 · prototype

```
Pass * llvm::createDxilValueCachePass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916080"></a>

## llvm::IVStrideUse::IVStrideUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 40 · function

```
llvm::IVStrideUse::IVStrideUse(IVUsers * P,Instruction * U,Value * O)
```

AST · строки 40–42

```
41 Инициализирует — : CallbackVH(U), Parent(P), OperandValToReplace(O)
41 Пустое тело функции.
```

<a id="sym-1916081"></a>

## llvm::IVStrideUse::getUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 45 · function

```
Instruction * llvm::IVStrideUse::getUser() const
```

AST · строки 45–47

```
46 Возвращает cast<Instruction>(getValPtr())
```

<a id="sym-1916082"></a>

## llvm::IVStrideUse::setUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 50 · function

```
void llvm::IVStrideUse::setUser(Instruction * NewUser)
```

Передаёт управление setValPtr с аргументами NewUser. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает setValPtr(NewUser)
```

<a id="sym-1916083"></a>

## llvm::IVStrideUse::getOperandValToReplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 56 · function

```
Value * llvm::IVStrideUse::getOperandValToReplace() const
```

AST · строки 56–58

```
57 Возвращает OperandValToReplace
```

<a id="sym-1916084"></a>

## llvm::IVStrideUse::setOperandValToReplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 62 · function

```
void llvm::IVStrideUse::setOperandValToReplace(Value * Op)
```

Выполняет присваивание OperandValToReplace из Op. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–64

```
63 Записывает в OperandValToReplace значение Op
```

<a id="sym-1916085"></a>

## llvm::IVStrideUse::getPostIncLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 68 · function

```
const PostIncLoopSet & llvm::IVStrideUse::getPostIncLoops() const
```

Границы Ctags · строки 68–70

```
69 Возвращает PostIncLoops
```

<a id="sym-1916086"></a>

## llvm::IVStrideUse::transformToPostInc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 74 · prototype

```
void llvm::IVStrideUse::transformToPostInc(const Loop * L)
```

Комментарий исходника

```
transformToPostInc - Transform the expression to post-inc form for the
given loop.
```

<a id="sym-1916087"></a>

## llvm::IVStrideUse::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 90 · prototype

```
void llvm::IVStrideUse::deleted()
```

Комментарий исходника

```
Deleted - Implementation of CallbackVH virtual function to
receive notification when the User is deleted.
```

<a id="sym-1916088"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 99 · function

```
IVStrideUse * llvm::ilist_traits::createSentinel() const
```

AST · строки 99–109

```
108 Возвращает static_cast<IVStrideUse*>(&Sentinel)
```

<a id="sym-1916089"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 110 · function

```
void llvm::ilist_traits::destroySentinel(IVStrideUse *)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1916090"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 112 · function

```
IVStrideUse * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает createSentinel()
```

<a id="sym-1916091"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 113 · function

```
IVStrideUse * llvm::ilist_traits::ensureHead(IVStrideUse *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает createSentinel()
```

<a id="sym-1916092"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 114 · function

```
void llvm::ilist_traits::noteHead(IVStrideUse *,IVStrideUse *)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1916093"></a>

## llvm::IVUsers::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 136 · prototype

```
void llvm::IVUsers::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916094"></a>

## llvm::IVUsers::runOnLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 138 · prototype

```
bool llvm::IVUsers::runOnLoop(Loop * L,LPPassManager & LPM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916095"></a>

## llvm::IVUsers::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 140 · prototype

```
void llvm::IVUsers::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916096"></a>

## llvm::IVUsers::IVUsers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 144 · prototype

```
llvm::IVUsers::IVUsers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916097"></a>

## llvm::IVUsers::getLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 146 · function

```
Loop * llvm::IVUsers::getLoop() const
```

AST · строки 146–146

```
146 Возвращает L
```

<a id="sym-1916098"></a>

## llvm::IVUsers::AddUsersIfInteresting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 151 · prototype

```
bool llvm::IVUsers::AddUsersIfInteresting(Instruction * I)
```

Комментарий исходника

```
AddUsersIfInteresting - Inspect the specified Instruction.  If it is a
reducible SCEV, recursively add its users to the IVUsesByStride set and
return true.  Otherwise, return false.
```

<a id="sym-1916099"></a>

## llvm::IVUsers::AddUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 153 · prototype

```
IVStrideUse & llvm::IVUsers::AddUser(Instruction * User,Value * Operand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916100"></a>

## llvm::IVUsers::getReplacementExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 157 · prototype

```
const SCEV * llvm::IVUsers::getReplacementExpr(const IVStrideUse & IU) const
```

Комментарий исходника

```
getReplacementExpr - Return a SCEV expression which computes the
value of the OperandValToReplace of the given IVStrideUse.
```

<a id="sym-1916101"></a>

## llvm::IVUsers::getExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 160 · prototype

```
const SCEV * llvm::IVUsers::getExpr(const IVStrideUse & IU) const
```

Комментарий исходника

```
getExpr - Return the expression for the use.
```

<a id="sym-1916102"></a>

## llvm::IVUsers::getStride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 162 · prototype

```
const SCEV * llvm::IVUsers::getStride(const IVStrideUse & IU,const Loop * L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916103"></a>

## llvm::IVUsers::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 166 · function

```
iterator llvm::IVUsers::begin()
```

Возвращает результат IVUses.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает IVUses.begin()
```

<a id="sym-1916104"></a>

## llvm::IVUsers::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 167 · function

```
iterator llvm::IVUsers::end()
```

Возвращает результат IVUses.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает IVUses.end()
```

<a id="sym-1916105"></a>

## llvm::IVUsers::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 168 · function

```
const_iterator llvm::IVUsers::begin() const
```

Возвращает результат IVUses.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает IVUses.begin()
```

<a id="sym-1916106"></a>

## llvm::IVUsers::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 169 · function

```
const_iterator llvm::IVUsers::end() const
```

Возвращает результат IVUses.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает IVUses.end()
```

<a id="sym-1916107"></a>

## llvm::IVUsers::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 170 · function

```
bool llvm::IVUsers::empty() const
```

Возвращает результат IVUses.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает IVUses.empty()
```

<a id="sym-1916108"></a>

## llvm::IVUsers::isIVUserOrOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 172 · function

```
bool llvm::IVUsers::isIVUserOrOperand(Instruction * Inst) const
```

Возвращает результат Processed.count с аргументами Inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает Processed.count(Inst)
```

<a id="sym-1916109"></a>

## llvm::IVUsers::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 176 · prototype

```
void llvm::IVUsers::print(raw_ostream & OS,const Module * =nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916110"></a>

## llvm::IVUsers::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 179 · prototype

```
void llvm::IVUsers::dump() const
```

Комментарий исходника

```
dump - This method is used for debugging.
```

<a id="sym-1916111"></a>

## llvm::IVUsers::AddUsersImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 181 · prototype

```
bool llvm::IVUsers::AddUsersImpl(Instruction * I,SmallPtrSetImpl<Loop * > & SimpleLoopNests)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916112"></a>

## llvm::createIVUsersPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IVUsers.h, строка 184 · prototype

```
Pass * llvm::createIVUsersPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916113"></a>

## llvm::InlineCost::InlineCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 64 · function

```
llvm::InlineCost::InlineCost(int Cost,int Threshold)
```

AST · строки 64–64

```
64 Инициализирует — : Cost(Cost), Threshold(Threshold)
64 Пустое тело функции.
```

<a id="sym-1916114"></a>

## llvm::InlineCost::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 67 · function

```
InlineCost llvm::InlineCost::get(int Cost,int Threshold)
```

AST · строки 67–71

```
68 Вызывает assert(Cost > AlwaysInlineCost && "Cost crosses sentinel value")
69 Вызывает assert(Cost < NeverInlineCost && "Cost crosses sentinel value")
70 Возвращает InlineCost(Cost, Threshold)
```

<a id="sym-1916115"></a>

## llvm::InlineCost::getAlways

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 72 · function

```
InlineCost llvm::InlineCost::getAlways()
```

Возвращает результат InlineCost с аргументами AlwaysInlineCost, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает InlineCost(AlwaysInlineCost, 0)
```

<a id="sym-1916116"></a>

## llvm::InlineCost::getNever

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 75 · function

```
InlineCost llvm::InlineCost::getNever()
```

Возвращает результат InlineCost с аргументами NeverInlineCost, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–77

```
76 Возвращает InlineCost(NeverInlineCost, 0)
```

<a id="sym-1916117"></a>

## llvm::InlineCost::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 80 · function

```
llvm::InlineCost::operator bool() const
```

Результат определяет оператор < для левого операнда Cost и правого операнда Threshold.

Границы Ctags · строки 80–82

```
81 Возвращает Cost < Threshold
```

<a id="sym-1916118"></a>

## llvm::InlineCost::isAlways

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 84 · function

```
bool llvm::InlineCost::isAlways() const
```

Результат определяет оператор == для левого операнда Cost и правого операнда AlwaysInlineCost.

AST · строки 84–84

```
84 Возвращает Cost == AlwaysInlineCost
```

<a id="sym-1916119"></a>

## llvm::InlineCost::isNever

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 85 · function

```
bool llvm::InlineCost::isNever() const
```

Результат определяет оператор == для левого операнда Cost и правого операнда NeverInlineCost.

AST · строки 85–85

```
85 Возвращает Cost == NeverInlineCost
```

<a id="sym-1916120"></a>

## llvm::InlineCost::isVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 86 · function

```
bool llvm::InlineCost::isVariable() const
```

AST · строки 86–86

```
86 Возвращает !isAlways() && !isNever()
```

<a id="sym-1916121"></a>

## llvm::InlineCost::getCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 90 · function

```
int llvm::InlineCost::getCost() const
```

AST · строки 90–93

```
91 Вызывает assert(isVariable() && "Invalid access of InlineCost")
92 Возвращает Cost
```

<a id="sym-1916122"></a>

## llvm::InlineCost::getCostDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 98 · function

```
int llvm::InlineCost::getCostDelta() const
```

AST · строки 98–98

```
98 Возвращает Threshold - getCost()
```

<a id="sym-1916123"></a>

## llvm::InlineCostAnalysis::InlineCostAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 109 · prototype

```
llvm::InlineCostAnalysis::InlineCostAnalysis()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916124"></a>

## llvm::InlineCostAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 113 · prototype

```
void llvm::InlineCostAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Комментарий исходника

```
Pass interface implementation.
```

<a id="sym-1916125"></a>

## llvm::InlineCostAnalysis::runOnSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 114 · prototype

```
bool llvm::InlineCostAnalysis::runOnSCC(CallGraphSCC & SCC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916126"></a>

## llvm::InlineCostAnalysis::getInlineCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 126 · prototype

```
InlineCost llvm::InlineCostAnalysis::getInlineCost(CallSite CS,int Threshold)
```

Комментарий исходника

```
\brief Get an InlineCost object representing the cost of inlining this
callsite.

Note that threshold is passed into this function. Only costs below the
threshold are computed with any accuracy. The threshold can be used to
bound the computation necessary to determine whether the cost is
sufficiently low to warrant inlining.

Also note that calling this function *dynamically* computes the cost of
inlining the callsite. It is an expensive, heavyweight call.
```

<a id="sym-1916127"></a>

## llvm::InlineCostAnalysis::getInlineCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 135 · prototype

```
InlineCost llvm::InlineCostAnalysis::getInlineCost(CallSite CS,Function * Callee,int Threshold)
```

Комментарий исходника

```
\brief Get an InlineCost with the callee explicitly specified.
This allows you to calculate the cost of inlining a function via a
pointer. This behaves exactly as the version with no explicit callee
parameter in all other respects.

Note: This is used by out-of-tree passes, please do not remove without
adding a replacement API.
```

<a id="sym-1916128"></a>

## llvm::InlineCostAnalysis::isInlineViable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InlineCost.h, строка 138 · prototype

```
bool llvm::InlineCostAnalysis::isInlineViable(Function & Callee)
```

Комментарий исходника

```
\brief Minimal filter to detect invalid constructs for inlining.
```

<a id="sym-1916129"></a>

## llvm::SimplifyAddInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 51 · prototype

```
Value * llvm::SimplifyAddInst(Value * LHS,Value * RHS,bool isNSW,bool isNUW,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyAddInst - Given operands for an Add, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916130"></a>

## llvm::SimplifySubInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 60 · prototype

```
Value * llvm::SimplifySubInst(Value * LHS,Value * RHS,bool isNSW,bool isNUW,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifySubInst - Given operands for a Sub, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916131"></a>

## llvm::SimplifyFAddInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 69 · prototype

```
Value * llvm::SimplifyFAddInst(Value * LHS,Value * RHS,FastMathFlags FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
Given operands for an FAdd, see if we can fold the result.  If not, this
returns null.
```

<a id="sym-1916132"></a>

## llvm::SimplifyFSubInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 78 · prototype

```
Value * llvm::SimplifyFSubInst(Value * LHS,Value * RHS,FastMathFlags FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
Given operands for an FSub, see if we can fold the result.  If not, this
returns null.
```

<a id="sym-1916133"></a>

## llvm::SimplifyFMulInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 87 · prototype

```
Value * llvm::SimplifyFMulInst(Value * LHS,Value * RHS,FastMathFlags FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
Given operands for an FMul, see if we can fold the result.  If not, this
returns null.
```

<a id="sym-1916134"></a>

## llvm::SimplifyMulInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 96 · prototype

```
Value * llvm::SimplifyMulInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyMulInst - Given operands for a Mul, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916135"></a>

## llvm::SimplifySDivInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 104 · prototype

```
Value * llvm::SimplifySDivInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifySDivInst - Given operands for an SDiv, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916136"></a>

## llvm::SimplifyUDivInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 112 · prototype

```
Value * llvm::SimplifyUDivInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyUDivInst - Given operands for a UDiv, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916137"></a>

## llvm::SimplifyFDivInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 120 · prototype

```
Value * llvm::SimplifyFDivInst(Value * LHS,Value * RHS,FastMathFlags FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyFDivInst - Given operands for an FDiv, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916138"></a>

## llvm::SimplifySRemInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 129 · prototype

```
Value * llvm::SimplifySRemInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifySRemInst - Given operands for an SRem, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916139"></a>

## llvm::SimplifyURemInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 137 · prototype

```
Value * llvm::SimplifyURemInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyURemInst - Given operands for a URem, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916140"></a>

## llvm::SimplifyFRemInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 145 · prototype

```
Value * llvm::SimplifyFRemInst(Value * LHS,Value * RHS,FastMathFlags FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyFRemInst - Given operands for an FRem, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916141"></a>

## llvm::SimplifyShlInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 154 · prototype

```
Value * llvm::SimplifyShlInst(Value * Op0,Value * Op1,bool isNSW,bool isNUW,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyShlInst - Given operands for a Shl, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916142"></a>

## llvm::SimplifyLShrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 163 · prototype

```
Value * llvm::SimplifyLShrInst(Value * Op0,Value * Op1,bool isExact,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyLShrInst - Given operands for a LShr, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916143"></a>

## llvm::SimplifyAShrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 172 · prototype

```
Value * llvm::SimplifyAShrInst(Value * Op0,Value * Op1,bool isExact,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyAShrInst - Given operands for a AShr, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916144"></a>

## llvm::SimplifyAndInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 181 · prototype

```
Value * llvm::SimplifyAndInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyAndInst - Given operands for an And, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916145"></a>

## llvm::SimplifyOrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 189 · prototype

```
Value * llvm::SimplifyOrInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyOrInst - Given operands for an Or, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916146"></a>

## llvm::SimplifyXorInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 197 · prototype

```
Value * llvm::SimplifyXorInst(Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyXorInst - Given operands for a Xor, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916147"></a>

## llvm::SimplifyICmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 205 · prototype

```
Value * llvm::SimplifyICmpInst(unsigned Predicate,Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyICmpInst - Given operands for an ICmpInst, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916148"></a>

## llvm::SimplifyFCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 214 · prototype

```
Value * llvm::SimplifyFCmpInst(unsigned Predicate,Value * LHS,Value * RHS,FastMathFlags FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyFCmpInst - Given operands for an FCmpInst, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916149"></a>

## llvm::SimplifySelectInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 223 · prototype

```
Value * llvm::SimplifySelectInst(Value * Cond,Value * TrueVal,Value * FalseVal,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifySelectInst - Given operands for a SelectInst, see if we can fold
the result.  If not, this returns null.
```

<a id="sym-1916150"></a>

## llvm::SimplifyGEPInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 232 · prototype

```
Value * llvm::SimplifyGEPInst(ArrayRef<Value * > Ops,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyGEPInst - Given operands for an GetElementPtrInst, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916151"></a>

## llvm::SimplifyInsertValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 240 · prototype

```
Value * llvm::SimplifyInsertValueInst(Value * Agg,Value * Val,ArrayRef<unsigned> Idxs,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyInsertValueInst - Given operands for an InsertValueInst, see if we
can fold the result.  If not, this returns null.
```

<a id="sym-1916152"></a>

## llvm::SimplifyExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 249 · prototype

```
Value * llvm::SimplifyExtractValueInst(Value * Agg,ArrayRef<unsigned> Idxs,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
\brief Given operands for an ExtractValueInst, see if we can fold the
result.  If not, this returns null.
```

<a id="sym-1916153"></a>

## llvm::SimplifyExtractElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 258 · prototype

```
Value * llvm::SimplifyExtractElementInst(Value * Vec,Value * Idx,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
\brief Given operands for an ExtractElementInst, see if we can fold the
result.  If not, this returns null.
```

<a id="sym-1916154"></a>

## llvm::SimplifyTruncInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 267 · prototype

```
Value * llvm::SimplifyTruncInst(Value * Op,Type * Ty,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyTruncInst - Given operands for an TruncInst, see if we can fold
the result.  If not, this returns null.
```

<a id="sym-1916155"></a>

## llvm::SimplifyCmpInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 278 · prototype

```
Value * llvm::SimplifyCmpInst(unsigned Predicate,Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyCmpInst - Given operands for a CmpInst, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916156"></a>

## llvm::SimplifyBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 287 · prototype

```
Value * llvm::SimplifyBinOp(unsigned Opcode,Value * LHS,Value * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyBinOp - Given operands for a BinaryOperator, see if we can
fold the result.  If not, this returns null.
```

<a id="sym-1916157"></a>

## llvm::SimplifyFPBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 297 · prototype

```
Value * llvm::SimplifyFPBinOp(unsigned Opcode,Value * LHS,Value * RHS,const FastMathFlags & FMF,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
SimplifyFPBinOp - Given operands for a BinaryOperator, see if we can
fold the result.  If not, this returns null.
In contrast to SimplifyBinOp, try to use FastMathFlag when folding the
result. In case we don't need FastMathFlags, simply fall to SimplifyBinOp.
```

<a id="sym-1916158"></a>

## llvm::SimplifyCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 308 · prototype

```
Value * llvm::SimplifyCall(Value * V,User::op_iterator ArgBegin,User::op_iterator ArgEnd,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
\brief Given a function and iterators over arguments, see if we can fold
the result.

If this call could not be simplified returns null.
```

<a id="sym-1916159"></a>

## llvm::SimplifyCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 319 · prototype

```
Value * llvm::SimplifyCall(Value * V,ArrayRef<Value * > Args,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr,const Instruction * CxtI=nullptr)
```

Комментарий исходника

```
\brief Given a function and set of arguments, see if we can fold the
result.

If this call could not be simplified returns null.
```

<a id="sym-1916160"></a>

## llvm::SimplifyCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 326 · prototype

```
Value * llvm::SimplifyCastInst(unsigned CastOpc,Value * Op,Type * Ty,const DataLayout & DL)
```

Комментарий исходника

```
HLSL Change - Begin
```

<a id="sym-1916161"></a>

## llvm::SimplifyInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 332 · prototype

```
Value * llvm::SimplifyInstruction(Instruction * I,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr)
```

Комментарий исходника

```
SimplifyInstruction - See if we can compute a simplified version of this
instruction.  If not, this returns null.
```

<a id="sym-1916162"></a>

## llvm::replaceAndRecursivelySimplify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 345 · prototype

```
bool llvm::replaceAndRecursivelySimplify(Instruction * I,Value * SimpleV,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr)
```

Комментарий исходника

```
\brief Replace all uses of 'I' with 'SimpleV' and simplify the uses
recursively.

This first performs a normal RAUW of I with SimpleV. It then recursively
attempts to simplify those users updated by the operation. The 'I'
instruction must not be equal to the simplified value 'SimpleV'.

The function returns true if any simplifications were performed.
```

<a id="sym-1916163"></a>

## llvm::recursivelySimplifyInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/InstructionSimplify.h, строка 356 · prototype

```
bool llvm::recursivelySimplifyInstruction(Instruction * I,const TargetLibraryInfo * TLI=nullptr,const DominatorTree * DT=nullptr,AssumptionCache * AC=nullptr)
```

Комментарий исходника

```
\brief Recursively attempt to simplify an instruction.

This routine uses SimplifyInstruction to simplify 'I', and if successful
replaces uses of 'I' with the simplified value. It then recurses on each
of the users impacted. It returns true if any simplifications were
performed.
```

<a id="sym-1916164"></a>

## llvm::Interval::Interval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 47 · function

```
llvm::Interval::Interval(BasicBlock * Header)
```

AST · строки 47–49

```
47 Инициализирует — : HeaderNode(Header)
48 Вызывает Nodes.push_back(Header)
```

<a id="sym-1916165"></a>

## llvm::Interval::getHeaderNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 51 · function

```
BasicBlock * llvm::Interval::getHeaderNode() const
```

AST · строки 51–51

```
51 Возвращает HeaderNode
```

<a id="sym-1916166"></a>

## llvm::Interval::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 69 · function

```
bool llvm::Interval::contains(BasicBlock * BB) const
```

AST · строки 69–75

```
70 Цикл — for (unsigned i = 0; i < Nodes.size(); ++i)
71   Если (Nodes[i] == BB)
71     Возвращает true
72 Возвращает false
```

<a id="sym-1916167"></a>

## llvm::Interval::isSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 78 · function

```
bool llvm::Interval::isSuccessor(BasicBlock * BB) const
```

AST · строки 78–84

```
79 Цикл — for (unsigned i = 0; i < Successors.size(); ++i)
80   Если (Successors[i] == BB)
80     Возвращает true
81 Возвращает false
```

<a id="sym-1916168"></a>

## llvm::Interval::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 90 · function

```
bool llvm::Interval::operator ==(const Interval & I) const
```

Результат определяет оператор == для левого операнда HeaderNode и правого операнда I.HeaderNode.

AST · строки 90–92

```
91 Возвращает HeaderNode == I.HeaderNode
```

<a id="sym-1916169"></a>

## llvm::Interval::isLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 95 · prototype

```
bool llvm::Interval::isLoop() const
```

Комментарий исходника

```
isLoop - Find out if there is a back edge in this interval...
```

<a id="sym-1916170"></a>

## llvm::Interval::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 98 · prototype

```
void llvm::Interval::print(raw_ostream & O) const
```

Комментарий исходника

```
print - Show contents in human readable format...
```

<a id="sym-1916171"></a>

## llvm::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 104 · function

```
Interval::succ_iterator llvm::succ_begin(Interval * I)
```

Возвращает результат I->Successors.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–106

```
105 Возвращает I->Successors.begin()
```

<a id="sym-1916172"></a>

## llvm::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 107 · function

```
Interval::succ_iterator llvm::succ_end(Interval * I)
```

Возвращает результат I->Successors.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает I->Successors.end()
```

<a id="sym-1916173"></a>

## llvm::pred_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 114 · function

```
Interval::pred_iterator llvm::pred_begin(Interval * I)
```

Возвращает результат I->Predecessors.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает I->Predecessors.begin()
```

<a id="sym-1916174"></a>

## llvm::pred_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 117 · function

```
Interval::pred_iterator llvm::pred_end(Interval * I)
```

Возвращает результат I->Predecessors.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает I->Predecessors.end()
```

<a id="sym-1916175"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 125 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Interval * I)
```

AST · строки 125–125

```
125 Возвращает I
```

<a id="sym-1916176"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 128 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат succ_begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает succ_begin(N)
```

<a id="sym-1916177"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 131 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат succ_end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает succ_end(N)
```

<a id="sym-1916178"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 139 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<Interval * > G)
```

AST · строки 139–139

```
139 Возвращает G.Graph
```

<a id="sym-1916179"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 140 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат pred_begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает pred_begin(N)
```

<a id="sym-1916180"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Interval.h, строка 143 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат pred_end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–145

```
144 Возвращает pred_end(N)
```

<a id="sym-1916181"></a>

## llvm::getNodeHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 49 · function

```
BasicBlock * llvm::getNodeHeader(BasicBlock * BB)
```

AST · строки 49–49

```
49 Возвращает BB
```

<a id="sym-1916182"></a>

## llvm::getNodeHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 50 · function

```
BasicBlock * llvm::getNodeHeader(Interval * I)
```

Возвращает результат I->getHeaderNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает I->getHeaderNode()
```

<a id="sym-1916183"></a>

## llvm::getSourceGraphNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 56 · function

```
BasicBlock * llvm::getSourceGraphNode(Function *,BasicBlock * BB)
```

AST · строки 56–58

```
57 Возвращает BB
```

<a id="sym-1916184"></a>

## llvm::getSourceGraphNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 59 · function

```
Interval * llvm::getSourceGraphNode(IntervalPartition * IP,BasicBlock * BB)
```

Возвращает результат IP->getBlockInterval с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает IP->getBlockInterval(BB)
```

<a id="sym-1916185"></a>

## llvm::addNodeToInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 68 · function

```
void llvm::addNodeToInterval(Interval * Int,BasicBlock * BB)
```

Передаёт управление Int->Nodes.push_back с аргументами BB. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает Int->Nodes.push_back(BB)
```

<a id="sym-1916186"></a>

## llvm::addNodeToInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 79 · function

```
void llvm::addNodeToInterval(Interval * Int,Interval * I)
```

AST · строки 79–82

```
81 Вызывает Int->Nodes.insert(Int->Nodes.end(), I->Nodes.begin(), I->Nodes.end())
```

<a id="sym-1916187"></a>

## llvm::IntervalIterator::IntervalIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 99 · function

```
llvm::IntervalIterator::IntervalIterator()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1916188"></a>

## llvm::IntervalIterator::IntervalIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 100 · function

```
llvm::IntervalIterator::IntervalIterator(Function * M,bool OwnMemory)
```

AST · строки 100–105

```
100 Инициализирует — : IOwnMem(OwnMemory)
101 Записывает в OrigContainer значение M
102 Если (!ProcessInterval(&M->front()))
103   Вызывает llvm_unreachable("ProcessInterval should never fail for first interval!")
```

<a id="sym-1916189"></a>

## llvm::IntervalIterator::IntervalIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 107 · function

```
llvm::IntervalIterator::IntervalIterator(IntervalIterator && x)
```

AST · строки 107–111

```
108 Инициализирует — : IntStack(std::move(x.IntStack)), Visited(std::move(x.Visited)), OrigContainer(x.OrigContainer), IOwnMem(x.IOwnMem)
110 Записывает в x.IOwnMem значение false
```

<a id="sym-1916190"></a>

## llvm::IntervalIterator::IntervalIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 113 · function

```
llvm::IntervalIterator::IntervalIterator(IntervalPartition & IP,bool OwnMemory)
```

AST · строки 113–118

```
113 Инициализирует — : IOwnMem(OwnMemory)
114 Записывает в OrigContainer значение &IP
115 Если (!ProcessInterval(IP.getRootInterval()))
116   Вызывает llvm_unreachable("ProcessInterval should never fail for first interval!")
```

<a id="sym-1916191"></a>

## llvm::IntervalIterator::~IntervalIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 120 · function

```
llvm::IntervalIterator::~IntervalIterator()
```

AST с фрагментами · строки 120–126

```
121 Если (IOwnMem)
122   Цикл с условием — while (!IntStack.empty())
123     Операция — delete operator*()
124     Вызывает IntStack.pop_back()
```

<a id="sym-1916192"></a>

## llvm::IntervalIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 128 · function

```
bool llvm::IntervalIterator::operator ==(const IntervalIterator & x) const
```

Результат определяет оператор == для левого операнда IntStack и правого операнда x.IntStack.

AST · строки 128–130

```
129 Возвращает IntStack == x.IntStack
```

<a id="sym-1916193"></a>

## llvm::IntervalIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 131 · function

```
bool llvm::IntervalIterator::operator !=(const IntervalIterator & x) const
```

AST · строки 131–131

```
131 Возвращает !(*this == x)
```

<a id="sym-1916194"></a>

## llvm::IntervalIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 133 · function

```
const Interval * llvm::IntervalIterator::operator *() const
```

AST · строки 133–133

```
133 Возвращает IntStack.back().first
```

<a id="sym-1916195"></a>

## llvm::IntervalIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 134 · function

```
Interval * llvm::IntervalIterator::operator *()
```

AST · строки 134–134

```
134 Возвращает IntStack.back().first
```

<a id="sym-1916196"></a>

## llvm::IntervalIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 135 · function

```
const Interval * llvm::IntervalIterator::operator ->() const
```

AST с фрагментами · строки 135–135

```
135 Возвращает operator*()
```

<a id="sym-1916197"></a>

## llvm::IntervalIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 136 · function

```
Interval * llvm::IntervalIterator::operator ->()
```

AST с фрагментами · строки 136–136

```
136 Возвращает operator*()
```

<a id="sym-1916198"></a>

## llvm::IntervalIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 138 · function

```
IntervalIterator & llvm::IntervalIterator::operator ++()
```

Границы Ctags · строки 138–159

```
139 Вызывает assert(!IntStack.empty() && "Attempting to use interval iterator at end!")
140 Тело цикла — do
143   Объявляет — Interval::succ_iterator &SuccIt = IntStack.back().second, EndIt = succ_end(IntStack.back().first);
145   Цикл с условием — while (SuccIt != EndIt)
146     Объявляет — bool Done = ProcessInterval(getSourceGraphNode(OrigContainer, *SuccIt));
147     Операция — ++SuccIt
148     Если (Done)
148       Возвращает *this
152   Если (IOwnMem)
152     Операция — delete IntStack.back().first
155   Вызывает IntStack.pop_back()
140 Условие продолжения — (!IntStack.empty())
158 Возвращает *this
```

<a id="sym-1916199"></a>

## llvm::IntervalIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 160 · function

```
IntervalIterator llvm::IntervalIterator::operator ++(int)
```

AST · строки 160–164

```
161 Объявляет — IntervalIterator tmp = *this;
162 Операция — ++*this
163 Возвращает tmp
```

<a id="sym-1916200"></a>

## llvm::IntervalIterator::ProcessInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 175 · function

```
bool llvm::IntervalIterator::ProcessInterval(NodeTy * Node)
```

AST · строки 175–189

```
176 Объявляет — BasicBlock *Header = getNodeHeader(Node);
177 Если (!Visited.insert(Header).second)
178   Возвращает false
180 Объявляет — Interval *Int = new Interval(Header);
183 Цикл — for (typename GT::ChildIteratorType I = GT::child_begin(Node), E = GT::child_end(Node); I != E; ++I)
185   Вызывает ProcessNode(Int, getSourceGraphNode(OrigContainer, *I))
187 Вызывает IntStack.push_back(std::make_pair(Int, succ_begin(Int)))
188 Возвращает true
```

<a id="sym-1916201"></a>

## llvm::IntervalIterator::ProcessNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 200 · function

```
void llvm::IntervalIterator::ProcessNode(Interval * Int,NodeTy * Node)
```

AST · строки 200–241

```
201 Вызывает assert(Int && "Null interval == bad!")
202 Вызывает assert(Node && "Null Node == bad!")
204 Объявляет — BasicBlock *NodeHeader = getNodeHeader(Node);
206 Если (Visited.count(NodeHeader))
207   Если (Int->contains(NodeHeader))
208     Завершает вызов без значения
209   Иначе
210     Если (!Int->isSuccessor(NodeHeader))
211       Вызывает Int->Successors.push_back(NodeHeader)
213 Иначе
214   Цикл — for (typename IGT::ChildIteratorType I = IGT::child_begin(Node), E = IGT::child_end(Node); I != E; ++I)
216     Если (!Int->contains(*I))
217       Если (!Int->isSuccessor(NodeHeader))
218         Вызывает Int->Successors.push_back(NodeHeader)
219       Завершает вызов без значения
225   Вызывает addNodeToInterval(Int, Node)
226   Вызывает Visited.insert(NodeHeader)
228   Если (Int->isSuccessor(NodeHeader))
230     Вызывает Int->Successors.erase(std::remove(Int->Successors.begin(), Int->Successors.end(), NodeHeader), Int->Successors.end())
237   Цикл — for (typename GT::ChildIteratorType It = GT::child_begin(Node), End = GT::child_end(Node); It != End; ++It)
239     Вызывает ProcessNode(Int, getSourceGraphNode(OrigContainer, *It))
```

<a id="sym-1916202"></a>

## llvm::intervals_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 249 · function

```
function_interval_iterator llvm::intervals_begin(Function * F,bool DeleteInts=true)
```

Возвращает результат function_interval_iterator с аргументами F, DeleteInts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает function_interval_iterator(F, DeleteInts)
```

<a id="sym-1916203"></a>

## llvm::intervals_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 253 · function

```
function_interval_iterator llvm::intervals_end(Function *)
```

Возвращает результат function_interval_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает function_interval_iterator()
```

<a id="sym-1916204"></a>

## llvm::intervals_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 258 · function

```
interval_part_interval_iterator llvm::intervals_begin(IntervalPartition & IP,bool DeleteIntervals=true)
```

Возвращает результат interval_part_interval_iterator с аргументами IP, DeleteIntervals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает interval_part_interval_iterator(IP, DeleteIntervals)
```

<a id="sym-1916205"></a>

## llvm::intervals_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalIterator.h, строка 262 · function

```
interval_part_interval_iterator llvm::intervals_end(IntervalPartition & IP)
```

Возвращает результат interval_part_interval_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–264

```
263 Возвращает interval_part_interval_iterator()
```

<a id="sym-1916206"></a>

## llvm::IntervalPartition::IntervalPartition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 51 · function

```
llvm::IntervalPartition::IntervalPartition()
```

AST · строки 51–53

```
51 Инициализирует — : FunctionPass(ID), RootInterval(nullptr)
52 Вызывает initializeIntervalPartitionPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1916207"></a>

## llvm::IntervalPartition::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 56 · prototype

```
bool llvm::IntervalPartition::runOnFunction(Function & F)
```

Комментарий исходника

```
run - Calculate the interval partition for this function
```

<a id="sym-1916208"></a>

## llvm::IntervalPartition::IntervalPartition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 62 · prototype

```
llvm::IntervalPartition::IntervalPartition(IntervalPartition & I,bool)
```

Комментарий исходника

```
IntervalPartition ctor - Build a reduced interval partition from an
existing interval graph.  This takes an additional boolean parameter to
distinguish it from a copy constructor.  Always pass in false for now.
```

<a id="sym-1916209"></a>

## llvm::IntervalPartition::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 65 · prototype

```
void llvm::IntervalPartition::print(raw_ostream & O,const Module * =nullptr) const
```

Комментарий исходника

```
print - Show contents in human readable format...
```

<a id="sym-1916210"></a>

## llvm::IntervalPartition::getRootInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 69 · function

```
Interval * llvm::IntervalPartition::getRootInterval()
```

AST · строки 69–69

```
69 Возвращает RootInterval
```

<a id="sym-1916211"></a>

## llvm::IntervalPartition::isDegeneratePartition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 73 · function

```
bool llvm::IntervalPartition::isDegeneratePartition()
```

AST · строки 73–73

```
73 Возвращает Intervals.size() == 1
```

<a id="sym-1916212"></a>

## llvm::IntervalPartition::getBlockInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 78 · function

```
Interval * llvm::IntervalPartition::getBlockInterval(BasicBlock * BB)
```

AST · строки 78–81

```
79 Объявляет — IntervalMapTy::iterator I = IntervalMap.find(BB);
80 Возвращает I != IntervalMap.end() ? I->second : nullptr
```

<a id="sym-1916213"></a>

## llvm::IntervalPartition::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 84 · function

```
void llvm::IntervalPartition::getAnalysisUsage(AnalysisUsage & AU) const
```

Передаёт управление AU.setPreservesAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–86

```
85 Вызывает AU.setPreservesAll()
```

<a id="sym-1916214"></a>

## llvm::IntervalPartition::getIntervals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 89 · function

```
const std::vector<Interval * > & llvm::IntervalPartition::getIntervals() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Intervals
```

<a id="sym-1916215"></a>

## llvm::IntervalPartition::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 92 · prototype

```
void llvm::IntervalPartition::releaseMemory()
```

Комментарий исходника

```
releaseMemory - Reset state back to before function was analyzed
```

<a id="sym-1916216"></a>

## llvm::IntervalPartition::addIntervalToPartition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 99 · prototype

```
void llvm::IntervalPartition::addIntervalToPartition(Interval * I)
```

Комментарий исходника

```
addIntervalToPartition - Add an interval to the internal list of intervals,
and then add mappings from all of the basic blocks in the interval to the
interval itself (in the IntervalMap).
```

<a id="sym-1916217"></a>

## llvm::IntervalPartition::updatePredecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IntervalPartition.h, строка 106 · prototype

```
void llvm::IntervalPartition::updatePredecessors(Interval * Int)
```

Комментарий исходника

```
updatePredecessors - Interval generation only sets the successor fields of
the interval data structures.  After interval generation is complete,
run through all of the intervals and propagate successor info as
predecessor info.
```

<a id="sym-1916218"></a>

## llvm::IDFCalculator::IDFCalculator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IteratedDominanceFrontier.h, строка 50 · function

```
llvm::IDFCalculator::IDFCalculator(DominatorTree & DT)
```

AST · строки 50–50

```
50 Инициализирует — : DT(DT), useLiveIn(false)
50 Пустое тело функции.
```

<a id="sym-1916219"></a>

## llvm::IDFCalculator::setDefiningBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IteratedDominanceFrontier.h, строка 57 · function

```
void llvm::IDFCalculator::setDefiningBlocks(const SmallPtrSetImpl<BasicBlock * > & Blocks)
```

AST · строки 57–59

```
58 Записывает в DefBlocks значение &Blocks
```

<a id="sym-1916220"></a>

## llvm::IDFCalculator::setLiveInBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IteratedDominanceFrontier.h, строка 67 · function

```
void llvm::IDFCalculator::setLiveInBlocks(const SmallPtrSetImpl<BasicBlock * > & Blocks)
```

AST · строки 67–70

```
68 Записывает в LiveInBlocks значение &Blocks
69 Записывает в useLiveIn значение true
```

<a id="sym-1916221"></a>

## llvm::IDFCalculator::resetLiveInBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IteratedDominanceFrontier.h, строка 74 · function

```
void llvm::IDFCalculator::resetLiveInBlocks()
```

AST · строки 74–77

```
75 Записывает в LiveInBlocks значение nullptr
76 Записывает в useLiveIn значение false
```

<a id="sym-1916222"></a>

## llvm::IDFCalculator::calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/IteratedDominanceFrontier.h, строка 85 · prototype

```
void llvm::IDFCalculator::calculate(SmallVectorImpl<BasicBlock * > & IDFBlocks)
```

Комментарий исходника

```
\brief Calculate iterated dominance frontiers

This uses the linear-time phi algorithm based on DJ-graphs mentioned in
the file-level comment.  It performs DF->IDF pruning using the live-in
set, to avoid computing the IDF for blocks where an inserted PHI node
would be dead.
```

<a id="sym-1916223"></a>

## llvm::LazyCallGraph::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 126 · function

```
llvm::LazyCallGraph::iterator::iterator(LazyCallGraph & G,NodeVectorImplT::iterator NI,NodeVectorImplT::iterator E)
```

AST · строки 126–131

```
128 Инициализирует — : iterator_adaptor_base(NI), G(&G), E(E)
129 Цикл с условием — while (I != E && I->isNull())
130   Операция — ++I
```

<a id="sym-1916224"></a>

## llvm::LazyCallGraph::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 134 · function

```
llvm::LazyCallGraph::iterator::iterator()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1916225"></a>

## llvm::LazyCallGraph::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 137 · function

```
iterator & llvm::LazyCallGraph::iterator::operator ++()
```

Границы Ctags · строки 137–142

```
138 Тело цикла — do
139   Операция — ++I
138 Условие продолжения — (I != E && I->isNull())
141 Возвращает *this
```

<a id="sym-1916226"></a>

## llvm::LazyCallGraph::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 144 · function

```
reference llvm::LazyCallGraph::iterator::operator *() const
```

AST · строки 144–152

```
145 Если (I->is<Node *>())
146   Возвращает *I->get<Node *>()
148 Объявляет — Function *F = I->get<Function *>();
149 Объявляет — Node &ChildN = G->get(*F);
150 Записывает в *I значение &ChildN
151 Возвращает ChildN
```

<a id="sym-1916227"></a>

## llvm::LazyCallGraph::Node::Node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 177 · prototype

```
llvm::LazyCallGraph::Node::Node(LazyCallGraph & G,Function & F)
```

Комментарий исходника

```
\brief Basic constructor implements the scanning of F into Callees and
CalleeIndexMap.
```

<a id="sym-1916228"></a>

## llvm::LazyCallGraph::Node::insertEdgeInternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 180 · prototype

```
void llvm::LazyCallGraph::Node::insertEdgeInternal(Function & Callee)
```

Комментарий исходника

```
\brief Internal helper to insert a callee.
```

<a id="sym-1916229"></a>

## llvm::LazyCallGraph::Node::insertEdgeInternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 183 · prototype

```
void llvm::LazyCallGraph::Node::insertEdgeInternal(Node & CalleeN)
```

Комментарий исходника

```
\brief Internal helper to insert a callee.
```

<a id="sym-1916230"></a>

## llvm::LazyCallGraph::Node::removeEdgeInternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 186 · prototype

```
void llvm::LazyCallGraph::Node::removeEdgeInternal(Function & Callee)
```

Комментарий исходника

```
\brief Internal helper to remove a callee from this node.
```

<a id="sym-1916231"></a>

## llvm::LazyCallGraph::Node::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 191 · function

```
Function & llvm::LazyCallGraph::Node::getFunction() const
```

Границы Ctags · строки 191–193

```
192 Возвращает F
```

<a id="sym-1916232"></a>

## llvm::LazyCallGraph::Node::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 195 · function

```
iterator llvm::LazyCallGraph::Node::begin() const
```

AST · строки 195–197

```
196 Возвращает iterator(*G, Callees.begin(), Callees.end())
```

<a id="sym-1916233"></a>

## llvm::LazyCallGraph::Node::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 198 · function

```
iterator llvm::LazyCallGraph::Node::end() const
```

AST · строки 198–198

```
198 Возвращает iterator(*G, Callees.end(), Callees.end())
```

<a id="sym-1916234"></a>

## llvm::LazyCallGraph::Node::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 201 · function

```
bool llvm::LazyCallGraph::Node::operator ==(const Node & N) const
```

AST · строки 201–201

```
201 Возвращает this == &N
```

<a id="sym-1916235"></a>

## llvm::LazyCallGraph::Node::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 202 · function

```
bool llvm::LazyCallGraph::Node::operator !=(const Node & N) const
```

AST · строки 202–202

```
202 Возвращает !operator==(N)
```

<a id="sym-1916236"></a>

## llvm::LazyCallGraph::SCC::SCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 218 · function

```
llvm::LazyCallGraph::SCC::SCC(LazyCallGraph & G)
```

AST · строки 218–218

```
218 Инициализирует — : G(&G)
218 Пустое тело функции.
```

<a id="sym-1916237"></a>

## llvm::LazyCallGraph::SCC::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 220 · prototype

```
void llvm::LazyCallGraph::SCC::insert(Node & N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916238"></a>

## llvm::LazyCallGraph::SCC::internalDFS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 223 · prototype

```
void llvm::LazyCallGraph::SCC::internalDFS(SmallVectorImpl<std::pair<Node *,Node::iterator>> & DFSStack,SmallVectorImpl<Node * > & PendingSCCStack,Node * N,SmallVectorImpl<SCC * > & ResultSCCs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916239"></a>

## llvm::LazyCallGraph::SCC::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 231 · function

```
iterator llvm::LazyCallGraph::SCC::begin() const
```

Возвращает результат Nodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает Nodes.begin()
```

<a id="sym-1916240"></a>

## llvm::LazyCallGraph::SCC::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 232 · function

```
iterator llvm::LazyCallGraph::SCC::end() const
```

Возвращает результат Nodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает Nodes.end()
```

<a id="sym-1916241"></a>

## llvm::LazyCallGraph::SCC::parent_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 234 · function

```
parent_iterator llvm::LazyCallGraph::SCC::parent_begin() const
```

Возвращает результат ParentSCCs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает ParentSCCs.begin()
```

<a id="sym-1916242"></a>

## llvm::LazyCallGraph::SCC::parent_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 235 · function

```
parent_iterator llvm::LazyCallGraph::SCC::parent_end() const
```

Возвращает результат ParentSCCs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает ParentSCCs.end()
```

<a id="sym-1916243"></a>

## llvm::LazyCallGraph::SCC::parents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 237 · function

```
iterator_range<parent_iterator> llvm::LazyCallGraph::SCC::parents() const
```

AST · строки 237–239

```
238 Возвращает iterator_range<parent_iterator>(parent_begin(), parent_end())
```

<a id="sym-1916244"></a>

## llvm::LazyCallGraph::SCC::isParentOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 242 · function

```
bool llvm::LazyCallGraph::SCC::isParentOf(const SCC & C) const
```

Возвращает результат C.isChildOf с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает C.isChildOf(*this)
```

<a id="sym-1916245"></a>

## llvm::LazyCallGraph::SCC::isAncestorOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 245 · function

```
bool llvm::LazyCallGraph::SCC::isAncestorOf(const SCC & C) const
```

Возвращает результат C.isDescendantOf с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает C.isDescendantOf(*this)
```

<a id="sym-1916246"></a>

## llvm::LazyCallGraph::SCC::isChildOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 248 · function

```
bool llvm::LazyCallGraph::SCC::isChildOf(const SCC & C) const
```

AST · строки 248–250

```
249 Возвращает ParentSCCs.count(const_cast<SCC *>(&C))
```

<a id="sym-1916247"></a>

## llvm::LazyCallGraph::SCC::isDescendantOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 253 · prototype

```
bool llvm::LazyCallGraph::SCC::isDescendantOf(const SCC & C) const
```

Комментарий исходника

```
\brief Test if this SCC is a descendant of \a C.
```

<a id="sym-1916248"></a>

## llvm::LazyCallGraph::SCC::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 259 · function

```
StringRef llvm::LazyCallGraph::SCC::getName() const
```

AST · строки 259–259

```
259 Возвращает (*begin())->getFunction().getName()
```

<a id="sym-1916249"></a>

## llvm::LazyCallGraph::SCC::insertIntraSCCEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 274 · prototype

```
void llvm::LazyCallGraph::SCC::insertIntraSCCEdge(Node & CallerN,Node & CalleeN)
```

Комментарий исходника

```
\brief Insert an edge from one node in this SCC to another in this SCC.

By the definition of an SCC, this does not change the nature or make-up
of any SCCs.
```

<a id="sym-1916250"></a>

## llvm::LazyCallGraph::SCC::insertOutgoingEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 282 · prototype

```
void llvm::LazyCallGraph::SCC::insertOutgoingEdge(Node & CallerN,Node & CalleeN)
```

Комментарий исходника

```
\brief Insert an edge whose tail is in this SCC and head is in some
child SCC.

There must be an existing path from the caller to the callee. This
operation is inexpensive and does not change the set of SCCs in the
graph.
```

<a id="sym-1916251"></a>

## llvm::LazyCallGraph::SCC::insertIncomingEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 298 · prototype

```
SmallVector<SCC *,1> llvm::LazyCallGraph::SCC::insertIncomingEdge(Node & CallerN,Node & CalleeN)
```

Комментарий исходника

```
\brief Insert an edge whose tail is in a descendant SCC and head is in
this SCC.

There must be an existing path from the callee to the caller in this
case. NB! This is has the potential to be a very expensive function. It
inherently forms a cycle in the prior SCC DAG and we have to merge SCCs
to resolve that cycle. But finding all of the SCCs which participate in
the cycle can in the worst case require traversing every SCC in the
graph. Every attempt is made to avoid that, but passes must still
exercise caution calling this routine repeatedly.

FIXME: We could possibly optimize this quite a bit for cases where the
caller and callee are very nearby in the graph. See comments in the
implementation for details, but that use case might impact users.
```

<a id="sym-1916252"></a>

## llvm::LazyCallGraph::SCC::removeInterSCCEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 310 · prototype

```
void llvm::LazyCallGraph::SCC::removeInterSCCEdge(Node & CallerN,Node & CalleeN)
```

Комментарий исходника

```
\brief Remove an edge whose source is in this SCC and target is *not*.

This removes an inter-SCC edge. All inter-SCC edges originating from
this SCC have been fully explored by any in-flight DFS SCC formation,
so this is always safe to call once you have the source SCC.

This operation does not change the set of SCCs or the members of the
SCCs and so is very inexpensive. It may change the connectivity graph
of the SCCs though, so be careful calling this while iterating over
them.
```

<a id="sym-1916253"></a>

## llvm::LazyCallGraph::SCC::removeIntraSCCEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 344 · prototype

```
SmallVector<SCC *,1> llvm::LazyCallGraph::SCC::removeIntraSCCEdge(Node & CallerN,Node & CalleeN)
```

Комментарий исходника

```
\brief Remove an edge which is entirely within this SCC.

Both the \a Caller and the \a Callee must be within this SCC. Removing
such an edge make break cycles that form this SCC and thus this
operation may change the SCC graph significantly. In particular, this
operation will re-form new SCCs based on the remaining connectivity of
the graph. The following invariants are guaranteed to hold after
calling this method:

1) This SCC is still an SCC in the graph.
2) This SCC will be the parent of any new SCCs. Thus, this SCC is
preserved as the root of any new SCC directed graph formed.
3) No SCC other than this SCC has its member set changed (this is
inherent in the definition of removing such an edge).
4) All of the parent links of the SCC graph will be updated to reflect
the new SCC structure.
5) All SCCs formed out of this SCC, excluding this SCC, will be
returned in a vector.
6) The order of the SCCs in the vector will be a valid postorder
traversal of the new SCCs.

These invariants are very important to ensure that we can build
optimization pipeliens on top of the CGSCC pass manager which
intelligently update the SCC graph without invalidating other parts of
the SCC graph.

The runtime complexity of this method is, in the worst case, O(V+E)
where V is the number of nodes in this SCC and E is the number of edges
leaving the nodes in this SCC. Note that E includes both edges within
this SCC and edges from this SCC to child SCCs. Some effort has been
made to minimize the overhead of common cases such as self-edges and
edge removals which result in a spanning tree with no more cycles.
```

<a id="sym-1916254"></a>

## llvm::LazyCallGraph::postorder_scc_iterator::postorder_scc_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 368 · function

```
llvm::LazyCallGraph::postorder_scc_iterator::postorder_scc_iterator(LazyCallGraph & G)
```

AST · строки 368–370

```
368 Инициализирует — : G(&G)
369 Записывает в C значение G.getNextSCCInPostOrder()
```

<a id="sym-1916255"></a>

## llvm::LazyCallGraph::postorder_scc_iterator::postorder_scc_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 373 · function

```
llvm::LazyCallGraph::postorder_scc_iterator::postorder_scc_iterator(LazyCallGraph & G,IsAtEndT)
```

AST · строки 373–374

```
374 Инициализирует — : G(&G), C(nullptr)
374 Пустое тело функции.
```

<a id="sym-1916256"></a>

## llvm::LazyCallGraph::postorder_scc_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 377 · function

```
bool llvm::LazyCallGraph::postorder_scc_iterator::operator ==(const postorder_scc_iterator & Arg) const
```

AST · строки 377–379

```
378 Возвращает G == Arg.G && C == Arg.C
```

<a id="sym-1916257"></a>

## llvm::LazyCallGraph::postorder_scc_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 381 · function

```
reference llvm::LazyCallGraph::postorder_scc_iterator::operator *() const
```

AST · строки 381–381

```
381 Возвращает *C
```

<a id="sym-1916258"></a>

## llvm::LazyCallGraph::postorder_scc_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 384 · function

```
postorder_scc_iterator & llvm::LazyCallGraph::postorder_scc_iterator::operator ++()
```

Границы Ctags · строки 384–387

```
385 Записывает в C значение G->getNextSCCInPostOrder()
386 Возвращает *this
```

<a id="sym-1916259"></a>

## llvm::LazyCallGraph::LazyCallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 395 · prototype

```
llvm::LazyCallGraph::LazyCallGraph(Module & M)
```

Комментарий исходника

```
\brief Construct a graph for the given module.

This sets up the graph and computes all of the entry points of the graph.
No function definitions are scanned until their nodes in the graph are
requested during traversal.
```

<a id="sym-1916260"></a>

## llvm::LazyCallGraph::LazyCallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 397 · prototype

```
llvm::LazyCallGraph::LazyCallGraph(LazyCallGraph && G)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916261"></a>

## llvm::LazyCallGraph::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 398 · prototype

```
LazyCallGraph & llvm::LazyCallGraph::operator =(LazyCallGraph && RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916262"></a>

## llvm::LazyCallGraph::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 400 · function

```
iterator llvm::LazyCallGraph::begin()
```

AST · строки 400–402

```
401 Возвращает iterator(*this, EntryNodes.begin(), EntryNodes.end())
```

<a id="sym-1916263"></a>

## llvm::LazyCallGraph::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 403 · function

```
iterator llvm::LazyCallGraph::end()
```

AST · строки 403–403

```
403 Возвращает iterator(*this, EntryNodes.end(), EntryNodes.end())
```

<a id="sym-1916264"></a>

## llvm::LazyCallGraph::postorder_scc_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 405 · function

```
postorder_scc_iterator llvm::LazyCallGraph::postorder_scc_begin()
```

Возвращает результат postorder_scc_iterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–407

```
406 Возвращает postorder_scc_iterator(*this)
```

<a id="sym-1916265"></a>

## llvm::LazyCallGraph::postorder_scc_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 408 · function

```
postorder_scc_iterator llvm::LazyCallGraph::postorder_scc_end()
```

AST · строки 408–410

```
409 Возвращает postorder_scc_iterator(*this, postorder_scc_iterator::IsAtEndT())
```

<a id="sym-1916266"></a>

## llvm::LazyCallGraph::postorder_sccs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 412 · function

```
iterator_range<postorder_scc_iterator> llvm::LazyCallGraph::postorder_sccs()
```

AST · строки 412–415

```
413 Возвращает iterator_range<postorder_scc_iterator>(postorder_scc_begin(), postorder_scc_end())
```

<a id="sym-1916267"></a>

## llvm::LazyCallGraph::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 419 · function

```
Node * llvm::LazyCallGraph::lookup(const Function & F) const
```

Возвращает результат NodeMap.lookup с аргументами &F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–419

```
419 Возвращает NodeMap.lookup(&F)
```

<a id="sym-1916268"></a>

## llvm::LazyCallGraph::lookupSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 425 · function

```
SCC * llvm::LazyCallGraph::lookupSCC(Node & N) const
```

Возвращает результат SCCMap.lookup с аргументами &N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает SCCMap.lookup(&N)
```

<a id="sym-1916269"></a>

## llvm::LazyCallGraph::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 429 · function

```
Node & llvm::LazyCallGraph::get(Function & F)
```

Границы Ctags · строки 429–435

```
430 Объявляет — Node *&N = NodeMap[&F];
431 Если (N)
432   Возвращает *N
434 Возвращает insertInto(F, N)
```

<a id="sym-1916270"></a>

## llvm::LazyCallGraph::insertEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 448 · prototype

```
void llvm::LazyCallGraph::insertEdge(Node & Caller,Function & Callee)
```

Комментарий исходника

```
\brief Update the call graph after inserting a new edge.
```

<a id="sym-1916271"></a>

## llvm::LazyCallGraph::insertEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 451 · function

```
void llvm::LazyCallGraph::insertEdge(Function & Caller,Function & Callee)
```

AST · строки 451–453

```
452 Возвращает insertEdge(get(Caller), Callee)
```

<a id="sym-1916272"></a>

## llvm::LazyCallGraph::removeEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 456 · prototype

```
void llvm::LazyCallGraph::removeEdge(Node & Caller,Function & Callee)
```

Комментарий исходника

```
\brief Update the call graph after deleting an edge.
```

<a id="sym-1916273"></a>

## llvm::LazyCallGraph::removeEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 459 · function

```
void llvm::LazyCallGraph::removeEdge(Function & Caller,Function & Callee)
```

AST · строки 459–461

```
460 Возвращает removeEdge(get(Caller), Callee)
```

<a id="sym-1916274"></a>

## llvm::LazyCallGraph::insertInto

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 507 · prototype

```
Node & llvm::LazyCallGraph::insertInto(Function & F,Node * & MappedN)
```

Комментарий исходника

```
\brief Helper to insert a new function, with an already looked-up entry in
the NodeMap.
```

<a id="sym-1916275"></a>

## llvm::LazyCallGraph::updateGraphPtrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 510 · prototype

```
void llvm::LazyCallGraph::updateGraphPtrs()
```

Комментарий исходника

```
\brief Helper to update pointers back to the graph object during moves.
```

<a id="sym-1916276"></a>

## llvm::LazyCallGraph::formSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 514 · prototype

```
SCC * llvm::LazyCallGraph::formSCC(Node * RootN,SmallVectorImpl<Node * > & NodeStack)
```

Комментарий исходника

```
\brief Helper to form a new SCC out of the top of a DFSStack-like
structure.
```

<a id="sym-1916277"></a>

## llvm::LazyCallGraph::getNextSCCInPostOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 517 · prototype

```
SCC * llvm::LazyCallGraph::getNextSCCInPostOrder()
```

Комментарий исходника

```
\brief Retrieve the next node in the post-order SCC walk of the call graph.
```

<a id="sym-1916278"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 525 · function

```
NodeType * llvm::GraphTraits::getEntryNode(NodeType * N)
```

AST · строки 525–525

```
525 Возвращает N
```

<a id="sym-1916279"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 526 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает N->begin()
```

<a id="sym-1916280"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 527 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает N->end()
```

<a id="sym-1916281"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 533 · function

```
NodeType * llvm::GraphTraits::getEntryNode(NodeType * N)
```

AST · строки 533–533

```
533 Возвращает N
```

<a id="sym-1916282"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 534 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает N->begin()
```

<a id="sym-1916283"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 535 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–535

```
535 Возвращает N->end()
```

<a id="sym-1916284"></a>

## llvm::LazyCallGraphAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 544 · function

```
void * llvm::LazyCallGraphAnalysis::ID()
```

AST · строки 544–544

```
544 Возвращает (void *)&PassID
```

<a id="sym-1916285"></a>

## llvm::LazyCallGraphAnalysis::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 546 · function

```
StringRef llvm::LazyCallGraphAnalysis::name()
```

AST · строки 546–546

```
546 Возвращает "Lazy CallGraph Analysis"
```

<a id="sym-1916286"></a>

## llvm::LazyCallGraphAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 552 · function

```
LazyCallGraph llvm::LazyCallGraphAnalysis::run(Module & M)
```

Возвращает результат LazyCallGraph с аргументами M. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает LazyCallGraph(M)
```

<a id="sym-1916287"></a>

## llvm::LazyCallGraphPrinterPass::LazyCallGraphPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 565 · prototype

```
llvm::LazyCallGraphPrinterPass::LazyCallGraphPrinterPass(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916288"></a>

## llvm::LazyCallGraphPrinterPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 567 · prototype

```
PreservedAnalyses llvm::LazyCallGraphPrinterPass::run(Module & M,ModuleAnalysisManager * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916289"></a>

## llvm::LazyCallGraphPrinterPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyCallGraph.h, строка 569 · function

```
StringRef llvm::LazyCallGraphPrinterPass::name()
```

AST · строки 569–569

```
569 Возвращает "LazyCallGraphPrinterPass"
```

<a id="sym-1916290"></a>

## llvm::LazyValueInfo::LazyValueInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 35 · prototype

```
llvm::LazyValueInfo::LazyValueInfo(const LazyValueInfo &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916291"></a>

## llvm::LazyValueInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 36 · prototype

```
void llvm::LazyValueInfo::operator =(const LazyValueInfo &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916292"></a>

## llvm::LazyValueInfo::LazyValueInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 39 · function

```
llvm::LazyValueInfo::LazyValueInfo()
```

AST · строки 39–41

```
39 Инициализирует — : FunctionPass(ID), PImpl(nullptr)
40 Вызывает initializeLazyValueInfoPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1916293"></a>

## llvm::LazyValueInfo::~LazyValueInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 42 · function

```
llvm::LazyValueInfo::~LazyValueInfo()
```

Передаёт управление assert с аргументами !PImpl && "releaseMemory not called". Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает assert(!PImpl && "releaseMemory not called")
```

<a id="sym-1916294"></a>

## llvm::LazyValueInfo::getPredicateOnEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 55 · prototype

```
Tristate llvm::LazyValueInfo::getPredicateOnEdge(unsigned Pred,Value * V,Constant * C,BasicBlock * FromBB,BasicBlock * ToBB,Instruction * CxtI=nullptr)
```

Комментарий исходника

```
Determine whether the specified value comparison with a constant is known
to be true or false on the specified CFG edge.
Pred is a CmpInst predicate.
```

<a id="sym-1916295"></a>

## llvm::LazyValueInfo::getPredicateAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 62 · prototype

```
Tristate llvm::LazyValueInfo::getPredicateAt(unsigned Pred,Value * V,Constant * C,Instruction * CxtI)
```

Комментарий исходника

```
Determine whether the specified value comparison with a constant is known
to be true or false at the specified instruction
(from an assume intrinsic). Pred is a CmpInst predicate.
```

<a id="sym-1916296"></a>

## llvm::LazyValueInfo::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 67 · prototype

```
Constant * llvm::LazyValueInfo::getConstant(Value * V,BasicBlock * BB,Instruction * CxtI=nullptr)
```

Комментарий исходника

```
Determine whether the specified value is known to be a
constant at the end of the specified block.  Return null if not.
```

<a id="sym-1916297"></a>

## llvm::LazyValueInfo::getConstantOnEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 71 · prototype

```
Constant * llvm::LazyValueInfo::getConstantOnEdge(Value * V,BasicBlock * FromBB,BasicBlock * ToBB,Instruction * CxtI=nullptr)
```

Комментарий исходника

```
Determine whether the specified value is known to be a
constant on the specified edge.  Return null if not.
```

<a id="sym-1916298"></a>

## llvm::LazyValueInfo::threadEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 76 · prototype

```
void llvm::LazyValueInfo::threadEdge(BasicBlock * PredBB,BasicBlock * OldSucc,BasicBlock * NewSucc)
```

Комментарий исходника

```
Inform the analysis cache that we have threaded an edge from
PredBB to OldSucc to be from PredBB to NewSucc instead.
```

<a id="sym-1916299"></a>

## llvm::LazyValueInfo::eraseBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 79 · prototype

```
void llvm::LazyValueInfo::eraseBlock(BasicBlock * BB)
```

Комментарий исходника

```
Inform the analysis cache that we have erased a block.
```

<a id="sym-1916300"></a>

## llvm::LazyValueInfo::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 83 · prototype

```
void llvm::LazyValueInfo::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916301"></a>

## llvm::LazyValueInfo::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 84 · prototype

```
void llvm::LazyValueInfo::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916302"></a>

## llvm::LazyValueInfo::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LazyValueInfo.h, строка 85 · prototype

```
bool llvm::LazyValueInfo::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916303"></a>

## llvm::LibCallAliasAnalysis::LibCallAliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 31 · function

```
llvm::LibCallAliasAnalysis::LibCallAliasAnalysis(LibCallInfo * LC=nullptr)
```

AST · строки 31–34

```
32 Инициализирует — : FunctionPass(ID), LCI(LC)
33 Вызывает initializeLibCallAliasAnalysisPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1916304"></a>

## llvm::LibCallAliasAnalysis::LibCallAliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 35 · function

```
llvm::LibCallAliasAnalysis::LibCallAliasAnalysis(char & ID,LibCallInfo * LC)
```

AST · строки 35–38

```
36 Инициализирует — : FunctionPass(ID), LCI(LC)
37 Вызывает initializeLibCallAliasAnalysisPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1916305"></a>

## llvm::LibCallAliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 41 · prototype

```
ModRefResult llvm::LibCallAliasAnalysis::getModRefInfo(ImmutableCallSite CS,const MemoryLocation & Loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916306"></a>

## llvm::LibCallAliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 44 · function

```
ModRefResult llvm::LibCallAliasAnalysis::getModRefInfo(ImmutableCallSite CS1,ImmutableCallSite CS2)
```

Возвращает результат AliasAnalysis::getModRefInfo с аргументами CS1, CS2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
47 Возвращает AliasAnalysis::getModRefInfo(CS1, CS2)
```

<a id="sym-1916307"></a>

## llvm::LibCallAliasAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 50 · prototype

```
void llvm::LibCallAliasAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916308"></a>

## llvm::LibCallAliasAnalysis::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 52 · prototype

```
bool llvm::LibCallAliasAnalysis::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916309"></a>

## llvm::LibCallAliasAnalysis::getAdjustedAnalysisPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 58 · function

```
void * llvm::LibCallAliasAnalysis::getAdjustedAnalysisPointer(const void * PI)
```

AST · строки 58–62

```
59 Если (PI == &AliasAnalysis::ID)
60   Возвращает (AliasAnalysis*)this
61 Возвращает this
```

<a id="sym-1916310"></a>

## llvm::LibCallAliasAnalysis::AnalyzeLibCallDetails

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallAliasAnalysis.h, строка 65 · prototype

```
ModRefResult llvm::LibCallAliasAnalysis::AnalyzeLibCallDetails(const LibCallFunctionInfo * FI,ImmutableCallSite CS,const MemoryLocation & Loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916311"></a>

## llvm::LibCallInfo::LibCallInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 133 · function

```
llvm::LibCallInfo::LibCallInfo()
```

AST · строки 133–133

```
133 Инициализирует — : Impl(nullptr), Locations(nullptr), NumLocations(0)
133 Пустое тело функции.
```

<a id="sym-1916312"></a>

## llvm::LibCallInfo::~LibCallInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 134 · prototype

```
llvm::LibCallInfo::~LibCallInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916313"></a>

## llvm::LibCallInfo::getLocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 141 · prototype

```
const LibCallLocationInfo & llvm::LibCallInfo::getLocationInfo(unsigned LocID) const
```

Комментарий исходника

```
getLocationInfo - Return information about the specified LocationID.
```

<a id="sym-1916314"></a>

## llvm::LibCallInfo::getFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 146 · prototype

```
const LibCallFunctionInfo * llvm::LibCallInfo::getFunctionInfo(const Function * F) const
```

Комментарий исходника

```
getFunctionInfo - Return the LibCallFunctionInfo object corresponding to
the specified function if we have it.  If not, return null.
```

<a id="sym-1916315"></a>

## llvm::LibCallInfo::getLocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 155 · function

```
unsigned llvm::LibCallInfo::getLocationInfo(const LibCallLocationInfo * & Array) const
```

AST · строки 155–157

```
156 Возвращает 0
```

<a id="sym-1916316"></a>

## llvm::LibCallInfo::getFunctionInfoArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 162 · prototype

```
const LibCallFunctionInfo * llvm::LibCallInfo::getFunctionInfoArray() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1916317"></a>

## llvm::classifyEHPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 179 · prototype

```
EHPersonality llvm::classifyEHPersonality(const Value * Pers)
```

Комментарий исходника

```
\brief See if the given exception handling personality function is one
that we understand.  If so, return a description of it; otherwise return
Unknown.
```

<a id="sym-1916318"></a>

## llvm::isAsynchronousEHPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 183 · function

```
bool llvm::isAsynchronousEHPersonality(EHPersonality Pers)
```

AST · строки 183–193

```
186 Выбор ветви — switch (Pers)
187   Ветка EHPersonality::MSVC_X86SEH
188   Ветка EHPersonality::MSVC_Win64SEH
189     Возвращает true
190   Ветка default
190     Возвращает false
192 Вызывает llvm_unreachable("invalid enum")
```

<a id="sym-1916319"></a>

## llvm::isMSVCEHPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 196 · function

```
bool llvm::isMSVCEHPersonality(EHPersonality Pers)
```

AST · строки 196–207

```
199 Выбор ветви — switch (Pers)
200   Ветка EHPersonality::MSVC_CXX
201   Ветка EHPersonality::MSVC_X86SEH
202   Ветка EHPersonality::MSVC_Win64SEH
203     Возвращает true
204   Ветка default
204     Возвращает false
206 Вызывает llvm_unreachable("invalid enum")
```

<a id="sym-1916320"></a>

## llvm::isNoOpWithoutInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 211 · function

```
bool llvm::isNoOpWithoutInvoke(EHPersonality Pers)
```

AST · строки 211–219

```
212 Выбор ветви — switch (Pers)
213   Ветка EHPersonality::Unknown
214     Возвращает false
216   Ветка default
216     Возвращает true
218 Вызывает llvm_unreachable("invalid enum")
```

<a id="sym-1916321"></a>

## llvm::canSimplifyInvokeNoUnwind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LibCallSemantics.h, строка 221 · prototype

```
bool llvm::canSimplifyInvokeNoUnwind(const Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916322"></a>

## llvm::createLintPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Lint.h, строка 32 · prototype

```
FunctionPass * llvm::createLintPass()
```

Комментарий исходника

```
@brief Create a lint pass.

Check a module or function.
```

<a id="sym-1916323"></a>

## llvm::lintModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Lint.h, строка 38 · prototype

```
void llvm::lintModule(const Module & M)
```

Комментарий исходника

```
@brief Check a module.

This should only be used for debugging, because it plays games with
PassManagers and stuff.
```

<a id="sym-1916324"></a>

## llvm::lintFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Lint.h, строка 43 · prototype

```
void llvm::lintFunction(const Function & F)
```

Комментарий исходника

```
lintFunction - Check a function.
```

<a id="sym-1916325"></a>

## llvm::isSafeToLoadUnconditionally

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Loads.h, строка 29 · prototype

```
bool llvm::isSafeToLoadUnconditionally(Value * V,Instruction * ScanFrom,unsigned Align)
```

Комментарий исходника

```
isSafeToLoadUnconditionally - Return true if we know that executing a load
from this value cannot trap.  If it is not obviously safe to load from the
specified pointer, we do a quick local scan of the basic block containing
ScanFrom, to determine if the address is already accessed.
```

<a id="sym-1916326"></a>

## llvm::FindAvailableLoadedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Loads.h, строка 49 · prototype

```
Value * llvm::FindAvailableLoadedValue(Value * Ptr,BasicBlock * ScanBB,BasicBlock::iterator & ScanFrom,unsigned MaxInstsToScan=6,AliasAnalysis * AA=nullptr,AAMDNodes * AATags=nullptr)
```

Комментарий исходника

```
FindAvailableLoadedValue - Scan the ScanBB block backwards (starting at
the instruction before ScanFrom) checking to see if we have the value at
the memory address *Ptr locally available within a small number of
instructions. If the value is available, return it.

If not, return the iterator for the last validated instruction that the
value would be live through.  If we scanned the entire block and didn't
find something that invalidates *Ptr or provides it, ScanFrom would be
left at begin() and this returns null.  ScanFrom could also be left

MaxInstsToScan specifies the maximum instructions to scan in the block.
If it is set to 0, it will scan the whole block. You can also optionally
specify an alias analysis implementation, which makes this more precise.

If AATags is non-null and a load or store is found, the AA tags from the
load or store are recorded there.  If there are no AA tags or if no access
is found, it is left unmodified.
```

<a id="sym-1916327"></a>

## llvm::LoopAccessReport::LoopAccessReport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 44 · function

```
llvm::LoopAccessReport::LoopAccessReport(const Twine & Message,const Instruction * I)
```

AST · строки 44–45

```
45 Инициализирует — : Message(Message.str()), Instr(I)
45 Пустое тело функции.
```

<a id="sym-1916328"></a>

## llvm::LoopAccessReport::LoopAccessReport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 48 · function

```
llvm::LoopAccessReport::LoopAccessReport(const Instruction * I=nullptr)
```

AST · строки 48–48

```
48 Инициализирует — : Instr(I)
48 Пустое тело функции.
```

<a id="sym-1916329"></a>

## llvm::LoopAccessReport::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 50 · function

```
LoopAccessReport & llvm::LoopAccessReport::operator <<(const A & Value)
```

Границы Ctags · строки 50–54

```
51 Объявляет — raw_string_ostream Out(Message);
52 Операция — Out << Value
53 Возвращает *this
```

<a id="sym-1916330"></a>

## llvm::LoopAccessReport::getInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 56 · function

```
const Instruction * llvm::LoopAccessReport::getInstr() const
```

AST · строки 56–56

```
56 Возвращает Instr
```

<a id="sym-1916331"></a>

## llvm::LoopAccessReport::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 58 · function

```
std::string & llvm::LoopAccessReport::str()
```

Границы Ctags · строки 58–58

```
58 Возвращает Message
```

<a id="sym-1916332"></a>

## llvm::LoopAccessReport::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 59 · function

```
const std::string & llvm::LoopAccessReport::str() const
```

Границы Ctags · строки 59–59

```
59 Возвращает Message
```

<a id="sym-1916333"></a>

## llvm::LoopAccessReport::operator Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 60 · function

```
llvm::LoopAccessReport::operator Twine()
```

Границы Ctags · строки 60–60

```
60 Возвращает Message
```

<a id="sym-1916334"></a>

## llvm::LoopAccessReport::emitAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 65 · prototype

```
void llvm::LoopAccessReport::emitAnalysis(const LoopAccessReport & Message,const Function * TheFunction,const Loop * TheLoop,const char * PassName)
```

Комментарий исходника

```
\brief Emit an analysis note for \p PassName with the debug location from
the instruction in \p Message if available.  Otherwise use the location of
\p TheLoop.
```

<a id="sym-1916335"></a>

## llvm::VectorizerParams::isInterleaveForced

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 82 · prototype

```
bool llvm::VectorizerParams::isInterleaveForced()
```

Комментарий исходника

```
\brief True if force-vector-interleave was specified by the user.
```

<a id="sym-1916336"></a>

## llvm::MemoryDepChecker::Dependence::Dependence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 162 · function

```
llvm::MemoryDepChecker::Dependence::Dependence(unsigned Source,unsigned Destination,DepType Type)
```

AST · строки 162–163

```
163 Инициализирует — : Source(Source), Destination(Destination), Type(Type)
163 Пустое тело функции.
```

<a id="sym-1916337"></a>

## llvm::MemoryDepChecker::Dependence::isSafeForVectorization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 166 · prototype

```
bool llvm::MemoryDepChecker::Dependence::isSafeForVectorization(DepType Type)
```

Комментарий исходника

```
\brief Dependence types that don't prevent vectorization.
```

<a id="sym-1916338"></a>

## llvm::MemoryDepChecker::Dependence::isInterestingDependence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 169 · prototype

```
bool llvm::MemoryDepChecker::Dependence::isInterestingDependence(DepType Type)
```

Комментарий исходника

```
\brief Dependence types that can be queried from the analysis.
```

<a id="sym-1916339"></a>

## llvm::MemoryDepChecker::Dependence::isPossiblyBackward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 172 · prototype

```
bool llvm::MemoryDepChecker::Dependence::isPossiblyBackward() const
```

Комментарий исходника

```
\brief Lexically backward dependence types.
```

<a id="sym-1916340"></a>

## llvm::MemoryDepChecker::Dependence::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 176 · prototype

```
void llvm::MemoryDepChecker::Dependence::print(raw_ostream & OS,unsigned Depth,const SmallVectorImpl<Instruction * > & Instrs) const
```

Комментарий исходника

```
\brief Print the dependence.  \p Instr is used to map the instruction
indices to instructions.
```

<a id="sym-1916341"></a>

## llvm::MemoryDepChecker::MemoryDepChecker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 180 · function

```
llvm::MemoryDepChecker::MemoryDepChecker(ScalarEvolution * Se,const Loop * L)
```

AST · строки 180–183

```
181 Инициализирует — : SE(Se), InnermostLoop(L), AccessIdx(0), ShouldRetryWithRuntimeCheck(false), SafeForVectorization(true), RecordInterestingDependences(true)
183 Пустое тело функции.
```

<a id="sym-1916342"></a>

## llvm::MemoryDepChecker::addAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 187 · function

```
void llvm::MemoryDepChecker::addAccess(StoreInst * SI)
```

AST · строки 187–192

```
188 Объявляет — Value *Ptr = SI->getPointerOperand();
189 Вызывает Accesses[MemAccessInfo(Ptr, true)].push_back(AccessIdx)
190 Вызывает InstMap.push_back(SI)
191 Операция — ++AccessIdx
```

<a id="sym-1916343"></a>

## llvm::MemoryDepChecker::addAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 196 · function

```
void llvm::MemoryDepChecker::addAccess(LoadInst * LI)
```

AST · строки 196–201

```
197 Объявляет — Value *Ptr = LI->getPointerOperand();
198 Вызывает Accesses[MemAccessInfo(Ptr, false)].push_back(AccessIdx)
199 Вызывает InstMap.push_back(LI)
200 Операция — ++AccessIdx
```

<a id="sym-1916344"></a>

## llvm::MemoryDepChecker::areDepsSafe

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 206 · prototype

```
bool llvm::MemoryDepChecker::areDepsSafe(DepCandidates & AccessSets,MemAccessInfoSet & CheckDeps,const ValueToValueMap & Strides)
```

Комментарий исходника

```
\brief Check whether the dependencies between the accesses are safe.

Only checks sets with elements in \p CheckDeps.
```

<a id="sym-1916345"></a>

## llvm::MemoryDepChecker::isSafeForVectorization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 211 · function

```
bool llvm::MemoryDepChecker::isSafeForVectorization() const
```

AST · строки 211–211

```
211 Возвращает SafeForVectorization
```

<a id="sym-1916346"></a>

## llvm::MemoryDepChecker::getMaxSafeDepDistBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 215 · function

```
unsigned llvm::MemoryDepChecker::getMaxSafeDepDistBytes()
```

AST · строки 215–215

```
215 Возвращает MaxSafeDepDistBytes
```

<a id="sym-1916347"></a>

## llvm::MemoryDepChecker::shouldRetryWithRuntimeCheck

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 219 · function

```
bool llvm::MemoryDepChecker::shouldRetryWithRuntimeCheck()
```

AST · строки 219–219

```
219 Возвращает ShouldRetryWithRuntimeCheck
```

<a id="sym-1916348"></a>

## llvm::MemoryDepChecker::getInterestingDependences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 224 · function

```
const SmallVectorImpl<Dependence> * llvm::MemoryDepChecker::getInterestingDependences() const
```

AST · строки 224–226

```
225 Возвращает RecordInterestingDependences ? &InterestingDependences : nullptr
```

<a id="sym-1916349"></a>

## llvm::MemoryDepChecker::clearInterestingDependences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 228 · function

```
void llvm::MemoryDepChecker::clearInterestingDependences()
```

Передаёт управление InterestingDependences.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает InterestingDependences.clear()
```

<a id="sym-1916350"></a>

## llvm::MemoryDepChecker::getMemoryInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 232 · function

```
const SmallVectorImpl<Instruction * > & llvm::MemoryDepChecker::getMemoryInstructions() const
```

Границы Ctags · строки 232–234

```
233 Возвращает InstMap
```

<a id="sym-1916351"></a>

## llvm::MemoryDepChecker::getInstructionsForAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 237 · prototype

```
SmallVector<Instruction *,4> llvm::MemoryDepChecker::getInstructionsForAccess(Value * Ptr,bool isWrite) const
```

Комментарий исходника

```
\brief Find the set of instructions that read or write via \p Ptr.
```

<a id="sym-1916352"></a>

## llvm::MemoryDepChecker::isDependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 286 · prototype

```
Dependence::DepType llvm::MemoryDepChecker::isDependent(const MemAccessInfo & A,unsigned AIdx,const MemAccessInfo & B,unsigned BIdx,const ValueToValueMap & Strides)
```

Комментарий исходника

```
\brief Check whether there is a plausible dependence between the two
accesses.

Access \p A must happen before \p B in program order. The two indices
identify the index into the program order map.

This function checks  whether there is a plausible dependence (or the
absence of such can't be proved) between the two accesses. If there is a
plausible dependence but the dependence distance is bigger than one
element access it records this distance in \p MaxSafeDepDistBytes (if this
distance is smaller than any other distance encountered so far).
Otherwise, this function returns true signaling a possible dependence.
```

<a id="sym-1916353"></a>

## llvm::MemoryDepChecker::couldPreventStoreLoadForward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 292 · prototype

```
bool llvm::MemoryDepChecker::couldPreventStoreLoadForward(unsigned Distance,unsigned TypeByteSize)
```

Комментарий исходника

```
\brief Check whether the data dependence could prevent store-load
forwarding.
```

<a id="sym-1916354"></a>

## llvm::RuntimePointerChecking::PointerInfo::PointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 316 · function

```
llvm::RuntimePointerChecking::PointerInfo::PointerInfo(Value * PointerValue,const SCEV * Start,const SCEV * End,bool IsWritePtr,unsigned DependencySetId,unsigned AliasSetId,const SCEV * Expr)
```

AST · строки 316–321

```
319 Инициализирует — : PointerValue(PointerValue), Start(Start), End(End), IsWritePtr(IsWritePtr), DependencySetId(DependencySetId), AliasSetId(AliasSetId), Expr(Expr)
321 Пустое тело функции.
```

<a id="sym-1916355"></a>

## llvm::RuntimePointerChecking::RuntimePointerChecking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 324 · function

```
llvm::RuntimePointerChecking::RuntimePointerChecking(ScalarEvolution * SE)
```

AST · строки 324–324

```
324 Инициализирует — : Need(false), SE(SE)
324 Пустое тело функции.
```

<a id="sym-1916356"></a>

## llvm::RuntimePointerChecking::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 327 · function

```
void llvm::RuntimePointerChecking::reset()
```

AST · строки 327–330

```
328 Записывает в Need значение false
329 Вызывает Pointers.clear()
```

<a id="sym-1916357"></a>

## llvm::RuntimePointerChecking::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 333 · prototype

```
void llvm::RuntimePointerChecking::insert(Loop * Lp,Value * Ptr,bool WritePtr,unsigned DepSetId,unsigned ASId,const ValueToValueMap & Strides)
```

Комментарий исходника

```
Insert a pointer and calculate the start and end SCEVs.
```

<a id="sym-1916358"></a>

## llvm::RuntimePointerChecking::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 337 · function

```
bool llvm::RuntimePointerChecking::empty() const
```

Возвращает результат Pointers.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает Pointers.empty()
```

<a id="sym-1916359"></a>

## llvm::RuntimePointerChecking::CheckingPtrGroup::CheckingPtrGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 344 · function

```
llvm::RuntimePointerChecking::CheckingPtrGroup::CheckingPtrGroup(unsigned Index,RuntimePointerChecking & RtCheck)
```

AST · строки 344–348

```
345 Инициализирует — : RtCheck(RtCheck), High(RtCheck.Pointers[Index].End), Low(RtCheck.Pointers[Index].Start)
347 Вызывает Members.push_back(Index)
```

<a id="sym-1916360"></a>

## llvm::RuntimePointerChecking::CheckingPtrGroup::addPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 355 · prototype

```
bool llvm::RuntimePointerChecking::CheckingPtrGroup::addPointer(unsigned Index)
```

Комментарий исходника

```
\brief Tries to add the pointer recorded in RtCheck at index
\p Index to this pointer checking group. We can only add a pointer
to a checking group if we will still be able to get
the upper and lower bounds of the check. Returns true in case
of success, false otherwise.
```

<a id="sym-1916361"></a>

## llvm::RuntimePointerChecking::groupChecks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 375 · prototype

```
void llvm::RuntimePointerChecking::groupChecks(MemoryDepChecker::DepCandidates & DepCands,bool UseDependencies)
```

Комментарий исходника

```
\brief Groups pointers such that a single memcheck is required
between two different groups. This will clear the CheckingGroups vector
and re-compute it. We will only group dependecies if \p UseDependencies
is true, otherwise we will create a separate group for each pointer.
```

<a id="sym-1916362"></a>

## llvm::RuntimePointerChecking::needsChecking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 380 · prototype

```
bool llvm::RuntimePointerChecking::needsChecking(const CheckingPtrGroup & M,const CheckingPtrGroup & N,const SmallVectorImpl<int> * PtrPartition) const
```

Комментарий исходника

```
\brief Decide if we need to add a check between two groups of pointers,
according to needsChecking.
```

<a id="sym-1916363"></a>

## llvm::RuntimePointerChecking::needsAnyChecking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 385 · prototype

```
bool llvm::RuntimePointerChecking::needsAnyChecking(const SmallVectorImpl<int> * PtrPartition) const
```

Комментарий исходника

```
\brief Return true if any pointer requires run-time checking according
to needsChecking.
```

<a id="sym-1916364"></a>

## llvm::RuntimePointerChecking::getNumberOfChecks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 389 · prototype

```
unsigned llvm::RuntimePointerChecking::getNumberOfChecks(const SmallVectorImpl<int> * PtrPartition) const
```

Комментарий исходника

```
\brief Returns the number of run-time checks required according to
needsChecking.
```

<a id="sym-1916365"></a>

## llvm::RuntimePointerChecking::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 396 · prototype

```
void llvm::RuntimePointerChecking::print(raw_ostream & OS,unsigned Depth=0,const SmallVectorImpl<int> * PtrPartition=nullptr) const
```

Комментарий исходника

```
\brief Print the list run-time memory checks necessary.

If \p PtrPartition is set, it contains the partition number for
pointers (-1 if the pointer belongs to multiple partitions).  In this
case omit checks between pointers belonging to the same partition.
```

<a id="sym-1916366"></a>

## llvm::RuntimePointerChecking::needsChecking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 415 · prototype

```
bool llvm::RuntimePointerChecking::needsChecking(unsigned I,unsigned J,const SmallVectorImpl<int> * PtrPartition) const
```

Комментарий исходника

```
\brief Decide whether we need to issue a run-time check for pointer at
index \p I and \p J to prove their independence.

If \p PtrPartition is set, it contains the partition number for
pointers (-1 if the pointer belongs to multiple partitions).  In this
case omit checks between pointers belonging to the same partition.
```

<a id="sym-1916367"></a>

## llvm::LoopAccessInfo::LoopAccessInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 438 · prototype

```
llvm::LoopAccessInfo::LoopAccessInfo(Loop * L,ScalarEvolution * SE,const DataLayout & DL,const TargetLibraryInfo * TLI,AliasAnalysis * AA,DominatorTree * DT,LoopInfo * LI,const ValueToValueMap & Strides)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916368"></a>

## llvm::LoopAccessInfo::canVectorizeMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 445 · function

```
bool llvm::LoopAccessInfo::canVectorizeMemory() const
```

AST · строки 445–445

```
445 Возвращает CanVecMem
```

<a id="sym-1916369"></a>

## llvm::LoopAccessInfo::getRuntimePointerChecking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 447 · function

```
const RuntimePointerChecking * llvm::LoopAccessInfo::getRuntimePointerChecking() const
```

Применяет унарный оператор & к PtrRtChecking и возвращает результат.

AST · строки 447–449

```
448 Возвращает &PtrRtChecking
```

<a id="sym-1916370"></a>

## llvm::LoopAccessInfo::getNumRuntimePointerChecks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 453 · function

```
unsigned llvm::LoopAccessInfo::getNumRuntimePointerChecks(const SmallVectorImpl<int> * PtrPartition=nullptr) const
```

Возвращает результат PtrRtChecking.getNumberOfChecks с аргументами PtrPartition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает PtrRtChecking.getNumberOfChecks(PtrPartition)
```

<a id="sym-1916371"></a>

## llvm::LoopAccessInfo::blockNeedsPredication

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 460 · prototype

```
bool llvm::LoopAccessInfo::blockNeedsPredication(BasicBlock * BB,Loop * TheLoop,DominatorTree * DT)
```

Комментарий исходника

```
Return true if the block BB needs to be predicated in order for the loop
to be vectorized.
```

<a id="sym-1916372"></a>

## llvm::LoopAccessInfo::isUniform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 464 · prototype

```
bool llvm::LoopAccessInfo::isUniform(Value * V) const
```

Комментарий исходника

```
Returns true if the value V is uniform within the loop.
```

<a id="sym-1916373"></a>

## llvm::LoopAccessInfo::getMaxSafeDepDistBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 466 · function

```
unsigned llvm::LoopAccessInfo::getMaxSafeDepDistBytes() const
```

AST · строки 466–466

```
466 Возвращает MaxSafeDepDistBytes
```

<a id="sym-1916374"></a>

## llvm::LoopAccessInfo::getNumStores

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 467 · function

```
unsigned llvm::LoopAccessInfo::getNumStores() const
```

AST · строки 467–467

```
467 Возвращает NumStores
```

<a id="sym-1916375"></a>

## llvm::LoopAccessInfo::getNumLoads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 468 · function

```
unsigned llvm::LoopAccessInfo::getNumLoads() const
```

AST · строки 468–468

```
468 Возвращает NumLoads
```

<a id="sym-1916376"></a>

## llvm::LoopAccessInfo::addRuntimeCheck

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 480 · prototype

```
std::pair<Instruction *,Instruction * > llvm::LoopAccessInfo::addRuntimeCheck(Instruction * Loc,const SmallVectorImpl<int> * PtrPartition=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916377"></a>

## llvm::LoopAccessInfo::getReport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 485 · function

```
const Optional<LoopAccessReport> & llvm::LoopAccessInfo::getReport() const
```

Границы Ctags · строки 485–485

```
485 Возвращает Report
```

<a id="sym-1916378"></a>

## llvm::LoopAccessInfo::getDepChecker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 489 · function

```
const MemoryDepChecker & llvm::LoopAccessInfo::getDepChecker() const
```

Границы Ctags · строки 489–489

```
489 Возвращает DepChecker
```

<a id="sym-1916379"></a>

## llvm::LoopAccessInfo::getInstructionsForAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 493 · function

```
SmallVector<Instruction *,4> llvm::LoopAccessInfo::getInstructionsForAccess(Value * Ptr,bool isWrite) const
```

Возвращает результат DepChecker.getInstructionsForAccess с аргументами Ptr, isWrite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает DepChecker.getInstructionsForAccess(Ptr, isWrite)
```

<a id="sym-1916380"></a>

## llvm::LoopAccessInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 499 · prototype

```
void llvm::LoopAccessInfo::print(raw_ostream & OS,unsigned Depth=0) const
```

Комментарий исходника

```
\brief Print the information about the memory accesses in the loop.
```

<a id="sym-1916381"></a>

## llvm::LoopAccessInfo::hasStoreToLoopInvariantAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 509 · function

```
bool llvm::LoopAccessInfo::hasStoreToLoopInvariantAddress() const
```

AST · строки 509–511

```
510 Возвращает StoreToLoopInvariantAddress
```

<a id="sym-1916382"></a>

## llvm::LoopAccessInfo::analyzeLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 515 · prototype

```
void llvm::LoopAccessInfo::analyzeLoop(const ValueToValueMap & Strides)
```

Комментарий исходника

```
\brief Analyze the loop.  Substitute symbolic strides using Strides.
```

<a id="sym-1916383"></a>

## llvm::LoopAccessInfo::canAnalyzeLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 519 · prototype

```
bool llvm::LoopAccessInfo::canAnalyzeLoop()
```

Комментарий исходника

```
\brief Check if the structure of the loop allows it to be analyzed by this
pass.
```

<a id="sym-1916384"></a>

## llvm::LoopAccessInfo::emitAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 521 · prototype

```
void llvm::LoopAccessInfo::emitAnalysis(LoopAccessReport & Message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916385"></a>

## llvm::stripIntegerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 556 · prototype

```
Value * llvm::stripIntegerCast(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916386"></a>

## llvm::replaceSymbolicStrideSCEV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 564 · prototype

```
const SCEV * llvm::replaceSymbolicStrideSCEV(ScalarEvolution * SE,const ValueToValueMap & PtrToStride,Value * Ptr,Value * OrigPtr=nullptr)
```

Комментарий исходника

```
\brief Return the SCEV corresponding to a pointer with the symbolic stride
replaced with constant one.

If \p OrigPtr is not null, use it to look up the stride value instead of \p
Ptr.  \p PtrToStride provides the mapping between the pointer value and its
stride as collected by LoopVectorizationLegality::collectStridedAccess.
```

<a id="sym-1916387"></a>

## llvm::isStridedPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 570 · prototype

```
int llvm::isStridedPtr(ScalarEvolution * SE,Value * Ptr,const Loop * Lp,const ValueToValueMap & StridesMap)
```

Комментарий исходника

```
\brief Check the stride of the pointer and ensure that it does not wrap in
the address space.
```

<a id="sym-1916388"></a>

## llvm::LoopAccessAnalysis::LoopAccessAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 584 · function

```
llvm::LoopAccessAnalysis::LoopAccessAnalysis()
```

AST · строки 584–586

```
584 Инициализирует — : FunctionPass(ID)
585 Вызывает initializeLoopAccessAnalysisPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1916389"></a>

## llvm::LoopAccessAnalysis::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 588 · prototype

```
bool llvm::LoopAccessAnalysis::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916390"></a>

## llvm::LoopAccessAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 590 · prototype

```
void llvm::LoopAccessAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916391"></a>

## llvm::LoopAccessAnalysis::getInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 598 · prototype

```
const LoopAccessInfo & llvm::LoopAccessAnalysis::getInfo(Loop * L,const ValueToValueMap & Strides)
```

Комментарий исходника

```
\brief Query the result of the loop access information for the loop \p L.

If the client speculates (and then issues run-time checks) for the values
of symbolic strides, \p Strides provides the mapping (see
replaceSymbolicStrideSCEV).  If there is no cached result available run
the analysis.
```

<a id="sym-1916392"></a>

## llvm::LoopAccessAnalysis::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 600 · function

```
void llvm::LoopAccessAnalysis::releaseMemory()
```

Передаёт управление LoopAccessInfoMap.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 600–603

```
602 Вызывает LoopAccessInfoMap.clear()
```

<a id="sym-1916393"></a>

## llvm::LoopAccessAnalysis::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopAccessAnalysis.h, строка 606 · prototype

```
void llvm::LoopAccessAnalysis::print(raw_ostream & OS,const Module * M=nullptr) const
```

Комментарий исходника

```
\brief Print the result of the analysis when invoked with -analyze.
```

<a id="sym-1916394"></a>

## llvm::LoopBase::LoopBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 75 · prototype

```
llvm::LoopBase::LoopBase(const LoopBase<BlockT,LoopT> &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916395"></a>

## llvm::LoopBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 77 · prototype

```
const LoopBase<BlockT,LoopT> & llvm::LoopBase::operator =(const LoopBase<BlockT,LoopT> &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916396"></a>

## llvm::LoopBase::LoopBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 80 · function

```
llvm::LoopBase::LoopBase()
```

AST · строки 80–80

```
80 Инициализирует — : ParentLoop(nullptr)
80 Пустое тело функции.
```

<a id="sym-1916397"></a>

## llvm::LoopBase::~LoopBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 81 · function

```
llvm::LoopBase::~LoopBase()
```

AST · строки 81–84

```
82 Цикл — for (size_t i = 0, e = SubLoops.size(); i != e; ++i)
83   Операция — delete SubLoops[i]
```

<a id="sym-1916398"></a>

## llvm::LoopBase::getLoopDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 89 · function

```
unsigned llvm::LoopBase::getLoopDepth() const
```

AST · строки 89–95

```
90 Объявляет — unsigned D = 1;
91 Цикл — for (const LoopT *CurLoop = ParentLoop; CurLoop; CurLoop = CurLoop->ParentLoop)
93   Операция — ++D
94 Возвращает D
```

<a id="sym-1916399"></a>

## llvm::LoopBase::getHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 96 · function

```
BlockT * llvm::LoopBase::getHeader() const
```

Возвращает результат Blocks.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает Blocks.front()
```

<a id="sym-1916400"></a>

## llvm::LoopBase::getParentLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 97 · function

```
LoopT * llvm::LoopBase::getParentLoop() const
```

AST · строки 97–97

```
97 Возвращает ParentLoop
```

<a id="sym-1916401"></a>

## llvm::LoopBase::setParentLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 100 · function

```
void llvm::LoopBase::setParentLoop(LoopT * L)
```

Выполняет присваивание ParentLoop из L. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в ParentLoop значение L
```

<a id="sym-1916402"></a>

## llvm::LoopBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 105 · function

```
bool llvm::LoopBase::contains(const LoopT * L) const
```

AST · строки 105–112

```
106 Если (L == this)
106   Возвращает true
107 Если (!L)
107   Возвращает false
108 Операция — #pragma warning(push)
109 Операция — #pragma warning(suppress: 6011) // HLSL Change - suppress incorrect warning about null dereference
110 Возвращает contains(L->getParentLoop())
111 Операция — #pragma warning(pop)
```

<a id="sym-1916403"></a>

## llvm::LoopBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 116 · function

```
bool llvm::LoopBase::contains(const BlockT * BB) const
```

Возвращает результат DenseBlockSet.count с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает DenseBlockSet.count(BB)
```

<a id="sym-1916404"></a>

## llvm::LoopBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 123 · function

```
bool llvm::LoopBase::contains(const InstT * Inst) const
```

AST · строки 123–125

```
124 Возвращает contains(Inst->getParent())
```

<a id="sym-1916405"></a>

## llvm::LoopBase::getSubLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 129 · function

```
const std::vector<LoopT * > & llvm::LoopBase::getSubLoops() const
```

Границы Ctags · строки 129–129

```
129 Возвращает SubLoops
```

<a id="sym-1916406"></a>

## llvm::LoopBase::getSubLoopsVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 130 · function

```
std::vector<LoopT * > & llvm::LoopBase::getSubLoopsVector()
```

Границы Ctags · строки 130–130

```
130 Возвращает SubLoops
```

<a id="sym-1916407"></a>

## llvm::LoopBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 134 · function

```
iterator llvm::LoopBase::begin() const
```

Возвращает результат SubLoops.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает SubLoops.begin()
```

<a id="sym-1916408"></a>

## llvm::LoopBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 135 · function

```
iterator llvm::LoopBase::end() const
```

Возвращает результат SubLoops.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает SubLoops.end()
```

<a id="sym-1916409"></a>

## llvm::LoopBase::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 136 · function

```
reverse_iterator llvm::LoopBase::rbegin() const
```

Возвращает результат SubLoops.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает SubLoops.rbegin()
```

<a id="sym-1916410"></a>

## llvm::LoopBase::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 137 · function

```
reverse_iterator llvm::LoopBase::rend() const
```

Возвращает результат SubLoops.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает SubLoops.rend()
```

<a id="sym-1916411"></a>

## llvm::LoopBase::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 138 · function

```
bool llvm::LoopBase::empty() const
```

Возвращает результат SubLoops.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает SubLoops.empty()
```

<a id="sym-1916412"></a>

## llvm::LoopBase::getBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 142 · function

```
const std::vector<BlockT * > & llvm::LoopBase::getBlocks() const
```

Границы Ctags · строки 142–142

```
142 Возвращает Blocks
```

<a id="sym-1916413"></a>

## llvm::LoopBase::block_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 144 · function

```
block_iterator llvm::LoopBase::block_begin() const
```

Возвращает результат Blocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает Blocks.begin()
```

<a id="sym-1916414"></a>

## llvm::LoopBase::block_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 145 · function

```
block_iterator llvm::LoopBase::block_end() const
```

Возвращает результат Blocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает Blocks.end()
```

<a id="sym-1916415"></a>

## llvm::LoopBase::getNumBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 148 · function

```
unsigned llvm::LoopBase::getNumBlocks() const
```

Возвращает результат Blocks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает Blocks.size()
```

<a id="sym-1916416"></a>

## llvm::LoopBase::isLoopExiting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 155 · function

```
bool llvm::LoopBase::isLoopExiting(const BlockT * BB) const
```

AST · строки 155–164

```
156 Операция — typedef GraphTraits<const BlockT*> BlockTraits;
157 Цикл — for (typename BlockTraits::ChildIteratorType SI = BlockTraits::child_begin(BB), SE = BlockTraits::child_end(BB); SI != SE; ++SI)
160   Если (!contains(*SI))
161     Возвращает true
163 Возвращает false
```

<a id="sym-1916417"></a>

## llvm::LoopBase::getNumBackEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 168 · function

```
unsigned llvm::LoopBase::getNumBackEdges() const
```

AST · строки 168–180

```
169 Объявляет — unsigned NumBackEdges = 0;
170 Объявляет — BlockT *H = getHeader();
172 Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
173 Цикл — for (typename InvBlockTraits::ChildIteratorType I = InvBlockTraits::child_begin(H), E = InvBlockTraits::child_end(H); I != E; ++I)
176   Если (contains(*I))
177     Операция — ++NumBackEdges
179 Возвращает NumBackEdges
```

<a id="sym-1916418"></a>

## llvm::LoopBase::getExitingBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 194 · prototype

```
void llvm::LoopBase::getExitingBlocks(SmallVectorImpl<BlockT * > & ExitingBlocks) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916511)

Комментарий исходника

```
getExitingBlocks - Return all blocks inside the loop that have successors
outside of the loop.  These are the blocks _inside of the current loop_
which branch out.  The returned list is always unique.
```

<a id="sym-1916419"></a>

## llvm::LoopBase::getExitingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 198 · prototype

```
BlockT * llvm::LoopBase::getExitingBlock() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916512)

Комментарий исходника

```
getExitingBlock - If getExitingBlocks would return exactly one block,
return that block. Otherwise return null.
```

<a id="sym-1916420"></a>

## llvm::LoopBase::getExitBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 203 · prototype

```
void llvm::LoopBase::getExitBlocks(SmallVectorImpl<BlockT * > & ExitBlocks) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916513)

Комментарий исходника

```
getExitBlocks - Return all of the successor blocks of this loop.  These
are the blocks _outside of the current loop_ which are branched to.
```

<a id="sym-1916421"></a>

## llvm::LoopBase::getExitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 207 · prototype

```
BlockT * llvm::LoopBase::getExitBlock() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916514)

Комментарий исходника

```
getExitBlock - If getExitBlocks would return exactly one block,
return that block. Otherwise return null.
```

<a id="sym-1916422"></a>

## llvm::LoopBase::getExitEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 213 · prototype

```
void llvm::LoopBase::getExitEdges(SmallVectorImpl<Edge> & ExitEdges) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916515)

Комментарий исходника

```
getExitEdges - Return all pairs of (_inside_block_,_outside_block_).
```

<a id="sym-1916423"></a>

## llvm::LoopBase::getLoopPreheader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 222 · prototype

```
BlockT * llvm::LoopBase::getLoopPreheader() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916516)

Комментарий исходника

```
getLoopPreheader - If there is a preheader for this loop, return it.  A
loop has a preheader if there is only one edge to the header of the loop
from outside of the loop.  If this is the case, the block branching to the
header of the loop is the preheader node.

This method returns null if there is no preheader for the loop.
```

<a id="sym-1916424"></a>

## llvm::LoopBase::getLoopPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 229 · prototype

```
BlockT * llvm::LoopBase::getLoopPredecessor() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916517)

Комментарий исходника

```
getLoopPredecessor - If the given loop's header has exactly one unique
predecessor outside the loop, return it. Otherwise return null.
This is less strict that the loop "preheader" concept, which requires
the predecessor to have exactly one successor.
```

<a id="sym-1916425"></a>

## llvm::LoopBase::getLoopLatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 233 · prototype

```
BlockT * llvm::LoopBase::getLoopLatch() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916518)

Комментарий исходника

```
getLoopLatch - If there is a single latch block for this loop, return it.
A latch block is a block that contains a branch back to the header.
```

<a id="sym-1916426"></a>

## llvm::LoopBase::getLoopLatches

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 237 · function

```
void llvm::LoopBase::getLoopLatches(SmallVectorImpl<BlockT * > & LoopLatches) const
```

AST · строки 237–245

```
238 Объявляет — BlockT *H = getHeader();
239 Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
240 Цикл — for (typename InvBlockTraits::ChildIteratorType I = InvBlockTraits::child_begin(H), E = InvBlockTraits::child_end(H); I != E; ++I)
243   Если (contains(*I))
244     Вызывает LoopLatches.push_back(*I)
```

<a id="sym-1916427"></a>

## llvm::LoopBase::addBasicBlockToLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 257 · prototype

```
void llvm::LoopBase::addBasicBlockToLoop(BlockT * NewBB,LoopInfoBase<BlockT,LoopT> & LI)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916519)

Комментарий исходника

```
addBasicBlockToLoop - This method is used by other analyses to update loop
information.  NewBB is set to be a new member of the current loop.
Because of this, it is added as a member of all parent loops, and is added
to the specified LoopInfo object as being in the current basic block.  It
is not valid to replace the loop header with this method.
```

<a id="sym-1916428"></a>

## llvm::LoopBase::replaceChildLoopWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 263 · prototype

```
void llvm::LoopBase::replaceChildLoopWith(LoopT * OldChild,LoopT * NewChild)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916520)

Комментарий исходника

```
replaceChildLoopWith - This is used when splitting loops up.  It replaces
the OldChild entry in our children list with NewChild, and updates the
parent pointer of OldChild to be null and the NewChild to be this loop.
This updates the loop depth of the new child.
```

<a id="sym-1916429"></a>

## llvm::LoopBase::addChildLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 268 · function

```
void llvm::LoopBase::addChildLoop(LoopT * NewChild)
```

AST · строки 268–272

```
269 Вызывает assert(!NewChild->ParentLoop && "NewChild already has a parent!")
270 Записывает в NewChild->ParentLoop значение static_cast<LoopT *>(this)
271 Вызывает SubLoops.push_back(NewChild)
```

<a id="sym-1916430"></a>

## llvm::LoopBase::removeChildLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 277 · function

```
LoopT * llvm::LoopBase::removeChildLoop(iterator I)
```

AST · строки 277–284

```
278 Вызывает assert(I != SubLoops.end() && "Cannot remove end iterator!")
279 Объявляет — LoopT *Child = *I;
280 Вызывает assert(Child->ParentLoop == this && "Child is not a child of this loop!")
281 Вызывает SubLoops.erase(SubLoops.begin()+(I-begin()))
282 Записывает в Child->ParentLoop значение nullptr
283 Возвращает Child
```

<a id="sym-1916431"></a>

## llvm::LoopBase::addBlockEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 289 · function

```
void llvm::LoopBase::addBlockEntry(BlockT * BB)
```

AST · строки 289–292

```
290 Вызывает Blocks.push_back(BB)
291 Вызывает DenseBlockSet.insert(BB)
```

<a id="sym-1916432"></a>

## llvm::LoopBase::reverseBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 295 · function

```
void llvm::LoopBase::reverseBlock(unsigned from)
```

AST · строки 295–297

```
296 Вызывает std::reverse(Blocks.begin() + from, Blocks.end())
```

<a id="sym-1916433"></a>

## llvm::LoopBase::reserveBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 300 · function

```
void llvm::LoopBase::reserveBlocks(unsigned size)
```

Передаёт управление Blocks.reserve с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 300–302

```
301 Вызывает Blocks.reserve(size)
```

<a id="sym-1916434"></a>

## llvm::LoopBase::moveToHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 307 · function

```
void llvm::LoopBase::moveToHeader(BlockT * BB)
```

AST · строки 307–317

```
308 Если (Blocks[0] == BB)
308   Завершает вызов без значения
309 Цикл — for (unsigned i = 0; ; ++i)
310   Вызывает assert(i != Blocks.size() && "Loop does not contain BB!")
311   Если (Blocks[i] == BB)
312     Записывает в Blocks[i] значение Blocks[0]
313     Записывает в Blocks[0] значение BB
314     Завершает вызов без значения
```

<a id="sym-1916435"></a>

## llvm::LoopBase::removeBlockFromLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 322 · function

```
void llvm::LoopBase::removeBlockFromLoop(BlockT * BB)
```

AST · строки 322–328

```
323 Объявляет — auto I = std::find(Blocks.begin(), Blocks.end(), BB);
324 Вызывает assert(I != Blocks.end() && "N is not in this list!")
325 Вызывает Blocks.erase(I)
327 Вызывает DenseBlockSet.erase(BB)
```

<a id="sym-1916436"></a>

## llvm::LoopBase::verifyLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 331 · prototype

```
void llvm::LoopBase::verifyLoop() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916521)

Комментарий исходника

```
verifyLoop - Verify loop structure
```

<a id="sym-1916437"></a>

## llvm::LoopBase::verifyLoopNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 334 · prototype

```
void llvm::LoopBase::verifyLoopNest(DenseSet<const LoopT * > * Loops) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916522)

Комментарий исходника

```
verifyLoop - Verify loop structure of this loop and all nested loops.
```

<a id="sym-1916438"></a>

## llvm::LoopBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 336 · prototype

```
void llvm::LoopBase::print(raw_ostream & OS,unsigned Depth=0) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916523)

<a id="sym-1916439"></a>

## llvm::LoopBase::LoopBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 340 · function

```
llvm::LoopBase::LoopBase(BlockT * BB)
```

AST · строки 340–343

```
340 Инициализирует — : ParentLoop(nullptr)
341 Вызывает Blocks.push_back(BB)
342 Вызывает DenseBlockSet.insert(BB)
```

<a id="sym-1916440"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 347 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const LoopBase<BlockT,LoopT> & Loop)
```

Границы Ctags · строки 347–350

```
348 Вызывает Loop.print(OS)
349 Возвращает OS
```

<a id="sym-1916441"></a>

## llvm::Loop::Loop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 357 · function

```
llvm::Loop::Loop()
```

AST · строки 357–357

```
357 Пустое тело функции.
```

<a id="sym-1916442"></a>

## llvm::Loop::isLoopInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 361 · prototype

```
bool llvm::Loop::isLoopInvariant(const Value * V) const
```

Комментарий исходника

```
isLoopInvariant - Return true if the specified value is loop invariant
```

<a id="sym-1916443"></a>

## llvm::Loop::hasLoopInvariantOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 365 · prototype

```
bool llvm::Loop::hasLoopInvariantOperands(const Instruction * I) const
```

Комментарий исходника

```
hasLoopInvariantOperands - Return true if all the operands of the
specified instruction are loop invariant.
```

<a id="sym-1916444"></a>

## llvm::Loop::makeLoopInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 376 · prototype

```
bool llvm::Loop::makeLoopInvariant(Value * V,bool & Changed,Instruction * InsertPt=nullptr) const
```

Комментарий исходника

```
makeLoopInvariant - If the given value is an instruction inside of the
loop and it can be hoisted, do so to make it trivially loop-invariant.
Return true if the value after any hoisting is loop invariant. This
function can be used as a slightly more aggressive replacement for
isLoopInvariant.

If InsertPt is specified, it is the point to hoist instructions to.
If null, the terminator of the loop preheader is used.
```

<a id="sym-1916445"></a>

## llvm::Loop::makeLoopInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 388 · prototype

```
bool llvm::Loop::makeLoopInvariant(Instruction * I,bool & Changed,Instruction * InsertPt=nullptr) const
```

Комментарий исходника

```
makeLoopInvariant - If the given instruction is inside of the
loop and it can be hoisted, do so to make it trivially loop-invariant.
Return true if the instruction after any hoisting is loop invariant. This
function can be used as a slightly more aggressive replacement for
isLoopInvariant.

If InsertPt is specified, it is the point to hoist instructions to.
If null, the terminator of the loop preheader is used.
```

<a id="sym-1916446"></a>

## llvm::Loop::getCanonicalInductionVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 399 · prototype

```
PHINode * llvm::Loop::getCanonicalInductionVariable() const
```

Комментарий исходника

```
getCanonicalInductionVariable - Check to see if the loop has a canonical
induction variable: an integer recurrence that starts at 0 and increments
by one each time through the loop.  If so, return the phi node that
corresponds to it.

The IndVarSimplify pass transforms loops to have a canonical induction
variable.
```

<a id="sym-1916447"></a>

## llvm::Loop::isLCSSAForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 402 · prototype

```
bool llvm::Loop::isLCSSAForm(DominatorTree & DT) const
```

Комментарий исходника

```
isLCSSAForm - Return true if the Loop is in LCSSA form
```

<a id="sym-1916448"></a>

## llvm::Loop::isLoopSimplifyForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 407 · prototype

```
bool llvm::Loop::isLoopSimplifyForm() const
```

Комментарий исходника

```
isLoopSimplifyForm - Return true if the Loop is in the form that
the LoopSimplify form transforms loops to, which is sometimes called
normal form.
```

<a id="sym-1916449"></a>

## llvm::Loop::isSafeToClone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 410 · prototype

```
bool llvm::Loop::isSafeToClone() const
```

Комментарий исходника

```
isSafeToClone - Return true if the loop body is safe to clone in practice.
```

<a id="sym-1916450"></a>

## llvm::Loop::isAnnotatedParallel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 424 · prototype

```
bool llvm::Loop::isAnnotatedParallel() const
```

Комментарий исходника

```
Returns true if the loop is annotated parallel.

A parallel loop can be assumed to not contain any dependencies between
iterations by the compiler. That is, any loop-carried dependency checking
can be skipped completely when parallelizing the loop on the target
machine. Thus, if the parallel loop information originates from the
programmer, e.g. via the OpenMP parallel for pragma, it is the
programmer's responsibility to ensure there are no loop-carried
dependencies. The final execution order of the instructions across
iterations is not guaranteed, thus, the end result might or might not
implement actual concurrent execution of instructions across multiple
iterations.
```

<a id="sym-1916451"></a>

## llvm::Loop::getLoopID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 432 · prototype

```
MDNode * llvm::Loop::getLoopID() const
```

Комментарий исходника

```
Return the llvm.loop loop id metadata node for this loop if it is present.

If this loop contains the same llvm.loop metadata on each branch to the
header then the node is returned. If any latch instruction does not
contain llvm.loop or or if multiple latches contain different nodes then
0 is returned.
```

<a id="sym-1916452"></a>

## llvm::Loop::setLoopID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 440 · prototype

```
void llvm::Loop::setLoopID(MDNode * LoopID) const
```

Комментарий исходника

```
Set the llvm.loop loop id metadata for this loop.

The LoopID metadata node will be added to each terminator instruction in
the loop that branches to the loop header.

The LoopID metadata node should have one or more operands and the first
operand should should be the node itself.
```

<a id="sym-1916453"></a>

## llvm::Loop::hasDedicatedExits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 444 · prototype

```
bool llvm::Loop::hasDedicatedExits() const
```

Комментарий исходника

```
hasDedicatedExits - Return true if no exit block for the loop
has a predecessor that is outside the loop.
```

<a id="sym-1916454"></a>

## llvm::Loop::getUniqueExitBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 450 · prototype

```
void llvm::Loop::getUniqueExitBlocks(SmallVectorImpl<BasicBlock * > & ExitBlocks) const
```

Комментарий исходника

```
getUniqueExitBlocks - Return all unique successor blocks of this loop.
These are the blocks _outside of the current loop_ which are branched to.
This assumes that loop exits are in canonical form.
```

<a id="sym-1916455"></a>

## llvm::Loop::getUniqueExitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 454 · prototype

```
BasicBlock * llvm::Loop::getUniqueExitBlock() const
```

Комментарий исходника

```
getUniqueExitBlock - If getUniqueExitBlocks would return exactly one
block, return that block. Otherwise return null.
```

<a id="sym-1916456"></a>

## llvm::Loop::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 456 · prototype

```
void llvm::Loop::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916457"></a>

## llvm::Loop::getStartLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 463 · function

```
DebugLoc llvm::Loop::getStartLoc() const
```

AST · строки 463–478

```
464 Объявляет — BasicBlock *HeadBB;
467 Если ((HeadBB = getLoopPreheader()) != nullptr)
468   Если (DebugLoc DL = HeadBB->getTerminator()->getDebugLoc())
469     Возвращает DL
473 Записывает в HeadBB значение getHeader()
474 Если (HeadBB)
475   Возвращает HeadBB->getTerminator()->getDebugLoc()
477 Возвращает DebugLoc()
```

<a id="sym-1916458"></a>

## llvm::Loop::Loop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 482 · function

```
llvm::Loop::Loop(BasicBlock * BB)
```

AST · строки 482–482

```
482 Инициализирует — : LoopBase<BasicBlock, Loop>(BB)
482 Пустое тело функции.
```

<a id="sym-1916459"></a>

## llvm::LoopInfoBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 498 · prototype

```
void llvm::LoopInfoBase::operator =(const LoopInfoBase &)
```

Явное объявление · строки 498–498

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916460"></a>

## llvm::LoopInfoBase::LoopInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 499 · prototype

```
llvm::LoopInfoBase::LoopInfoBase(const LoopInfoBase &)
```

Явное объявление · строки 499–499

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916461"></a>

## llvm::LoopInfoBase::LoopInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 501 · function

```
llvm::LoopInfoBase::LoopInfoBase()
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1916462"></a>

## llvm::LoopInfoBase::~LoopInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 502 · function

```
llvm::LoopInfoBase::~LoopInfoBase()
```

Передаёт управление releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–502

```
502 Вызывает releaseMemory()
```

<a id="sym-1916463"></a>

## llvm::LoopInfoBase::LoopInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 504 · function

```
llvm::LoopInfoBase::LoopInfoBase(LoopInfoBase && Arg)
```

AST · строки 504–509

```
505 Инициализирует — : BBMap(std::move(Arg.BBMap)), TopLevelLoops(std::move(Arg.TopLevelLoops))
508 Вызывает Arg.TopLevelLoops.clear()
```

<a id="sym-1916464"></a>

## llvm::LoopInfoBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 510 · function

```
LoopInfoBase & llvm::LoopInfoBase::operator =(LoopInfoBase && RHS)
```

Границы Ctags · строки 510–518

```
511 Записывает в BBMap значение std::move(RHS.BBMap)
513 Перебор — for (auto *L : TopLevelLoops)
514   Операция — delete L
515 Записывает в TopLevelLoops значение std::move(RHS.TopLevelLoops)
516 Вызывает RHS.TopLevelLoops.clear()
517 Возвращает *this
```

<a id="sym-1916465"></a>

## llvm::LoopInfoBase::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 520 · function

```
void llvm::LoopInfoBase::releaseMemory()
```

AST · строки 520–526

```
521 Вызывает BBMap.clear()
523 Перебор — for (auto *L : TopLevelLoops)
524   Операция — delete L
525 Вызывает TopLevelLoops.clear()
```

<a id="sym-1916466"></a>

## llvm::LoopInfoBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 534 · function

```
iterator llvm::LoopInfoBase::begin() const
```

Возвращает результат TopLevelLoops.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает TopLevelLoops.begin()
```

<a id="sym-1916467"></a>

## llvm::LoopInfoBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 535 · function

```
iterator llvm::LoopInfoBase::end() const
```

Возвращает результат TopLevelLoops.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–535

```
535 Возвращает TopLevelLoops.end()
```

<a id="sym-1916468"></a>

## llvm::LoopInfoBase::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 536 · function

```
reverse_iterator llvm::LoopInfoBase::rbegin() const
```

Возвращает результат TopLevelLoops.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает TopLevelLoops.rbegin()
```

<a id="sym-1916469"></a>

## llvm::LoopInfoBase::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 537 · function

```
reverse_iterator llvm::LoopInfoBase::rend() const
```

Возвращает результат TopLevelLoops.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает TopLevelLoops.rend()
```

<a id="sym-1916470"></a>

## llvm::LoopInfoBase::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 538 · function

```
bool llvm::LoopInfoBase::empty() const
```

Возвращает результат TopLevelLoops.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–538

```
538 Возвращает TopLevelLoops.empty()
```

<a id="sym-1916471"></a>

## llvm::LoopInfoBase::getLoopFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 543 · function

```
LoopT * llvm::LoopInfoBase::getLoopFor(const BlockT * BB) const
```

Возвращает результат BBMap.lookup с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–543

```
543 Возвращает BBMap.lookup(BB)
```

<a id="sym-1916472"></a>

## llvm::LoopInfoBase::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 547 · function

```
const LoopT * llvm::LoopInfoBase::operator [](const BlockT * BB) const
```

Возвращает результат getLoopFor с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–549

```
548 Возвращает getLoopFor(BB)
```

<a id="sym-1916473"></a>

## llvm::LoopInfoBase::getLoopDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 554 · function

```
unsigned llvm::LoopInfoBase::getLoopDepth(const BlockT * BB) const
```

AST · строки 554–557

```
555 Объявляет — const LoopT *L = getLoopFor(BB);
556 Возвращает L ? L->getLoopDepth() : 0
```

<a id="sym-1916474"></a>

## llvm::LoopInfoBase::isLoopHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 560 · function

```
bool llvm::LoopInfoBase::isLoopHeader(const BlockT * BB) const
```

AST · строки 560–563

```
561 Объявляет — const LoopT *L = getLoopFor(BB);
562 Возвращает L && L->getHeader() == BB
```

<a id="sym-1916475"></a>

## llvm::LoopInfoBase::removeLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 568 · function

```
LoopT * llvm::LoopInfoBase::removeLoop(iterator I)
```

AST · строки 568–574

```
569 Вызывает assert(I != end() && "Cannot remove end iterator!")
570 Объявляет — LoopT *L = *I;
571 Вызывает assert(!L->getParentLoop() && "Not a top-level loop!")
572 Вызывает TopLevelLoops.erase(TopLevelLoops.begin() + (I-begin()))
573 Возвращает L
```

<a id="sym-1916476"></a>

## llvm::LoopInfoBase::changeLoopFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 579 · function

```
void llvm::LoopInfoBase::changeLoopFor(BlockT * BB,LoopT * L)
```

AST · строки 579–585

```
580 Если (!L)
581   Вызывает BBMap.erase(BB)
582   Завершает вызов без значения
584 Записывает в BBMap[BB] значение L
```

<a id="sym-1916477"></a>

## llvm::LoopInfoBase::changeTopLevelLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 589 · function

```
void llvm::LoopInfoBase::changeTopLevelLoop(LoopT * OldLoop,LoopT * NewLoop)
```

AST · строки 589–596

```
591 Объявляет — auto I = std::find(TopLevelLoops.begin(), TopLevelLoops.end(), OldLoop);
592 Вызывает assert(I != TopLevelLoops.end() && "Old loop not at top level!")
593 Записывает в *I значение NewLoop
594 Вызывает assert(!NewLoop->ParentLoop && !OldLoop->ParentLoop && "Loops already embedded into a subloop!")
```

<a id="sym-1916478"></a>

## llvm::LoopInfoBase::addTopLevelLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 600 · function

```
void llvm::LoopInfoBase::addTopLevelLoop(LoopT * New)
```

AST · строки 600–603

```
601 Вызывает assert(!New->getParentLoop() && "Loop already in subloop!")
602 Вызывает TopLevelLoops.push_back(New)
```

<a id="sym-1916479"></a>

## llvm::LoopInfoBase::removeBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 608 · function

```
void llvm::LoopInfoBase::removeBlock(BlockT * BB)
```

AST · строки 608–616

```
609 Объявляет — auto I = BBMap.find(BB);
610 Если (I != BBMap.end())
611   Цикл — for (LoopT *L = I->second; L; L = L->getParentLoop())
612     Вызывает L->removeBlockFromLoop(BB)
614   Вызывает BBMap.erase(I)
```

<a id="sym-1916480"></a>

## llvm::LoopInfoBase::isNotAlreadyContainedIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 620 · function

```
bool llvm::LoopInfoBase::isNotAlreadyContainedIn(const LoopT * SubLoop,const LoopT * ParentLoop)
```

AST · строки 620–625

```
622 Если (!SubLoop)
622   Возвращает true
623 Если (SubLoop == ParentLoop)
623   Возвращает false
624 Возвращает isNotAlreadyContainedIn(SubLoop->getParentLoop(), ParentLoop)
```

<a id="sym-1916481"></a>

## llvm::LoopInfoBase::Analyze

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 628 · prototype

```
void llvm::LoopInfoBase::Analyze(DominatorTreeBase<BlockT> & DomTree)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916530)

Комментарий исходника

```
Create the loop forest using a stable algorithm.
```

<a id="sym-1916482"></a>

## llvm::LoopInfoBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 631 · prototype

```
void llvm::LoopInfoBase::print(raw_ostream & OS) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916531)

Комментарий исходника

```
Debugging
```

<a id="sym-1916483"></a>

## llvm::LoopInfoBase::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 633 · prototype

```
void llvm::LoopInfoBase::verify() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916532)

<a id="sym-1916484"></a>

## llvm::LoopInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 644 · prototype

```
void llvm::LoopInfo::operator =(const LoopInfo &)
```

Явное объявление · строки 644–644

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916485"></a>

## llvm::LoopInfo::LoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 645 · prototype

```
llvm::LoopInfo::LoopInfo(const LoopInfo &)
```

Явное объявление · строки 645–645

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916486"></a>

## llvm::LoopInfo::LoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 647 · function

```
llvm::LoopInfo::LoopInfo()
```

AST · строки 647–647

```
647 Пустое тело функции.
```

<a id="sym-1916487"></a>

## llvm::LoopInfo::LoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 649 · function

```
llvm::LoopInfo::LoopInfo(LoopInfo && Arg)
```

AST · строки 649–649

```
649 Инициализирует — : BaseT(std::move(static_cast<BaseT &>(Arg)))
649 Пустое тело функции.
```

<a id="sym-1916488"></a>

## llvm::LoopInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 650 · function

```
LoopInfo & llvm::LoopInfo::operator =(LoopInfo && RHS)
```

Границы Ctags · строки 650–653

```
651 Вызывает BaseT::operator=(std::move(static_cast<BaseT &>(RHS)))
652 Возвращает *this
```

<a id="sym-1916489"></a>

## llvm::LoopInfo::updateUnloop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 661 · prototype

```
void llvm::LoopInfo::updateUnloop(Loop * Unloop)
```

Комментарий исходника

```
updateUnloop - Update LoopInfo after removing the last backedge from a
loop--now the "unloop". This updates the loop forest and parent loops for
each block so that Unloop is no longer referenced, but the caller must
actually delete the Unloop object.
```

<a id="sym-1916490"></a>

## llvm::LoopInfo::replacementPreservesLCSSAForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 665 · function

```
bool llvm::LoopInfo::replacementPreservesLCSSAForm(Instruction * From,Value * To)
```

AST · строки 665–682

```
668 Объявляет — Instruction *I = dyn_cast<Instruction>(To);
669 Если (!I)
669   Возвращает true
672 Если (I->getParent() == From->getParent())
673   Возвращает true
676 Объявляет — Loop *ToLoop = getLoopFor(I->getParent());
677 Если (!ToLoop)
677   Возвращает true
681 Возвращает ToLoop->contains(getLoopFor(From->getParent()))
```

<a id="sym-1916491"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 690 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const Loop * L)
```

AST · строки 690–690

```
690 Возвращает L
```

<a id="sym-1916492"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 691 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–693

```
692 Возвращает N->begin()
```

<a id="sym-1916493"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 694 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–696

```
695 Возвращает N->end()
```

<a id="sym-1916494"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 703 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Loop * L)
```

AST · строки 703–703

```
703 Возвращает L
```

<a id="sym-1916495"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 704 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–706

```
705 Возвращает N->begin()
```

<a id="sym-1916496"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 707 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–709

```
708 Возвращает N->end()
```

<a id="sym-1916497"></a>

## llvm::LoopAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 720 · function

```
void * llvm::LoopAnalysis::ID()
```

AST · строки 720–720

```
720 Возвращает (void *)&PassID
```

<a id="sym-1916498"></a>

## llvm::LoopAnalysis::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 723 · function

```
StringRef llvm::LoopAnalysis::name()
```

AST · строки 723–723

```
723 Возвращает "LoopAnalysis"
```

<a id="sym-1916499"></a>

## llvm::LoopAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 725 · prototype

```
LoopInfo llvm::LoopAnalysis::run(Function & F,AnalysisManager<Function> * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916500"></a>

## llvm::LoopPrinterPass::LoopPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 733 · function

```
llvm::LoopPrinterPass::LoopPrinterPass(raw_ostream & OS)
```

AST · строки 733–733

```
733 Инициализирует — : OS(OS)
733 Пустое тело функции.
```

<a id="sym-1916501"></a>

## llvm::LoopPrinterPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 734 · prototype

```
PreservedAnalyses llvm::LoopPrinterPass::run(Function & F,AnalysisManager<Function> * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916502"></a>

## llvm::LoopPrinterPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 736 · function

```
StringRef llvm::LoopPrinterPass::name()
```

AST · строки 736–736

```
736 Возвращает "LoopPrinterPass"
```

<a id="sym-1916503"></a>

## llvm::LoopInfoWrapperPass::LoopInfoWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 746 · function

```
llvm::LoopInfoWrapperPass::LoopInfoWrapperPass()
```

AST · строки 746–748

```
746 Инициализирует — : FunctionPass(ID)
747 Вызывает initializeLoopInfoWrapperPassPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1916504"></a>

## llvm::LoopInfoWrapperPass::getLoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 750 · function

```
LoopInfo & llvm::LoopInfoWrapperPass::getLoopInfo()
```

Границы Ctags · строки 750–750

```
750 Возвращает LI
```

<a id="sym-1916505"></a>

## llvm::LoopInfoWrapperPass::getLoopInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 751 · function

```
const LoopInfo & llvm::LoopInfoWrapperPass::getLoopInfo() const
```

Границы Ctags · строки 751–751

```
751 Возвращает LI
```

<a id="sym-1916506"></a>

## llvm::LoopInfoWrapperPass::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 754 · prototype

```
bool llvm::LoopInfoWrapperPass::runOnFunction(Function & F)
```

Комментарий исходника

```
\brief Calculate the natural loop information for a given function.
```

<a id="sym-1916507"></a>

## llvm::LoopInfoWrapperPass::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 756 · prototype

```
void llvm::LoopInfoWrapperPass::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916508"></a>

## llvm::LoopInfoWrapperPass::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 758 · function

```
void llvm::LoopInfoWrapperPass::releaseMemory()
```

Передаёт управление LI.releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 758–758

```
758 Вызывает LI.releaseMemory()
```

<a id="sym-1916509"></a>

## llvm::LoopInfoWrapperPass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 760 · prototype

```
void llvm::LoopInfoWrapperPass::print(raw_ostream & O,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916510"></a>

## llvm::LoopInfoWrapperPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfo.h, строка 762 · prototype

```
void llvm::LoopInfoWrapperPass::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916511"></a>

## llvm::LoopBase::getExitingBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 35 · function

```
void llvm::LoopBase::getExitingBlocks(SmallVectorImpl<BlockT * > & ExitingBlocks) const
```

AST · строки 35–46

```
36 Операция — typedef GraphTraits<BlockT*> BlockTraits;
37 Цикл — for (block_iterator BI = block_begin(), BE = block_end(); BI != BE; ++BI)
38   Цикл — for (typename BlockTraits::ChildIteratorType I = BlockTraits::child_begin(*BI), E = BlockTraits::child_end(*BI); I != E; ++I)
41     Если (!contains(*I))
43       Вызывает ExitingBlocks.push_back(*BI)
44       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1916512"></a>

## llvm::LoopBase::getExitingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 51 · function

```
BlockT * llvm::LoopBase::getExitingBlock() const
```

AST · строки 51–57

```
52 Объявляет — SmallVector<BlockT*, 8> ExitingBlocks;
53 Вызывает getExitingBlocks(ExitingBlocks)
54 Если (ExitingBlocks.size() == 1)
55   Возвращает ExitingBlocks[0]
56 Возвращает nullptr
```

<a id="sym-1916513"></a>

## llvm::LoopBase::getExitBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 64 · function

```
void llvm::LoopBase::getExitBlocks(SmallVectorImpl<BlockT * > & ExitBlocks) const
```

AST · строки 64–73

```
65 Операция — typedef GraphTraits<BlockT*> BlockTraits;
66 Цикл — for (block_iterator BI = block_begin(), BE = block_end(); BI != BE; ++BI)
67   Цикл — for (typename BlockTraits::ChildIteratorType I = BlockTraits::child_begin(*BI), E = BlockTraits::child_end(*BI); I != E; ++I)
70     Если (!contains(*I))
72       Вызывает ExitBlocks.push_back(*I)
```

<a id="sym-1916514"></a>

## llvm::LoopBase::getExitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 78 · function

```
BlockT * llvm::LoopBase::getExitBlock() const
```

AST · строки 78–84

```
79 Объявляет — SmallVector<BlockT*, 8> ExitBlocks;
80 Вызывает getExitBlocks(ExitBlocks)
81 Если (ExitBlocks.size() == 1)
82   Возвращает ExitBlocks[0]
83 Возвращает nullptr
```

<a id="sym-1916515"></a>

## llvm::LoopBase::getExitEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 89 · function

```
void llvm::LoopBase::getExitEdges(SmallVectorImpl<Edge> & ExitEdges) const
```

AST · строки 89–98

```
90 Операция — typedef GraphTraits<BlockT*> BlockTraits;
91 Цикл — for (block_iterator BI = block_begin(), BE = block_end(); BI != BE; ++BI)
92   Цикл — for (typename BlockTraits::ChildIteratorType I = BlockTraits::child_begin(*BI), E = BlockTraits::child_end(*BI); I != E; ++I)
95     Если (!contains(*I))
97       Вызывает ExitEdges.push_back(Edge(*BI, *I))
```

<a id="sym-1916516"></a>

## llvm::LoopBase::getLoopPreheader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 108 · function

```
BlockT * llvm::LoopBase::getLoopPreheader() const
```

AST · строки 108–122

```
110 Объявляет — BlockT *Out = getLoopPredecessor();
111 Если (!Out)
111   Возвращает nullptr
114 Операция — typedef GraphTraits<BlockT*> BlockTraits;
115 Объявляет — typename BlockTraits::ChildIteratorType SI = BlockTraits::child_begin(Out);
116 Операция — ++SI
117 Если (SI != BlockTraits::child_end(Out))
118   Возвращает nullptr
121 Возвращает Out
```

<a id="sym-1916517"></a>

## llvm::LoopBase::getLoopPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 130 · function

```
BlockT * llvm::LoopBase::getLoopPredecessor() const
```

AST · строки 130–151

```
132 Объявляет — BlockT *Out = nullptr;
135 Объявляет — BlockT *Header = getHeader();
136 Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
137 Цикл — for (typename InvBlockTraits::ChildIteratorType PI = InvBlockTraits::child_begin(Header), PE = InvBlockTraits::child_end(Header); PI != PE; ++PI)
140   Объявляет — typename InvBlockTraits::NodeType *N = *PI;
141   Если (!contains(N))
142     Если (Out && Out != N)
143       Возвращает nullptr
144     Записывает в Out значение N
149 Вызывает assert(Out && "Header of loop has no predecessors from outside loop?")
150 Возвращает Out
```

<a id="sym-1916518"></a>

## llvm::LoopBase::getLoopLatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 156 · function

```
BlockT * llvm::LoopBase::getLoopLatch() const
```

AST · строки 156–173

```
157 Объявляет — BlockT *Header = getHeader();
158 Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
159 Объявляет — typename InvBlockTraits::ChildIteratorType PI = InvBlockTraits::child_begin(Header);
161 Объявляет — typename InvBlockTraits::ChildIteratorType PE = InvBlockTraits::child_end(Header);
163 Объявляет — BlockT *Latch = nullptr;
164 Цикл — for (; PI != PE; ++PI)
165   Объявляет — typename InvBlockTraits::NodeType *N = *PI;
166   Если (contains(N))
167     Если (Latch)
167       Возвращает nullptr
168     Записывает в Latch значение N
172 Возвращает Latch
```

<a id="sym-1916519"></a>

## llvm::LoopBase::addBasicBlockToLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 187 · function

```
void llvm::LoopBase::addBasicBlockToLoop(BlockT * NewBB,LoopInfoBase<BlockT,LoopT> & LIB)
```

AST · строки 187–203

```
188 Вызывает assert((Blocks.empty() || LIB[getHeader()] == this) && "Incorrect LI specified for this loop!")
190 Вызывает assert(NewBB && "Cannot add a null basic block to the loop!")
191 Вызывает assert(!LIB[NewBB] && "BasicBlock already in the loop!")
193 Объявляет — LoopT *L = static_cast<LoopT *>(this);
196 Записывает в LIB.BBMap[NewBB] значение L
199 Цикл с условием — while (L)
200   Вызывает L->addBlockEntry(NewBB)
201   Записывает в L значение L->getParentLoop()
```

<a id="sym-1916520"></a>

## llvm::LoopBase::replaceChildLoopWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 211 · function

```
void llvm::LoopBase::replaceChildLoopWith(LoopT * OldChild,LoopT * NewChild)
```

AST · строки 211–220

```
212 Вызывает assert(OldChild->ParentLoop == this && "This loop is already broken!")
213 Вызывает assert(!NewChild->ParentLoop && "NewChild already has a parent!")
214 Объявляет — typename std::vector<LoopT *>::iterator I = std::find(SubLoops.begin(), SubLoops.end(), OldChild);
216 Вызывает assert(I != SubLoops.end() && "OldChild not in loop!")
217 Записывает в *I значение NewChild
218 Записывает в OldChild->ParentLoop значение nullptr
219 Записывает в NewChild->ParentLoop значение static_cast<LoopT *>(this)
```

<a id="sym-1916521"></a>

## llvm::LoopBase::verifyLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 224 · function

```
void llvm::LoopBase::verifyLoop() const
```

AST · строки 224–304

```
225 Ветка препроцессора — #ifndef NDEBUG
226   Вызывает assert(!Blocks.empty() && "Loop header is missing")
229   Объявляет — SmallVector<BlockT*, 8> ExitBBs;
230   Вызывает getExitBlocks(ExitBBs)
231   Объявляет — llvm::SmallPtrSet<BlockT*, 8> VisitSet;
232   Вызывает VisitSet.insert(ExitBBs.begin(), ExitBBs.end())
233   Объявляет — df_ext_iterator<BlockT*, llvm::SmallPtrSet<BlockT*, 8> > BI = df_ext_begin(getHeader(), VisitSet), BE = df_ext_end(getHeader(), VisitSet);
238   Объявляет — unsigned NumVisited = 0;
241   Цикл — for ( ; BI != BE; ++BI)
242     Объявляет — BlockT *BB = *BI;
243     Объявляет — bool HasInsideLoopSuccs = false;
244     Объявляет — bool HasInsideLoopPreds = false;
245     Объявляет — SmallVector<BlockT *, 2> OutsideLoopPreds;
247     Операция — typedef GraphTraits<BlockT*> BlockTraits;
248     Цикл — for (typename BlockTraits::ChildIteratorType SI = BlockTraits::child_begin(BB), SE = BlockTraits::child_end(BB); SI != SE; ++SI)
251       Если (contains(*SI))
252         Записывает в HasInsideLoopSuccs значение true
253         Выходит из ближайшего цикла или switch — break;
255     Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
256     Цикл — for (typename InvBlockTraits::ChildIteratorType PI = InvBlockTraits::child_begin(BB), PE = InvBlockTraits::child_end(BB); PI != PE; ++PI)
259       Объявляет — BlockT *N = *PI;
260       Если (contains(N))
261         Записывает в HasInsideLoopPreds значение true
262       Иначе
263         Вызывает OutsideLoopPreds.push_back(N)
266     Если (BB == getHeader())
267       Вызывает assert(!OutsideLoopPreds.empty() && "Loop is unreachable!")
268     Иначе
268       Если (!OutsideLoopPreds.empty())
272         Объявляет — BlockT *EntryBB = BB->getParent()->begin();
273         Перебор — for (BlockT *CB : depth_first(EntryBB))
274           Цикл — for (unsigned i = 0, e = OutsideLoopPreds.size(); i != e; ++i)
275             Вызывает assert(CB != OutsideLoopPreds[i] && "Loop has multiple entry points!")
278     Вызывает assert(HasInsideLoopPreds && "Loop block has no in-loop predecessors!")
279     Вызывает assert(HasInsideLoopSuccs && "Loop block has no in-loop successors!")
280     Вызывает assert(BB != getHeader()->getParent()->begin() && "Loop contains function entry block!")
283     Операция — NumVisited++
286   Вызывает assert(NumVisited == getNumBlocks() && "Unreachable block in loop")
289   Цикл — for (iterator I = begin(), E = end(); I != E; ++I) // Each block in each subloop should be contained within this loop.
291     Цикл — for (block_iterator BI = (*I)->block_begin(), BE = (*I)->block_end(); BI != BE; ++BI)
293       Вызывает assert(contains(*BI) && "Loop does not contain all the blocks of a subloop!")
298   Если (ParentLoop)
299     Вызывает assert(std::find(ParentLoop->begin(), ParentLoop->end(), this) != ParentLoop->end() && "Loop is not a subloop of its parent!")
```

<a id="sym-1916522"></a>

## llvm::LoopBase::verifyLoopNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 308 · function

```
void llvm::LoopBase::verifyLoopNest(DenseSet<const LoopT * > * Loops) const
```

AST · строки 308–316

```
310 Вызывает Loops->insert(static_cast<const LoopT *>(this))
312 Вызывает verifyLoop()
314 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
315   Вызывает (*I)->verifyLoopNest(Loops)
```

<a id="sym-1916523"></a>

## llvm::LoopBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 319 · function

```
void llvm::LoopBase::print(raw_ostream & OS,unsigned Depth) const
```

AST · строки 319–335

```
320 Операция — OS.indent(Depth*2) << "Loop at depth " << getLoopDepth() << " containing: "
323 Цикл — for (unsigned i = 0; i < getBlocks().size(); ++i)
324   Если (i)
324     Операция — OS << ","
325   Объявляет — BlockT *BB = getBlocks()[i];
326   Вызывает BB->printAsOperand(OS, false)
327   Если (BB == getHeader())
327     Операция — OS << "<header>"
328   Если (BB == getLoopLatch())
328     Операция — OS << "<latch>"
329   Если (isLoopExiting(BB))
329     Операция — OS << "<exiting>"
331 Операция — OS << "\n"
333 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
334   Вызывает (*I)->print(OS, Depth+2)
```

<a id="sym-1916524"></a>

## llvm::discoverAndMapSubloop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 346 · function

```
void llvm::discoverAndMapSubloop(LoopT * L,ArrayRef<BlockT * > Backedges,LoopInfoBase<BlockT,LoopT> * LI,DominatorTreeBase<BlockT> & DomTree)
```

AST · строки 346–403

```
349 Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
351 Объявляет — unsigned NumBlocks = 0;
352 Объявляет — unsigned NumSubloops = 0;
355 Объявляет — std::vector<BlockT *> ReverseCFGWorklist(Backedges.begin(), Backedges.end());
356 Цикл с условием — while (!ReverseCFGWorklist.empty())
357   Объявляет — BlockT *PredBB = ReverseCFGWorklist.back();
358   Вызывает ReverseCFGWorklist.pop_back()
360   Объявляет — LoopT *Subloop = LI->getLoopFor(PredBB);
361   Если (!Subloop)
362     Если (!DomTree.isReachableFromEntry(PredBB))
363       Переходит к следующей итерации — continue;
366     Вызывает LI->changeLoopFor(PredBB, L)
367     Операция — ++NumBlocks
368     Если (PredBB == L->getHeader())
369       Переходит к следующей итерации — continue;
371     Вызывает ReverseCFGWorklist.insert(ReverseCFGWorklist.end(), InvBlockTraits::child_begin(PredBB), InvBlockTraits::child_end(PredBB))
375   Иначе
377     Цикл с условием — while (LoopT *Parent = Subloop->getParentLoop())
378       Записывает в Subloop значение Parent
381     Если (Subloop == L)
382       Переходит к следующей итерации — continue;
385     Вызывает Subloop->setParentLoop(L)
386     Операция — ++NumSubloops
387     Обновляет NumBlocks операцией += с Subloop->getBlocks().capacity()
388     Записывает в PredBB значение Subloop->getHeader()
393     Цикл — for (typename InvBlockTraits::ChildIteratorType PI = InvBlockTraits::child_begin(PredBB), PE = InvBlockTraits::child_end(PredBB); PI != PE; ++PI)
396       Если (LI->getLoopFor(*PI) != Subloop)
397         Вызывает ReverseCFGWorklist.push_back(*PI)
401 Вызывает L->getSubLoopsVector().reserve(NumSubloops)
402 Вызывает L->reserveBlocks(NumBlocks)
```

<a id="sym-1916525"></a>

## llvm::PopulateLoopsDFS::PopulateLoopsDFS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 413 · function

```
llvm::PopulateLoopsDFS::PopulateLoopsDFS(LoopInfoBase<BlockT,LoopT> * li)
```

AST · строки 413–414

```
413 Инициализирует — : LI(li)
414 Пустое тело функции.
```

<a id="sym-1916526"></a>

## llvm::PopulateLoopsDFS::traverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 416 · prototype

```
void llvm::PopulateLoopsDFS::traverse(BlockT * EntryBlock)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916528)

<a id="sym-1916527"></a>

## llvm::PopulateLoopsDFS::insertIntoLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 419 · prototype

```
void llvm::PopulateLoopsDFS::insertIntoLoop(BlockT * Block)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916529)

<a id="sym-1916528"></a>

## llvm::PopulateLoopsDFS::traverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 424 · function

```
void llvm::PopulateLoopsDFS::traverse(BlockT * EntryBlock)
```

AST · строки 424–427

```
425 Перебор — for (BlockT *BB : post_order(EntryBlock))
426   Вызывает insertIntoLoop(BB)
```

<a id="sym-1916529"></a>

## llvm::PopulateLoopsDFS::insertIntoLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 433 · function

```
void llvm::PopulateLoopsDFS::insertIntoLoop(BlockT * Block)
```

AST · строки 433–453

```
434 Объявляет — LoopT *Subloop = LI->getLoopFor(Block);
435 Если (Subloop && Block == Subloop->getHeader())
438   Если (Subloop->getParentLoop())
439     Вызывает Subloop->getParentLoop()->getSubLoopsVector().push_back(Subloop)
440   Иначе
441     Вызывает LI->addTopLevelLoop(Subloop)
445   Вызывает Subloop->reverseBlock(1)
446   Вызывает std::reverse(Subloop->getSubLoopsVector().begin(), Subloop->getSubLoopsVector().end())
449   Записывает в Subloop значение Subloop->getParentLoop()
451 Цикл — for (; Subloop; Subloop = Subloop->getParentLoop())
452   Вызывает Subloop->addBlockEntry(Block)
```

<a id="sym-1916530"></a>

## llvm::LoopInfoBase::Analyze

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 471 · function

```
void llvm::LoopInfoBase::Analyze(DominatorTreeBase<BlockT> & DomTree)
```

AST · строки 471–504

```
474 Объявляет — DomTreeNodeBase<BlockT>* DomRoot = DomTree.getRootNode();
475 Перебор — for (auto DomNode : post_order(DomRoot))
477   Объявляет — BlockT *Header = DomNode->getBlock();
478   Объявляет — SmallVector<BlockT *, 4> Backedges;
481   Операция — typedef GraphTraits<Inverse<BlockT*> > InvBlockTraits;
482   Цикл — for (typename InvBlockTraits::ChildIteratorType PI = InvBlockTraits::child_begin(Header), PE = InvBlockTraits::child_end(Header); PI != PE; ++PI)
486     Объявляет — BlockT *Backedge = *PI;
489     Если (DomTree.dominates(Header, Backedge) && DomTree.isReachableFromEntry(Backedge))
491       Вызывает Backedges.push_back(Backedge)
495   Если (!Backedges.empty())
496     Объявляет — LoopT *L = new LoopT(Header);
497     Вызывает discoverAndMapSubloop(L, ArrayRef<BlockT*>(Backedges), this, DomTree)
502 Объявляет — PopulateLoopsDFS<BlockT, LoopT> DFS(this);
503 Вызывает DFS.traverse(DomRoot->getBlock())
```

<a id="sym-1916531"></a>

## llvm::LoopInfoBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 508 · function

```
void llvm::LoopInfoBase::print(raw_ostream & OS) const
```

AST · строки 508–517

```
509 Цикл — for (unsigned i = 0; i < TopLevelLoops.size(); ++i)
510   Вызывает TopLevelLoops[i]->print(OS)
511 Ветка препроцессора — #if 0
512   Цикл — for (DenseMap<BasicBlock*, LoopT*>::const_iterator I = BBMap.begin(), E = BBMap.end(); I != E; ++I)
514     Операция — OS << "BB '" << I->first->getName() << "' level = " << I->second->getLoopDepth() << "\n"
```

<a id="sym-1916532"></a>

## llvm::LoopInfoBase::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopInfoImpl.h, строка 520 · function

```
void llvm::LoopInfoBase::verify() const
```

AST · строки 520–536

```
521 Объявляет — DenseSet<const LoopT*> Loops;
522 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
523   Вызывает assert(!(*I)->getParentLoop() && "Top-level loop has a parent!")
524   Вызывает (*I)->verifyLoopNest(&Loops)
528 Ветка препроцессора — #ifndef NDEBUG
529   Перебор — for (auto &Entry : BBMap)
530     Объявляет — const BlockT *BB = Entry.first;
531     Объявляет — LoopT *L = Entry.second;
532     Вызывает assert(Loops.count(L) && "orphaned loop")
533     Вызывает assert(L->contains(BB) && "orphaned block")
```

<a id="sym-1916533"></a>

## llvm::LoopBlocksDFS::LoopBlocksDFS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 56 · function

```
llvm::LoopBlocksDFS::LoopBlocksDFS(Loop * Container)
```

AST · строки 56–59

```
56 Инициализирует — : L(Container), PostNumbers(NextPowerOf2(Container->getNumBlocks()))
58 Вызывает PostBlocks.reserve(Container->getNumBlocks())
```

<a id="sym-1916534"></a>

## llvm::LoopBlocksDFS::getLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 61 · function

```
Loop * llvm::LoopBlocksDFS::getLoop() const
```

AST · строки 61–61

```
61 Возвращает L
```

<a id="sym-1916535"></a>

## llvm::LoopBlocksDFS::perform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 64 · prototype

```
void llvm::LoopBlocksDFS::perform(LoopInfo * LI)
```

Комментарий исходника

```
Traverse the loop blocks and store the DFS result.
```

<a id="sym-1916536"></a>

## llvm::LoopBlocksDFS::isComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 67 · function

```
bool llvm::LoopBlocksDFS::isComplete() const
```

AST · строки 67–67

```
67 Возвращает PostBlocks.size() == L->getNumBlocks()
```

<a id="sym-1916537"></a>

## llvm::LoopBlocksDFS::beginPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 70 · function

```
POIterator llvm::LoopBlocksDFS::beginPostorder() const
```

AST · строки 70–73

```
71 Вызывает assert(isComplete() && "bad loop DFS")
72 Возвращает PostBlocks.begin()
```

<a id="sym-1916538"></a>

## llvm::LoopBlocksDFS::endPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 74 · function

```
POIterator llvm::LoopBlocksDFS::endPostorder() const
```

Возвращает результат PostBlocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает PostBlocks.end()
```

<a id="sym-1916539"></a>

## llvm::LoopBlocksDFS::beginRPO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 77 · function

```
RPOIterator llvm::LoopBlocksDFS::beginRPO() const
```

AST · строки 77–80

```
78 Вызывает assert(isComplete() && "bad loop DFS")
79 Возвращает PostBlocks.rbegin()
```

<a id="sym-1916540"></a>

## llvm::LoopBlocksDFS::endRPO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 81 · function

```
RPOIterator llvm::LoopBlocksDFS::endRPO() const
```

Возвращает результат PostBlocks.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает PostBlocks.rend()
```

<a id="sym-1916541"></a>

## llvm::LoopBlocksDFS::hasPreorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 84 · function

```
bool llvm::LoopBlocksDFS::hasPreorder(BasicBlock * BB) const
```

Возвращает результат PostNumbers.count с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает PostNumbers.count(BB)
```

<a id="sym-1916542"></a>

## llvm::LoopBlocksDFS::hasPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 87 · function

```
bool llvm::LoopBlocksDFS::hasPostorder(BasicBlock * BB) const
```

AST · строки 87–90

```
88 Объявляет — DenseMap<BasicBlock*, unsigned>::const_iterator I = PostNumbers.find(BB);
89 Возвращает I != PostNumbers.end() && I->second
```

<a id="sym-1916543"></a>

## llvm::LoopBlocksDFS::getPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 93 · function

```
unsigned llvm::LoopBlocksDFS::getPostorder(BasicBlock * BB) const
```

AST · строки 93–98

```
94 Объявляет — DenseMap<BasicBlock*, unsigned>::const_iterator I = PostNumbers.find(BB);
95 Вызывает assert(I != PostNumbers.end() && "block not visited by DFS")
96 Вызывает assert(I->second && "block not finished by DFS")
97 Возвращает I->second
```

<a id="sym-1916544"></a>

## llvm::LoopBlocksDFS::getRPO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 101 · function

```
unsigned llvm::LoopBlocksDFS::getRPO(BasicBlock * BB) const
```

AST · строки 101–103

```
102 Возвращает 1 + PostBlocks.size() - getPostorder(BB)
```

<a id="sym-1916545"></a>

## llvm::LoopBlocksDFS::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 105 · function

```
void llvm::LoopBlocksDFS::clear()
```

AST · строки 105–108

```
106 Вызывает PostNumbers.clear()
107 Вызывает PostBlocks.clear()
```

<a id="sym-1916546"></a>

## llvm::po_iterator_storage::po_iterator_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 115 · function

```
llvm::po_iterator_storage::po_iterator_storage(LoopBlocksTraversal & lbs)
```

AST · строки 115–115

```
115 Инициализирует — : LBT(lbs)
115 Пустое тело функции.
```

<a id="sym-1916547"></a>

## llvm::po_iterator_storage::insertEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 117 · prototype

```
bool llvm::po_iterator_storage::insertEdge(BasicBlock * From,BasicBlock * To)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916554)

Комментарий исходника

```
These functions are defined below.
```

<a id="sym-1916548"></a>

## llvm::po_iterator_storage::finishPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 118 · prototype

```
void llvm::po_iterator_storage::finishPostorder(BasicBlock * BB)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916555)

<a id="sym-1916549"></a>

## llvm::LoopBlocksTraversal::LoopBlocksTraversal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 132 · function

```
llvm::LoopBlocksTraversal::LoopBlocksTraversal(LoopBlocksDFS & Storage,LoopInfo * LInfo)
```

AST · строки 132–133

```
132 Инициализирует — : DFS(Storage), LI(LInfo)
133 Пустое тело функции.
```

<a id="sym-1916550"></a>

## llvm::LoopBlocksTraversal::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 138 · function

```
POTIterator llvm::LoopBlocksTraversal::begin()
```

AST · строки 138–142

```
139 Вызывает assert(DFS.PostBlocks.empty() && "Need clear DFS result before traversing")
140 Вызывает assert(DFS.L->getNumBlocks() && "po_iterator cannot handle an empty graph")
141 Возвращает po_ext_begin(DFS.L->getHeader(), *this)
```

<a id="sym-1916551"></a>

## llvm::LoopBlocksTraversal::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 143 · function

```
POTIterator llvm::LoopBlocksTraversal::end()
```

AST · строки 143–146

```
145 Возвращает po_ext_end(DFS.L->getHeader(), *this)
```

<a id="sym-1916552"></a>

## llvm::LoopBlocksTraversal::visitPreorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 153 · function

```
bool llvm::LoopBlocksTraversal::visitPreorder(BasicBlock * BB)
```

AST · строки 153–158

```
154 Если (!DFS.L->contains(LI->getLoopFor(BB)))
155   Возвращает false
157 Возвращает DFS.PostNumbers.insert(std::make_pair(BB, 0)).second
```

<a id="sym-1916553"></a>

## llvm::LoopBlocksTraversal::finishPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 162 · function

```
void llvm::LoopBlocksTraversal::finishPostorder(BasicBlock * BB)
```

AST · строки 162–166

```
163 Вызывает assert(DFS.PostNumbers.count(BB) && "Loop DFS skipped preorder")
164 Вызывает DFS.PostBlocks.push_back(BB)
165 Записывает в DFS.PostNumbers[BB] значение DFS.PostBlocks.size()
```

<a id="sym-1916554"></a>

## llvm::po_iterator_storage::insertEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 170 · function

```
bool llvm::po_iterator_storage::insertEdge(BasicBlock * From,BasicBlock * To)
```

Возвращает результат LBT.visitPreorder с аргументами To. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает LBT.visitPreorder(To)
```

<a id="sym-1916555"></a>

## llvm::po_iterator_storage::finishPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopIterator.h, строка 175 · function

```
void llvm::po_iterator_storage::finishPostorder(BasicBlock * BB)
```

Передаёт управление LBT.finishPostorder с аргументами BB. Сам вызов записан как отдельная инструкция.

AST · строки 175–177

```
176 Вызывает LBT.finishPostorder(BB)
```

<a id="sym-1916556"></a>

## llvm::LoopPass::LoopPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 31 · function

```
llvm::LoopPass::LoopPass(char & pid)
```

AST · строки 31–31

```
31 Инициализирует — : Pass(PT_Loop, pid)
31 Пустое тело функции.
```

<a id="sym-1916557"></a>

## llvm::LoopPass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 35 · prototype

```
Pass * llvm::LoopPass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
getPrinterPass - Get a pass to print the function corresponding
to a Loop.
```

<a id="sym-1916558"></a>

## llvm::LoopPass::runOnLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 40 · prototype

```
bool llvm::LoopPass::runOnLoop(Loop * L,LPPassManager & LPM)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1916559"></a>

## llvm::LoopPass::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 46 · function

```
bool llvm::LoopPass::doInitialization(Loop * L,LPPassManager & LPM)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–48

```
47 Возвращает false
```

<a id="sym-1916560"></a>

## llvm::LoopPass::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 52 · function

```
bool llvm::LoopPass::doFinalization()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1916561"></a>

## llvm::LoopPass::preparePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 60 · prototype

```
void llvm::LoopPass::preparePassManager(PMStack & PMS)
```

Комментарий исходника

```
Check if this pass is suitable for the current LPPassManager, if
available. This pass P is not suitable for a LPPassManager if P
is not preserving higher level analysis info used by other
LPPassManager passes. In such case, pop LPPassManager from the
stack. This will force assignPassManager() to create new
LPPassManger as expected.
```

<a id="sym-1916562"></a>

## llvm::LoopPass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 63 · prototype

```
void llvm::LoopPass::assignPassManager(PMStack & PMS,PassManagerType PMT)
```

Комментарий исходника

```
Assign pass manager to manage this pass
```

<a id="sym-1916563"></a>

## llvm::LoopPass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 66 · function

```
PassManagerType llvm::LoopPass::getPotentialPassManagerType() const
```

AST · строки 66–68

```
67 Возвращает PMT_LoopPassManager
```

<a id="sym-1916564"></a>

## llvm::LoopPass::cloneBasicBlockAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 80 · function

```
void llvm::LoopPass::cloneBasicBlockAnalysis(BasicBlock * F,BasicBlock * T,Loop * L)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1916565"></a>

## llvm::LoopPass::deleteAnalysisValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 83 · function

```
void llvm::LoopPass::deleteAnalysisValue(Value * V,Loop * L)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1916566"></a>

## llvm::LoopPass::deleteAnalysisLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 88 · function

```
void llvm::LoopPass::deleteAnalysisLoop(Loop * L)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1916567"></a>

## llvm::LoopPass::skipOptnoneFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 93 · prototype

```
bool llvm::LoopPass::skipOptnoneFunction(const Loop * L) const
```

Комментарий исходника

```
skipOptnoneFunction - Containing function has Attribute::OptimizeNone
and most transformation passes should skip it.
```

<a id="sym-1916568"></a>

## llvm::LPPassManager::LPPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 99 · prototype

```
llvm::LPPassManager::LPPassManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916569"></a>

## llvm::LPPassManager::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 103 · prototype

```
bool llvm::LPPassManager::runOnFunction(Function & F)
```

Комментарий исходника

```
run - Execute all of the passes scheduled for execution.  Keep track of
whether any of the passes modifies the module, and if so, return true.
```

<a id="sym-1916570"></a>

## llvm::LPPassManager::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 107 · prototype

```
void llvm::LPPassManager::getAnalysisUsage(AnalysisUsage & Info) const
```

Комментарий исходника

```
Pass Manager itself does not invalidate any analysis info.
LPPassManager needs LoopInfo.
```

<a id="sym-1916571"></a>

## llvm::LPPassManager::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 109 · function

```
StringRef llvm::LPPassManager::getPassName() const
```

AST · строки 109–111

```
110 Возвращает "Loop Pass Manager"
```

<a id="sym-1916572"></a>

## llvm::LPPassManager::getAsPMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 113 · function

```
PMDataManager * llvm::LPPassManager::getAsPMDataManager()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 113–113

```
113 Возвращает this
```

<a id="sym-1916573"></a>

## llvm::LPPassManager::getAsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 114 · function

```
Pass * llvm::LPPassManager::getAsPass()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 114–114

```
114 Возвращает this
```

<a id="sym-1916574"></a>

## llvm::LPPassManager::dumpPassStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 117 · prototype

```
void llvm::LPPassManager::dumpPassStructure(unsigned Offset)
```

Комментарий исходника

```
Print passes managed by this manager
```

<a id="sym-1916575"></a>

## llvm::LPPassManager::getContainedPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 119 · function

```
LoopPass * llvm::LPPassManager::getContainedPass(unsigned N)
```

AST · строки 119–123

```
120 Вызывает assert(N < PassVector.size() && "Pass number out of range!")
121 Объявляет — LoopPass *LP = static_cast<LoopPass *>(PassVector[N]);
122 Возвращает LP
```

<a id="sym-1916576"></a>

## llvm::LPPassManager::getPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 125 · function

```
PassManagerType llvm::LPPassManager::getPassManagerType() const
```

AST · строки 125–127

```
126 Возвращает PMT_LoopPassManager
```

<a id="sym-1916577"></a>

## llvm::LPPassManager::deleteLoopFromQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 131 · prototype

```
void llvm::LPPassManager::deleteLoopFromQueue(Loop * L)
```

Комментарий исходника

```
Delete loop from the loop queue and loop nest (LoopInfo).
```

<a id="sym-1916578"></a>

## llvm::LPPassManager::insertLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 135 · prototype

```
void llvm::LPPassManager::insertLoop(Loop * L,Loop * ParentLoop)
```

Комментарий исходника

```
Insert loop into the loop queue and add it as a child of the
given parent.
```

<a id="sym-1916579"></a>

## llvm::LPPassManager::insertLoopIntoQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 138 · prototype

```
void llvm::LPPassManager::insertLoopIntoQueue(Loop * L)
```

Комментарий исходника

```
Insert a loop into the loop queue.
```

<a id="sym-1916580"></a>

## llvm::LPPassManager::redoLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 143 · prototype

```
void llvm::LPPassManager::redoLoop(Loop * L)
```

Комментарий исходника

```
Reoptimize this loop. LPPassManager will re-insert this loop into the
queue. This allows LoopPass to change loop nest for the loop. This
utility may send LPPassManager into infinite loops so use caution.
```

<a id="sym-1916581"></a>

## llvm::LPPassManager::cloneBasicBlockSimpleAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 154 · prototype

```
void llvm::LPPassManager::cloneBasicBlockSimpleAnalysis(BasicBlock * From,BasicBlock * To,Loop * L)
```

Комментарий исходника

```
cloneBasicBlockSimpleAnalysis - Invoke cloneBasicBlockAnalysis hook for
all passes that implement simple analysis interface.
```

<a id="sym-1916582"></a>

## llvm::LPPassManager::deleteSimpleAnalysisValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 158 · prototype

```
void llvm::LPPassManager::deleteSimpleAnalysisValue(Value * V,Loop * L)
```

Комментарий исходника

```
deleteSimpleAnalysisValue - Invoke deleteAnalysisValue hook for all passes
that implement simple analysis interface.
```

<a id="sym-1916583"></a>

## llvm::LPPassManager::deleteSimpleAnalysisLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/LoopPass.h, строка 162 · prototype

```
void llvm::LPPassManager::deleteSimpleAnalysisLoop(Loop * L)
```

Комментарий исходника

```
Invoke deleteAnalysisLoop hook for all passes that implement simple
analysis interface.
```

<a id="sym-1916584"></a>

## llvm::isAllocationFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 39 · prototype

```
bool llvm::isAllocationFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a library function that
allocates or reallocates memory (either malloc, calloc, realloc, or strdup
like).
```

<a id="sym-1916585"></a>

## llvm::isNoAliasFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 44 · prototype

```
bool llvm::isNoAliasFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a function that returns a
NoAlias pointer (including malloc/calloc/realloc/strdup-like functions).
```

<a id="sym-1916586"></a>

## llvm::isMallocLikeFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 49 · prototype

```
bool llvm::isMallocLikeFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a library function that
allocates uninitialized memory (such as malloc).
```

<a id="sym-1916587"></a>

## llvm::isCallocLikeFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 54 · prototype

```
bool llvm::isCallocLikeFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a library function that
allocates zero-filled memory (such as calloc).
```

<a id="sym-1916588"></a>

## llvm::isAllocLikeFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 59 · prototype

```
bool llvm::isAllocLikeFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a library function that
allocates memory (either malloc, calloc, or strdup like).
```

<a id="sym-1916589"></a>

## llvm::isReallocLikeFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 64 · prototype

```
bool llvm::isReallocLikeFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a library function that
reallocates memory (such as realloc).
```

<a id="sym-1916590"></a>

## llvm::isOperatorNewLikeFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 69 · prototype

```
bool llvm::isOperatorNewLikeFn(const Value * V,const TargetLibraryInfo * TLI,bool LookThroughBitCast=false)
```

Комментарий исходника

```
\brief Tests if a value is a call or invoke to a library function that
allocates memory and never returns null (such as operator new).
```

<a id="sym-1916591"></a>

## llvm::extractMallocCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 79 · prototype

```
const CallInst * llvm::extractMallocCall(const Value * I,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
extractMallocCall - Returns the corresponding CallInst if the instruction
is a malloc call.  Since CallInst::CreateMalloc() only creates calls, we
ignore InvokeInst here.
```

<a id="sym-1916592"></a>

## llvm::extractMallocCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 80 · function

```
CallInst * llvm::extractMallocCall(Value * I,const TargetLibraryInfo * TLI)
```

AST · строки 80–83

```
82 Возвращает const_cast<CallInst*>(extractMallocCall((const Value*)I, TLI))
```

<a id="sym-1916593"></a>

## llvm::getMallocType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 90 · prototype

```
PointerType * llvm::getMallocType(const CallInst * CI,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
getMallocType - Returns the PointerType resulting from the malloc call.
The PointerType depends on the number of bitcast uses of the malloc call:
0: PointerType is the malloc calls' return type.
1: PointerType is the bitcast's result type.
>1: Unique PointerType cannot be determined, return NULL.
```

<a id="sym-1916594"></a>

## llvm::getMallocAllocatedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 97 · prototype

```
Type * llvm::getMallocAllocatedType(const CallInst * CI,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
getMallocAllocatedType - Returns the Type allocated by malloc call.
The Type depends on the number of bitcast uses of the malloc call:
0: PointerType is the malloc calls' return type.
1: PointerType is the bitcast's result type.
>1: Unique PointerType cannot be determined, return NULL.
```

<a id="sym-1916595"></a>

## llvm::getMallocArraySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 104 · prototype

```
Value * llvm::getMallocArraySize(CallInst * CI,const DataLayout & DL,const TargetLibraryInfo * TLI,bool LookThroughSExt=false)
```

Комментарий исходника

```
getMallocArraySize - Returns the array size of a malloc call.  If the
argument passed to malloc is a multiple of the size of the malloced type,
then return that multiple.  For non-array mallocs, the multiple is
constant 1.  Otherwise, return NULL for mallocs whose array size cannot be
determined.
```

<a id="sym-1916596"></a>

## llvm::extractCallocCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 114 · prototype

```
const CallInst * llvm::extractCallocCall(const Value * I,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
extractCallocCall - Returns the corresponding CallInst if the instruction
is a calloc call.
```

<a id="sym-1916597"></a>

## llvm::extractCallocCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 115 · function

```
CallInst * llvm::extractCallocCall(Value * I,const TargetLibraryInfo * TLI)
```

AST · строки 115–118

```
117 Возвращает const_cast<CallInst*>(extractCallocCall((const Value*)I, TLI))
```

<a id="sym-1916598"></a>

## llvm::isFreeCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 126 · prototype

```
const CallInst * llvm::isFreeCall(const Value * I,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
isFreeCall - Returns non-null if the value is a call to the builtin free()
```

<a id="sym-1916599"></a>

## llvm::isFreeCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 128 · function

```
CallInst * llvm::isFreeCall(Value * I,const TargetLibraryInfo * TLI)
```

AST · строки 128–130

```
129 Возвращает const_cast<CallInst*>(isFreeCall((const Value*)I, TLI))
```

<a id="sym-1916600"></a>

## llvm::getObjectSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 142 · prototype

```
bool llvm::getObjectSize(const Value * Ptr,uint64_t & Size,const DataLayout & DL,const TargetLibraryInfo * TLI,bool RoundToAlign=false)
```

Комментарий исходника

```
\brief Compute the size of the object pointed by Ptr. Returns true and the
object size in Size if successful, and false otherwise. In this context, by
object we mean the region of memory starting at Ptr to the end of the
underlying object pointed to by Ptr.
If RoundToAlign is true, then Size is rounded up to the aligment of allocas,
byval arguments, and global variables.
```

<a id="sym-1916601"></a>

## llvm::ObjectSizeOffsetVisitor::align

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 159 · prototype

```
APInt llvm::ObjectSizeOffsetVisitor::align(APInt Size,uint64_t Align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916602"></a>

## llvm::ObjectSizeOffsetVisitor::unknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 161 · function

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::unknown()
```

AST · строки 161–163

```
162 Возвращает std::make_pair(APInt(), APInt())
```

<a id="sym-1916603"></a>

## llvm::ObjectSizeOffsetVisitor::ObjectSizeOffsetVisitor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 166 · prototype

```
llvm::ObjectSizeOffsetVisitor::ObjectSizeOffsetVisitor(const DataLayout & DL,const TargetLibraryInfo * TLI,LLVMContext & Context,bool RoundToAlign=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916604"></a>

## llvm::ObjectSizeOffsetVisitor::compute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 169 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::compute(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916605"></a>

## llvm::ObjectSizeOffsetVisitor::knownSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 171 · function

```
bool llvm::ObjectSizeOffsetVisitor::knownSize(SizeOffsetType & SizeOffset)
```

AST · строки 171–173

```
172 Возвращает SizeOffset.first.getBitWidth() > 1
```

<a id="sym-1916606"></a>

## llvm::ObjectSizeOffsetVisitor::knownOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 175 · function

```
bool llvm::ObjectSizeOffsetVisitor::knownOffset(SizeOffsetType & SizeOffset)
```

AST · строки 175–177

```
176 Возвращает SizeOffset.second.getBitWidth() > 1
```

<a id="sym-1916607"></a>

## llvm::ObjectSizeOffsetVisitor::bothKnown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 179 · function

```
bool llvm::ObjectSizeOffsetVisitor::bothKnown(SizeOffsetType & SizeOffset)
```

AST · строки 179–181

```
180 Возвращает knownSize(SizeOffset) && knownOffset(SizeOffset)
```

<a id="sym-1916608"></a>

## llvm::ObjectSizeOffsetVisitor::visitAllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 185 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitAllocaInst(AllocaInst & I)
```

Комментарий исходника

```
These are "private", except they can't actually be made private. Only
compute() should be used by external users.
```

<a id="sym-1916609"></a>

## llvm::ObjectSizeOffsetVisitor::visitArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 186 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitArgument(Argument & A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916610"></a>

## llvm::ObjectSizeOffsetVisitor::visitCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 187 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitCallSite(CallSite CS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916611"></a>

## llvm::ObjectSizeOffsetVisitor::visitConstantPointerNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 188 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitConstantPointerNull(ConstantPointerNull &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916612"></a>

## llvm::ObjectSizeOffsetVisitor::visitExtractElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 189 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitExtractElementInst(ExtractElementInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916613"></a>

## llvm::ObjectSizeOffsetVisitor::visitExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 190 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitExtractValueInst(ExtractValueInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916614"></a>

## llvm::ObjectSizeOffsetVisitor::visitGEPOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 191 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitGEPOperator(GEPOperator & GEP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916615"></a>

## llvm::ObjectSizeOffsetVisitor::visitGlobalAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 192 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitGlobalAlias(GlobalAlias & GA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916616"></a>

## llvm::ObjectSizeOffsetVisitor::visitGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 193 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitGlobalVariable(GlobalVariable & GV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916617"></a>

## llvm::ObjectSizeOffsetVisitor::visitIntToPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 194 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitIntToPtrInst(IntToPtrInst &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916618"></a>

## llvm::ObjectSizeOffsetVisitor::visitLoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 195 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitLoadInst(LoadInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916619"></a>

## llvm::ObjectSizeOffsetVisitor::visitPHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 196 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitPHINode(PHINode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916620"></a>

## llvm::ObjectSizeOffsetVisitor::visitSelectInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 197 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitSelectInst(SelectInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916621"></a>

## llvm::ObjectSizeOffsetVisitor::visitUndefValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 198 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitUndefValue(UndefValue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916622"></a>

## llvm::ObjectSizeOffsetVisitor::visitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 199 · prototype

```
SizeOffsetType llvm::ObjectSizeOffsetVisitor::visitInstruction(Instruction & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916623"></a>

## llvm::ObjectSizeOffsetEvaluator::unknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 225 · function

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::unknown()
```

Возвращает результат std::make_pair с аргументами nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает std::make_pair(nullptr, nullptr)
```

<a id="sym-1916624"></a>

## llvm::ObjectSizeOffsetEvaluator::compute_

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 228 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::compute_(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916625"></a>

## llvm::ObjectSizeOffsetEvaluator::ObjectSizeOffsetEvaluator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 231 · prototype

```
llvm::ObjectSizeOffsetEvaluator::ObjectSizeOffsetEvaluator(const DataLayout & DL,const TargetLibraryInfo * TLI,LLVMContext & Context,bool RoundToAlign=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916626"></a>

## llvm::ObjectSizeOffsetEvaluator::compute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 233 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::compute(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916627"></a>

## llvm::ObjectSizeOffsetEvaluator::knownSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 235 · function

```
bool llvm::ObjectSizeOffsetEvaluator::knownSize(SizeOffsetEvalType SizeOffset)
```

AST · строки 235–237

```
236 Возвращает SizeOffset.first
```

<a id="sym-1916628"></a>

## llvm::ObjectSizeOffsetEvaluator::knownOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 239 · function

```
bool llvm::ObjectSizeOffsetEvaluator::knownOffset(SizeOffsetEvalType SizeOffset)
```

AST · строки 239–241

```
240 Возвращает SizeOffset.second
```

<a id="sym-1916629"></a>

## llvm::ObjectSizeOffsetEvaluator::anyKnown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 243 · function

```
bool llvm::ObjectSizeOffsetEvaluator::anyKnown(SizeOffsetEvalType SizeOffset)
```

AST · строки 243–245

```
244 Возвращает knownSize(SizeOffset) || knownOffset(SizeOffset)
```

<a id="sym-1916630"></a>

## llvm::ObjectSizeOffsetEvaluator::bothKnown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 247 · function

```
bool llvm::ObjectSizeOffsetEvaluator::bothKnown(SizeOffsetEvalType SizeOffset)
```

AST · строки 247–249

```
248 Возвращает knownSize(SizeOffset) && knownOffset(SizeOffset)
```

<a id="sym-1916631"></a>

## llvm::ObjectSizeOffsetEvaluator::visitAllocaInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 252 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitAllocaInst(AllocaInst & I)
```

Комментарий исходника

```
The individual instruction visitors should be treated as private.
```

<a id="sym-1916632"></a>

## llvm::ObjectSizeOffsetEvaluator::visitCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 253 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitCallSite(CallSite CS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916633"></a>

## llvm::ObjectSizeOffsetEvaluator::visitExtractElementInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 254 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitExtractElementInst(ExtractElementInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916634"></a>

## llvm::ObjectSizeOffsetEvaluator::visitExtractValueInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 255 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitExtractValueInst(ExtractValueInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916635"></a>

## llvm::ObjectSizeOffsetEvaluator::visitGEPOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 256 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitGEPOperator(GEPOperator & GEP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916636"></a>

## llvm::ObjectSizeOffsetEvaluator::visitIntToPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 257 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitIntToPtrInst(IntToPtrInst &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916637"></a>

## llvm::ObjectSizeOffsetEvaluator::visitLoadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 258 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitLoadInst(LoadInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916638"></a>

## llvm::ObjectSizeOffsetEvaluator::visitPHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 259 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitPHINode(PHINode & PHI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916639"></a>

## llvm::ObjectSizeOffsetEvaluator::visitSelectInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 260 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitSelectInst(SelectInst & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916640"></a>

## llvm::ObjectSizeOffsetEvaluator::visitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryBuiltins.h, строка 261 · prototype

```
SizeOffsetEvalType llvm::ObjectSizeOffsetEvaluator::visitInstruction(Instruction & I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916641"></a>

## llvm::MemDepResult::MemDepResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 99 · function

```
llvm::MemDepResult::MemDepResult(PairTy V)
```

AST · строки 99–99

```
99 Инициализирует — : Value(V)
99 Пустое тело функции.
```

<a id="sym-1916642"></a>

## llvm::MemDepResult::MemDepResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 101 · function

```
llvm::MemDepResult::MemDepResult()
```

AST · строки 101–101

```
101 Инициализирует — : Value(nullptr, Invalid)
101 Пустое тело функции.
```

<a id="sym-1916643"></a>

## llvm::MemDepResult::getDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 105 · function

```
MemDepResult llvm::MemDepResult::getDef(Instruction * Inst)
```

AST · строки 105–108

```
106 Вызывает assert(Inst && "Def requires inst")
107 Возвращает MemDepResult(PairTy(Inst, Def))
```

<a id="sym-1916644"></a>

## llvm::MemDepResult::getClobber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 109 · function

```
MemDepResult llvm::MemDepResult::getClobber(Instruction * Inst)
```

AST · строки 109–112

```
110 Вызывает assert(Inst && "Clobber requires inst")
111 Возвращает MemDepResult(PairTy(Inst, Clobber))
```

<a id="sym-1916645"></a>

## llvm::MemDepResult::getNonLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 113 · function

```
MemDepResult llvm::MemDepResult::getNonLocal()
```

AST · строки 113–116

```
114 Возвращает MemDepResult( PairTy(reinterpret_cast<Instruction*>(NonLocal), Other))
```

<a id="sym-1916646"></a>

## llvm::MemDepResult::getNonFuncLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 117 · function

```
MemDepResult llvm::MemDepResult::getNonFuncLocal()
```

AST · строки 117–120

```
118 Возвращает MemDepResult( PairTy(reinterpret_cast<Instruction*>(NonFuncLocal), Other))
```

<a id="sym-1916647"></a>

## llvm::MemDepResult::getUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 121 · function

```
MemDepResult llvm::MemDepResult::getUnknown()
```

AST · строки 121–124

```
122 Возвращает MemDepResult( PairTy(reinterpret_cast<Instruction*>(Unknown), Other))
```

<a id="sym-1916648"></a>

## llvm::MemDepResult::isClobber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 128 · function

```
bool llvm::MemDepResult::isClobber() const
```

AST · строки 128–128

```
128 Возвращает Value.getInt() == Clobber
```

<a id="sym-1916649"></a>

## llvm::MemDepResult::isDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 132 · function

```
bool llvm::MemDepResult::isDef() const
```

AST · строки 132–132

```
132 Возвращает Value.getInt() == Def
```

<a id="sym-1916650"></a>

## llvm::MemDepResult::isNonLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 137 · function

```
bool llvm::MemDepResult::isNonLocal() const
```

AST · строки 137–140

```
138 Возвращает Value.getInt() == Other && Value.getPointer() == reinterpret_cast<Instruction*>(NonLocal)
```

<a id="sym-1916651"></a>

## llvm::MemDepResult::isNonFuncLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 144 · function

```
bool llvm::MemDepResult::isNonFuncLocal() const
```

AST · строки 144–147

```
145 Возвращает Value.getInt() == Other && Value.getPointer() == reinterpret_cast<Instruction*>(NonFuncLocal)
```

<a id="sym-1916652"></a>

## llvm::MemDepResult::isUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 151 · function

```
bool llvm::MemDepResult::isUnknown() const
```

AST · строки 151–154

```
152 Возвращает Value.getInt() == Other && Value.getPointer() == reinterpret_cast<Instruction*>(Unknown)
```

<a id="sym-1916653"></a>

## llvm::MemDepResult::getInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 158 · function

```
Instruction * llvm::MemDepResult::getInst() const
```

AST · строки 158–161

```
159 Если (Value.getInt() == Other)
159   Возвращает nullptr
160 Возвращает Value.getPointer()
```

<a id="sym-1916654"></a>

## llvm::MemDepResult::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 163 · function

```
bool llvm::MemDepResult::operator ==(const MemDepResult & M) const
```

Результат определяет оператор == для левого операнда Value и правого операнда M.Value.

AST · строки 163–163

```
163 Возвращает Value == M.Value
```

<a id="sym-1916655"></a>

## llvm::MemDepResult::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 164 · function

```
bool llvm::MemDepResult::operator !=(const MemDepResult & M) const
```

Результат определяет оператор != для левого операнда Value и правого операнда M.Value.

AST · строки 164–164

```
164 Возвращает Value != M.Value
```

<a id="sym-1916656"></a>

## llvm::MemDepResult::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 165 · function

```
bool llvm::MemDepResult::operator <(const MemDepResult & M) const
```

Результат определяет оператор < для левого операнда Value и правого операнда M.Value.

AST · строки 165–165

```
165 Возвращает Value < M.Value
```

<a id="sym-1916657"></a>

## llvm::MemDepResult::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 166 · function

```
bool llvm::MemDepResult::operator >(const MemDepResult & M) const
```

Результат определяет оператор > для левого операнда Value и правого операнда M.Value.

AST · строки 166–166

```
166 Возвращает Value > M.Value
```

<a id="sym-1916658"></a>

## llvm::MemDepResult::isDirty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 181 · function

```
bool llvm::MemDepResult::isDirty() const
```

AST · строки 181–181

```
181 Возвращает Value.getInt() == Invalid
```

<a id="sym-1916659"></a>

## llvm::MemDepResult::getDirty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 183 · function

```
MemDepResult llvm::MemDepResult::getDirty(Instruction * Inst)
```

AST · строки 183–185

```
184 Возвращает MemDepResult(PairTy(Inst, Invalid))
```

<a id="sym-1916660"></a>

## llvm::NonLocalDepEntry::NonLocalDepEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 194 · function

```
llvm::NonLocalDepEntry::NonLocalDepEntry(BasicBlock * bb,MemDepResult result)
```

AST · строки 194–195

```
195 Инициализирует — : BB(bb), Result(result)
195 Пустое тело функции.
```

<a id="sym-1916661"></a>

## llvm::NonLocalDepEntry::NonLocalDepEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 198 · function

```
llvm::NonLocalDepEntry::NonLocalDepEntry(BasicBlock * bb)
```

AST · строки 198–198

```
198 Инициализирует — : BB(bb)
198 Пустое тело функции.
```

<a id="sym-1916662"></a>

## llvm::NonLocalDepEntry::getBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 201 · function

```
BasicBlock * llvm::NonLocalDepEntry::getBB() const
```

AST · строки 201–201

```
201 Возвращает BB
```

<a id="sym-1916663"></a>

## llvm::NonLocalDepEntry::setResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 203 · function

```
void llvm::NonLocalDepEntry::setResult(const MemDepResult & R)
```

Выполняет присваивание Result из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в Result значение R
```

<a id="sym-1916664"></a>

## llvm::NonLocalDepEntry::getResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 205 · function

```
const MemDepResult & llvm::NonLocalDepEntry::getResult() const
```

Границы Ctags · строки 205–205

```
205 Возвращает Result
```

<a id="sym-1916665"></a>

## llvm::NonLocalDepEntry::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 207 · function

```
bool llvm::NonLocalDepEntry::operator <(const NonLocalDepEntry & RHS) const
```

Результат определяет оператор < для левого операнда BB и правого операнда RHS.BB.

AST · строки 207–209

```
208 Возвращает BB < RHS.BB
```

<a id="sym-1916666"></a>

## llvm::NonLocalDepResult::NonLocalDepResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 219 · function

```
llvm::NonLocalDepResult::NonLocalDepResult(BasicBlock * bb,MemDepResult result,Value * address)
```

AST · строки 219–220

```
220 Инициализирует — : Entry(bb, result), Address(address)
220 Пустое тело функции.
```

<a id="sym-1916667"></a>

## llvm::NonLocalDepResult::getBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 223 · function

```
BasicBlock * llvm::NonLocalDepResult::getBB() const
```

Возвращает результат Entry.getBB без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает Entry.getBB()
```

<a id="sym-1916668"></a>

## llvm::NonLocalDepResult::setResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 225 · function

```
void llvm::NonLocalDepResult::setResult(const MemDepResult & R,Value * Addr)
```

AST · строки 225–228

```
226 Вызывает Entry.setResult(R)
227 Записывает в Address значение Addr
```

<a id="sym-1916669"></a>

## llvm::NonLocalDepResult::getResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 230 · function

```
const MemDepResult & llvm::NonLocalDepResult::getResult() const
```

Возвращает результат Entry.getResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–230

```
230 Возвращает Entry.getResult()
```

<a id="sym-1916670"></a>

## llvm::NonLocalDepResult::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 239 · function

```
Value * llvm::NonLocalDepResult::getAddress() const
```

AST · строки 239–239

```
239 Возвращает Address
```

<a id="sym-1916671"></a>

## llvm::MemoryDependenceAnalysis::NonLocalPointerInfo::NonLocalPointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 290 · function

```
llvm::MemoryDependenceAnalysis::NonLocalPointerInfo::NonLocalPointerInfo()
```

AST · строки 290–290

```
290 Инициализирует — : Size(MemoryLocation::UnknownSize)
290 Пустое тело функции.
```

<a id="sym-1916672"></a>

## llvm::MemoryDependenceAnalysis::MemoryDependenceAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 332 · prototype

```
llvm::MemoryDependenceAnalysis::MemoryDependenceAnalysis()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916673"></a>

## llvm::MemoryDependenceAnalysis::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 337 · prototype

```
bool llvm::MemoryDependenceAnalysis::runOnFunction(Function &)
```

Комментарий исходника

```
Pass Implementation stuff.  This doesn't do any analysis eagerly.
```

<a id="sym-1916674"></a>

## llvm::MemoryDependenceAnalysis::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 340 · prototype

```
void llvm::MemoryDependenceAnalysis::releaseMemory()
```

Комментарий исходника

```
Clean up memory in between runs
```

<a id="sym-1916675"></a>

## llvm::MemoryDependenceAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 345 · prototype

```
void llvm::MemoryDependenceAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Комментарий исходника

```
getAnalysisUsage - Does not modify anything.  It uses Value Numbering
and Alias Analysis.
```

<a id="sym-1916676"></a>

## llvm::MemoryDependenceAnalysis::getDependency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 350 · prototype

```
MemDepResult llvm::MemoryDependenceAnalysis::getDependency(Instruction * QueryInst,unsigned ScanLimit=0)
```

Комментарий исходника

```
getDependency - Return the instruction on which a memory operation
depends.  See the class comment for more details.  It is illegal to call
this on non-memory instructions.
```

<a id="sym-1916677"></a>

## llvm::MemoryDependenceAnalysis::getNonLocalCallDependency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 364 · prototype

```
const NonLocalDepInfo & llvm::MemoryDependenceAnalysis::getNonLocalCallDependency(CallSite QueryCS)
```

Комментарий исходника

```
getNonLocalCallDependency - Perform a full dependency query for the
specified call, returning the set of blocks that the value is
potentially live across.  The returned set of results will include a
"NonLocal" result for all blocks where the value is live across.

This method assumes the instruction returns a "NonLocal" dependency
within its own block.

This returns a reference to an internal data structure that may be
invalidated on the next non-local query or when an instruction is
removed.  Clients must copy this data if they want it around longer than
that.
```

<a id="sym-1916678"></a>

## llvm::MemoryDependenceAnalysis::getNonLocalPointerDependency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 377 · prototype

```
void llvm::MemoryDependenceAnalysis::getNonLocalPointerDependency(Instruction * QueryInst,SmallVectorImpl<NonLocalDepResult> & Result)
```

Комментарий исходника

```
getNonLocalPointerDependency - Perform a full dependency query for an
access to the QueryInst's specified memory location, returning the set
of instructions that either define or clobber the value.

Warning: For a volatile query instruction, the dependencies will be
accurate, and thus usable for reordering, but it is never legal to
remove the query instruction.

This method assumes the pointer has a "NonLocal" dependency within
QueryInst's parent basic block.
```

<a id="sym-1916679"></a>

## llvm::MemoryDependenceAnalysis::removeInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 382 · prototype

```
void llvm::MemoryDependenceAnalysis::removeInstruction(Instruction * InstToRemove)
```

Комментарий исходника

```
removeInstruction - Remove an instruction from the dependence analysis,
updating the dependence of instructions that previously depended on it.
```

<a id="sym-1916680"></a>

## llvm::MemoryDependenceAnalysis::invalidateCachedPointerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 390 · prototype

```
void llvm::MemoryDependenceAnalysis::invalidateCachedPointerInfo(Value * Ptr)
```

Комментарий исходника

```
invalidateCachedPointerInfo - This method is used to invalidate cached
information about the specified pointer, because it may be too
conservative in memdep.  This is an optional call that can be used when
the client detects an equivalence between the pointer and some other
value and replaces the other value with ptr. This can make Ptr available
in more places that cached info does not necessarily keep.
```

<a id="sym-1916681"></a>

## llvm::MemoryDependenceAnalysis::invalidateCachedPredecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 395 · prototype

```
void llvm::MemoryDependenceAnalysis::invalidateCachedPredecessors()
```

Комментарий исходника

```
invalidateCachedPredecessors - Clear the PredIteratorCache info.
This needs to be done when the CFG changes, e.g., due to splitting
critical edges.
```

<a id="sym-1916682"></a>

## llvm::MemoryDependenceAnalysis::getPointerDependencyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 406 · prototype

```
MemDepResult llvm::MemoryDependenceAnalysis::getPointerDependencyFrom(const MemoryLocation & Loc,bool isLoad,BasicBlock::iterator ScanIt,BasicBlock * BB,Instruction * QueryInst=nullptr,unsigned Limit=0)
```

Комментарий исходника

```
getPointerDependencyFrom - Return the instruction on which a memory
location depends.  If isLoad is true, this routine ignores may-aliases
with read-only operations.  If isLoad is false, this routine ignores
may-aliases with reads from read-only locations. If possible, pass
the query instruction as well; this function may take advantage of
the metadata annotated to the query instruction to refine the result.

Note that this is an uncached query, and thus may be inefficient.
```

<a id="sym-1916683"></a>

## llvm::MemoryDependenceAnalysis::getLoadLoadClobberFullWidthSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 420 · prototype

```
unsigned llvm::MemoryDependenceAnalysis::getLoadLoadClobberFullWidthSize(const Value * MemLocBase,int64_t MemLocOffs,unsigned MemLocSize,const LoadInst * LI)
```

Комментарий исходника

```
getLoadLoadClobberFullWidthSize - This is a little bit of analysis that
looks at a memory location for a load (specified by MemLocBase, Offs,
and Size) and compares it against a load.  If the specified load could
be safely widened to a larger integer load that is 1) still efficient,
2) safe for the target, and 3) would provide the specified memory
location value, then this function returns the size in bytes of the
load width to use.  If not, this returns zero.
```

<a id="sym-1916684"></a>

## llvm::MemoryDependenceAnalysis::getCallSiteDependencyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 426 · prototype

```
MemDepResult llvm::MemoryDependenceAnalysis::getCallSiteDependencyFrom(CallSite C,bool isReadOnlyCall,BasicBlock::iterator ScanIt,BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916685"></a>

## llvm::MemoryDependenceAnalysis::getNonLocalPointerDepFromBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 429 · prototype

```
bool llvm::MemoryDependenceAnalysis::getNonLocalPointerDepFromBB(Instruction * QueryInst,const PHITransAddr & Pointer,const MemoryLocation & Loc,bool isLoad,BasicBlock * BB,SmallVectorImpl<NonLocalDepResult> & Result,DenseMap<BasicBlock *,Value * > & Visited,bool SkipFirstBlock=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916686"></a>

## llvm::MemoryDependenceAnalysis::GetNonLocalInfoForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 436 · prototype

```
MemDepResult llvm::MemoryDependenceAnalysis::GetNonLocalInfoForBlock(Instruction * QueryInst,const MemoryLocation & Loc,bool isLoad,BasicBlock * BB,NonLocalDepInfo * Cache,unsigned NumSortedEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916687"></a>

## llvm::MemoryDependenceAnalysis::RemoveCachedNonLocalPointerDependencies

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 441 · prototype

```
void llvm::MemoryDependenceAnalysis::RemoveCachedNonLocalPointerDependencies(ValueIsLoadPair P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916688"></a>

## llvm::MemoryDependenceAnalysis::verifyRemoved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryDependenceAnalysis.h, строка 445 · prototype

```
void llvm::MemoryDependenceAnalysis::verifyRemoved(Instruction * Inst) const
```

Комментарий исходника

```
verifyRemoved - Verify that the specified instruction does not occur
in our internal data structures.
```

<a id="sym-1916689"></a>

## llvm::MemoryLocation::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 65 · prototype

```
MemoryLocation llvm::MemoryLocation::get(const LoadInst * LI)
```

Комментарий исходника

```
Return a location with information about the memory reference by the given
instruction.
```

<a id="sym-1916690"></a>

## llvm::MemoryLocation::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 66 · prototype

```
MemoryLocation llvm::MemoryLocation::get(const StoreInst * SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916691"></a>

## llvm::MemoryLocation::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 67 · prototype

```
MemoryLocation llvm::MemoryLocation::get(const VAArgInst * VI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916692"></a>

## llvm::MemoryLocation::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 68 · prototype

```
MemoryLocation llvm::MemoryLocation::get(const AtomicCmpXchgInst * CXI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916693"></a>

## llvm::MemoryLocation::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 69 · prototype

```
MemoryLocation llvm::MemoryLocation::get(const AtomicRMWInst * RMWI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916694"></a>

## llvm::MemoryLocation::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 70 · function

```
MemoryLocation llvm::MemoryLocation::get(const Instruction * Inst)
```

AST · строки 70–82

```
71 Если (auto *I = dyn_cast<LoadInst>(Inst))
72   Возвращает get(I)
73 Иначе
73   Если (auto *I = dyn_cast<StoreInst>(Inst))
74     Возвращает get(I)
75   Иначе
75     Если (auto *I = dyn_cast<VAArgInst>(Inst))
76       Возвращает get(I)
77     Иначе
77       Если (auto *I = dyn_cast<AtomicCmpXchgInst>(Inst))
78         Возвращает get(I)
79       Иначе
79         Если (auto *I = dyn_cast<AtomicRMWInst>(Inst))
80           Возвращает get(I)
81 Вызывает llvm_unreachable("unsupported memory instruction")
```

<a id="sym-1916695"></a>

## llvm::MemoryLocation::getForSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 85 · prototype

```
MemoryLocation llvm::MemoryLocation::getForSource(const MemTransferInst * MTI)
```

Комментарий исходника

```
Return a location representing the source of a memory transfer.
```

<a id="sym-1916696"></a>

## llvm::MemoryLocation::getForDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 89 · prototype

```
MemoryLocation llvm::MemoryLocation::getForDest(const MemIntrinsic * MI)
```

Комментарий исходника

```
Return a location representing the destination of a memory set or
transfer.
```

<a id="sym-1916697"></a>

## llvm::MemoryLocation::getForArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 92 · prototype

```
MemoryLocation llvm::MemoryLocation::getForArgument(ImmutableCallSite CS,unsigned ArgIdx,const TargetLibraryInfo & TLI)
```

Комментарий исходника

```
Return a location representing a particular argument of a call.
```

<a id="sym-1916698"></a>

## llvm::MemoryLocation::MemoryLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 95 · function

```
llvm::MemoryLocation::MemoryLocation(const Value * Ptr=nullptr,uint64_t Size=UnknownSize,const AAMDNodes & AATags=AAMDNodes ())
```

AST · строки 95–98

```
98 Инициализирует — : Ptr(Ptr), Size(Size), AATags(AATags)
98 Пустое тело функции.
```

<a id="sym-1916699"></a>

## llvm::MemoryLocation::getWithNewPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 100 · function

```
MemoryLocation llvm::MemoryLocation::getWithNewPtr(const Value * NewPtr) const
```

AST · строки 100–104

```
101 Объявляет — MemoryLocation Copy(*this);
102 Записывает в Copy.Ptr значение NewPtr
103 Возвращает Copy
```

<a id="sym-1916700"></a>

## llvm::MemoryLocation::getWithNewSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 106 · function

```
MemoryLocation llvm::MemoryLocation::getWithNewSize(uint64_t NewSize) const
```

AST · строки 106–110

```
107 Объявляет — MemoryLocation Copy(*this);
108 Записывает в Copy.Size значение NewSize
109 Возвращает Copy
```

<a id="sym-1916701"></a>

## llvm::MemoryLocation::getWithoutAATags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 112 · function

```
MemoryLocation llvm::MemoryLocation::getWithoutAATags() const
```

AST · строки 112–116

```
113 Объявляет — MemoryLocation Copy(*this);
114 Записывает в Copy.AATags значение AAMDNodes()
115 Возвращает Copy
```

<a id="sym-1916702"></a>

## llvm::MemoryLocation::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 118 · function

```
bool llvm::MemoryLocation::operator ==(const MemoryLocation & Other) const
```

AST · строки 118–120

```
119 Возвращает Ptr == Other.Ptr && Size == Other.Size && AATags == Other.AATags
```

<a id="sym-1916703"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 125 · function

```
MemoryLocation llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 125–127

```
126 Возвращает MemoryLocation(DenseMapInfo<const Value *>::getEmptyKey(), 0)
```

<a id="sym-1916704"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 128 · function

```
MemoryLocation llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 128–130

```
129 Возвращает MemoryLocation(DenseMapInfo<const Value *>::getTombstoneKey(), 0)
```

<a id="sym-1916705"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 131 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const MemoryLocation & Val)
```

AST · строки 131–135

```
132 Возвращает DenseMapInfo<const Value *>::getHashValue(Val.Ptr) ^ DenseMapInfo<uint64_t>::getHashValue(Val.Size) ^ DenseMapInfo<AAMDNodes>::getHashValue(Val.AATags)
```

<a id="sym-1916706"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/MemoryLocation.h, строка 136 · function

```
bool llvm::DenseMapInfo::isEqual(const MemoryLocation & LHS,const MemoryLocation & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 136–138

```
137 Возвращает LHS == RHS
```

<a id="sym-1916707"></a>

## llvm::PHITransAddr::PHITransAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 52 · function

```
llvm::PHITransAddr::PHITransAddr(Value * addr,const DataLayout & DL,AssumptionCache * AC)
```

AST · строки 52–57

```
53 Инициализирует — : Addr(addr), DL(DL), TLI(nullptr), AC(AC)
55 Если (Instruction *I = dyn_cast<Instruction>(Addr))
56   Вызывает InstInputs.push_back(I)
```

<a id="sym-1916708"></a>

## llvm::PHITransAddr::getAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 59 · function

```
Value * llvm::PHITransAddr::getAddr() const
```

AST · строки 59–59

```
59 Возвращает Addr
```

<a id="sym-1916709"></a>

## llvm::PHITransAddr::NeedsPHITranslationFromBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 63 · function

```
bool llvm::PHITransAddr::NeedsPHITranslationFromBlock(BasicBlock * BB) const
```

AST · строки 63–70

```
66 Цикл — for (unsigned i = 0, e = InstInputs.size(); i != e; ++i)
67   Если (InstInputs[i]->getParent() == BB)
68     Возвращает true
69 Возвращает false
```

<a id="sym-1916710"></a>

## llvm::PHITransAddr::IsPotentiallyPHITranslatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 75 · prototype

```
bool llvm::PHITransAddr::IsPotentiallyPHITranslatable() const
```

Комментарий исходника

```
IsPotentiallyPHITranslatable - If this needs PHI translation, return true
if we have some hope of doing it.  This should be used as a filter to
avoid calling PHITranslateValue in hopeless situations.
```

<a id="sym-1916711"></a>

## llvm::PHITransAddr::PHITranslateValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 81 · prototype

```
bool llvm::PHITransAddr::PHITranslateValue(BasicBlock * CurBB,BasicBlock * PredBB,const DominatorTree * DT,bool MustDominate)
```

Комментарий исходника

```
PHITranslateValue - PHI translate the current address up the CFG from
CurBB to Pred, updating our state to reflect any needed changes.  If
'MustDominate' is true, the translated value must dominate
PredBB.  This returns true on failure and sets Addr to null.
```

<a id="sym-1916712"></a>

## llvm::PHITransAddr::PHITranslateWithInsertion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 91 · prototype

```
Value * llvm::PHITransAddr::PHITranslateWithInsertion(BasicBlock * CurBB,BasicBlock * PredBB,const DominatorTree & DT,SmallVectorImpl<Instruction * > & NewInsts)
```

Комментарий исходника

```
PHITranslateWithInsertion - PHI translate this value into the specified
predecessor block, inserting a computation of the value if it is
unavailable.

All newly created instructions are added to the NewInsts list.  This
returns null on failure.
```

<a id="sym-1916713"></a>

## llvm::PHITransAddr::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 95 · prototype

```
void llvm::PHITransAddr::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916714"></a>

## llvm::PHITransAddr::Verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 100 · prototype

```
bool llvm::PHITransAddr::Verify() const
```

Комментарий исходника

```
Verify - Check internal consistency of this data structure.  If the
structure is valid, it returns true.  If invalid, it prints errors and
returns false.
```

<a id="sym-1916715"></a>

## llvm::PHITransAddr::PHITranslateSubExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 102 · prototype

```
Value * llvm::PHITransAddr::PHITranslateSubExpr(Value * V,BasicBlock * CurBB,BasicBlock * PredBB,const DominatorTree * DT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916716"></a>

## llvm::PHITransAddr::InsertPHITranslatedSubExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 110 · prototype

```
Value * llvm::PHITransAddr::InsertPHITranslatedSubExpr(Value * InVal,BasicBlock * CurBB,BasicBlock * PredBB,const DominatorTree & DT,SmallVectorImpl<Instruction * > & NewInsts)
```

Комментарий исходника

```
InsertPHITranslatedSubExpr - Insert a computation of the PHI translated
version of 'V' for the edge PredBB->CurBB into the end of the PredBB
block.  All newly created instructions are added to the NewInsts list.
This returns null on failure.
```

<a id="sym-1916717"></a>

## llvm::PHITransAddr::AddAsInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PHITransAddr.h, строка 115 · function

```
Value * llvm::PHITransAddr::AddAsInput(Value * V)
```

AST · строки 115–120

```
117 Если (Instruction *VI = dyn_cast<Instruction>(V))
118   Вызывает InstInputs.push_back(VI)
119 Возвращает V
```

<a id="sym-1916718"></a>

## llvm::createGlobalsModRefPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 32 · prototype

```
Pass * llvm::createGlobalsModRefPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createGlobalsModRefPass - This pass provides alias and mod/ref info for
global values that do not have their addresses taken.
```

<a id="sym-1916719"></a>

## llvm::createAliasDebugger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 38 · prototype

```
Pass * llvm::createAliasDebugger()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createAliasDebugger - This pass helps debug clients of AA
```

<a id="sym-1916720"></a>

## llvm::createAliasAnalysisCounterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 45 · prototype

```
ModulePass * llvm::createAliasAnalysisCounterPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createAliasAnalysisCounterPass - This pass counts alias queries and how the
alias analysis implementation responds.
```

<a id="sym-1916721"></a>

## llvm::createAAEvalPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 52 · prototype

```
FunctionPass * llvm::createAAEvalPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createAAEvalPass - This pass implements a simple N^2 alias analysis
accuracy evaluator.
```

<a id="sym-1916722"></a>

## llvm::createNoAAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 58 · prototype

```
ImmutablePass * llvm::createNoAAPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createNoAAPass - This pass implements a "I don't know" alias analysis.
```

<a id="sym-1916723"></a>

## llvm::createBasicAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 65 · prototype

```
ImmutablePass * llvm::createBasicAliasAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createBasicAliasAnalysisPass - This pass implements the stateless alias
analysis.
```

<a id="sym-1916724"></a>

## llvm::createCFLAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 72 · prototype

```
ImmutablePass * llvm::createCFLAliasAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createCFLAliasAnalysisPass - This pass implements a set-based approach to
alias analysis.
```

<a id="sym-1916725"></a>

## llvm::createLibCallAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 80 · prototype

```
FunctionPass * llvm::createLibCallAliasAnalysisPass(LibCallInfo * LCI)
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createLibCallAliasAnalysisPass - Create an alias analysis pass that knows
about the semantics of a set of libcalls specified by LCI.  The newly
constructed pass takes ownership of the pointer that is provided.
```

<a id="sym-1916726"></a>

## llvm::createScalarEvolutionAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 87 · prototype

```
FunctionPass * llvm::createScalarEvolutionAliasAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createScalarEvolutionAliasAnalysisPass - This pass implements a simple
alias analysis using ScalarEvolution queries.
```

<a id="sym-1916727"></a>

## llvm::createTypeBasedAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 94 · prototype

```
ImmutablePass * llvm::createTypeBasedAliasAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createTypeBasedAliasAnalysisPass - This pass implements metadata-based
type-based alias analysis.
```

<a id="sym-1916728"></a>

## llvm::createScopedNoAliasAAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 101 · prototype

```
ImmutablePass * llvm::createScopedNoAliasAAPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createScopedNoAliasAAPass - This pass implements metadata-based
scoped noalias analysis.
```

<a id="sym-1916729"></a>

## llvm::createObjCARCAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 108 · prototype

```
ImmutablePass * llvm::createObjCARCAliasAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createObjCARCAliasAnalysisPass - This pass implements ObjC-ARC-based
alias analysis.
```

<a id="sym-1916730"></a>

## llvm::createPAEvalPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 110 · prototype

```
FunctionPass * llvm::createPAEvalPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916731"></a>

## llvm::createLazyValueInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 116 · prototype

```
FunctionPass * llvm::createLazyValueInfoPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createLazyValueInfoPass - This creates an instance of the LazyValueInfo
pass.
```

<a id="sym-1916732"></a>

## llvm::createDependenceAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 123 · prototype

```
FunctionPass * llvm::createDependenceAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createDependenceAnalysisPass - This creates an instance of the
DependenceAnalysis pass.
```

<a id="sym-1916733"></a>

## llvm::createCostModelAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 130 · prototype

```
FunctionPass * llvm::createCostModelAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createCostModelAnalysisPass - This creates an instance of the
CostModelAnalysis pass.
```

<a id="sym-1916734"></a>

## llvm::createDelinearizationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 137 · prototype

```
FunctionPass * llvm::createDelinearizationPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createDelinearizationPass - This pass implements attempts to restore
multidimensional array indices from linearized expressions.
```

<a id="sym-1916735"></a>

## llvm::createDivergenceAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 144 · prototype

```
FunctionPass * llvm::createDivergenceAnalysisPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createDivergenceAnalysisPass - This pass determines which branches in a GPU
program are divergent.
```

<a id="sym-1916736"></a>

## llvm::createInstCountPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 150 · prototype

```
FunctionPass * llvm::createInstCountPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

Minor pass prototypes, allowing us to expose them through bugpoint and
analyze.
```

<a id="sym-1916737"></a>

## llvm::createRegionInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 157 · prototype

```
FunctionPass * llvm::createRegionInfoPass()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createRegionInfoPass - This pass finds all single entry single exit regions
in a function and builds the region hierarchy.
```

<a id="sym-1916738"></a>

## llvm::createModuleDebugInfoPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 160 · prototype

```
ModulePass * llvm::createModuleDebugInfoPrinterPass()
```

Комментарий исходника

```
Print module-level debug info metadata in human-readable form.
```

<a id="sym-1916739"></a>

## llvm::createMemDepPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 167 · prototype

```
FunctionPass * llvm::createMemDepPrinter()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createMemDepPrinter - This pass exhaustively collects all memdep
information and prints it with -analyze.
```

<a id="sym-1916740"></a>

## llvm::createMemDerefPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/Passes.h, строка 174 · prototype

```
FunctionPass * llvm::createMemDerefPrinter()
```

Комментарий исходника

```
===--------------------------------------------------------------------===//

createMemDerefPrinter - This pass collects memory dereferenceability
information and prints it with -analyze.
```

<a id="sym-1916741"></a>

## llvm::PostDominatorTree::PostDominatorTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 28 · function

```
llvm::PostDominatorTree::PostDominatorTree()
```

AST · строки 28–31

```
28 Инициализирует — : FunctionPass(ID)
29 Вызывает initializePostDominatorTreePass(*PassRegistry::getPassRegistry())
30 Записывает в DT значение new DominatorTreeBase<BasicBlock>(true)
```

<a id="sym-1916742"></a>

## llvm::PostDominatorTree::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 35 · prototype

```
bool llvm::PostDominatorTree::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916743"></a>

## llvm::PostDominatorTree::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 37 · function

```
void llvm::PostDominatorTree::getAnalysisUsage(AnalysisUsage & AU) const
```

Передаёт управление AU.setPreservesAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает AU.setPreservesAll()
```

<a id="sym-1916744"></a>

## llvm::PostDominatorTree::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 41 · function

```
const std::vector<BasicBlock * > & llvm::PostDominatorTree::getRoots() const
```

Возвращает результат DT->getRoots без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–43

```
42 Возвращает DT->getRoots()
```

<a id="sym-1916745"></a>

## llvm::PostDominatorTree::getRootNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 45 · function

```
DomTreeNode * llvm::PostDominatorTree::getRootNode() const
```

Возвращает результат DT->getRootNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает DT->getRootNode()
```

<a id="sym-1916746"></a>

## llvm::PostDominatorTree::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 49 · function

```
DomTreeNode * llvm::PostDominatorTree::operator [](BasicBlock * BB) const
```

Возвращает результат DT->getNode с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает DT->getNode(BB)
```

<a id="sym-1916747"></a>

## llvm::PostDominatorTree::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 53 · function

```
DomTreeNode * llvm::PostDominatorTree::getNode(BasicBlock * BB) const
```

Возвращает результат DT->getNode с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает DT->getNode(BB)
```

<a id="sym-1916748"></a>

## llvm::PostDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 57 · function

```
bool llvm::PostDominatorTree::dominates(DomTreeNode * A,DomTreeNode * B) const
```

Возвращает результат DT->dominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает DT->dominates(A, B)
```

<a id="sym-1916749"></a>

## llvm::PostDominatorTree::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 61 · function

```
bool llvm::PostDominatorTree::dominates(const BasicBlock * A,const BasicBlock * B) const
```

Возвращает результат DT->dominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает DT->dominates(A, B)
```

<a id="sym-1916750"></a>

## llvm::PostDominatorTree::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 65 · function

```
bool llvm::PostDominatorTree::properlyDominates(const DomTreeNode * A,DomTreeNode * B) const
```

Возвращает результат DT->properlyDominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает DT->properlyDominates(A, B)
```

<a id="sym-1916751"></a>

## llvm::PostDominatorTree::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 69 · function

```
bool llvm::PostDominatorTree::properlyDominates(BasicBlock * A,BasicBlock * B) const
```

Возвращает результат DT->properlyDominates с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает DT->properlyDominates(A, B)
```

<a id="sym-1916752"></a>

## llvm::PostDominatorTree::findNearestCommonDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 73 · function

```
BasicBlock * llvm::PostDominatorTree::findNearestCommonDominator(BasicBlock * A,BasicBlock * B)
```

Возвращает результат DT->findNearestCommonDominator с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает DT->findNearestCommonDominator(A, B)
```

<a id="sym-1916753"></a>

## llvm::PostDominatorTree::findNearestCommonDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 77 · function

```
const BasicBlock * llvm::PostDominatorTree::findNearestCommonDominator(const BasicBlock * A,const BasicBlock * B)
```

Возвращает результат DT->findNearestCommonDominator с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает DT->findNearestCommonDominator(A, B)
```

<a id="sym-1916754"></a>

## llvm::PostDominatorTree::getDescendants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 83 · function

```
void llvm::PostDominatorTree::getDescendants(BasicBlock * R,SmallVectorImpl<BasicBlock * > & Result) const
```

Передаёт управление DT->getDescendants с аргументами R, Result. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает DT->getDescendants(R, Result)
```

<a id="sym-1916755"></a>

## llvm::PostDominatorTree::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 88 · function

```
void llvm::PostDominatorTree::releaseMemory()
```

Передаёт управление DT->releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–90

```
89 Вызывает DT->releaseMemory()
```

<a id="sym-1916756"></a>

## llvm::PostDominatorTree::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 92 · prototype

```
void llvm::PostDominatorTree::print(raw_ostream & OS,const Module *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916757"></a>

## llvm::createPostDomTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 95 · prototype

```
FunctionPass * llvm::createPostDomTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916758"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 99 · function

```
NodeType * llvm::GraphTraits::getEntryNode(PostDominatorTree * DT)
```

Возвращает результат DT->getRootNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает DT->getRootNode()
```

<a id="sym-1916759"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 103 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(PostDominatorTree * N)
```

AST · строки 103–108

```
104 Если (getEntryNode(N))
105   Возвращает df_begin(getEntryNode(N))
106 Иначе
107   Возвращает df_end(getEntryNode(N))
```

<a id="sym-1916760"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PostDominators.h, строка 110 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(PostDominatorTree * N)
```

AST · строки 110–112

```
111 Возвращает df_end(getEntryNode(N))
```

<a id="sym-1916761"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::PtrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 51 · function

```
llvm::detail::PtrUseVisitorBase::PtrInfo::PtrInfo()
```

AST · строки 51–51

```
51 Инициализирует — : AbortedInfo(nullptr, false), EscapedInfo(nullptr, false)
51 Пустое тело функции.
```

<a id="sym-1916762"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 54 · function

```
void llvm::detail::PtrUseVisitorBase::PtrInfo::reset()
```

AST · строки 54–59

```
55 Вызывает AbortedInfo.setPointer(nullptr)
56 Вызывает AbortedInfo.setInt(false)
57 Вызывает EscapedInfo.setPointer(nullptr)
58 Вызывает EscapedInfo.setInt(false)
```

<a id="sym-1916763"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::isAborted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 62 · function

```
bool llvm::detail::PtrUseVisitorBase::PtrInfo::isAborted() const
```

Возвращает результат AbortedInfo.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает AbortedInfo.getInt()
```

<a id="sym-1916764"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::isEscaped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 65 · function

```
bool llvm::detail::PtrUseVisitorBase::PtrInfo::isEscaped() const
```

Возвращает результат EscapedInfo.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает EscapedInfo.getInt()
```

<a id="sym-1916765"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::getAbortingInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 70 · function

```
Instruction * llvm::detail::PtrUseVisitorBase::PtrInfo::getAbortingInst() const
```

Возвращает результат AbortedInfo.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает AbortedInfo.getPointer()
```

<a id="sym-1916766"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::getEscapingInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 75 · function

```
Instruction * llvm::detail::PtrUseVisitorBase::PtrInfo::getEscapingInst() const
```

Возвращает результат EscapedInfo.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает EscapedInfo.getPointer()
```

<a id="sym-1916767"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::setAborted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 79 · function

```
void llvm::detail::PtrUseVisitorBase::PtrInfo::setAborted(Instruction * I=nullptr)
```

AST · строки 79–82

```
80 Вызывает AbortedInfo.setInt(true)
81 Вызывает AbortedInfo.setPointer(I)
```

<a id="sym-1916768"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::setEscaped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 86 · function

```
void llvm::detail::PtrUseVisitorBase::PtrInfo::setEscaped(Instruction * I=nullptr)
```

AST · строки 86–89

```
87 Вызывает EscapedInfo.setInt(true)
88 Вызывает EscapedInfo.setPointer(I)
```

<a id="sym-1916769"></a>

## llvm::detail::PtrUseVisitorBase::PtrInfo::setEscapedAndAborted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 95 · function

```
void llvm::detail::PtrUseVisitorBase::PtrInfo::setEscapedAndAborted(Instruction * I=nullptr)
```

AST · строки 95–98

```
96 Вызывает setEscaped(I)
97 Вызывает setAborted(I)
```

<a id="sym-1916770"></a>

## llvm::detail::PtrUseVisitorBase::PtrUseVisitorBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 151 · function

```
llvm::detail::PtrUseVisitorBase::PtrUseVisitorBase(const DataLayout & DL)
```

AST · строки 151–151

```
151 Инициализирует — : DL(DL)
151 Пустое тело функции.
```

<a id="sym-1916771"></a>

## llvm::detail::PtrUseVisitorBase::enqueueUsers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 157 · prototype

```
void llvm::detail::PtrUseVisitorBase::enqueueUsers(Instruction & I)
```

Комментарий исходника

```
\brief Enqueue the users of this instruction in the visit worklist.

This will visit the users with the same offset of the current visit
(including an unknown offset if that is the current state).
```

<a id="sym-1916772"></a>

## llvm::detail::PtrUseVisitorBase::adjustOffsetForGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 163 · prototype

```
bool llvm::detail::PtrUseVisitorBase::adjustOffsetForGEP(GetElementPtrInst & GEPI)
```

Комментарий исходника

```
\brief Walk the operands of a GEP and adjust the offset as appropriate.

This routine does the heavy lifting of the pointer walk by computing
offsets and looking through GEPs.
```

<a id="sym-1916773"></a>

## llvm::PtrUseVisitor::PtrUseVisitor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 199 · function

```
llvm::PtrUseVisitor::PtrUseVisitor(const DataLayout & DL)
```

AST · строки 199–199

```
199 Инициализирует — : PtrUseVisitorBase(DL)
199 Пустое тело функции.
```

<a id="sym-1916774"></a>

## llvm::PtrUseVisitor::visitPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 203 · function

```
PtrInfo llvm::PtrUseVisitor::visitPtr(Instruction & I)
```

AST · строки 203–230

```
207 Вызывает assert(I.getType()->isPointerTy())
208 Объявляет — IntegerType *IntPtrTy = cast<IntegerType>(DL.getIntPtrType(I.getType()));
209 Записывает в IsOffsetKnown значение true
210 Записывает в Offset значение APInt(IntPtrTy->getBitWidth(), 0)
211 Вызывает PI.reset()
214 Вызывает enqueueUsers(I)
217 Цикл с условием — while (!Worklist.empty())
218   Объявляет — UseToVisit ToVisit = Worklist.pop_back_val();
219   Записывает в U значение ToVisit.UseAndIsOffsetKnown.getPointer()
220   Записывает в IsOffsetKnown значение ToVisit.UseAndIsOffsetKnown.getInt()
221   Если (IsOffsetKnown)
222     Записывает в Offset значение std::move(ToVisit.Offset)
224   Объявляет — Instruction *I = cast<Instruction>(U->getUser());
225   Вызывает static_cast<DerivedT*>(this)->visit(I)
226   Если (PI.isAborted())
227     Выходит из ближайшего цикла или switch — break;
229 Возвращает PI
```

<a id="sym-1916775"></a>

## llvm::PtrUseVisitor::visitStoreInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 233 · function

```
void llvm::PtrUseVisitor::visitStoreInst(StoreInst & SI)
```

AST · строки 233–236

```
234 Если (SI.getValueOperand() == U->get())
235   Вызывает PI.setEscaped(&SI)
```

<a id="sym-1916776"></a>

## llvm::PtrUseVisitor::visitBitCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 238 · function

```
void llvm::PtrUseVisitor::visitBitCastInst(BitCastInst & BC)
```

Передаёт управление enqueueUsers с аргументами BC. Сам вызов записан как отдельная инструкция.

AST · строки 238–240

```
239 Вызывает enqueueUsers(BC)
```

<a id="sym-1916777"></a>

## llvm::PtrUseVisitor::visitPtrToIntInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 242 · function

```
void llvm::PtrUseVisitor::visitPtrToIntInst(PtrToIntInst & I)
```

Передаёт управление PI.setEscaped с аргументами &I. Сам вызов записан как отдельная инструкция.

AST · строки 242–244

```
243 Вызывает PI.setEscaped(&I)
```

<a id="sym-1916778"></a>

## llvm::PtrUseVisitor::visitGetElementPtrInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 246 · function

```
void llvm::PtrUseVisitor::visitGetElementPtrInst(GetElementPtrInst & GEPI)
```

AST · строки 246–258

```
247 Если (GEPI.use_empty())
248   Завершает вызов без значения
251 Если (!adjustOffsetForGEP(GEPI))
252   Записывает в IsOffsetKnown значение false
253   Записывает в Offset значение APInt()
257 Вызывает enqueueUsers(GEPI)
```

<a id="sym-1916779"></a>

## llvm::PtrUseVisitor::visitDbgInfoIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 262 · function

```
void llvm::PtrUseVisitor::visitDbgInfoIntrinsic(DbgInfoIntrinsic & I)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1916780"></a>

## llvm::PtrUseVisitor::visitMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 263 · function

```
void llvm::PtrUseVisitor::visitMemIntrinsic(MemIntrinsic & I)
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1916781"></a>

## llvm::PtrUseVisitor::visitIntrinsicInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 264 · function

```
void llvm::PtrUseVisitor::visitIntrinsicInst(IntrinsicInst & II)
```

AST · строки 264–273

```
265 Выбор ветви — switch (II.getIntrinsicID())
266   Ветка default
267     Возвращает Base::visitIntrinsicInst(II)
269   Ветка Intrinsic::lifetime_start
270   Ветка Intrinsic::lifetime_end
271     Завершает вызов без значения
```

<a id="sym-1916782"></a>

## llvm::PtrUseVisitor::visitCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/PtrUseVisitor.h, строка 277 · function

```
void llvm::PtrUseVisitor::visitCallSite(CallSite CS)
```

AST · строки 277–280

```
278 Вызывает PI.setEscaped(CS.getInstruction())
279 Вызывает Base::visitCallSite(CS)
```

<a id="sym-1916783"></a>

## llvm::createReducibilityAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ReducibilityAnalysis.h, строка 28 · prototype

```
llvm::FunctionPass * llvm::createReducibilityAnalysisPass(IrreducibilityAction Action=IrreducibilityAction::ThrowException)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916784"></a>

## llvm::initializeReducibilityAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ReducibilityAnalysis.h, строка 31 · prototype

```
void llvm::initializeReducibilityAnalysisPass(llvm::PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916785"></a>

## llvm::IsReducible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ReducibilityAnalysis.h, строка 33 · prototype

```
bool llvm::IsReducible(const llvm::Module & M,IrreducibilityAction Action=IrreducibilityAction::ThrowException)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916786"></a>

## llvm::IsReducible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ReducibilityAnalysis.h, строка 36 · prototype

```
bool llvm::IsReducible(const llvm::Function & F,IrreducibilityAction Action=IrreducibilityAction::ThrowException)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916787"></a>

## llvm::RegionTraits::getNumSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 92 · function

```
unsigned llvm::RegionTraits::getNumSuccessors(BasicBlock * BB)
```

AST · строки 92–94

```
93 Возвращает BB->getTerminator()->getNumSuccessors()
```

<a id="sym-1916788"></a>

## llvm::RegionNodeBase::RegionNodeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 118 · prototype

```
llvm::RegionNodeBase::RegionNodeBase(const RegionNodeBase &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916789"></a>

## llvm::RegionNodeBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 119 · prototype

```
const RegionNodeBase & llvm::RegionNodeBase::operator =(const RegionNodeBase &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916790"></a>

## llvm::RegionNodeBase::RegionNodeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 146 · function

```
llvm::RegionNodeBase::RegionNodeBase(RegionT * Parent,BlockT * Entry,bool isSubRegion=false)
```

AST · строки 146–148

```
148 Инициализирует — : entry(Entry, isSubRegion), parent(Parent)
148 Пустое тело функции.
```

<a id="sym-1916791"></a>

## llvm::RegionNodeBase::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 159 · function

```
RegionT * llvm::RegionNodeBase::getParent() const
```

AST · строки 159–159

```
159 Возвращает parent
```

<a id="sym-1916792"></a>

## llvm::RegionNodeBase::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 167 · function

```
BlockT * llvm::RegionNodeBase::getEntry() const
```

Возвращает результат entry.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает entry.getPointer()
```

<a id="sym-1916793"></a>

## llvm::RegionNodeBase::getNodeAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 175 · prototype

```
T * llvm::RegionNodeBase::getNodeAs() const
```

Комментарий исходника

```
@brief Get the content of this RegionNode.

This can be either a BasicBlock or a subregion. Before calling getNodeAs()
check the type of the content with the isSubRegion() function call.

@return The content of this RegionNode.
```

<a id="sym-1916794"></a>

## llvm::RegionNodeBase::isSubRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 181 · function

```
bool llvm::RegionNodeBase::isSubRegion() const
```

Возвращает результат entry.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает entry.getInt()
```

<a id="sym-1916795"></a>

## llvm::RegionBase::RegionBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 264 · prototype

```
llvm::RegionBase::RegionBase(const RegionBase &)
```

Явное объявление · строки 264–264

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916796"></a>

## llvm::RegionBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 265 · prototype

```
const RegionBase & llvm::RegionBase::operator =(const RegionBase &)
```

Явное объявление · строки 265–265

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916797"></a>

## llvm::RegionBase::verifyBBInRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 287 · prototype

```
void llvm::RegionBase::verifyBBInRegion(BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916918)

Комментарий исходника

```
verifyBBInRegion - Check if a BB is in this Region. This check also works
if the region is incorrectly built. (EXPENSIVE!)
```

<a id="sym-1916798"></a>

## llvm::RegionBase::verifyWalk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 292 · prototype

```
void llvm::RegionBase::verifyWalk(BlockT * BB,std::set<BlockT * > * visitedBB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916919)

Комментарий исходника

```
verifyWalk - Walk over all the BBs of the region starting from BB and
verify that all reachable basic blocks are elements of the region.
(EXPENSIVE!)
```

<a id="sym-1916799"></a>

## llvm::RegionBase::verifyRegionNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 296 · prototype

```
void llvm::RegionBase::verifyRegionNest() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916921)

Комментарий исходника

```
verifyRegionNest - Verify if the region and its children are valid
regions (EXPENSIVE!)
```

<a id="sym-1916800"></a>

## llvm::RegionBase::RegionBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 307 · prototype

```
llvm::RegionBase::RegionBase(BlockT * Entry,BlockT * Exit,RegionInfoT * RI,DomTreeT * DT,RegionT * Parent=nullptr)
```

Комментарий исходника

```
@brief Create a new region.

@param Entry  The entry basic block of the region.
@param Exit   The exit basic block of the region.
@param RI     The region info object that is managing this region.
@param DT     The dominator tree of the current function.
@param Parent The surrounding region or NULL if this is a top level
region.
```

<a id="sym-1916801"></a>

## llvm::RegionBase::~RegionBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 311 · prototype

```
llvm::RegionBase::~RegionBase()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916905)

Комментарий исходника

```
Delete the Region and all its subregions.
```

<a id="sym-1916802"></a>

## llvm::RegionBase::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 315 · function

```
BlockT * llvm::RegionBase::getEntry() const
```

AST · строки 315–317

```
316 Возвращает RegionNodeBase<Tr>::getEntry()
```

<a id="sym-1916803"></a>

## llvm::RegionBase::replaceEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 323 · prototype

```
void llvm::RegionBase::replaceEntry(BlockT * BB)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916906)

Комментарий исходника

```
@brief Replace the entry basic block of the region with the new basic
block.

@param BB  The new entry basic block of the region.
```

<a id="sym-1916804"></a>

## llvm::RegionBase::replaceExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 329 · prototype

```
void llvm::RegionBase::replaceExit(BlockT * BB)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916907)

Комментарий исходника

```
@brief Replace the exit basic block of the region with the new basic
block.

@param BB  The new exit basic block of the region.
```

<a id="sym-1916805"></a>

## llvm::RegionBase::replaceEntryRecursive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 338 · prototype

```
void llvm::RegionBase::replaceEntryRecursive(BlockT * NewEntry)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916908)

Комментарий исходника

```
@brief Recursively replace the entry basic block of the region.

This function replaces the entry basic block with a new basic block. It
also updates all child regions that have the same entry basic block as
this region.

@param NewEntry The new entry basic block.
```

<a id="sym-1916806"></a>

## llvm::RegionBase::replaceExitRecursive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 347 · prototype

```
void llvm::RegionBase::replaceExitRecursive(BlockT * NewExit)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916909)

Комментарий исходника

```
@brief Recursively replace the exit basic block of the region.

This function replaces the exit basic block with a new basic block. It
also updates all child regions that have the same exit basic block as
this region.

@param NewExit The new exit basic block.
```

<a id="sym-1916807"></a>

## llvm::RegionBase::getExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 352 · function

```
BlockT * llvm::RegionBase::getExit() const
```

AST · строки 352–352

```
352 Возвращает exit
```

<a id="sym-1916808"></a>

## llvm::RegionBase::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 357 · function

```
RegionT * llvm::RegionBase::getParent() const
```

AST · строки 357–359

```
358 Возвращает RegionNodeBase<Tr>::getParent()
```

<a id="sym-1916809"></a>

## llvm::RegionBase::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 363 · function

```
RegionNodeT * llvm::RegionBase::getNode() const
```

AST · строки 363–366

```
364 Возвращает const_cast<RegionNodeT *>( reinterpret_cast<const RegionNodeT *>(this))
```

<a id="sym-1916810"></a>

## llvm::RegionBase::getDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 373 · prototype

```
unsigned llvm::RegionBase::getDepth() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916934)

Комментарий исходника

```
@brief Get the nesting level of this Region.

An toplevel Region has depth 0.

@return The depth of the region.
```

<a id="sym-1916811"></a>

## llvm::RegionBase::isTopLevelRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 378 · function

```
bool llvm::RegionBase::isTopLevelRegion() const
```

Результат определяет оператор == для левого операнда exit и правого операнда nullptr.

AST · строки 378–378

```
378 Возвращает exit == nullptr
```

<a id="sym-1916812"></a>

## llvm::RegionBase::getExpandedRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 386 · prototype

```
RegionT * llvm::RegionBase::getExpandedRegion() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916935)

Комментарий исходника

```
@brief Return a new (non-canonical) region, that is obtained by joining
this region with its predecessors.

@return A region also starting at getEntry(), but reaching to the next
basic block that forms with getEntry() a (non-canonical) region.
NULL if such a basic block does not exist.
```

<a id="sym-1916813"></a>

## llvm::RegionBase::getEnteringBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 393 · prototype

```
BlockT * llvm::RegionBase::getEnteringBlock() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916914)

Комментарий исходника

```
@brief Return the first block of this region's single entry edge,
if existing.

@return The BasicBlock starting this region's single entry edge,
else NULL.
```

<a id="sym-1916814"></a>

## llvm::RegionBase::getExitingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 400 · prototype

```
BlockT * llvm::RegionBase::getExitingBlock() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916915)

Комментарий исходника

```
@brief Return the first block of this region's single exit edge,
if existing.

@return The BasicBlock starting this region's single exit edge,
else NULL.
```

<a id="sym-1916815"></a>

## llvm::RegionBase::isSimple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 407 · prototype

```
bool llvm::RegionBase::isSimple() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916916)

Комментарий исходника

```
@brief Is this a simple region?

A region is simple if it has exactly one exit and one entry edge.

@return True if the Region is simple.
```

<a id="sym-1916816"></a>

## llvm::RegionBase::getNameStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 411 · prototype

```
std::string llvm::RegionBase::getNameStr() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916917)

Комментарий исходника

```
@brief Returns the name of the Region.
@return The Name of the Region.
```

<a id="sym-1916817"></a>

## llvm::RegionBase::getRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 414 · function

```
RegionInfoT * llvm::RegionBase::getRegionInfo() const
```

AST · строки 414–414

```
414 Возвращает RI
```

<a id="sym-1916818"></a>

## llvm::RegionBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 424 · prototype

```
void llvm::RegionBase::print(raw_ostream & OS,bool printTree=true,unsigned level=0,PrintStyle Style=PrintNone) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916936)

Комментарий исходника

```
@brief Print the region.

@param OS The output stream the Region is printed to.
@param printTree Print also the tree of subregions.
@param level The indentation level used for printing.
```

<a id="sym-1916819"></a>

## llvm::RegionBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 429 · prototype

```
void llvm::RegionBase::dump() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916937)

Комментарий исходника

```
@brief Print the region to stderr.
```

<a id="sym-1916820"></a>

## llvm::RegionBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 436 · prototype

```
bool llvm::RegionBase::contains(const BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916910)

Комментарий исходника

```
@brief Check if the region contains a BasicBlock.

@param BB The BasicBlock that might be contained in this Region.
@return True if the block is contained in the region otherwise false.
```

<a id="sym-1916821"></a>

## llvm::RegionBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 442 · function

```
bool llvm::RegionBase::contains(const RegionT * SubRegion) const
```

AST · строки 442–450

```
444 Если (!getExit())
445   Возвращает true
447 Возвращает contains(SubRegion->getEntry()) && (contains(SubRegion->getExit()) || SubRegion->getExit() == getExit())
```

<a id="sym-1916822"></a>

## llvm::RegionBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 457 · function

```
bool llvm::RegionBase::contains(const InstT * Inst) const
```

AST · строки 457–457

```
457 Возвращает contains(Inst->getParent())
```

<a id="sym-1916823"></a>

## llvm::RegionBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 466 · prototype

```
bool llvm::RegionBase::contains(const LoopT * L) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916911)

Комментарий исходника

```
@brief Check if the region contains a loop.

@param L The loop that might be contained in this region.
@return True if the loop is contained in the region otherwise false.
In case a NULL pointer is passed to this function the result
is false, except for the region that describes the whole function.
In that case true is returned.
```

<a id="sym-1916824"></a>

## llvm::RegionBase::outermostLoopInRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 476 · prototype

```
LoopT * llvm::RegionBase::outermostLoopInRegion(LoopT * L) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916912)

Комментарий исходника

```
@brief Get the outermost loop in the region that contains a loop.

Find for a Loop L the outermost loop OuterL that is a parent loop of L
and is itself contained in the region.

@param L The loop the lookup is started.
@return The outermost loop in the region, NULL if such a loop does not
exist or if the region describes the whole function.
```

<a id="sym-1916825"></a>

## llvm::RegionBase::outermostLoopInRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 487 · prototype

```
LoopT * llvm::RegionBase::outermostLoopInRegion(LoopInfoT * LI,BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916913)

Комментарий исходника

```
@brief Get the outermost loop in the region that contains a basic block.

Find for a basic block BB the outermost loop L that contains BB and is
itself contained in the region.

@param LI A pointer to a LoopInfo analysis.
@param BB The basic block surrounded by the loop.
@return The outermost loop in the region, NULL if such a loop does not
exist or if the region describes the whole function.
```

<a id="sym-1916826"></a>

## llvm::RegionBase::getSubRegionNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 493 · prototype

```
RegionT * llvm::RegionBase::getSubRegionNode(BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916926)

Комментарий исходника

```
@brief Get the subregion that starts at a BasicBlock

@param BB The BasicBlock the subregion should start.
@return The Subregion if available, otherwise NULL.
```

<a id="sym-1916827"></a>

## llvm::RegionBase::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 501 · prototype

```
RegionNodeT * llvm::RegionBase::getNode(BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916928)

Комментарий исходника

```
@brief Get the RegionNode for a BasicBlock

@param BB The BasicBlock at which the RegionNode should start.
@return If available, the RegionNode that represents the subregion
starting at BB. If no subregion starts at BB, the RegionNode
representing BB.
```

<a id="sym-1916828"></a>

## llvm::RegionBase::getBBNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 507 · prototype

```
RegionNodeT * llvm::RegionBase::getBBNode(BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916927)

Комментарий исходника

```
@brief Get the BasicBlock RegionNode for a BasicBlock

@param BB The BasicBlock for which the RegionNode is requested.
@return The RegionNode representing the BB.
```

<a id="sym-1916829"></a>

## llvm::RegionBase::addSubRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 514 · prototype

```
void llvm::RegionBase::addSubRegion(RegionT * SubRegion,bool moveChildren=false)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916930)

Комментарий исходника

```
@brief Add a new subregion to this Region.

@param SubRegion The new subregion that will be added.
@param moveChildren Move the children of this region, that are also
contained in SubRegion into SubRegion.
```

<a id="sym-1916830"></a>

## llvm::RegionBase::removeSubRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 521 · prototype

```
RegionT * llvm::RegionBase::removeSubRegion(RegionT * SubRegion)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916932)

Комментарий исходника

```
@brief Remove a subregion from this Region.

The subregion is not deleted, as it will probably be inserted into another
region.
@param SubRegion The SubRegion that will be removed.
```

<a id="sym-1916831"></a>

## llvm::RegionBase::transferChildrenTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 526 · prototype

```
void llvm::RegionBase::transferChildrenTo(RegionT * To)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916929)

Комментарий исходника

```
@brief Move all direct child nodes of this Region to another Region.

@param To The Region the child nodes will be transferred to.
```

<a id="sym-1916832"></a>

## llvm::RegionBase::verifyRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 532 · prototype

```
void llvm::RegionBase::verifyRegion() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916920)

Комментарий исходника

```
@brief Verify if the region is a correct region.

Check if this is a correctly build Region. This is an expensive check, as
the complete CFG of the Region will be walked.
```

<a id="sym-1916833"></a>

## llvm::RegionBase::clearNodeCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 539 · prototype

```
void llvm::RegionBase::clearNodeCache()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916938)

Комментарий исходника

```
@brief Clear the cache for BB RegionNodes.

After calling this function the BasicBlock RegionNodes will be stored at
different memory locations. RegionNodes obtained before this function is
called are therefore not comparable to RegionNodes abtained afterwords.
```

<a id="sym-1916834"></a>

## llvm::RegionBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 548 · function

```
iterator llvm::RegionBase::begin()
```

Возвращает результат children.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает children.begin()
```

<a id="sym-1916835"></a>

## llvm::RegionBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 549 · function

```
iterator llvm::RegionBase::end()
```

Возвращает результат children.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает children.end()
```

<a id="sym-1916836"></a>

## llvm::RegionBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 551 · function

```
const_iterator llvm::RegionBase::begin() const
```

Возвращает результат children.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–551

```
551 Возвращает children.begin()
```

<a id="sym-1916837"></a>

## llvm::RegionBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 552 · function

```
const_iterator llvm::RegionBase::end() const
```

Возвращает результат children.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает children.end()
```

<a id="sym-1916838"></a>

## llvm::RegionBase::block_iterator_wrapper::block_iterator_wrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 573 · function

```
llvm::RegionBase::block_iterator_wrapper::block_iterator_wrapper(pointer Entry,pointer Exit)
```

AST · строки 573–579

```
574 Инициализирует — : super(df_begin(Entry))
578 Вызывает super::Visited.insert(Exit)
```

<a id="sym-1916839"></a>

## llvm::RegionBase::block_iterator_wrapper::block_iterator_wrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 582 · function

```
llvm::RegionBase::block_iterator_wrapper::block_iterator_wrapper()
```

AST · строки 582–582

```
582 Инициализирует — : super(df_end<pointer>((BlockT *)nullptr))
582 Пустое тело функции.
```

<a id="sym-1916840"></a>

## llvm::RegionBase::block_iterator_wrapper::block_iterator_wrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 584 · function

```
llvm::RegionBase::block_iterator_wrapper::block_iterator_wrapper(super I)
```

AST · строки 584–584

```
584 Инициализирует — : super(I)
584 Пустое тело функции.
```

<a id="sym-1916841"></a>

## llvm::RegionBase::block_iterator_wrapper::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 589 · function

```
BlockT * llvm::RegionBase::block_iterator_wrapper::operator *() const
```

AST · строки 589–591

```
590 Возвращает const_cast<BlockT *>(super::operator*())
```

<a id="sym-1916842"></a>

## llvm::RegionBase::block_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 597 · function

```
block_iterator llvm::RegionBase::block_begin()
```

AST · строки 597–597

```
597 Возвращает block_iterator(getEntry(), getExit())
```

<a id="sym-1916843"></a>

## llvm::RegionBase::block_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 599 · function

```
block_iterator llvm::RegionBase::block_end()
```

Возвращает результат block_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–599

```
599 Возвращает block_iterator()
```

<a id="sym-1916844"></a>

## llvm::RegionBase::block_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 601 · function

```
const_block_iterator llvm::RegionBase::block_begin() const
```

AST · строки 601–603

```
602 Возвращает const_block_iterator(getEntry(), getExit())
```

<a id="sym-1916845"></a>

## llvm::RegionBase::block_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 604 · function

```
const_block_iterator llvm::RegionBase::block_end() const
```

Возвращает результат const_block_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает const_block_iterator()
```

<a id="sym-1916846"></a>

## llvm::RegionBase::blocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 610 · function

```
block_range llvm::RegionBase::blocks()
```

AST · строки 610–612

```
611 Возвращает block_range(block_begin(), block_end())
```

<a id="sym-1916847"></a>

## llvm::RegionBase::blocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 617 · function

```
const_block_range llvm::RegionBase::blocks() const
```

AST · строки 617–619

```
618 Возвращает const_block_range(block_begin(), block_end())
```

<a id="sym-1916848"></a>

## llvm::RegionBase::element_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 635 · prototype

```
element_iterator llvm::RegionBase::element_begin()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916922)

<a id="sym-1916849"></a>

## llvm::RegionBase::element_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 636 · prototype

```
element_iterator llvm::RegionBase::element_end()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916923)

<a id="sym-1916850"></a>

## llvm::RegionBase::element_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 638 · prototype

```
const_element_iterator llvm::RegionBase::element_begin() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916924)

<a id="sym-1916851"></a>

## llvm::RegionBase::element_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 639 · prototype

```
const_element_iterator llvm::RegionBase::element_end() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916925)

<a id="sym-1916852"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 645 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const RegionNodeBase<Tr> & Node)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916903)

Комментарий исходника

```
Print a RegionNode.
```

<a id="sym-1916853"></a>

## llvm::RegionInfoBase::RegionInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 674 · prototype

```
llvm::RegionInfoBase::RegionInfoBase()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916939)

<a id="sym-1916854"></a>

## llvm::RegionInfoBase::~RegionInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 675 · prototype

```
llvm::RegionInfoBase::~RegionInfoBase()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916940)

<a id="sym-1916855"></a>

## llvm::RegionInfoBase::RegionInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 677 · prototype

```
llvm::RegionInfoBase::RegionInfoBase(const RegionInfoBase &)
```

Явное объявление · строки 677–677

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1916856"></a>

## llvm::RegionInfoBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 678 · prototype

```
const RegionInfoBase & llvm::RegionInfoBase::operator =(const RegionInfoBase &)
```

Явное объявление · строки 678–678

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1916857"></a>

## llvm::RegionInfoBase::isCommonDomFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 694 · prototype

```
bool llvm::RegionInfoBase::isCommonDomFrontier(BlockT * BB,BlockT * entry,BlockT * exit) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916941)

Комментарий исходника

```
isCommonDomFrontier - Returns true if BB is in the dominance frontier of
entry, because it was inherited from exit. In the other case there is an
edge going from entry to BB without passing exit.
```

<a id="sym-1916858"></a>

## llvm::RegionInfoBase::isRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 698 · prototype

```
bool llvm::RegionInfoBase::isRegion(BlockT * entry,BlockT * exit) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916942)

Комментарий исходника

```
isRegion - Check if entry and exit surround a valid region, based on
dominance tree and dominance frontier.
```

<a id="sym-1916859"></a>

## llvm::RegionInfoBase::insertShortCut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 702 · prototype

```
void llvm::RegionInfoBase::insertShortCut(BlockT * entry,BlockT * exit,BBtoBBMap * ShortCut) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916943)

Комментарий исходника

```
insertShortCut - Saves a shortcut pointing from entry to exit.
This function may extend this shortcut if possible.
```

<a id="sym-1916860"></a>

## llvm::RegionInfoBase::getNextPostDom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 706 · prototype

```
DomTreeNodeT * llvm::RegionInfoBase::getNextPostDom(DomTreeNodeT * N,BBtoBBMap * ShortCut) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916944)

Комментарий исходника

```
getNextPostDom - Returns the next BB that postdominates N, while skipping
all post dominators that cannot finish a canonical region.
```

<a id="sym-1916861"></a>

## llvm::RegionInfoBase::isTrivialRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 709 · prototype

```
bool llvm::RegionInfoBase::isTrivialRegion(BlockT * entry,BlockT * exit) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916945)

Комментарий исходника

```
isTrivialRegion - A region is trivial, if it contains only one BB.
```

<a id="sym-1916862"></a>

## llvm::RegionInfoBase::createRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 712 · prototype

```
RegionT * llvm::RegionInfoBase::createRegion(BlockT * entry,BlockT * exit)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916946)

Комментарий исходника

```
createRegion - Creates a single entry single exit region.
```

<a id="sym-1916863"></a>

## llvm::RegionInfoBase::findRegionsWithEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 715 · prototype

```
void llvm::RegionInfoBase::findRegionsWithEntry(BlockT * entry,BBtoBBMap * ShortCut)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916947)

Комментарий исходника

```
findRegionsWithEntry - Detect all regions starting with bb 'entry'.
```

<a id="sym-1916864"></a>

## llvm::RegionInfoBase::scanForRegions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 718 · prototype

```
void llvm::RegionInfoBase::scanForRegions(FuncT & F,BBtoBBMap * ShortCut)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916948)

Комментарий исходника

```
scanForRegions - Detects regions in F.
```

<a id="sym-1916865"></a>

## llvm::RegionInfoBase::getTopMostParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 721 · prototype

```
RegionT * llvm::RegionInfoBase::getTopMostParent(RegionT * region)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916949)

Комментарий исходника

```
getTopMostParent - Get the top most parent with the same entry block.
```

<a id="sym-1916866"></a>

## llvm::RegionInfoBase::buildRegionsTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 724 · prototype

```
void llvm::RegionInfoBase::buildRegionsTree(DomTreeNodeT * N,RegionT * region)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916950)

Комментарий исходника

```
buildRegionsTree - build the region hierarchy after all region detected.
```

<a id="sym-1916867"></a>

## llvm::RegionInfoBase::updateStatistics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 727 · prototype

```
void llvm::RegionInfoBase::updateStatistics(RegionT * R)
```

Явное объявление · строки 727–727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1916868"></a>

## llvm::RegionInfoBase::calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 730 · prototype

```
void llvm::RegionInfoBase::calculate(FuncT & F)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916963)

Комментарий исходника

```
calculate - detect all regions in function and build the region tree.
```

<a id="sym-1916869"></a>

## llvm::RegionInfoBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 736 · prototype

```
void llvm::RegionInfoBase::print(raw_ostream & OS) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916951)

<a id="sym-1916870"></a>

## llvm::RegionInfoBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 738 · prototype

```
void llvm::RegionInfoBase::dump() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916952)

<a id="sym-1916871"></a>

## llvm::RegionInfoBase::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 741 · prototype

```
void llvm::RegionInfoBase::releaseMemory()
```

[Разбор связанной реализации](symbols-1917.md#sym-1916953)

<a id="sym-1916872"></a>

## llvm::RegionInfoBase::getRegionFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 748 · prototype

```
RegionT * llvm::RegionInfoBase::getRegionFor(BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916955)

Комментарий исходника

```
@brief Get the smallest region that contains a BasicBlock.

@param BB The basic block.
@return The smallest region, that contains BB or NULL, if there is no
region containing BB.
```

<a id="sym-1916873"></a>

## llvm::RegionInfoBase::setRegionFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 754 · prototype

```
void llvm::RegionInfoBase::setRegionFor(BlockT * BB,RegionT * R)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916956)

Комментарий исходника

```
@brief  Set the smallest region that surrounds a basic block.

@param BB The basic block surrounded by a region.
@param R The smallest region that surrounds BB.
```

<a id="sym-1916874"></a>

## llvm::RegionInfoBase::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 761 · prototype

```
RegionT * llvm::RegionInfoBase::operator [](BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916957)

Комментарий исходника

```
@brief A shortcut for getRegionFor().

@param BB The basic block.
@return The smallest region, that contains BB or NULL, if there is no
region containing BB.
```

<a id="sym-1916875"></a>

## llvm::RegionInfoBase::getMaxRegionExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 767 · prototype

```
BlockT * llvm::RegionInfoBase::getMaxRegionExit(BlockT * BB) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916958)

Комментарий исходника

```
@brief Return the exit of the maximal refined region, that starts at a
BasicBlock.

@param BB The BasicBlock the refined region starts.
```

<a id="sym-1916876"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 774 · prototype

```
RegionT * llvm::RegionInfoBase::getCommonRegion(RegionT * A,RegionT * B) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916959)

Комментарий исходника

```
@brief Find the smallest region that contains two regions.

@param A The first region.
@param B The second region.
@return The smallest region containing A and B.
```

<a id="sym-1916877"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 781 · function

```
RegionT * llvm::RegionInfoBase::getCommonRegion(BlockT * A,BlockT * B) const
```

AST · строки 781–783

```
782 Возвращает getCommonRegion(getRegionFor(A), getRegionFor(B))
```

<a id="sym-1916878"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 789 · prototype

```
RegionT * llvm::RegionInfoBase::getCommonRegion(SmallVectorImpl<RegionT * > & Regions) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916960)

Комментарий исходника

```
@brief Find the smallest region that contains a set of regions.

@param Regions A vector of regions.
@return The smallest region that contains all regions in Regions.
```

<a id="sym-1916879"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 795 · prototype

```
RegionT * llvm::RegionInfoBase::getCommonRegion(SmallVectorImpl<BlockT * > & BBs) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916961)

Комментарий исходника

```
@brief Find the smallest region that contains a set of basic blocks.

@param BBs A vector of basic blocks.
@return The smallest region that contains all basic blocks in BBS.
```

<a id="sym-1916880"></a>

## llvm::RegionInfoBase::getTopLevelRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 797 · function

```
RegionT * llvm::RegionInfoBase::getTopLevelRegion() const
```

AST · строки 797–797

```
797 Возвращает TopLevelRegion
```

<a id="sym-1916881"></a>

## llvm::RegionInfoBase::splitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 803 · prototype

```
void llvm::RegionInfoBase::splitBlock(BlockT * NewBB,BlockT * OldBB)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916962)

Комментарий исходника

```
@brief Update RegionInfo after a basic block was split.

@param NewBB The basic block that was created before OldBB.
@param OldBB The old basic block.
```

<a id="sym-1916882"></a>

## llvm::RegionInfoBase::clearNodeCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 808 · function

```
void llvm::RegionInfoBase::clearNodeCache()
```

AST · строки 808–811

```
809 Если (TopLevelRegion)
810   Вызывает TopLevelRegion->clearNodeCache()
```

<a id="sym-1916883"></a>

## llvm::RegionInfoBase::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 813 · prototype

```
void llvm::RegionInfoBase::verifyAnalysis() const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916954)

<a id="sym-1916884"></a>

## llvm::RegionNode::RegionNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 820 · function

```
llvm::RegionNode::RegionNode(Region * Parent,BasicBlock * Entry,bool isSubRegion=false)
```

AST · строки 820–821

```
821 Инициализирует — : RegionNodeBase<RegionTraits<Function>>(Parent, Entry, isSubRegion)
821 Пустое тело функции.
```

<a id="sym-1916885"></a>

## llvm::RegionNode::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 823 · function

```
bool llvm::RegionNode::operator ==(const Region & RN) const
```

AST · строки 823–825

```
824 Возвращает this == reinterpret_cast<const RegionNode *>(&RN)
```

<a id="sym-1916886"></a>

## llvm::Region::Region

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 830 · prototype

```
llvm::Region::Region(BasicBlock * Entry,BasicBlock * Exit,RegionInfo * RI,DominatorTree * DT,Region * Parent=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916887"></a>

## llvm::Region::~Region

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 832 · prototype

```
llvm::Region::~Region()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916888"></a>

## llvm::Region::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 834 · function

```
bool llvm::Region::operator ==(const RegionNode & RN) const
```

AST · строки 834–836

```
835 Возвращает &RN == reinterpret_cast<const RegionNode *>(this)
```

<a id="sym-1916889"></a>

## llvm::RegionInfo::RegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 841 · prototype

```
llvm::RegionInfo::RegionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916890"></a>

## llvm::RegionInfo::updateStatistics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 846 · prototype

```
void llvm::RegionInfo::updateStatistics(Region * R)
```

Комментарий исходника

```
updateStatistics - Update statistic about created regions.
```

<a id="sym-1916891"></a>

## llvm::RegionInfo::recalculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 848 · prototype

```
void llvm::RegionInfo::recalculate(Function & F,DominatorTree * DT,PostDominatorTree * PDT,DominanceFrontier * DF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1916892"></a>

## llvm::RegionInfoPass::RegionInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 857 · prototype

```
llvm::RegionInfoPass::RegionInfoPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916893"></a>

## llvm::RegionInfoPass::getRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 861 · function

```
RegionInfo & llvm::RegionInfoPass::getRegionInfo()
```

Границы Ctags · строки 861–861

```
861 Возвращает RI
```

<a id="sym-1916894"></a>

## llvm::RegionInfoPass::getRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 863 · function

```
const RegionInfo & llvm::RegionInfoPass::getRegionInfo() const
```

Границы Ctags · строки 863–863

```
863 Возвращает RI
```

<a id="sym-1916895"></a>

## llvm::RegionInfoPass::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 867 · prototype

```
bool llvm::RegionInfoPass::runOnFunction(Function & F)
```

Комментарий исходника

```
@name FunctionPass interface
@{
```

<a id="sym-1916896"></a>

## llvm::RegionInfoPass::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 868 · prototype

```
void llvm::RegionInfoPass::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1916897"></a>

## llvm::RegionInfoPass::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 869 · prototype

```
void llvm::RegionInfoPass::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916898"></a>

## llvm::RegionInfoPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 870 · prototype

```
void llvm::RegionInfoPass::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916899"></a>

## llvm::RegionInfoPass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 871 · prototype

```
void llvm::RegionInfoPass::print(raw_ostream & OS,const Module *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916900"></a>

## llvm::RegionInfoPass::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 872 · prototype

```
void llvm::RegionInfoPass::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1916901"></a>

## llvm::RegionNodeBase::getNodeAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 879 · function

```
BasicBlock * llvm::RegionNodeBase::getNodeAs() const
```

Границы Ctags · строки 879–882

```
880 Вызывает assert(!isSubRegion() && "This is not a BasicBlock RegionNode!")
881 Возвращает getEntry()
```

<a id="sym-1916902"></a>

## llvm::RegionNodeBase::getNodeAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 887 · function

```
Region * llvm::RegionNodeBase::getNodeAs() const
```

Границы Ctags · строки 887–891

```
888 Вызывает assert(isSubRegion() && "This is not a subregion RegionNode!")
889 Объявляет — auto Unconst = const_cast<RegionNodeBase<RegionTraits<Function>> *>(this);
890 Возвращает reinterpret_cast<Region *>(Unconst)
```

<a id="sym-1916903"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfo.h, строка 894 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const RegionNodeBase<Tr> & Node)
```

Границы Ctags · строки 894–903

```
896 Операция — typedef typename Tr::BlockT BlockT;
897 Операция — typedef typename Tr::RegionT RegionT;
899 Если (Node.isSubRegion())
900   Возвращает OS << Node.template getNodeAs<RegionT>()->getNameStr()
901 Иначе
902   Возвращает OS << Node.template getNodeAs<BlockT>()->getName()
```

<a id="sym-1916904"></a>

## llvm::RegionBase::RegionBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 35 · function

```
llvm::RegionBase::RegionBase(BlockT * Entry,BlockT * Exit,typename Tr::RegionInfoT * RInfo,DomTreeT * dt,RegionT * Parent)
```

AST · строки 35–38

```
38 Инициализирует — : RegionNodeBase<Tr>(Parent, Entry, 1), RI(RInfo), DT(dt), exit(Exit)
38 Пустое тело функции.
```

<a id="sym-1916905"></a>

## llvm::RegionBase::~RegionBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 41 · function

```
llvm::RegionBase::~RegionBase()
```

AST · строки 41–51

```
43 Цикл — for (typename BBNodeMapT::iterator it = BBNodeMap.begin(), ie = BBNodeMap.end(); it != ie; ++it)
46   Операция — delete it->second
50 Вызывает BBNodeMap.clear()
```

<a id="sym-1916906"></a>

## llvm::RegionBase::replaceEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 54 · function

```
void llvm::RegionBase::replaceEntry(BlockT * BB)
```

Передаёт управление this->entry.setPointer с аргументами BB. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает this->entry.setPointer(BB)
```

<a id="sym-1916907"></a>

## llvm::RegionBase::replaceExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 59 · function

```
void llvm::RegionBase::replaceExit(BlockT * BB)
```

AST · строки 59–62

```
60 Вызывает assert(exit && "No exit to replace!")
61 Записывает в exit значение BB
```

<a id="sym-1916908"></a>

## llvm::RegionBase::replaceEntryRecursive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 65 · function

```
void llvm::RegionBase::replaceEntryRecursive(BlockT * NewEntry)
```

AST · строки 65–81

```
66 Объявляет — std::vector<RegionT *> RegionQueue;
67 Объявляет — BlockT *OldEntry = getEntry();
69 Вызывает RegionQueue.push_back(static_cast<RegionT *>(this))
70 Цикл с условием — while (!RegionQueue.empty())
71   Объявляет — RegionT *R = RegionQueue.back();
72   Вызывает RegionQueue.pop_back()
74   Вызывает R->replaceEntry(NewEntry)
75   Цикл — for (typename RegionT::const_iterator RI = R->begin(), RE = R->end(); RI != RE; ++RI)
77     Если ((*RI)->getEntry() == OldEntry)
78       Вызывает RegionQueue.push_back(RI->get())
```

<a id="sym-1916909"></a>

## llvm::RegionBase::replaceExitRecursive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 84 · function

```
void llvm::RegionBase::replaceExitRecursive(BlockT * NewExit)
```

AST · строки 84–100

```
85 Объявляет — std::vector<RegionT *> RegionQueue;
86 Объявляет — BlockT *OldExit = getExit();
88 Вызывает RegionQueue.push_back(static_cast<RegionT *>(this))
89 Цикл с условием — while (!RegionQueue.empty())
90   Объявляет — RegionT *R = RegionQueue.back();
91   Вызывает RegionQueue.pop_back()
93   Вызывает R->replaceExit(NewExit)
94   Цикл — for (typename RegionT::const_iterator RI = R->begin(), RE = R->end(); RI != RE; ++RI)
96     Если ((*RI)->getExit() == OldExit)
97       Вызывает RegionQueue.push_back(RI->get())
```

<a id="sym-1916910"></a>

## llvm::RegionBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 103 · function

```
bool llvm::RegionBase::contains(const BlockT * B) const
```

AST · строки 103–117

```
104 Объявляет — BlockT *BB = const_cast<BlockT *>(B);
106 Если (!DT->getNode(BB))
107   Возвращает false
109 Объявляет — BlockT *entry = getEntry(), *exit = getExit();
112 Если (!exit)
113   Возвращает true
115 Возвращает (DT->dominates(entry, BB) && !(DT->dominates(exit, BB) && DT->dominates(entry, exit)))
```

<a id="sym-1916911"></a>

## llvm::RegionBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 120 · function

```
bool llvm::RegionBase::contains(const LoopT * L) const
```

AST · строки 120–139

```
124 Если (!L)
125   Возвращает getExit() == nullptr
127 Если (!contains(L->getHeader()))
128   Возвращает false
130 Объявляет — SmallVector<BlockT *, 8> ExitingBlocks;
131 Вызывает L->getExitingBlocks(ExitingBlocks)
133 Перебор — for (BlockT *BB : ExitingBlocks)
134   Если (!contains(BB))
135     Возвращает false
138 Возвращает true
```

<a id="sym-1916912"></a>

## llvm::RegionBase::outermostLoopInRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 142 · function

```
Tr::LoopT * llvm::RegionBase::outermostLoopInRegion(LoopT * L) const
```

AST · строки 142–151

```
143 Если (!contains(L))
144   Возвращает nullptr
146 Цикл с условием — while (L && contains(L->getParentLoop()))
147   Записывает в L значение L->getParentLoop()
150 Возвращает L
```

<a id="sym-1916913"></a>

## llvm::RegionBase::outermostLoopInRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 154 · function

```
Tr::LoopT * llvm::RegionBase::outermostLoopInRegion(LoopInfoT * LI,BlockT * BB) const
```

AST · строки 154–159

```
156 Вызывает assert(LI && BB && "LI and BB cannot be null!")
157 Объявляет — LoopT *L = LI->getLoopFor(BB);
158 Возвращает outermostLoopInRegion(L)
```

<a id="sym-1916914"></a>

## llvm::RegionBase::getEnteringBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 162 · function

```
RegionBase<Tr>::BlockT * llvm::RegionBase::getEnteringBlock() const
```

AST · строки 162–180

```
163 Объявляет — BlockT *entry = getEntry();
164 Объявляет — BlockT *Pred;
165 Объявляет — BlockT *enteringBlock = nullptr;
167 Цикл — for (PredIterTy PI = InvBlockTraits::child_begin(entry), PE = InvBlockTraits::child_end(entry); PI != PE; ++PI)
170   Записывает в Pred значение *PI
171   Если (DT->getNode(Pred) && !contains(Pred))
172     Если (enteringBlock)
173       Возвращает nullptr
175     Записывает в enteringBlock значение Pred
179 Возвращает enteringBlock
```

<a id="sym-1916915"></a>

## llvm::RegionBase::getExitingBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 183 · function

```
RegionBase<Tr>::BlockT * llvm::RegionBase::getExitingBlock() const
```

AST · строки 183–204

```
184 Объявляет — BlockT *exit = getExit();
185 Объявляет — BlockT *Pred;
186 Объявляет — BlockT *exitingBlock = nullptr;
188 Если (!exit)
189   Возвращает nullptr
191 Цикл — for (PredIterTy PI = InvBlockTraits::child_begin(exit), PE = InvBlockTraits::child_end(exit); PI != PE; ++PI)
194   Записывает в Pred значение *PI
195   Если (contains(Pred))
196     Если (exitingBlock)
197       Возвращает nullptr
199     Записывает в exitingBlock значение Pred
203 Возвращает exitingBlock
```

<a id="sym-1916916"></a>

## llvm::RegionBase::isSimple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 207 · function

```
bool llvm::RegionBase::isSimple() const
```

AST · строки 207–209

```
208 Возвращает !isTopLevelRegion() && getEnteringBlock() && getExitingBlock()
```

<a id="sym-1916917"></a>

## llvm::RegionBase::getNameStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 212 · function

```
std::string llvm::RegionBase::getNameStr() const
```

AST · строки 212–234

```
213 Объявляет — std::string exitName;
214 Объявляет — std::string entryName;
216 Если (getEntry()->getName().empty())
217   Объявляет — raw_string_ostream OS(entryName);
219   Вызывает getEntry()->printAsOperand(OS, false)
220 Иначе
221   Записывает в entryName значение getEntry()->getName()
223 Если (getExit())
224   Если (getExit()->getName().empty())
225     Объявляет — raw_string_ostream OS(exitName);
227     Вызывает getExit()->printAsOperand(OS, false)
228   Иначе
229     Записывает в exitName значение getExit()->getName()
230 Иначе
231   Записывает в exitName значение "<Function Return>"
233 Возвращает entryName + " => " + exitName
```

<a id="sym-1916918"></a>

## llvm::RegionBase::verifyBBInRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 237 · function

```
void llvm::RegionBase::verifyBBInRegion(BlockT * BB) const
```

AST · строки 237–258

```
238 Если (!contains(BB))
239   Вызывает llvm_unreachable("Broken region found!")
241 Объявляет — BlockT *entry = getEntry(), *exit = getExit();
243 Цикл — for (SuccIterTy SI = BlockTraits::child_begin(BB), SE = BlockTraits::child_end(BB); SI != SE; ++SI)
246   Если (!contains(*SI) && exit != *SI)
247     Вызывает llvm_unreachable("Broken region found!")
250 Если (entry != BB)
251   Цикл — for (PredIterTy SI = InvBlockTraits::child_begin(BB), SE = InvBlockTraits::child_end(BB); SI != SE; ++SI)
254     Если (!contains(*SI))
255       Вызывает llvm_unreachable("Broken region found!")
```

<a id="sym-1916919"></a>

## llvm::RegionBase::verifyWalk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 261 · function

```
void llvm::RegionBase::verifyWalk(BlockT * BB,std::set<BlockT * > * visited) const
```

AST · строки 261–274

```
262 Объявляет — BlockT *exit = getExit();
264 Вызывает visited->insert(BB)
266 Вызывает verifyBBInRegion(BB)
268 Цикл — for (SuccIterTy SI = BlockTraits::child_begin(BB), SE = BlockTraits::child_end(BB); SI != SE; ++SI)
271   Если (*SI != exit && visited->find(*SI) == visited->end())
272     Вызывает verifyWalk(*SI, visited)
```

<a id="sym-1916920"></a>

## llvm::RegionBase::verifyRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 277 · function

```
void llvm::RegionBase::verifyRegion() const
```

AST · строки 277–286

```
281 Если (!RegionInfoBase<Tr>::VerifyRegionInfo)
282   Завершает вызов без значения
284 Объявляет — std::set<BlockT *> visited;
285 Вызывает verifyWalk(getEntry(), &visited)
```

<a id="sym-1916921"></a>

## llvm::RegionBase::verifyRegionNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 289 · function

```
void llvm::RegionBase::verifyRegionNest() const
```

AST · строки 289–295

```
290 Цикл — for (typename RegionT::const_iterator RI = begin(), RE = end(); RI != RE; ++RI)
292   Вызывает (*RI)->verifyRegionNest()
294 Вызывает verifyRegion()
```

<a id="sym-1916922"></a>

## llvm::RegionBase::element_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 298 · function

```
RegionBase<Tr>::element_iterator llvm::RegionBase::element_begin()
```

AST · строки 298–300

```
299 Возвращает GraphTraits<RegionT *>::nodes_begin(static_cast<RegionT *>(this))
```

<a id="sym-1916923"></a>

## llvm::RegionBase::element_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 303 · function

```
RegionBase<Tr>::element_iterator llvm::RegionBase::element_end()
```

AST · строки 303–305

```
304 Возвращает GraphTraits<RegionT *>::nodes_end(static_cast<RegionT *>(this))
```

<a id="sym-1916924"></a>

## llvm::RegionBase::element_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 309 · function

```
RegionBase<Tr>::const_element_iterator llvm::RegionBase::element_begin() const
```

AST · строки 309–312

```
310 Возвращает GraphTraits<const RegionT *>::nodes_begin( static_cast<const RegionT *>(this))
```

<a id="sym-1916925"></a>

## llvm::RegionBase::element_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 316 · function

```
RegionBase<Tr>::const_element_iterator llvm::RegionBase::element_end() const
```

AST · строки 316–319

```
317 Возвращает GraphTraits<const RegionT *>::nodes_end( static_cast<const RegionT *>(this))
```

<a id="sym-1916926"></a>

## llvm::RegionBase::getSubRegionNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 322 · function

```
Tr::RegionT * llvm::RegionBase::getSubRegionNode(BlockT * BB) const
```

AST · строки 322–339

```
323 Операция — typedef typename Tr::RegionT RegionT;
324 Объявляет — RegionT *R = RI->getRegionFor(BB);
326 Если (!R || R == this)
327   Возвращает nullptr
330 Вызывает assert(contains(R) && "BB not in current region!")
332 Цикл с условием — while (contains(R->getParent()) && R->getParent() != this)
333   Записывает в R значение R->getParent()
335 Если (R->getEntry() != BB)
336   Возвращает nullptr
338 Возвращает R
```

<a id="sym-1916927"></a>

## llvm::RegionBase::getBBNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 342 · function

```
Tr::RegionNodeT * llvm::RegionBase::getBBNode(BlockT * BB) const
```

AST · строки 342–354

```
343 Вызывает assert(contains(BB) && "Can get BB node out of this region!")
345 Объявляет — typename BBNodeMapT::const_iterator at = BBNodeMap.find(BB);
347 Если (at != BBNodeMap.end())
348   Возвращает at->second
350 Объявляет — auto Deconst = const_cast<RegionBase<Tr> *>(this);
351 Объявляет — RegionNodeT *NewNode = new RegionNodeT(static_cast<RegionT *>(Deconst), BB);
352 Вызывает BBNodeMap.insert(std::make_pair(BB, NewNode))
353 Возвращает NewNode
```

<a id="sym-1916928"></a>

## llvm::RegionBase::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 357 · function

```
Tr::RegionNodeT * llvm::RegionBase::getNode(BlockT * BB) const
```

AST · строки 357–363

```
358 Вызывает assert(contains(BB) && "Can get BB node out of this region!")
359 Если (RegionT *Child = getSubRegionNode(BB))
360   Возвращает Child->getNode()
362 Возвращает getBBNode(BB)
```

<a id="sym-1916929"></a>

## llvm::RegionBase::transferChildrenTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 366 · function

```
void llvm::RegionBase::transferChildrenTo(RegionT * To)
```

AST · строки 366–372

```
367 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
368   Записывает в (*I)->parent значение To
369   Вызывает To->children.push_back(std::move(*I))
371 Вызывает children.clear()
```

<a id="sym-1916930"></a>

## llvm::RegionBase::addSubRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 375 · function

```
void llvm::RegionBase::addSubRegion(RegionT * SubRegion,bool moveChildren)
```

AST · строки 375–414

```
376 Вызывает assert(!SubRegion->parent && "SubRegion already has a parent!")
377 Вызывает assert(std::find_if(begin(), end(), [&](const std::unique_ptr<RegionT> &R) { return R.get() == SubRegion; }) == children.end() && "Subregion already exists!")
382 Записывает в SubRegion->parent значение static_cast<RegionT *>(this)
383 Вызывает children.push_back(std::unique_ptr<RegionT>(SubRegion))
385 Если (!moveChildren)
386   Завершает вызов без значения
388 Вызывает assert(SubRegion->children.empty() && "SubRegions that contain children are not supported")
391 Цикл — for (element_iterator I = element_begin(), E = element_end(); I != E; ++I)
392   Если (!(*I)->isSubRegion())
393     Объявляет — BlockT *BB = (*I)->template getNodeAs<BlockT>();
395     Если (SubRegion->contains(BB))
396       Вызывает RI->setRegionFor(BB, SubRegion)
400 Объявляет — std::vector<std::unique_ptr<RegionT>> Keep;
401 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
402   Если (SubRegion->contains(I->get()) && I->get() != SubRegion)
403     Записывает в (*I)->parent значение SubRegion
404     Вызывает SubRegion->children.push_back(std::move(*I))
405   Иначе
406     Вызывает Keep.push_back(std::move(*I))
409 Вызывает children.clear()
410 Вызывает children.insert( children.begin(), std::move_iterator<typename RegionSet::iterator>(Keep.begin()), std::move_iterator<typename RegionSet::iterator>(Keep.end()))
```

<a id="sym-1916931"></a>

## llvm::RegionBase::addSubRegion::__anon19b2cf7b0102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 377 · function

```
llvm::RegionBase::addSubRegion::__anon19b2cf7b0102(const std::unique_ptr<RegionT> &R)
```

Лямбда AST · строки 377–379

```
377 Захват лямбды — [&]
378 Возвращает R.get() == SubRegion
```

<a id="sym-1916932"></a>

## llvm::RegionBase::removeSubRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 417 · function

```
Tr::RegionT * llvm::RegionBase::removeSubRegion(RegionT * Child)
```

AST · строки 417–426

```
418 Вызывает assert(Child->parent == this && "Child is not a child of this region!")
419 Записывает в Child->parent значение nullptr
420 Объявляет — typename RegionSet::iterator I = std::find_if( children.begin(), children.end(), [&](const std::unique_ptr<RegionT> &R) { return R.get() == Child; });
423 Вызывает assert(I != children.end() && "Region does not exit. Unable to remove.")
424 Вызывает children.erase(children.begin() + (I - begin()))
425 Возвращает Child
```

<a id="sym-1916933"></a>

## llvm::RegionBase::removeSubRegion::__anon19b2cf7b0202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 422 · function

```
llvm::RegionBase::removeSubRegion::__anon19b2cf7b0202(const std::unique_ptr<RegionT> &R)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [&]
422 Возвращает R.get() == Child
```

<a id="sym-1916934"></a>

## llvm::RegionBase::getDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 429 · function

```
unsigned llvm::RegionBase::getDepth() const
```

AST · строки 429–436

```
430 Объявляет — unsigned Depth = 0;
432 Цикл — for (RegionT *R = getParent(); R != nullptr; R = R->getParent())
433   Операция — ++Depth
435 Возвращает Depth
```

<a id="sym-1916935"></a>

## llvm::RegionBase::getExpandedRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 439 · function

```
Tr::RegionT * llvm::RegionBase::getExpandedRegion() const
```

AST · строки 439–473

```
440 Объявляет — unsigned NumSuccessors = Tr::getNumSuccessors(exit);
442 Если (NumSuccessors == 0)
443   Возвращает nullptr
445 Цикл — for (PredIterTy PI = InvBlockTraits::child_begin(getExit()), PE = InvBlockTraits::child_end(getExit()); PI != PE; ++PI)
448   Если (!DT->dominates(getEntry(), *PI))
449     Возвращает nullptr
452 Объявляет — RegionT *R = RI->getRegionFor(exit);
454 Если (R->getEntry() != exit)
455   Если (Tr::getNumSuccessors(exit) == 1)
456     Возвращает new RegionT(getEntry(), *BlockTraits::child_begin(exit), RI, DT)
457   Возвращает nullptr
460 Цикл с условием — while (R->getParent() && R->getParent()->getEntry() == exit)
461   Записывает в R значение R->getParent()
463 Если (!DT->dominates(getEntry(), R->getExit()))
464   Цикл — for (PredIterTy PI = InvBlockTraits::child_begin(getExit()), PE = InvBlockTraits::child_end(getExit()); PI != PE; ++PI)
467     Если (!DT->dominates(R->getExit(), *PI))
468       Возвращает nullptr
472 Возвращает new RegionT(getEntry(), R->getExit(), RI, DT)
```

<a id="sym-1916936"></a>

## llvm::RegionBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 476 · function

```
void llvm::RegionBase::print(raw_ostream & OS,bool print_tree,unsigned level,PrintStyle Style) const
```

AST · строки 476–509

```
478 Если (print_tree)
479   Операция — OS.indent(level * 2) << '[' << level << "] " << getNameStr()
480 Иначе
481   Операция — OS.indent(level * 2) << getNameStr()
483 Операция — OS << '\n'
485 Если (Style != PrintNone)
486   Операция — OS.indent(level * 2) << "{\n"
487   Вызывает OS.indent(level * 2 + 2)
489   Если (Style == PrintBB)
490     Перебор — for (const auto *BB : blocks())
491       Операция — OS << BB->getName() << ", "
492   Иначе
492     Если (Style == PrintRN)
493       Цикл — for (const_element_iterator I = element_begin(), E = element_end(); I != E; ++I)
495         Операция — OS << **I << ", "
499   Операция — OS << '\n'
502 Если (print_tree)
503   Цикл — for (const_iterator RI = begin(), RE = end(); RI != RE; ++RI)
504     Вызывает (*RI)->print(OS, print_tree, level + 1, Style)
507 Если (Style != PrintNone)
508   Операция — OS.indent(level * 2) << "} \n"
```

<a id="sym-1916937"></a>

## llvm::RegionBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 513 · function

```
void llvm::RegionBase::dump() const
```

AST · строки 513–515

```
514 Вызывает print(dbgs(), true, getDepth(), RegionInfoBase<Tr>::printStyle)
```

<a id="sym-1916938"></a>

## llvm::RegionBase::clearNodeCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 519 · function

```
void llvm::RegionBase::clearNodeCache()
```

AST · строки 519–529

```
521 Цикл — for (typename BBNodeMapT::iterator I = BBNodeMap.begin(), IE = BBNodeMap.end(); I != IE; ++I)
524   Операция — delete I->second
526 Вызывает BBNodeMap.clear()
527 Цикл — for (typename RegionT::iterator RI = begin(), RE = end(); RI != RE; ++RI)
528   Вызывает (*RI)->clearNodeCache()
```

<a id="sym-1916939"></a>

## llvm::RegionInfoBase::RegionInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 536 · function

```
llvm::RegionInfoBase::RegionInfoBase()
```

AST · строки 536–537

```
537 Инициализирует — : TopLevelRegion(nullptr)
537 Пустое тело функции.
```

<a id="sym-1916940"></a>

## llvm::RegionInfoBase::~RegionInfoBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 540 · function

```
llvm::RegionInfoBase::~RegionInfoBase()
```

Передаёт управление releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–542

```
541 Вызывает releaseMemory()
```

<a id="sym-1916941"></a>

## llvm::RegionInfoBase::isCommonDomFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 545 · function

```
bool llvm::RegionInfoBase::isCommonDomFrontier(BlockT * BB,BlockT * entry,BlockT * exit) const
```

AST · строки 545–556

```
547 Цикл — for (PredIterTy PI = InvBlockTraits::child_begin(BB), PE = InvBlockTraits::child_end(BB); PI != PE; ++PI)
550   Объявляет — BlockT *P = *PI;
551   Если (DT->dominates(entry, P) && !DT->dominates(exit, P))
552     Возвращает false
555 Возвращает true
```

<a id="sym-1916942"></a>

## llvm::RegionInfoBase::isRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 559 · function

```
bool llvm::RegionInfoBase::isRegion(BlockT * entry,BlockT * exit) const
```

AST · строки 559–599

```
560 Вызывает assert(entry && exit && "entry and exit must not be null!")
561 Операция — typedef typename DomFrontierT::DomSetType DST;
563 Объявляет — DST *entrySuccs = &DF->find(entry)->second;
567 Если (!DT->dominates(entry, exit))
568   Цикл — for (typename DST::iterator SI = entrySuccs->begin(), SE = entrySuccs->end(); SI != SE; ++SI)
571     Если (*SI != exit && *SI != entry)
572       Возвращает false
575   Возвращает true
578 Объявляет — DST *exitSuccs = &DF->find(exit)->second;
581 Цикл — for (typename DST::iterator SI = entrySuccs->begin(), SE = entrySuccs->end(); SI != SE; ++SI)
583   Если (*SI == exit || *SI == entry)
584     Переходит к следующей итерации — continue;
585   Если (exitSuccs->find(*SI) == exitSuccs->end())
586     Возвращает false
587   Если (!isCommonDomFrontier(*SI, entry, exit))
588     Возвращает false
592 Цикл — for (typename DST::iterator SI = exitSuccs->begin(), SE = exitSuccs->end(); SI != SE; ++SI)
594   Если (DT->properlyDominates(entry, *SI) && *SI != exit)
595     Возвращает false
598 Возвращает true
```

<a id="sym-1916943"></a>

## llvm::RegionInfoBase::insertShortCut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 602 · function

```
void llvm::RegionInfoBase::insertShortCut(BlockT * entry,BlockT * exit,BBtoBBMap * ShortCut) const
```

AST · строки 602–618

```
604 Вызывает assert(entry && exit && "entry and exit must not be null!")
606 Объявляет — typename BBtoBBMap::iterator e = ShortCut->find(exit);
608 Если (e == ShortCut->end())
610   Записывает в (*ShortCut)[entry] значение exit
611 Иначе
615   Объявляет — BlockT *BB = e->second;
616   Записывает в (*ShortCut)[entry] значение BB
```

<a id="sym-1916944"></a>

## llvm::RegionInfoBase::getNextPostDom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 622 · function

```
Tr::DomTreeNodeT * llvm::RegionInfoBase::getNextPostDom(DomTreeNodeT * N,BBtoBBMap * ShortCut) const
```

AST · строки 622–629

```
623 Объявляет — typename BBtoBBMap::iterator e = ShortCut->find(N->getBlock());
625 Если (e == ShortCut->end())
626   Возвращает N->getIDom()
628 Возвращает PDT->getNode(e->second)->getIDom()
```

<a id="sym-1916945"></a>

## llvm::RegionInfoBase::isTrivialRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 632 · function

```
bool llvm::RegionInfoBase::isTrivialRegion(BlockT * entry,BlockT * exit) const
```

AST · строки 632–642

```
633 Вызывает assert(entry && exit && "entry and exit must not be null!")
635 Объявляет — unsigned num_successors = BlockTraits::child_end(entry) - BlockTraits::child_begin(entry);
638 Если (num_successors <= 1 && exit == *(BlockTraits::child_begin(entry)))
639   Возвращает true
641 Возвращает false
```

<a id="sym-1916946"></a>

## llvm::RegionInfoBase::createRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 645 · function

```
Tr::RegionT * llvm::RegionInfoBase::createRegion(BlockT * entry,BlockT * exit)
```

AST · строки 645–664

```
647 Вызывает assert(entry && exit && "entry and exit must not be null!")
649 Если (isTrivialRegion(entry, exit))
650   Возвращает nullptr
652 Объявляет — RegionT *region = new RegionT(entry, exit, static_cast<RegionInfoT *>(this), DT);
654 Вызывает BBtoRegion.insert(std::make_pair(entry, region))
656 Ветка препроцессора — #ifdef XDEBUG
657   Вызывает region->verifyRegion()
658   Ветка препроцессора — #else
659     Вызывает DEBUG(region->verifyRegion())
662 Вызывает updateStatistics(region)
663 Возвращает region
```

<a id="sym-1916947"></a>

## llvm::RegionInfoBase::findRegionsWithEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 667 · function

```
void llvm::RegionInfoBase::findRegionsWithEntry(BlockT * entry,BBtoBBMap * ShortCut)
```

AST · строки 667–705

```
669 Вызывает assert(entry)
671 Объявляет — DomTreeNodeT *N = PDT->getNode(entry);
672 Если (!N)
673   Завершает вызов без значения
675 Объявляет — RegionT *lastRegion = nullptr;
676 Объявляет — BlockT *lastExit = entry;
680 Цикл с условием — while ((N = getNextPostDom(N, ShortCut)))
681   Объявляет — BlockT *exit = N->getBlock();
683   Если (!exit)
684     Выходит из ближайшего цикла или switch — break;
686   Если (isRegion(entry, exit))
687     Объявляет — RegionT *newRegion = createRegion(entry, exit);
689     Если (lastRegion)
690       Вызывает newRegion->addSubRegion(lastRegion)
692     Записывает в lastRegion значение newRegion
693     Записывает в lastExit значение exit
697   Если (!DT->dominates(entry, exit))
698     Выходит из ближайшего цикла или switch — break;
703 Если (lastExit != entry)
704   Вызывает insertShortCut(entry, lastExit, ShortCut)
```

<a id="sym-1916948"></a>

## llvm::RegionInfoBase::scanForRegions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 708 · function

```
void llvm::RegionInfoBase::scanForRegions(FuncT & F,BBtoBBMap * ShortCut)
```

AST · строки 708–719

```
709 Операция — typedef typename std::add_pointer<FuncT>::type FuncPtrT;
710 Объявляет — BlockT *entry = GraphTraits<FuncPtrT>::getEntryNode(&F);
711 Объявляет — DomTreeNodeT *N = DT->getNode(entry);
717 Перебор — for (auto DomNode : post_order(N))
718   Вызывает findRegionsWithEntry(DomNode->getBlock(), ShortCut)
```

<a id="sym-1916949"></a>

## llvm::RegionInfoBase::getTopMostParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 722 · function

```
Tr::RegionT * llvm::RegionInfoBase::getTopMostParent(RegionT * region)
```

AST · строки 722–727

```
723 Цикл с условием — while (region->getParent())
724   Записывает в region значение region->getParent()
726 Возвращает region
```

<a id="sym-1916950"></a>

## llvm::RegionInfoBase::buildRegionsTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 730 · function

```
void llvm::RegionInfoBase::buildRegionsTree(DomTreeNodeT * N,RegionT * region)
```

AST · строки 730–753

```
731 Объявляет — BlockT *BB = N->getBlock();
734 Цикл с условием — while (BB == region->getExit())
735   Записывает в region значение region->getParent()
737 Объявляет — typename BBtoRegionMap::iterator it = BBtoRegion.find(BB);
741 Если (it != BBtoRegion.end())
742   Объявляет — RegionT *newRegion = it->second;
743   Вызывает region->addSubRegion(getTopMostParent(newRegion))
744   Записывает в region значение newRegion
745 Иначе
746   Записывает в BBtoRegion[BB] значение region
749 Цикл — for (typename DomTreeNodeT::iterator CI = N->begin(), CE = N->end(); CI != CE; ++CI)
751   Вызывает buildRegionsTree(*CI, region)
```

<a id="sym-1916951"></a>

## llvm::RegionInfoBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 768 · function

```
void llvm::RegionInfoBase::print(raw_ostream & OS) const
```

AST · строки 768–772

```
769 Операция — OS << "Region tree:\n"
770 Вызывает TopLevelRegion->print(OS, true, 0, printStyle)
771 Операция — OS << "End region tree\n"
```

<a id="sym-1916952"></a>

## llvm::RegionInfoBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 776 · function

```
void llvm::RegionInfoBase::dump() const
```

AST · строки 776–776

```
776 Вызывает print(dbgs())
```

<a id="sym-1916953"></a>

## llvm::RegionInfoBase::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 780 · function

```
void llvm::RegionInfoBase::releaseMemory()
```

AST · строки 780–785

```
781 Вызывает BBtoRegion.clear()
782 Если (TopLevelRegion)
783   Операция — delete TopLevelRegion
784 Записывает в TopLevelRegion значение nullptr
```

<a id="sym-1916954"></a>

## llvm::RegionInfoBase::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 788 · function

```
void llvm::RegionInfoBase::verifyAnalysis() const
```

Передаёт управление TopLevelRegion->verifyRegionNest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 788–790

```
789 Вызывает TopLevelRegion->verifyRegionNest()
```

<a id="sym-1916955"></a>

## llvm::RegionInfoBase::getRegionFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 794 · function

```
Tr::RegionT * llvm::RegionInfoBase::getRegionFor(BlockT * BB) const
```

AST · строки 794–797

```
795 Объявляет — typename BBtoRegionMap::const_iterator I = BBtoRegion.find(BB);
796 Возвращает I != BBtoRegion.end() ? I->second : nullptr
```

<a id="sym-1916956"></a>

## llvm::RegionInfoBase::setRegionFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 800 · function

```
void llvm::RegionInfoBase::setRegionFor(BlockT * BB,RegionT * R)
```

AST · строки 800–802

```
801 Записывает в BBtoRegion[BB] значение R
```

<a id="sym-1916957"></a>

## llvm::RegionInfoBase::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 805 · function

```
Tr::RegionT * llvm::RegionInfoBase::operator [](BlockT * BB) const
```

Возвращает результат getRegionFor с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–807

```
806 Возвращает getRegionFor(BB)
```

<a id="sym-1916958"></a>

## llvm::RegionInfoBase::getMaxRegionExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 811 · function

```
RegionInfoBase<Tr>::BlockT * llvm::RegionInfoBase::getMaxRegionExit(BlockT * BB) const
```

AST · строки 811–849

```
812 Объявляет — BlockT *Exit = nullptr;
814 Цикл с условием — while (true)
816   Объявляет — RegionT *R = getRegionFor(BB);
817   Цикл с условием — while (R && R->getParent() && R->getParent()->getEntry() == BB)
818     Записывает в R значение R->getParent()
821   Если (R && R->getEntry() == BB)
822     Записывает в Exit значение R->getExit()
823   Иначе
823     Если (++BlockTraits::child_begin(BB) == BlockTraits::child_end(BB))
824       Записывает в Exit значение *BlockTraits::child_begin(BB)
825     Иначе
826       Возвращает Exit
829   Объявляет — RegionT *ExitR = getRegionFor(Exit);
830   Цикл с условием — while (ExitR && ExitR->getParent() && ExitR->getParent()->getEntry() == Exit)
832     Записывает в ExitR значение ExitR->getParent()
834   Цикл — for (PredIterTy PI = InvBlockTraits::child_begin(Exit), PE = InvBlockTraits::child_end(Exit); PI != PE; ++PI)
837     Если (!R->contains(*PI) && !ExitR->contains(*PI))
838       Выходит из ближайшего цикла или switch — break;
842   Если (DT->dominates(Exit, BB))
843     Выходит из ближайшего цикла или switch — break;
845   Записывает в BB значение Exit
848 Возвращает Exit
```

<a id="sym-1916959"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 852 · function

```
Tr::RegionT * llvm::RegionInfoBase::getCommonRegion(RegionT * A,RegionT * B) const
```

AST · строки 852–863

```
854 Вызывает assert(A && B && "One of the Regions is NULL")
856 Если (A->contains(B))
857   Возвращает A
859 Цикл с условием — while (!B->contains(A))
860   Записывает в B значение B->getParent()
862 Возвращает B
```

<a id="sym-1916960"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 867 · function

```
Tr::RegionT * llvm::RegionInfoBase::getCommonRegion(SmallVectorImpl<RegionT * > & Regions) const
```

AST · строки 867–875

```
868 Объявляет — RegionT *ret = Regions.back();
869 Вызывает Regions.pop_back()
871 Перебор — for (RegionT *R : Regions)
872   Записывает в ret значение getCommonRegion(ret, R)
874 Возвращает ret
```

<a id="sym-1916961"></a>

## llvm::RegionInfoBase::getCommonRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 879 · function

```
Tr::RegionT * llvm::RegionInfoBase::getCommonRegion(SmallVectorImpl<BlockT * > & BBs) const
```

AST · строки 879–887

```
880 Объявляет — RegionT *ret = getRegionFor(BBs.back());
881 Вызывает BBs.pop_back()
883 Перебор — for (BlockT *BB : BBs)
884   Записывает в ret значение getCommonRegion(ret, getRegionFor(BB))
886 Возвращает ret
```

<a id="sym-1916962"></a>

## llvm::RegionInfoBase::splitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 890 · function

```
void llvm::RegionInfoBase::splitBlock(BlockT * NewBB,BlockT * OldBB)
```

AST · строки 890–901

```
891 Объявляет — RegionT *R = getRegionFor(OldBB);
893 Вызывает setRegionFor(NewBB, R)
895 Цикл с условием — while (R->getEntry() == OldBB && !R->isTopLevelRegion())
896   Вызывает R->replaceEntry(NewBB)
897   Записывает в R значение R->getParent()
900 Вызывает setRegionFor(OldBB, R)
```

<a id="sym-1916963"></a>

## llvm::RegionInfoBase::calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionInfoImpl.h, строка 904 · function

```
void llvm::RegionInfoBase::calculate(FuncT & F)
```

AST · строки 904–915

```
905 Операция — typedef typename std::add_pointer<FuncT>::type FuncPtrT;
910 Объявляет — BBtoBBMap ShortCut;
912 Вызывает scanForRegions(F, &ShortCut)
913 Объявляет — BlockT *BB = GraphTraits<FuncPtrT>::getEntryNode(&F);
914 Вызывает buildRegionsTree(DT->getNode(BB), TopLevelRegion)
```

<a id="sym-1916964"></a>

## llvm::RNSuccIterator::advanceRegionSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 65 · function

```
void llvm::RNSuccIterator::advanceRegionSucc()
```

AST · строки 65–68

```
66 Вызывает assert(Node.getInt() == ItRgBegin && "Cannot advance region successor!")
67 Вызывает Node.setInt(ItRgEnd)
```

<a id="sym-1916965"></a>

## llvm::RNSuccIterator::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 70 · function

```
NodeType * llvm::RNSuccIterator::getNode() const
```

Возвращает результат Node.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Node.getPointer()
```

<a id="sym-1916966"></a>

## llvm::RNSuccIterator::isRegionMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 73 · function

```
bool llvm::RNSuccIterator::isRegionMode() const
```

AST · строки 73–73

```
73 Возвращает Node.getInt() != ItBB
```

<a id="sym-1916967"></a>

## llvm::RNSuccIterator::getISucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 77 · function

```
NodeType * llvm::RNSuccIterator::getISucc(BlockT * BB) const
```

AST · строки 77–82

```
78 Объявляет — NodeType *succ;
79 Записывает в succ значение getNode()->getParent()->getNode(BB)
80 Вызывает assert(succ && "BB not in Region or entered subregion!")
81 Возвращает succ
```

<a id="sym-1916968"></a>

## llvm::RNSuccIterator::getRegionSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 85 · function

```
BlockT * llvm::RNSuccIterator::getRegionSucc() const
```

AST · строки 85–88

```
86 Вызывает assert(Node.getInt() == ItRgBegin && "Cannot get the region successor!")
87 Возвращает getNode()->template getNodeAs<RegionT>()->getExit()
```

<a id="sym-1916969"></a>

## llvm::RNSuccIterator::isExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 91 · function

```
bool llvm::RNSuccIterator::isExit(BlockT * BB) const
```

AST · строки 91–93

```
92 Возвращает getNode()->getParent()->getExit() == BB
```

<a id="sym-1916970"></a>

## llvm::RNSuccIterator::RNSuccIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 98 · function

```
llvm::RNSuccIterator::RNSuccIterator(NodeType * node)
```

AST · строки 98–109

```
99 Инициализирует — : Node(node, node->isSubRegion() ? ItRgBegin : ItBB), BItor(BlockTraits::child_begin(node->getEntry()))
103 Если (!isRegionMode())
104   Цикл с условием — while (BlockTraits::child_end(node->getEntry()) != BItor && isExit(*BItor))
105     Операция — ++BItor
107 Если (isRegionMode() && isExit(getRegionSucc()))
108   Вызывает advanceRegionSucc()
```

<a id="sym-1916971"></a>

## llvm::RNSuccIterator::RNSuccIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 112 · function

```
llvm::RNSuccIterator::RNSuccIterator(NodeType * node,bool)
```

AST · строки 112–114

```
113 Инициализирует — : Node(node, node->isSubRegion() ? ItRgEnd : ItBB), BItor(BlockTraits::child_end(node->getEntry()))
114 Пустое тело функции.
```

<a id="sym-1916972"></a>

## llvm::RNSuccIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 116 · function

```
bool llvm::RNSuccIterator::operator ==(const Self & x) const
```

AST · строки 116–122

```
117 Вызывает assert(isRegionMode() == x.isRegionMode() && "Broken iterator!")
118 Если (isRegionMode())
119   Возвращает Node.getInt() == x.Node.getInt()
120 Иначе
121   Возвращает BItor == x.BItor
```

<a id="sym-1916973"></a>

## llvm::RNSuccIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 124 · function

```
bool llvm::RNSuccIterator::operator !=(const Self & x) const
```

AST · строки 124–124

```
124 Возвращает !operator==(x)
```

<a id="sym-1916974"></a>

## llvm::RNSuccIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 126 · function

```
pointer llvm::RNSuccIterator::operator *() const
```

AST · строки 126–130

```
127 Объявляет — BlockT *BB = isRegionMode() ? getRegionSucc() : *BItor;
128 Вызывает assert(!isExit(BB) && "Iterator out of range!")
129 Возвращает getISucc(BB)
```

<a id="sym-1916975"></a>

## llvm::RNSuccIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 132 · function

```
Self & llvm::RNSuccIterator::operator ++()
```

Границы Ctags · строки 132–144

```
133 Если (isRegionMode())
135   Вызывает advanceRegionSucc()
136 Иначе
138   Тело цикла — do
139     Операция — ++BItor
138   Условие продолжения — (BItor != BlockTraits::child_end(getNode()->getEntry()) && isExit(*BItor))
143 Возвращает *this
```

<a id="sym-1916976"></a>

## llvm::RNSuccIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 146 · function

```
Self llvm::RNSuccIterator::operator ++(int)
```

AST · строки 146–150

```
147 Объявляет — Self tmp = *this;
148 Операция — ++*this
149 Возвращает tmp
```

<a id="sym-1916977"></a>

## llvm::RNSuccIterator::RNSuccIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 180 · function

```
llvm::RNSuccIterator::RNSuccIterator(NodeType * node)
```

AST · строки 180–191

```
180 Инициализирует — : Node(node), Itor(BlockTraits::child_begin(node->getEntry()))
183 Вызывает assert(!Node->isSubRegion() && "Subregion node not allowed in flat iterating mode!")
185 Вызывает assert(Node->getParent() && "A BB node must have a parent!")
188 Цикл с условием — while (BlockTraits::child_end(Node->getEntry()) != Itor && Node->getParent()->getExit() == *Itor)
190   Операция — ++Itor
```

<a id="sym-1916978"></a>

## llvm::RNSuccIterator::RNSuccIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 194 · function

```
llvm::RNSuccIterator::RNSuccIterator(NodeType * node,bool)
```

AST · строки 194–199

```
194 Инициализирует — : Node(node), Itor(BlockTraits::child_end(node->getEntry()))
197 Вызывает assert(!Node->isSubRegion() && "Subregion node not allowed in flat iterating mode!")
```

<a id="sym-1916979"></a>

## llvm::RNSuccIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 201 · function

```
bool llvm::RNSuccIterator::operator ==(const Self & x) const
```

AST · строки 201–206

```
202 Вызывает assert(Node->getParent() == x.Node->getParent() && "Cannot compare iterators of different regions!")
205 Возвращает Itor == x.Itor && Node == x.Node
```

<a id="sym-1916980"></a>

## llvm::RNSuccIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 208 · function

```
bool llvm::RNSuccIterator::operator !=(const Self & x) const
```

AST · строки 208–208

```
208 Возвращает !operator==(x)
```

<a id="sym-1916981"></a>

## llvm::RNSuccIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 210 · function

```
pointer llvm::RNSuccIterator::operator *() const
```

AST · строки 210–221

```
211 Объявляет — BlockT *BB = *Itor;
214 Объявляет — RegionT *Parent = Node->getParent();
218 Вызывает assert(Parent->getExit() != BB && "iterator out of range!")
220 Возвращает Parent->getBBNode(BB)
```

<a id="sym-1916982"></a>

## llvm::RNSuccIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 223 · function

```
Self & llvm::RNSuccIterator::operator ++()
```

Границы Ctags · строки 223–231

```
225 Тело цикла — do
226   Операция — ++Itor
225 Условие продолжения — (Itor != succ_end(Node->getEntry()) && Node->getParent()->getExit() == *Itor)
230 Возвращает *this
```

<a id="sym-1916983"></a>

## llvm::RNSuccIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 233 · function

```
Self llvm::RNSuccIterator::operator ++(int)
```

AST · строки 233–237

```
234 Объявляет — Self tmp = *this;
235 Операция — ++*this
236 Возвращает tmp
```

<a id="sym-1916984"></a>

## llvm::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 241 · function

```
RNSuccIterator<NodeType,BlockT,RegionT> llvm::succ_begin(NodeType * Node)
```

AST · строки 241–243

```
242 Возвращает RNSuccIterator<NodeType, BlockT, RegionT>(Node)
```

<a id="sym-1916985"></a>

## llvm::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 246 · function

```
RNSuccIterator<NodeType,BlockT,RegionT> llvm::succ_end(NodeType * Node)
```

AST · строки 246–248

```
247 Возвращает RNSuccIterator<NodeType, BlockT, RegionT>(Node, true)
```

<a id="sym-1916986"></a>

## llvm::RegionNodeGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 310 · prototype

```
llvm::RegionNodeGraphTraits(RegionNode,BasicBlock,Region)
```

[Одноимённые определения макроса](macros.md#macro-1758)

<a id="sym-1916987"></a>

## llvm::RegionNodeGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 311 · prototype

```
llvm::RegionNodeGraphTraits(const RegionNode,BasicBlock,Region)
```

[Одноимённые определения макроса](macros.md#macro-1758)

<a id="sym-1916988"></a>

## llvm::RegionGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 313 · prototype

```
llvm::RegionGraphTraits(Region,RegionNode)
```

[Одноимённые определения макроса](macros.md#macro-1757)

<a id="sym-1916989"></a>

## llvm::RegionGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 314 · prototype

```
llvm::RegionGraphTraits(const Region,const RegionNode)
```

[Одноимённые определения макроса](macros.md#macro-1757)

<a id="sym-1916990"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 321 · function

```
NodeType * llvm::GraphTraits::getEntryNode(RegionInfo * RI)
```

AST · строки 321–323

```
322 Возвращает GraphTraits<FlatIt<Region*> >::getEntryNode(RI->getTopLevelRegion())
```

<a id="sym-1916991"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 324 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(RegionInfo * RI)
```

AST · строки 324–326

```
325 Возвращает nodes_iterator::begin(getEntryNode(RI))
```

<a id="sym-1916992"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 327 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(RegionInfo * RI)
```

AST · строки 327–329

```
328 Возвращает nodes_iterator::end(getEntryNode(RI))
```

<a id="sym-1916993"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 337 · function

```
NodeType * llvm::GraphTraits::getEntryNode(RegionInfoPass * RI)
```

AST · строки 337–339

```
338 Возвращает GraphTraits<RegionInfo*>::getEntryNode(&RI->getRegionInfo())
```

<a id="sym-1916994"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 340 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(RegionInfoPass * RI)
```

AST · строки 340–342

```
341 Возвращает GraphTraits<RegionInfo*>::nodes_begin(&RI->getRegionInfo())
```

<a id="sym-1916995"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionIterator.h, строка 343 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(RegionInfoPass * RI)
```

AST · строки 343–345

```
344 Возвращает GraphTraits<RegionInfo*>::nodes_end(&RI->getRegionInfo())
```

<a id="sym-1916996"></a>

## llvm::RegionPass::RegionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 36 · function

```
llvm::RegionPass::RegionPass(char & pid)
```

AST · строки 36–36

```
36 Инициализирует — : Pass(PT_Region, pid)
36 Пустое тело функции.
```

<a id="sym-1916997"></a>

## llvm::RegionPass::runOnRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 50 · prototype

```
bool llvm::RegionPass::runOnRegion(Region * R,RGPassManager & RGM)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1916998"></a>

## llvm::RegionPass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 58 · prototype

```
Pass * llvm::RegionPass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
@brief Get a pass to print the LLVM IR in the region.

@param O      The output stream to print the Region.
@param Banner The banner to separate different printed passes.

@return The pass to print the LLVM IR in the region.
```

<a id="sym-1916999"></a>

## llvm::RegionPass::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 64 · function

```
bool llvm::RegionPass::doInitialization(Region * R,RGPassManager & RGM)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1917000"></a>

## llvm::RegionPass::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/RegionPass.h, строка 65 · function

```
bool llvm::RegionPass::doFinalization()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

