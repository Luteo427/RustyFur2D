# Записи 1596001–1597000

[По модулям](README.md) · [Предыдущий том](symbols-1596.md) · [Следующий том](symbols-1598.md)

<a id="sym-1596001"></a>

## Verse::Vst::TNodePtrG::operator !=

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 194 · function

```
bool Verse::Vst::TNodePtrG::operator !=(const TNodePtrG<OtherNodeType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other._Object.

AST · строки 194–194

```
194 Возвращает _Object != Other._Object
```

<a id="sym-1596002"></a>

## Verse::Vst::Swap

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 197 · function

```
void Verse::Vst::Swap(TNodePtrG & A,TNodePtrG & B)
```

Передаёт управление uLang::Swap с аргументами A._Object, B._Object. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает uLang::Swap(A._Object, B._Object)
```

<a id="sym-1596003"></a>

## Verse::NullWhence

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 246 · function

```
SLocus Verse::NullWhence()
```

Возвращает результат SLocus с аргументами 0, 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает SLocus(0, 0, 0, 0)
```

<a id="sym-1596004"></a>

## Verse::Vst::GetNodeTypeName

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 296 · function

```
const char * Verse::Vst::GetNodeTypeName(const NodeType TypeOfNode)
```

AST · строки 296–299

```
298 Возвращает NodeInfos[static_cast<uint8_t>(TypeOfNode)].FormalName
```

<a id="sym-1596005"></a>

## Verse::Vst::GetNumRequiredChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 301 · function

```
int32_t Verse::Vst::GetNumRequiredChildren(const NodeType TypeOfNode)
```

AST · строки 301–304

```
303 Возвращает NodeInfos[static_cast<uint8_t>(TypeOfNode)].RequiredChildren
```

<a id="sym-1596006"></a>

## Verse::Vst::GetOperatorPrecedence

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 306 · function

```
int32_t Verse::Vst::GetOperatorPrecedence(const NodeType TypeOfNode)
```

AST · строки 306–309

```
308 Возвращает NodeInfos[static_cast<uint8_t>(TypeOfNode)].Precedence
```

<a id="sym-1596007"></a>

## Verse::Vst::GetSupportsManyChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 311 · function

```
ESupportsManyChildren Verse::Vst::GetSupportsManyChildren(const NodeType TypeOfNode)
```

AST · строки 311–314

```
313 Возвращает NodeInfos[static_cast<uint8_t>(TypeOfNode)].SupportsManyChildren
```

<a id="sym-1596008"></a>

## Verse::Vst::GetChildDeletionBehavior

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 316 · function

```
EChildDeletionBehavior Verse::Vst::GetChildDeletionBehavior(const NodeType TypeOfNode)
```

AST · строки 316–319

```
318 Возвращает NodeInfos[static_cast<uint8_t>(TypeOfNode)].ChildDeletionBehavior
```

<a id="sym-1596009"></a>

## Verse::Vst::Node::Node

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 325 · function

```
Verse::Vst::Node::Node()
```

AST · строки 325–337

```
326 Инициализирует — : _Children() , _Parent(nullptr) , _Aux() , _PreComments() , _PostComments() , _NumNewLinesBefore(0) , _NumNewLinesAfter(0) , _Tag(0) , _Type(static_cast<NodeType>(0)) , _MappedAstNode(nullptr) , _Tile(nullptr)
337 Пустое тело функции.
```

<a id="sym-1596010"></a>

## Verse::Vst::Node::Node

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 339 · prototype

```
Verse::Vst::Node::Node(const Node &)
```

Явное объявление · строки 339–339

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1596011"></a>

## Verse::Vst::Node::operator =

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 340 · prototype

```
Node & Verse::Vst::Node::operator =(const Node &)
```

Явное объявление · строки 340–340

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1596012"></a>

## Verse::Vst::Node::GetRefCount

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 342 · function

```
uint32_t Verse::Vst::Node::GetRefCount() const
```

AST · строки 342–342

```
342 Возвращает _RefCount
```

<a id="sym-1596013"></a>

## Verse::Vst::Node::Node

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 344 · function

```
Verse::Vst::Node::Node(NodeType in_type)
```

AST · строки 344–353

```
344 Инициализирует — : Node()
346 Записывает в _Type значение in_type
347 Вызывает ULANG_ASSERTF( in_type == NodeType::Project || in_type == NodeType::Package || in_type == NodeType::Module || in_type == NodeType::Snippet, "Invalid use of locus-free Node constructor for node type that requires a locus")
```

<a id="sym-1596014"></a>

## Verse::Vst::Node::Node

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 355 · function

```
Verse::Vst::Node::Node(NodeType in_type,const SLocus & whence)
```

AST · строки 355–360

```
355 Инициализирует — : Node()
357 Записывает в _Type значение in_type
358 Записывает в _Whence значение whence
359 Вызывает ULANG_ASSERTF(_Whence.IsValid(), "Node created with invalid locus")
```

<a id="sym-1596015"></a>

## Verse::Vst::Node::~Node

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 362 · prototype

```
UE_API Verse::Vst::Node::~Node()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593264)

<a id="sym-1596016"></a>

## Verse::Vst::Node::CombineLocii

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 364 · function

```
SLocus Verse::Vst::Node::CombineLocii(const NodeArray & Nodes)
```

AST · строки 364–376

```
366 Если (Nodes.IsFilled())
368   Объявляет — SLocus Whence = Nodes[0]->Whence();
369   Цикл — for (int32_t Index = 1; Index < Nodes.Num(); ++Index)
371     Обновляет Whence операцией |= с Nodes[Index]->Whence()
373   Возвращает Whence
375 Возвращает SLocus()
```

<a id="sym-1596017"></a>

## Verse::Vst::Node::As

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 379 · function

```
TNodeType & Verse::Vst::Node::As()
```

Границы Ctags · строки 379–379

```
379 Вызывает ULANG_ASSERTF(IsA<TNodeType>(), "Vst Node is type `%s` not of expected type `%s` so cannot cast!", NodeInfos[GetElementTypeInt()].FormalName, NodeInfos[static_cast<int32_t>(TNodeType::StaticType)].FormalName)
379 Возвращает *static_cast<TNodeType*>(this)
```

<a id="sym-1596018"></a>

## Verse::Vst::Node::As

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 382 · function

```
const TNodeType & Verse::Vst::Node::As() const
```

Границы Ctags · строки 382–382

```
382 Вызывает ULANG_ASSERTF(IsA<TNodeType>(), "Vst Node is type `%s` not of expected type `%s` so cannot cast!", NodeInfos[GetElementTypeInt()].FormalName, NodeInfos[static_cast<int32_t>(TNodeType::StaticType)].FormalName)
382 Возвращает *static_cast<const TNodeType*>(this)
```

<a id="sym-1596019"></a>

## Verse::Vst::Node::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 385 · function

```
TNodeType * Verse::Vst::Node::AsNullable()
```

AST · строки 385–385

```
385 Возвращает IsA<TNodeType>()? static_cast<TNodeType*>(this) : nullptr
```

<a id="sym-1596020"></a>

## Verse::Vst::Node::AsNullable

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 388 · function

```
const TNodeType * Verse::Vst::Node::AsNullable() const
```

AST · строки 388–388

```
388 Возвращает IsA<TNodeType>() ? static_cast<const TNodeType*>(this) : nullptr
```

<a id="sym-1596021"></a>

## Verse::Vst::Node::IsA

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 391 · function

```
bool Verse::Vst::Node::IsA() const
```

AST · строки 391–391

```
391 Возвращает GetElementType() == TNodeType::StaticType
```

<a id="sym-1596022"></a>

## Verse::Vst::Node::GetChildCount

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 393 · function

```
int Verse::Vst::Node::GetChildCount() const
```

Возвращает результат _Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает _Children.Num()
```

<a id="sym-1596023"></a>

## Verse::Vst::Node::GetElementType

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 394 · function

```
NodeType Verse::Vst::Node::GetElementType() const
```

AST · строки 394–394

```
394 Возвращает _Type
```

<a id="sym-1596024"></a>

## Verse::Vst::Node::GetElementTypeInt

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 395 · function

```
int32_t Verse::Vst::Node::GetElementTypeInt() const
```

AST · строки 395–395

```
395 Возвращает static_cast<int32_t>(GetElementType())
```

<a id="sym-1596025"></a>

## Verse::Vst::Node::GetTag

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 397 · function

```
OpType Verse::Vst::Node::GetTag() const
```

AST · строки 397–397

```
397 Возвращает static_cast<OpType>(_Tag)
```

<a id="sym-1596026"></a>

## Verse::Vst::Node::SetTag

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 399 · function

```
void Verse::Vst::Node::SetTag(OpType in_op)
```

AST · строки 399–399

```
399 Записывает в _Tag значение static_cast<uint8_t>(in_op)
```

<a id="sym-1596027"></a>

## Verse::Vst::Node::HasAttributes

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 401 · prototype

```
UE_API bool Verse::Vst::Node::HasAttributes() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593270)

<a id="sym-1596028"></a>

## Verse::Vst::Node::GetAttributeIdentifier

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 402 · prototype

```
UE_API const Identifier * Verse::Vst::Node::GetAttributeIdentifier(const CUTF8StringView & AttributeName) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593271)

<a id="sym-1596029"></a>

## Verse::Vst::Node::IsAttributePresent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 403 · prototype

```
UE_API bool Verse::Vst::Node::IsAttributePresent(const CUTF8StringView & AttributeName) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593272)

<a id="sym-1596030"></a>

## Verse::Vst::Node::TryGetFirstAttributeOfType

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 405 · prototype

```
UE_API const Node * Verse::Vst::Node::TryGetFirstAttributeOfType(NodeType Type) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593273)

<a id="sym-1596031"></a>

## Verse::Vst::Node::TryGetFirstAttributeOfType

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 408 · function

```
const TNodeType * Verse::Vst::Node::TryGetFirstAttributeOfType() const
```

AST · строки 408–418

```
410 Объявляет — const Node* Result = TryGetFirstAttributeOfType(TNodeType::StaticType);
412 Если (Result != nullptr)
414   Возвращает &Result->As<TNodeType>()
417 Возвращает nullptr
```

<a id="sym-1596032"></a>

## Verse::Vst::Node::PrependAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 420 · prototype

```
UE_API void Verse::Vst::Node::PrependAux(const TNodeRef<Node> & AuxChild)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593275)

<a id="sym-1596033"></a>

## Verse::Vst::Node::PrependAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 421 · prototype

```
UE_API void Verse::Vst::Node::PrependAux(const NodeArray & AuxChildren)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593276)

<a id="sym-1596034"></a>

## Verse::Vst::Node::AppendAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 422 · prototype

```
UE_API void Verse::Vst::Node::AppendAux(const TNodeRef<Node> & AuxChild)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593277)

<a id="sym-1596035"></a>

## Verse::Vst::Node::AppendAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 423 · prototype

```
UE_API void Verse::Vst::Node::AppendAux(const NodeArray & AuxChildren)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593278)

<a id="sym-1596036"></a>

## Verse::Vst::Node::AppendAuxAt

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 424 · prototype

```
UE_API void Verse::Vst::Node::AppendAuxAt(const TNodeRef<Node> & AuxChild,int32_t Idx)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593279)

<a id="sym-1596037"></a>

## Verse::Vst::Node::GetAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 425 · function

```
const TNodePtr<Clause> & Verse::Vst::Node::GetAux() const
```

Границы Ctags · строки 425–425

```
425 Возвращает _Aux
```

<a id="sym-1596038"></a>

## Verse::Vst::Node::SetAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 426 · prototype

```
UE_API void Verse::Vst::Node::SetAux(const TNodeRef<Clause> & Aux)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593280)

<a id="sym-1596039"></a>

## Verse::Vst::Node::RemoveAux

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 427 · function

```
void Verse::Vst::Node::RemoveAux()
```

Передаёт управление _Aux.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–427

```
427 Вызывает _Aux.Reset()
```

<a id="sym-1596040"></a>

## Verse::Vst::Node::AppendPrefixComment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 429 · prototype

```
UE_API void Verse::Vst::Node::AppendPrefixComment(const TNodeRef<Node> & CommentNode)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593281)

<a id="sym-1596041"></a>

## Verse::Vst::Node::AppendPrefixComment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 430 · prototype

```
UE_API void Verse::Vst::Node::AppendPrefixComment(TNodeRef<Node> && CommentNode)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593282)

<a id="sym-1596042"></a>

## Verse::Vst::Node::AppendPrefixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 431 · prototype

```
UE_API void Verse::Vst::Node::AppendPrefixComments(const NodeArray & CommentNodes)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593283)

<a id="sym-1596043"></a>

## Verse::Vst::Node::AppendPostfixComment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 432 · prototype

```
UE_API void Verse::Vst::Node::AppendPostfixComment(const TNodeRef<Node> & CommentNode)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593284)

<a id="sym-1596044"></a>

## Verse::Vst::Node::AppendPostfixComment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 433 · prototype

```
UE_API void Verse::Vst::Node::AppendPostfixComment(TNodeRef<Node> && CommentNode)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593285)

<a id="sym-1596045"></a>

## Verse::Vst::Node::AppendPostfixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 434 · prototype

```
UE_API void Verse::Vst::Node::AppendPostfixComments(const NodeArray & CommentNodes)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593286)

<a id="sym-1596046"></a>

## Verse::Vst::Node::GetPrefixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 435 · function

```
const NodeArray & Verse::Vst::Node::GetPrefixComments() const
```

Границы Ctags · строки 435–435

```
435 Возвращает _PreComments
```

<a id="sym-1596047"></a>

## Verse::Vst::Node::GetPostfixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 436 · function

```
const NodeArray & Verse::Vst::Node::GetPostfixComments() const
```

Границы Ctags · строки 436–436

```
436 Возвращает _PostComments
```

<a id="sym-1596048"></a>

## Verse::Vst::Node::AccessPrefixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 437 · function

```
NodeArray & Verse::Vst::Node::AccessPrefixComments()
```

Границы Ctags · строки 437–437

```
437 Возвращает _PreComments
```

<a id="sym-1596049"></a>

## Verse::Vst::Node::AccessPostfixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 438 · function

```
NodeArray & Verse::Vst::Node::AccessPostfixComments()
```

Границы Ctags · строки 438–438

```
438 Возвращает _PostComments
```

<a id="sym-1596050"></a>

## Verse::Vst::Node::SetWhence

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 440 · function

```
void Verse::Vst::Node::SetWhence(const SLocus & Whence)
```

Выполняет присваивание _Whence из Whence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–440

```
440 Записывает в _Whence значение Whence
```

<a id="sym-1596051"></a>

## Verse::Vst::Node::CombineWhenceWith

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 441 · function

```
void Verse::Vst::Node::CombineWhenceWith(const SLocus & Whence)
```

AST · строки 441–441

```
441 Обновляет _Whence операцией |= с Whence
```

<a id="sym-1596052"></a>

## Verse::Vst::Node::Whence

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 442 · function

```
const SLocus & Verse::Vst::Node::Whence() const
```

Границы Ctags · строки 442–442

```
442 Возвращает _Whence
```

<a id="sym-1596053"></a>

## Verse::Vst::Node::GetSnippetPath

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 443 · prototype

```
UE_API const CUTF8String & Verse::Vst::Node::GetSnippetPath() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593287)

<a id="sym-1596054"></a>

## Verse::Vst::Node::FindSnippetByFilePath

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 444 · prototype

```
UE_API const Snippet * Verse::Vst::Node::FindSnippetByFilePath(const CUTF8StringView & FilePath) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593288)

<a id="sym-1596055"></a>

## Verse::Vst::Node::FindChildByPosition

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 445 · prototype

```
UE_API const Node * Verse::Vst::Node::FindChildByPosition(const SPosition & TextPosition) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593289)

<a id="sym-1596056"></a>

## Verse::Vst::Node::FindChildClosestToPosition

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 446 · prototype

```
UE_API const TNodeRef<Node> Verse::Vst::Node::FindChildClosestToPosition(const SPosition & TextPosition,const SIndexedSourceText & SourceText) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1596057"></a>

## Verse::Vst::Node::VisitWith

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 448 · prototype

```
void Verse::Vst::Node::VisitWith(const TNodeRef<Node> & node,VisitPolicy & visit_policy)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596315)

<a id="sym-1596058"></a>

## Verse::Vst::Node::GetElementInfo

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 450 · function

```
const NodeInfo & Verse::Vst::Node::GetElementInfo() const
```

Границы Ctags · строки 450–450

```
450 Возвращает NodeInfos[GetElementTypeInt()]
```

<a id="sym-1596059"></a>

## Verse::Vst::Node::GetElementName

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 451 · function

```
const ChType * Verse::Vst::Node::GetElementName() const
```

AST · строки 451–451

```
451 Возвращает (const ChType*)NodeInfos[GetElementTypeInt()].FormalName
```

<a id="sym-1596060"></a>

## Verse::Vst::Node::GetPrecedence

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 452 · function

```
int32_t Verse::Vst::Node::GetPrecedence() const
```

AST · строки 452–452

```
452 Возвращает GetOperatorPrecedence(GetElementType())
```

<a id="sym-1596061"></a>

## Verse::Vst::Node::NumRequiredChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 453 · function

```
int32_t Verse::Vst::Node::NumRequiredChildren() const
```

AST · строки 453–456

```
455 Возвращает GetNumRequiredChildren(GetElementType())
```

<a id="sym-1596062"></a>

## Verse::Vst::Node::IsManyChildrenSupported

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 457 · function

```
ESupportsManyChildren Verse::Vst::Node::IsManyChildrenSupported() const
```

AST · строки 457–460

```
459 Возвращает GetSupportsManyChildren(GetElementType())
```

<a id="sym-1596063"></a>

## Verse::Vst::Node::NumNewLinesBefore

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 462 · function

```
int32_t Verse::Vst::Node::NumNewLinesBefore() const
```

AST · строки 462–465

```
464 Возвращает _NumNewLinesBefore
```

<a id="sym-1596064"></a>

## Verse::Vst::Node::SetNumNewLinesBefore

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 467 · function

```
void Verse::Vst::Node::SetNumNewLinesBefore(const int32_t Num)
```

Выполняет присваивание _NumNewLinesBefore из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–470

```
469 Записывает в _NumNewLinesBefore значение Num
```

<a id="sym-1596065"></a>

## Verse::Vst::Node::NumNewLinesAfter

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 472 · function

```
int32_t Verse::Vst::Node::NumNewLinesAfter() const
```

AST · строки 472–475

```
474 Возвращает _NumNewLinesAfter
```

<a id="sym-1596066"></a>

## Verse::Vst::Node::SetNumNewLinesAfter

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 477 · function

```
void Verse::Vst::Node::SetNumNewLinesAfter(const int32_t Num)
```

Выполняет присваивание _NumNewLinesAfter из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 477–480

```
479 Записывает в _NumNewLinesAfter значение Num
```

<a id="sym-1596067"></a>

## Verse::Vst::Node::SetNewLineAfter

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 482 · function

```
void Verse::Vst::Node::SetNewLineAfter(const bool bNewLineAfter)
```

AST · строки 482–500

```
484 Если (bNewLineAfter)
487   Если (NumNewLinesAfter() > 0)
489     Завершает вызов без значения
491   Иначе
493     Вызывает SetNumNewLinesAfter(1)
496 Иначе
498   Вызывает SetNumNewLinesAfter(0)
```

<a id="sym-1596068"></a>

## Verse::Vst::Node::HasNewLinesAfter

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 502 · function

```
bool Verse::Vst::Node::HasNewLinesAfter() const
```

Результат определяет оператор > для левого операнда _NumNewLinesAfter и правого операнда 0.

AST · строки 502–505

```
504 Возвращает _NumNewLinesAfter > 0
```

<a id="sym-1596069"></a>

## Verse::Vst::Node::HasNewLinesBefore

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 507 · function

```
bool Verse::Vst::Node::HasNewLinesBefore() const
```

Результат определяет оператор > для левого операнда _NumNewLinesBefore и правого операнда 0.

AST · строки 507–510

```
509 Возвращает _NumNewLinesBefore > 0
```

<a id="sym-1596070"></a>

## Verse::Vst::Node::IsEmpty

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 512 · function

```
bool Verse::Vst::Node::IsEmpty() const
```

Возвращает результат _Children.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает _Children.IsEmpty()
```

<a id="sym-1596071"></a>

## Verse::Vst::Node::GetChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 513 · function

```
const NodeArray & Verse::Vst::Node::GetChildren() const
```

Границы Ctags · строки 513–513

```
513 Возвращает _Children
```

<a id="sym-1596072"></a>

## Verse::Vst::Node::AccessChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 514 · function

```
NodeArray & Verse::Vst::Node::AccessChildren()
```

Границы Ctags · строки 514–514

```
514 Возвращает _Children
```

<a id="sym-1596073"></a>

## Verse::Vst::Node::TakeChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 515 · function

```
NodeArray Verse::Vst::Node::TakeChildren()
```

AST · строки 515–522

```
517 Перебор — for (const TNodeRef<Node>& Child : _Children)
519   Записывает в Child->_Parent значение nullptr
521 Возвращает Move(_Children)
```

<a id="sym-1596074"></a>

## Verse::Vst::Node::GetRightmostChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 523 · function

```
TNodePtr<Node> Verse::Vst::Node::GetRightmostChild() const
```

AST · строки 523–528

```
525 Возвращает GetChildCount() > 0 ? TNodePtr<Node>(GetChildren()[GetChildCount() - 1]) : TNodePtr<Node>(nullptr)
```

<a id="sym-1596075"></a>

## Verse::Vst::Node::AccessParent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 529 · function

```
Node * Verse::Vst::Node::AccessParent()
```

AST · строки 529–529

```
529 Возвращает _Parent
```

<a id="sym-1596076"></a>

## Verse::Vst::Node::GetSharedSelf

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 530 · function

```
TNodeRef<Node> Verse::Vst::Node::GetSharedSelf()
```

AST · строки 530–530

```
530 Возвращает TNodeRef<Node>::MakeSharedFromThis(this)
```

<a id="sym-1596077"></a>

## Verse::Vst::Node::GetSharedSelf

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 531 · function

```
TNodeRef<Node> Verse::Vst::Node::GetSharedSelf() const
```

AST · строки 531–531

```
531 Возвращает TNodeRef<Node>::MakeSharedFromThis(this)
```

<a id="sym-1596078"></a>

## Verse::Vst::Node::GetParent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 532 · function

```
const Node * Verse::Vst::Node::GetParent() const
```

AST · строки 532–532

```
532 Возвращает _Parent
```

<a id="sym-1596079"></a>

## Verse::Vst::Node::SetParentInternal

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 533 · function

```
void Verse::Vst::Node::SetParentInternal(TNodeRef<Node> InParent)
```

AST · строки 533–533

```
533 Вызывает DropParent(GetSharedSelf())
533 Записывает в _Parent значение InParent
```

<a id="sym-1596080"></a>

## Verse::Vst::Node::HasParent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 534 · function

```
bool Verse::Vst::Node::HasParent() const
```

AST · строки 534–537

```
536 Возвращает this->GetParent() != nullptr
```

<a id="sym-1596081"></a>

## Verse::Vst::Node::GetParentOfType

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 539 · function

```
const Type * Verse::Vst::Node::GetParentOfType() const
```

AST · строки 539–550

```
541 Цикл — for (const Node* CurNode = this; CurNode; CurNode = CurNode->_Parent)
543   Если (CurNode->GetElementType() == Type::StaticType)
545     Возвращает static_cast<const Type*>(CurNode)
549 Возвращает nullptr
```

<a id="sym-1596082"></a>

## Verse::Vst::Node::IsElementType

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 552 · function

```
bool Verse::Vst::Node::IsElementType(NodeType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда _Type.

AST · строки 552–552

```
552 Возвращает InType == _Type
```

<a id="sym-1596083"></a>

## Verse::Vst::Node::AsAtomNullable

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 554 · prototype

```
UE_API const CAtom * Verse::Vst::Node::AsAtomNullable() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593291)

<a id="sym-1596084"></a>

## Verse::Vst::Node::IsChildElementType

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 556 · function

```
bool Verse::Vst::Node::IsChildElementType(int32_t idx,NodeType InType) const
```

AST · строки 556–556

```
556 Возвращает _Children.Num() > idx && _Children[idx]->IsElementType(InType)
```

<a id="sym-1596085"></a>

## Verse::Vst::Node::IsError

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 558 · function

```
bool Verse::Vst::Node::IsError() const
```

AST · строки 558–558

```
558 Возвращает GetElementType() == NodeType::ParseError
```

<a id="sym-1596086"></a>

## Verse::Vst::Node::DebugOrphanCheck

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 560 · function

```
void Verse::Vst::Node::DebugOrphanCheck()
```

AST · строки 560–566

```
562 Ветка препроцессора — #ifdef _DEBUG
563   Объявляет — const Node* OrphanedNode = FindOrphanedNode(*this);
564   Вызывает ULANG_ASSERTF(!OrphanedNode, "An orphaned node was encountered!")
```

<a id="sym-1596087"></a>

## Verse::Vst::Node::Contains

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 568 · function

```
bool Verse::Vst::Node::Contains(const Node & Target,const bool bRecursive=true) const
```

AST · строки 568–615

```
570 Операция — struct FVstContains_Visitor { static bool Contains(const TNodeRef<Node>& Root, const Node& RecursiveTarget) { bool bRecursiveContains = false; for (const TNodePtr<Node> Child : Root->AccessChildren()) { if (Child.Get() == &RecursiveTarget) { bRecursiveContains = true; } else if (Child.IsValid()) { bRecursiveContains = Contains(Child.AsRef(), RecursiveTarget); } if (bRecursiveContains) { break; } } return bRecursiveContains; } }
596 Объявляет — bool bContains = false;
597 Перебор — for (const TNodeRef<Node>& Child : _Children)
599   Если (Child.Get() == &Target)
601     Записывает в bContains значение true
603   Иначе
603     Если (bRecursive)
605       Записывает в bContains значение FVstContains_Visitor::Contains(Child, Target)
608   Если (bContains)
610     Выходит из ближайшего цикла или switch — break;
614 Возвращает bContains
```

<a id="sym-1596088"></a>

## Verse::Vst::Node::Contains::FVstContains_Visitor::Contains

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 572 · function

```
bool Verse::Vst::Node::Contains::FVstContains_Visitor::Contains(const TNodeRef<Node> & Root,const Node & RecursiveTarget)
```

AST · строки 572–593

```
574 Объявляет — bool bRecursiveContains = false;
575 Перебор — for (const TNodePtr<Node> Child : Root->AccessChildren())
577   Если (Child.Get() == &RecursiveTarget)
579     Записывает в bRecursiveContains значение true
581   Иначе
581     Если (Child.IsValid())
583       Записывает в bRecursiveContains значение Contains(Child.AsRef(), RecursiveTarget)
586   Если (bRecursiveContains)
588     Выходит из ближайшего цикла или switch — break;
592 Возвращает bRecursiveContains
```

<a id="sym-1596089"></a>

## Verse::Vst::Node::FindPreviousSibling

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 617 · function

```
int32_t Verse::Vst::Node::FindPreviousSibling()
```

AST · строки 617–639

```
619 Если (!this->HasParent())
621   Возвращает uLang::IndexNone
623 Объявляет — const Node* Parent = this->GetParent();
624 Объявляет — const int32_t NumChildren = Parent->GetChildCount();
625 Если (NumChildren == 1)
627   Возвращает uLang::IndexNone
629 Объявляет — const NodeArray& Children = Parent->GetChildren();
630 Цикл — for (int32_t Index = 0; Index < NumChildren; ++Index)
632   Объявляет — const TNodeRef<Node>& CurNode = Children[Index];
633   Если (CurNode == this)
635     Возвращает Index - 1
638 Возвращает uLang::IndexNone
```

<a id="sym-1596090"></a>

## Verse::Vst::Node::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 641 · function

```
const TNodeRef<Node> & Verse::Vst::Node::AppendChild(const TNodeRef<Node> & child)
```

Границы Ctags · строки 641–648

```
643 Вызывает DropParent(child)
644 Записывает в child->_Parent значение this
645 Вызывает _Children.Push(child)
646 Вызывает DebugOrphanCheck()
647 Возвращает _Children.Last()
```

<a id="sym-1596091"></a>

## Verse::Vst::Node::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 650 · function

```
const TNodeRef<Node> & Verse::Vst::Node::AppendChild(const TNodeRef<Node> && child)
```

Границы Ctags · строки 650–657

```
652 Вызывает DropParent(child)
653 Записывает в child->_Parent значение this
654 Вызывает _Children.Push(child)
655 Вызывает DebugOrphanCheck()
656 Возвращает _Children.Last()
```

<a id="sym-1596092"></a>

## Verse::Vst::Node::AppendChildAt

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 659 · function

```
const TNodeRef<Node> & Verse::Vst::Node::AppendChildAt(const TNodeRef<Node> & child,int32_t idx)
```

Границы Ctags · строки 659–666

```
661 Вызывает DropParent(child)
662 Записывает в child->_Parent значение this
663 Вызывает _Children.Insert(child, idx)
664 Вызывает DebugOrphanCheck()
665 Возвращает _Children[idx]
```

<a id="sym-1596093"></a>

## Verse::Vst::Node::SetChildAt

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 668 · function

```
void Verse::Vst::Node::SetChildAt(int32_t Index,TNodeRef<Node> Child)
```

AST · строки 668–674

```
670 Вызывает DropParent(Child)
671 Записывает в Child->_Parent значение this
672 Записывает в _Children[Index] значение Move(Child)
673 Вызывает DebugOrphanCheck()
```

<a id="sym-1596094"></a>

## Verse::Vst::Node::TakeChildAt

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 676 · function

```
TNodeRef<Node> Verse::Vst::Node::TakeChildAt(int32_t idx,const TNodePtr<Node> Replacement=TNodePtr<Node> ())
```

AST · строки 676–690

```
678 Объявляет — const auto ChildAtIdx = _Children[idx];
679 Если (Replacement.IsValid())
681   Записывает в Replacement->_Parent значение this
682   Записывает в _Children[idx] значение Replacement.AsRef()
684 Иначе
686   Вызывает _Children.RemoveAt(idx)
688 Записывает в ChildAtIdx->_Parent значение nullptr
689 Возвращает ChildAtIdx
```

<a id="sym-1596095"></a>

## Verse::Vst::Node::AppendChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 692 · function

```
void Verse::Vst::Node::AppendChildren(const NodeArray & Children,int32_t NumToAppend=-1)
```

AST · строки 692–701

```
694 Записывает в NumToAppend значение NumToAppend == -1 ? Children.Num() : NumToAppend
695 Вызывает _Children.Reserve(_Children.Num() + NumToAppend)
696 Цикл — for (int32_t i = 0; i < NumToAppend; i += 1)
698   Объявляет — const auto& Expr = Children[i];
699   Вызывает AppendChild(Expr)
```

<a id="sym-1596096"></a>

## Verse::Vst::Node::PrependChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 705 · function

```
void Verse::Vst::Node::PrependChildren(const uLang::TArray<TNodeRef<Node>> & Children,int32_t NumToAppend=-1)
```

AST · строки 705–714

```
707 Записывает в NumToAppend значение NumToAppend == -1 ? Children.Num() : NumToAppend
708 Вызывает _Children.Reserve(_Children.Num() + NumToAppend)
709 Цикл — for (int32_t i = 0; i < NumToAppend; i += 1)
711   Объявляет — const auto& Expr = Children[i];
712   Вызывает AppendChildAt(Expr, 0)
```

<a id="sym-1596097"></a>

## Verse::Vst::Node::ReplaceSelfWith

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 716 · prototype

```
UE_API void Verse::Vst::Node::ReplaceSelfWith(const TNodeRef<Node> & replacement)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593265)

<a id="sym-1596098"></a>

## Verse::Vst::Node::RemoveFromParent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 719 · prototype

```
UE_API bool Verse::Vst::Node::RemoveFromParent(int32_t idx=uLang::IndexNone)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593266)

Комментарий исходника

```
Supply an index if you have one
```

<a id="sym-1596099"></a>

## Verse::Vst::Node::Empty

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 721 · function

```
void Verse::Vst::Node::Empty()
```

AST · строки 721–732

```
723 Перебор — for (const auto& Child : _Children)
725   Если (ULANG_ENSUREF(Child->_Parent == this, "Child does not belong to me!"))
727     Записывает в Child->_Parent значение nullptr
731 Вызывает _Children.Reset()
```

<a id="sym-1596100"></a>

## Verse::Vst::Node::FindSnippet

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 734 · function

```
const Snippet * Verse::Vst::Node::FindSnippet() const
```

AST · строки 734–737

```
736 Возвращает GetParentOfType<Snippet>()
```

<a id="sym-1596101"></a>

## Verse::Vst::Node::FindRoot

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 739 · function

```
Node * Verse::Vst::Node::FindRoot()
```

AST · строки 739–748

```
741 Объявляет — Node* root = this;
742 Цикл с условием — while (root->_Parent != nullptr && root->_Parent->GetElementType() != NodeType::Snippet)
744   Записывает в root значение root->AccessParent()
747 Возвращает root
```

<a id="sym-1596102"></a>

## Verse::Vst::Node::TransferChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 750 · function

```
void Verse::Vst::Node::TransferChildren(const TNodeRef<Node> & From,const TNodeRef<Node> & To,int32_t First,int32_t Last)
```

AST · строки 750–764

```
752 Вызывает ULANG_ASSERTF(Last <= From->GetChildCount() - 1, "Not enough elements in source array")
754 Вызывает To->AccessChildren().Reserve(To->GetChildCount() + Last - First + 1)
756 Цикл — for (int32_t i = First; i <= Last; i += 1)
758   Объявляет — const auto & CurChild = From->GetChildren()[i];
759   Записывает в CurChild->_Parent значение nullptr
760   Вызывает To->AppendChild(CurChild)
763 Вызывает From->AccessChildren().RemoveAt(First, Last - First + 1)
```

<a id="sym-1596103"></a>

## Verse::Vst::Node::TransferChildren

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 766 · function

```
void Verse::Vst::Node::TransferChildren(const TNodeRef<Node> & From,const TNodeRef<Node> & To)
```

AST · строки 766–769

```
768 Вызывает TransferChildren(From, To, 0, From->GetChildCount() - 1)
```

<a id="sym-1596104"></a>

## Verse::Vst::Node::TransferPrefixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 771 · function

```
void Verse::Vst::Node::TransferPrefixComments(const TNodeRef<Node> & From,const TNodeRef<Node> & To)
```

AST · строки 771–782

```
773 Объявляет — NodeArray& ToPrefixComments = To->AccessPrefixComments();
774 Объявляет — NodeArray& FromPrefixComments = From->AccessPrefixComments();
775 Вызывает ToPrefixComments.Reserve(ToPrefixComments.Num() + FromPrefixComments.Num())
776 Перебор — for (TNodeRef<Node>& FromPrefixComment : FromPrefixComments)
778   Записывает в FromPrefixComment->_Parent значение nullptr
779   Вызывает To->AppendPrefixComment(FromPrefixComment)
781 Вызывает FromPrefixComments.Empty()
```

<a id="sym-1596105"></a>

## Verse::Vst::Node::TransferPostfixComments

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 784 · function

```
void Verse::Vst::Node::TransferPostfixComments(const TNodeRef<Node> & From,const TNodeRef<Node> & To)
```

AST · строки 784–795

```
786 Объявляет — NodeArray& ToPostfixComments = To->AccessPostfixComments();
787 Объявляет — NodeArray& FromPostfixComments = From->AccessPostfixComments();
788 Вызывает ToPostfixComments.Reserve(ToPostfixComments.Num() + FromPostfixComments.Num())
789 Перебор — for (TNodeRef<Node>& FromPostfixComment : FromPostfixComments)
791   Записывает в FromPostfixComment->_Parent значение nullptr
792   Вызывает To->AppendPostfixComment(FromPostfixComment)
794 Вызывает FromPostfixComments.Empty()
```

<a id="sym-1596106"></a>

## Verse::Vst::Node::GetMappedAstNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 797 · function

```
const uLang::CAstNode * Verse::Vst::Node::GetMappedAstNode() const
```

AST · строки 797–797

```
797 Возвращает _MappedAstNode
```

<a id="sym-1596107"></a>

## Verse::Vst::Node::AddMapping

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 798 · prototype

```
UE_API void Verse::Vst::Node::AddMapping(uLang::CAstNode * AstNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593267)

<a id="sym-1596108"></a>

## Verse::Vst::Node::RemoveMapping

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 799 · prototype

```
UE_API void Verse::Vst::Node::RemoveMapping(uLang::CAstNode * AstNode)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593268)

<a id="sym-1596109"></a>

## Verse::Vst::Node::EnsureAuxAllocated

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 801 · prototype

```
UE_API void Verse::Vst::Node::EnsureAuxAllocated()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593274)

<a id="sym-1596110"></a>

## Verse::Vst::Node::SetTile

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 803 · function

```
void Verse::Vst::Node::SetTile(FTile * Tile)
```

Выполняет присваивание _Tile из Tile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 803–806

```
805 Записывает в _Tile значение Tile
```

<a id="sym-1596111"></a>

## Verse::Vst::Node::GetTile

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 808 · function

```
FTile * Verse::Vst::Node::GetTile()
```

AST · строки 808–811

```
810 Возвращает _Tile
```

<a id="sym-1596112"></a>

## Verse::Vst::Node::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 813 · prototype

```
TNodeRef<Node> Verse::Vst::Node::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593292)

<a id="sym-1596113"></a>

## Verse::Vst::Node::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 814 · prototype

```
void Verse::Vst::Node::CloneNodeFields(Node * DestOther) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593293)

<a id="sym-1596114"></a>

## Verse::Vst::Node::FindOrphanedNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 828 · function

```
const Node * Verse::Vst::Node::FindOrphanedNode(const Node & InNode)
```

AST · строки 828–855

```
830 Операция — struct SChildParent { const Node* _Child; const Node* _Parent; }
835 Объявляет — LArray<SChildParent> Stack;
837 Вызывает Stack.Reserve(256)
838 Перебор — for (const TNodeRef<Node>& CurChild : InNode.GetChildren())
840   Вызывает Stack.Add({CurChild.Get(), &InNode})
842 Цикл с условием — while (!Stack.IsEmpty())
844   Объявляет — const SChildParent& CurPair = Stack.Pop();
845   Если (CurPair._Child->GetParent() != CurPair._Parent)
847     Возвращает CurPair._Child
849   Перебор — for (const TNodeRef<Node>& CurChild : CurPair._Child->GetChildren())
851     Вызывает Stack.Add({CurChild, CurPair._Child})
854 Возвращает nullptr
```

<a id="sym-1596115"></a>

## Verse::Vst::Node::DropParent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 861 · function

```
void Verse::Vst::Node::DropParent(const TNodeRef<Node> & Child)
```

AST · строки 861–871

```
863 Если (ULANG_ENSUREF(Child->GetParent()==nullptr, "Child already has a parent!"))
866 Иначе
868   Вызывает Child->AccessParent()->AccessChildren().Remove(Child)
869   Записывает в Child->_Parent значение nullptr
```

<a id="sym-1596116"></a>

## Verse::Vst::Node::AppendChildInternal

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 873 · function

```
void Verse::Vst::Node::AppendChildInternal(const TNodeRef<Node> & child)
```

AST · строки 873–881

```
875 Вызывает DropParent(child)
877 Записывает в child->_Parent значение this
878 Вызывает _Children.Push(child)
880 Вызывает DebugOrphanCheck()
```

<a id="sym-1596117"></a>

## Verse::Vst::Node::AppendChildInternal

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 883 · function

```
void Verse::Vst::Node::AppendChildInternal(TNodeRef<Node> && child)
```

AST · строки 883–891

```
885 Вызывает DropParent(child)
887 Записывает в child->_Parent значение this
888 Вызывает _Children.Push(Move(child))
890 Вызывает DebugOrphanCheck()
```

<a id="sym-1596118"></a>

## Verse::Vst::Node::Reference

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 927 · function

```
void Verse::Vst::Node::Reference() const
```

AST · строки 927–927

```
927 Операция — ++_RefCount
```

<a id="sym-1596119"></a>

## Verse::Vst::Node::Dereference

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 928 · function

```
bool Verse::Vst::Node::Dereference() const
```

AST · строки 928–932

```
930 Вызывает ULANG_ASSERTF(_RefCount > 0, "Tried to dereference an object that has no references!")
931 Возвращает (--_RefCount == 0)
```

<a id="sym-1596120"></a>

## Verse::Vst::Clause::Clause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 962 · function

```
Verse::Vst::Clause::Clause(const SLocus & Whence,const EForm Form,const EPunctuation Punctuation)
```

AST · строки 962–962

```
962 Инициализирует — : Node(StaticType, Whence), _Form(Form), _Punctuation(Punctuation)
962 Пустое тело функции.
```

<a id="sym-1596121"></a>

## Verse::Vst::Clause::Clause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 964 · function

```
Verse::Vst::Clause::Clause(const SLocus & Whence,const EForm Form)
```

AST · строки 964–964

```
964 Инициализирует — : Node(StaticType, Whence), _Form(Form), _Punctuation(EPunctuation::Unknown)
964 Пустое тело функции.
```

<a id="sym-1596122"></a>

## Verse::Vst::Clause::Clause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 966 · function

```
Verse::Vst::Clause::Clause(uint8_t ClauseType,const SLocus & Whence,EForm Form)
```

AST · строки 966–969

```
966 Инициализирует — : Node(StaticType, Whence), _Form(Form), _Punctuation(EPunctuation::Unknown)
968 Записывает в _Tag значение ClauseType
```

<a id="sym-1596123"></a>

## Verse::Vst::Clause::Clause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 971 · function

```
Verse::Vst::Clause::Clause(const TNodeRef<Node> & Child,const SLocus & Whence,EForm Form)
```

AST · строки 971–974

```
971 Инициализирует — : Clause(0, Whence, Form)
973 Вызывает AppendChild(Child)
```

<a id="sym-1596124"></a>

## Verse::Vst::Clause::Clause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 976 · function

```
Verse::Vst::Clause::Clause(const NodeArray & Children,const SLocus & Whence,EForm Form)
```

AST · строки 976–979

```
976 Инициализирует — : Clause(0, Whence, Form)
978 Вызывает AppendChildren(Children)
```

<a id="sym-1596125"></a>

## Verse::Vst::Clause::Clause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 981 · function

```
Verse::Vst::Clause::Clause(const NodeArray & Children,int32_t NumToAdd,const SLocus & Whence,EForm Form)
```

AST · строки 981–984

```
981 Инициализирует — : Clause(0, Whence, Form)
983 Вызывает AppendChildren(Children, NumToAdd)
```

<a id="sym-1596126"></a>

## Verse::Vst::Clause::GetForm

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 986 · function

```
EForm Verse::Vst::Clause::GetForm() const
```

AST · строки 986–986

```
986 Возвращает _Form
```

<a id="sym-1596127"></a>

## Verse::Vst::Clause::SetForm

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 987 · function

```
void Verse::Vst::Clause::SetForm(const EForm InForm)
```

Выполняет присваивание this->_Form из InForm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 987–990

```
989 Записывает в this->_Form значение InForm
```

<a id="sym-1596128"></a>

## Verse::Vst::Clause::GetPunctuation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 992 · function

```
EPunctuation Verse::Vst::Clause::GetPunctuation() const
```

AST · строки 992–995

```
994 Возвращает _Punctuation
```

<a id="sym-1596129"></a>

## Verse::Vst::Clause::SetPunctuation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 996 · function

```
void Verse::Vst::Clause::SetPunctuation(const EPunctuation InPunctuation)
```

Выполняет присваивание this->_Punctuation из InPunctuation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 996–999

```
998 Записывает в this->_Punctuation значение InPunctuation
```

<a id="sym-1596130"></a>

## Verse::Vst::Clause::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1001 · prototype

```
TNodeRef<Node> Verse::Vst::Clause::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593316)

<a id="sym-1596131"></a>

## Verse::Vst::MakeStub

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1010 · prototype

```
const TNodeRef<Node> Verse::Vst::MakeStub(const SLocus & Whence)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593269)

<a id="sym-1596132"></a>

## Verse::Vst::CAtom::CAtom

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1026 · function

```
Verse::Vst::CAtom::CAtom(const uLang::CUTF8StringView & CodeStr,NodeType InType,const SLocus & Whence)
```

AST · строки 1026–1026

```
1026 Инициализирует — : Node(InType, Whence), _OriginalCode(CodeStr)
1026 Пустое тело функции.
```

<a id="sym-1596133"></a>

## Verse::Vst::CAtom::GetStringValue

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1028 · function

```
const string & Verse::Vst::CAtom::GetStringValue() const
```

Границы Ctags · строки 1028–1028

```
1028 Возвращает _OriginalCode
```

<a id="sym-1596134"></a>

## Verse::Vst::CAtom::GetSourceText

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1029 · function

```
const CUTF8String & Verse::Vst::CAtom::GetSourceText() const
```

Границы Ctags · строки 1029–1029

```
1029 Возвращает _OriginalCode
```

<a id="sym-1596135"></a>

## Verse::Vst::CAtom::GetSourceCStr

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1030 · function

```
const char * Verse::Vst::CAtom::GetSourceCStr() const
```

Возвращает результат _OriginalCode.AsCString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1030

```
1030 Возвращает _OriginalCode.AsCString()
```

<a id="sym-1596136"></a>

## Verse::Vst::Comment::Comment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1039 · function

```
Verse::Vst::Comment::Comment(EType Type,const CUTF8StringView & InText,const SLocus & Whence)
```

AST · строки 1039–1039

```
1039 Инициализирует — : CAtom(InText, StaticType, Whence), _Type(Type)
1039 Пустое тело функции.
```

<a id="sym-1596137"></a>

## Verse::Vst::Comment::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1041 · prototype

```
TNodeRef<Node> Verse::Vst::Comment::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593351)

<a id="sym-1596138"></a>

## Verse::Vst::CommentTypeToString

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1046 · prototype

```
const char * Verse::Vst::CommentTypeToString(Comment::EType Type)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593294)

<a id="sym-1596139"></a>

## Verse::Vst::Snippet::Snippet

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1052 · function

```
Verse::Vst::Snippet::Snippet()
```

AST · строки 1052–1052

```
1052 Инициализирует — : Node(StaticType)
1052 Пустое тело функции.
```

<a id="sym-1596140"></a>

## Verse::Vst::Snippet::Snippet

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1053 · function

```
Verse::Vst::Snippet::Snippet(const CUTF8StringView & Path)
```

AST · строки 1053–1053

```
1053 Инициализирует — : Node(StaticType), _Path(Path)
1053 Пустое тело функции.
```

<a id="sym-1596141"></a>

## Verse::Vst::Snippet::Snippet

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1054 · function

```
Verse::Vst::Snippet::Snippet(const CUTF8StringView & Path,const TNodeRef<Node> & FirstChild)
```

AST · строки 1054–1054

```
1054 Инициализирует — : Node(StaticType, FirstChild->Whence()), _Path(Path)
1054 Вызывает AppendChild(FirstChild)
```

<a id="sym-1596142"></a>

## Verse::Vst::Snippet::Snippet

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1055 · function

```
Verse::Vst::Snippet::Snippet(const TNodeRef<Node> & FirstChild)
```

AST · строки 1055–1055

```
1055 Инициализирует — : Node(StaticType, FirstChild->Whence())
1055 Вызывает AppendChild(FirstChild)
```

<a id="sym-1596143"></a>

## Verse::Vst::Snippet::HasErrors

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1057 · function

```
bool Verse::Vst::Snippet::HasErrors() const
```

AST · строки 1057–1069

```
1059 Объявляет — bool bHasErrors = false;
1060 Перебор — for (const TNodeRef<Node>& Node : _Children)
1062   Если (Node->IsError())
1064     Записывает в bHasErrors значение true
1065     Выходит из ближайшего цикла или switch — break;
1068 Возвращает bHasErrors
```

<a id="sym-1596144"></a>

## Verse::Vst::Snippet::GetForm

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1071 · function

```
Clause::EForm Verse::Vst::Snippet::GetForm() const
```

AST · строки 1071–1071

```
1071 Возвращает _Form
```

<a id="sym-1596145"></a>

## Verse::Vst::Snippet::SetForm

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1072 · function

```
void Verse::Vst::Snippet::SetForm(Clause::EForm Form)
```

Выполняет присваивание _Form из Form. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1072–1072

```
1072 Записывает в _Form значение Form
```

<a id="sym-1596146"></a>

## Verse::Vst::Snippet::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1074 · prototype

```
TNodeRef<Node> Verse::Vst::Snippet::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593326)

<a id="sym-1596147"></a>

## Verse::Vst::Snippet::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1075 · prototype

```
void Verse::Vst::Snippet::CloneNodeFields(Snippet * DestNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593327)

<a id="sym-1596148"></a>

## Verse::Vst::Module::Module

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1091 · function

```
Verse::Vst::Module::Module(const CUTF8StringView & Name)
```

AST · строки 1091–1091

```
1091 Инициализирует — : Node(StaticType), _Name(Name)
1091 Пустое тело функции.
```

<a id="sym-1596149"></a>

## Verse::Vst::Module::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1093 · prototype

```
TNodeRef<Node> Verse::Vst::Module::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593322)

<a id="sym-1596150"></a>

## Verse::Vst::Module::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1094 · prototype

```
void Verse::Vst::Module::CloneNodeFields(Module * DestNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593323)

<a id="sym-1596151"></a>

## Verse::Vst::Package::Package

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1108 · function

```
Verse::Vst::Package::Package(const CUTF8StringView & Name)
```

AST · строки 1108–1109

```
1108 Инициализирует — : Node(StaticType), _Name(Name), _DependencyPackages()
1109 Пустое тело функции.
```

<a id="sym-1596152"></a>

## Verse::Vst::Package::FindOrAddModule

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1158 · prototype

```
TNodeRef<Module> Verse::Vst::Package::FindOrAddModule(const CUTF8StringView & ModuleName,const CUTF8StringView & ParentModuleName=CUTF8StringView ())
```

[Разбор связанной реализации](symbols-1594.md#sym-1593295)

<a id="sym-1596153"></a>

## Verse::Vst::Package::FindModule

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1159 · prototype

```
uLang::TOptional<TNodeRef<Module>> Verse::Vst::Package::FindModule(const Node & ModuleContainer,const CUTF8StringView & ModuleName)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593296)

<a id="sym-1596154"></a>

## Verse::Vst::Package::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1161 · prototype

```
TNodeRef<Node> Verse::Vst::Package::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593297)

<a id="sym-1596155"></a>

## Verse::Vst::Package::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1162 · prototype

```
void Verse::Vst::Package::CloneNodeFields(Package * DestNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593317)

<a id="sym-1596156"></a>

## Verse::Vst::Project::Project

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1170 · function

```
Verse::Vst::Project::Project(const CUTF8StringView & Name)
```

AST · строки 1170–1170

```
1170 Инициализирует — : Node(StaticType), _Name(Name)
1170 Пустое тело функции.
```

<a id="sym-1596157"></a>

## Verse::Vst::Project::FindOrAddModule

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1178 · prototype

```
const TNodeRef<Module> & Verse::Vst::Project::FindOrAddModule(const CUTF8StringView & ModuleName,const CUTF8StringView & FilePath,const CUTF8StringView & ParentModuleName=CUTF8StringView ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1596158"></a>

## Verse::Vst::Project::FindModule

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1179 · prototype

```
uLang::TOptional<TNodeRef<Module>> Verse::Vst::Project::FindModule(const Node & ModuleContainer,const CUTF8StringView & ModuleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1596159"></a>

## Verse::Vst::Project::RemovePackagesWithName

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1189 · function

```
bool Verse::Vst::Project::RemovePackagesWithName(const CUTF8StringView & PackageName)
```

AST · строки 1189–1214

```
1193 Объявляет — NodeArray& Children = this->AccessChildren();
1194 Объявляет — const int32_t NumChildren = Children.Num();
1195 Если (NumChildren == 0)
1197   Возвращает false
1199 Объявляет — int32_t NumPackagesRemoved = 0;
1200 Цикл — for (int32_t Index = NumChildren - 1; Index >= 0; --Index)
1202   Объявляет — TNodeRef<Node> CurChild = Children[Index];
1203   Если (!CurChild->IsA<Package>())
1205     Переходит к следующей итерации — continue;
1207   Если (CurChild->As<Package>()._Name == PackageName)
1209     Вызывает Children.RemoveAt(Index)
1210     Операция — ++NumPackagesRemoved
1213 Возвращает NumPackagesRemoved > 0
```

<a id="sym-1596160"></a>

## Verse::Vst::Project::ReplaceSnippet

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1216 · function

```
bool Verse::Vst::Project::ReplaceSnippet(const CUTF8StringView & PathOfOldSnippetToReplace,TNodeRef<Snippet> NewSnippet,TNodePtr<Snippet> * OutOldSnippet=nullptr)
```

AST · строки 1216–1262

```
1218 Перебор — for (const TNodeRef<Node>& CurChild : this->_Children)
1220   Если (CurChild->IsA<Package>())
1222     Объявляет — Package& CurPackage = CurChild->As<Package>();
1223     Перебор — for (const TNodeRef<Node>& CurPkgChild : CurPackage.GetChildren())
1225       Если (CurPkgChild->IsA<Module>())
1227         Объявляет — Module& CurModule = CurPkgChild->As<Module>();
1228         Перебор — for (const TNodeRef<Node>& CurModuleChild : CurModule.GetChildren())
1230           Если (CurModuleChild->IsA<Snippet>())
1232             Объявляет — Snippet& CurSnippet = CurModuleChild->As<Snippet>();
1233             Если (CurSnippet._Path == PathOfOldSnippetToReplace)
1235               Если (OutOldSnippet != nullptr)
1237                 Записывает в *OutOldSnippet значение CurModuleChild.As<Snippet>()
1239               Вызывает CurSnippet.ReplaceSelfWith(NewSnippet)
1240               Возвращает true
1245       Иначе
1245         Если (CurPkgChild->IsA<Snippet>())
1247           Объявляет — Snippet& CurSnippet = CurPkgChild->As<Snippet>();
1248           Если (CurSnippet._Path == PathOfOldSnippetToReplace)
1250             Если (OutOldSnippet != nullptr)
1252               Записывает в *OutOldSnippet значение CurPkgChild.As<Snippet>()
1254             Вызывает CurSnippet.ReplaceSelfWith(NewSnippet)
1255             Возвращает true
1261 Возвращает false
```

<a id="sym-1596161"></a>

## Verse::Vst::Project::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1264 · prototype

```
TNodeRef<Node> Verse::Vst::Project::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593318)

<a id="sym-1596162"></a>

## Verse::Vst::Project::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1265 · prototype

```
void Verse::Vst::Project::CloneNodeFields(Project * DestNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593319)

<a id="sym-1596163"></a>

## Verse::Vst::Definition::Definition

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1302 · function

```
Verse::Vst::Definition::Definition(const SLocus & Whence,const TNodeRef<Node> & Lhs,const TNodeRef<Node> & Rhs)
```

AST · строки 1302–1307

```
1302 Инициализирует — : Node(StaticType, Whence)
1304 Вызывает _Children.Reserve(2)
1305 Вызывает AppendChildInternal(Lhs)
1306 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596164"></a>

## Verse::Vst::Definition::Definition

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1310 · function

```
Verse::Vst::Definition::Definition(const SLocus & Whence)
```

AST · строки 1310–1312

```
1310 Инициализирует — : Node(StaticType, Whence)
1311 Пустое тело функции.
```

<a id="sym-1596165"></a>

## Verse::Vst::Definition::GetOperandLeft

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1314 · function

```
const TNodeRef<Node> & Verse::Vst::Definition::GetOperandLeft() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 1314–1314

```
1314 Возвращает _Children[0]
```

<a id="sym-1596166"></a>

## Verse::Vst::Definition::GetOperandRight

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1315 · function

```
const TNodeRef<Node> & Verse::Vst::Definition::GetOperandRight() const
```

Возвращает результат индексирования _Children значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 1315–1315

```
1315 Возвращает _Children[1]
```

<a id="sym-1596167"></a>

## Verse::Vst::Definition::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1317 · prototype

```
TNodeRef<Node> Verse::Vst::Definition::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593347)

<a id="sym-1596168"></a>

## Verse::Vst::Assignment::Assignment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1343 · function

```
Verse::Vst::Assignment::Assignment(const SLocus & Whence,const TNodeRef<Node> & lhs,EOp InOp,const TNodeRef<Node> & rhs)
```

AST · строки 1343–1350

```
1343 Инициализирует — : Node(StaticType, Whence)
1345 Вызывает _Children.Reserve(2)
1346 Вызывает AppendChildInternal(lhs)
1348 Вызывает rhs->SetTag(static_cast<uint8_t>(InOp))
1349 Вызывает AppendChildInternal(rhs)
```

<a id="sym-1596169"></a>

## Verse::Vst::Assignment::Assignment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1353 · function

```
Verse::Vst::Assignment::Assignment(const SLocus & Whence)
```

AST · строки 1353–1355

```
1353 Инициализирует — : Node(StaticType, Whence)
1354 Пустое тело функции.
```

<a id="sym-1596170"></a>

## Verse::Vst::Assignment::GetOperandLeft

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1357 · function

```
const TNodeRef<Node> & Verse::Vst::Assignment::GetOperandLeft() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 1357–1357

```
1357 Возвращает _Children[0]
```

<a id="sym-1596171"></a>

## Verse::Vst::Assignment::GetOperandRight

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1358 · function

```
const TNodeRef<Node> & Verse::Vst::Assignment::GetOperandRight() const
```

Возвращает результат индексирования _Children значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 1358–1358

```
1358 Возвращает _Children[1]
```

<a id="sym-1596172"></a>

## Verse::Vst::Assignment::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1360 · prototype

```
TNodeRef<Node> Verse::Vst::Assignment::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593350)

<a id="sym-1596173"></a>

## Verse::Vst::AssignmentOpAsCString

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1363 · function

```
const char * Verse::Vst::AssignmentOpAsCString(Assignment::EOp Op)
```

AST · строки 1363–1374

```
1365 Выбор ветви — switch(Op)
1367   Ветка Assignment::EOp::assign
1367     Возвращает "assign"
1368   Ветка Assignment::EOp::addAssign
1368     Возвращает "addAssign"
1369   Ветка Assignment::EOp::subAssign
1369     Возвращает "subAssign"
1370   Ветка Assignment::EOp::mulAssign
1370     Возвращает "mulAssign"
1371   Ветка Assignment::EOp::divAssign
1371     Возвращает "divAssign"
1372   Ветка default
1372     Вызывает ULANG_UNREACHABLE()
1373 Операция — ;
```

<a id="sym-1596174"></a>

## Verse::Vst::FlowIf::FlowIf

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1411 · function

```
Verse::Vst::FlowIf::FlowIf(const SLocus & Whence)
```

AST · строки 1411–1411

```
1411 Инициализирует — : Node(StaticType, Whence)
1411 Пустое тело функции.
```

<a id="sym-1596175"></a>

## Verse::Vst::FlowIf::AddIfIdentifier

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1413 · function

```
void Verse::Vst::FlowIf::AddIfIdentifier(const TNodeRef<Node> & Child)
```

AST · строки 1413–1413

```
1413 Вызывает Child->SetTag(static_cast<uint8_t>(ClauseTag::if_identifier))
1413 Вызывает AppendChildInternal(Child)
```

<a id="sym-1596176"></a>

## Verse::Vst::FlowIf::AddCondition

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1414 · function

```
void Verse::Vst::FlowIf::AddCondition(const TNodeRef<Node> & Child)
```

AST · строки 1414–1414

```
1414 Вызывает Child->SetTag(static_cast<uint8_t>(ClauseTag::condition))
1414 Вызывает AppendChildInternal(Child)
```

<a id="sym-1596177"></a>

## Verse::Vst::FlowIf::AddBody

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1415 · function

```
void Verse::Vst::FlowIf::AddBody(const TNodeRef<Node> & Child)
```

AST · строки 1415–1415

```
1415 Вызывает Child->SetTag(static_cast<uint8_t>(ClauseTag::then_body))
1415 Вызывает AppendChildInternal(Child)
```

<a id="sym-1596178"></a>

## Verse::Vst::FlowIf::AddElseBody

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1416 · function

```
void Verse::Vst::FlowIf::AddElseBody(const TNodeRef<Node> & Child)
```

AST · строки 1416–1416

```
1416 Вызывает Child->SetTag(static_cast<uint8_t>(ClauseTag::else_body))
1416 Вызывает AppendChildInternal(Child)
```

<a id="sym-1596179"></a>

## Verse::Vst::FlowIf::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1418 · prototype

```
TNodeRef<Node> Verse::Vst::FlowIf::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593331)

<a id="sym-1596180"></a>

## Verse::Vst::BinaryOpLogicalOr::BinaryOpLogicalOr

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1424 · function

```
Verse::Vst::BinaryOpLogicalOr::BinaryOpLogicalOr(const SLocus & Whence,const TNodeRef<Node> & Lhs,const TNodeRef<Node> & Rhs)
```

AST · строки 1424–1430

```
1425 Инициализирует — : Node(StaticType, Whence)
1427 Вызывает _Children.Reserve(2)
1428 Вызывает AppendChild(Lhs)
1429 Вызывает AppendChild(Rhs)
```

<a id="sym-1596181"></a>

## Verse::Vst::BinaryOpLogicalOr::BinaryOpLogicalOr

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1433 · function

```
Verse::Vst::BinaryOpLogicalOr::BinaryOpLogicalOr(const SLocus & Whence)
```

AST · строки 1433–1436

```
1434 Инициализирует — : Node(StaticType, Whence)
1435 Пустое тело функции.
```

<a id="sym-1596182"></a>

## Verse::Vst::BinaryOpLogicalOr::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1438 · function

```
void Verse::Vst::BinaryOpLogicalOr::AppendChild(const TNodeRef<Node> & Rhs)
```

Передаёт управление AppendChildInternal с аргументами Rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1438–1438

```
1438 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596183"></a>

## Verse::Vst::BinaryOpLogicalOr::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1440 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpLogicalOr::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593344)

<a id="sym-1596184"></a>

## Verse::Vst::BinaryOpLogicalAnd::BinaryOpLogicalAnd

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1446 · function

```
Verse::Vst::BinaryOpLogicalAnd::BinaryOpLogicalAnd(const SLocus & Whence,const TNodeRef<Node> & Lhs,const TNodeRef<Node> & Rhs)
```

AST · строки 1446–1452

```
1447 Инициализирует — : Node(StaticType, Whence)
1449 Вызывает _Children.Reserve(2)
1450 Вызывает AppendChild(Lhs)
1451 Вызывает AppendChild(Rhs)
```

<a id="sym-1596185"></a>

## Verse::Vst::BinaryOpLogicalAnd::BinaryOpLogicalAnd

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1455 · function

```
Verse::Vst::BinaryOpLogicalAnd::BinaryOpLogicalAnd(const SLocus & Whence)
```

AST · строки 1455–1458

```
1456 Инициализирует — : Node(StaticType, Whence)
1457 Пустое тело функции.
```

<a id="sym-1596186"></a>

## Verse::Vst::BinaryOpLogicalAnd::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1460 · function

```
void Verse::Vst::BinaryOpLogicalAnd::AppendChild(const TNodeRef<Node> & Rhs)
```

Передаёт управление AppendChildInternal с аргументами Rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1460–1460

```
1460 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596187"></a>

## Verse::Vst::BinaryOpLogicalAnd::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1462 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpLogicalAnd::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593343)

<a id="sym-1596188"></a>

## Verse::Vst::PrefixOpLogicalNot::PrefixOpLogicalNot

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1468 · function

```
Verse::Vst::PrefixOpLogicalNot::PrefixOpLogicalNot(const SLocus & Whence,const TNodeRef<Node> & Rhs)
```

AST · строки 1468–1472

```
1469 Инициализирует — : Node(StaticType, Whence)
1471 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596189"></a>

## Verse::Vst::PrefixOpLogicalNot::PrefixOpLogicalNot

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1475 · function

```
Verse::Vst::PrefixOpLogicalNot::PrefixOpLogicalNot(const SLocus & Whence)
```

AST · строки 1475–1478

```
1476 Инициализирует — : Node(StaticType, Whence)
1477 Пустое тело функции.
```

<a id="sym-1596190"></a>

## Verse::Vst::PrefixOpLogicalNot::GetInnerNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1480 · function

```
const TNodeRef<Node> & Verse::Vst::PrefixOpLogicalNot::GetInnerNode() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 1480–1480

```
1480 Возвращает _Children[0]
```

<a id="sym-1596191"></a>

## Verse::Vst::PrefixOpLogicalNot::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1482 · prototype

```
TNodeRef<Node> Verse::Vst::PrefixOpLogicalNot::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593340)

<a id="sym-1596192"></a>

## Verse::Vst::BinaryOpCompare::BinaryOpCompare

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1491 · function

```
Verse::Vst::BinaryOpCompare::BinaryOpCompare(const SLocus & Whence,const TNodeRef<Node> & lhs,op in_op,const TNodeRef<Node> & rhs)
```

AST · строки 1491–1498

```
1492 Инициализирует — : Node(StaticType, Whence)
1494 Вызывает _Children.Reserve(2)
1495 Вызывает AppendChildInternal(lhs)
1496 Вызывает AppendChildInternal(rhs)
1497 Вызывает rhs->SetTag(static_cast<uint8_t>(in_op))
```

<a id="sym-1596193"></a>

## Verse::Vst::BinaryOpCompare::BinaryOpCompare

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1501 · function

```
Verse::Vst::BinaryOpCompare::BinaryOpCompare(const SLocus & Whence)
```

AST · строки 1501–1504

```
1502 Инициализирует — : Node(StaticType, Whence)
1503 Пустое тело функции.
```

<a id="sym-1596194"></a>

## Verse::Vst::BinaryOpCompare::GetOperandLeft

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1506 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpCompare::GetOperandLeft() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

AST · строки 1506–1506

```
1506 Возвращает _Children[0]
```

<a id="sym-1596195"></a>

## Verse::Vst::BinaryOpCompare::GetOperandRight

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1507 · function

```
TNodeRef<Node> Verse::Vst::BinaryOpCompare::GetOperandRight() const
```

Возвращает результат индексирования _Children значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

AST · строки 1507–1507

```
1507 Возвращает _Children[1]
```

<a id="sym-1596196"></a>

## Verse::Vst::BinaryOpCompare::GetOp

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1508 · function

```
op Verse::Vst::BinaryOpCompare::GetOp() const
```

AST · строки 1508–1508

```
1508 Возвращает _Children[1]->GetTag<op>()
```

<a id="sym-1596197"></a>

## Verse::Vst::BinaryOpCompare::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1510 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpCompare::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593342)

<a id="sym-1596198"></a>

## Verse::Vst::BinaryCompareOpAsCString

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1513 · function

```
const char * Verse::Vst::BinaryCompareOpAsCString(BinaryOpCompare::op Op)
```

AST · строки 1513–1525

```
1515 Выбор ветви — switch(Op)
1517   Ветка BinaryOpCompare::op::lt
1517     Возвращает "lt"
1518   Ветка BinaryOpCompare::op::lteq
1518     Возвращает "lteq"
1519   Ветка BinaryOpCompare::op::gt
1519     Возвращает "gt"
1520   Ветка BinaryOpCompare::op::gteq
1520     Возвращает "gteq"
1521   Ветка BinaryOpCompare::op::eq
1521     Возвращает "eq"
1522   Ветка BinaryOpCompare::op::noteq
1522     Возвращает "noteq"
1523   Ветка default
1523     Вызывает ULANG_UNREACHABLE()
1524 Операция — ;
```

<a id="sym-1596199"></a>

## Verse::Vst::BinaryCompareOpFlip

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1527 · function

```
BinaryOpCompare::op Verse::Vst::BinaryCompareOpFlip(BinaryOpCompare::op Op)
```

AST · строки 1527–1539

```
1529 Выбор ветви — switch(Op)
1531   Ветка BinaryOpCompare::op::lt
1531     Возвращает BinaryOpCompare::op::gt
1532   Ветка BinaryOpCompare::op::lteq
1532     Возвращает BinaryOpCompare::op::gteq
1533   Ветка BinaryOpCompare::op::gt
1533     Возвращает BinaryOpCompare::op::lt
1534   Ветка BinaryOpCompare::op::gteq
1534     Возвращает BinaryOpCompare::op::lteq
1535   Ветка BinaryOpCompare::op::eq
1535     Возвращает BinaryOpCompare::op::noteq
1536   Ветка BinaryOpCompare::op::noteq
1536     Возвращает BinaryOpCompare::op::eq
1537   Ветка default
1537     Вызывает ULANG_UNREACHABLE()
```

<a id="sym-1596200"></a>

## Verse::Vst::Where::Where

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1547 · function

```
Verse::Vst::Where::Where(const SLocus & Whence,const TNodeRef<Node> & Lhs,const NodeArray & RhsArray)
```

AST · строки 1547–1556

```
1548 Инициализирует — : Node(StaticType, Whence)
1550 Вызывает _Children.Reserve(1 + RhsArray.Num())
1551 Вызывает AppendChildInternal(Lhs)
1552 Перебор — for (const TNodeRef<Node>& Rhs : RhsArray)
1554   Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596201"></a>

## Verse::Vst::Where::Where

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1559 · function

```
Verse::Vst::Where::Where(const SLocus & Whence)
```

AST · строки 1559–1562

```
1560 Инициализирует — : Node(StaticType, Whence)
1561 Пустое тело функции.
```

<a id="sym-1596202"></a>

## Verse::Vst::Where::GetLhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1564 · function

```
TNodeRef<Node> Verse::Vst::Where::GetLhs() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

AST · строки 1564–1567

```
1566 Возвращает _Children[0]
```

<a id="sym-1596203"></a>

## Verse::Vst::Where::SetLhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1569 · function

```
void Verse::Vst::Where::SetLhs(TNodeRef<Node> Lhs)
```

AST · строки 1569–1572

```
1571 Вызывает SetChildAt(0, Move(Lhs))
```

<a id="sym-1596204"></a>

## Verse::Vst::Where::GetRhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1574 · function

```
RhsView Verse::Vst::Where::GetRhs() const
```

AST · строки 1574–1577

```
1576 Возвращает {_Children.begin() + 1, _Children.end()}
```

<a id="sym-1596205"></a>

## Verse::Vst::Where::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1579 · prototype

```
TNodeRef<Node> Verse::Vst::Where::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593349)

<a id="sym-1596206"></a>

## Verse::Vst::Mutation::Mutation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1593 · function

```
Verse::Vst::Mutation::Mutation(const SLocus & Whence,const TNodeRef<Node> & Child,EKeyword Keyword,bool bLive)
```

AST · строки 1593–1600

```
1594 Инициализирует — : Node(StaticType, Whence) , _Keyword(Keyword) , _bLive(bLive)
1598 Вызывает _Children.Reserve(1)
1599 Вызывает AppendChildInternal(Child)
```

<a id="sym-1596207"></a>

## Verse::Vst::Mutation::Mutation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1603 · function

```
Verse::Vst::Mutation::Mutation(const SLocus & Whence,EKeyword Keyword,bool bLive)
```

AST · строки 1603–1608

```
1604 Инициализирует — : Node(StaticType, Whence) , _Keyword(Keyword) , _bLive(bLive)
1607 Пустое тело функции.
```

<a id="sym-1596208"></a>

## Verse::Vst::Mutation::Child

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1610 · function

```
TNodeRef<Node> Verse::Vst::Mutation::Child() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

AST · строки 1610–1613

```
1612 Возвращает _Children[0]
```

<a id="sym-1596209"></a>

## Verse::Vst::Mutation::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1619 · prototype

```
TNodeRef<Node> Verse::Vst::Mutation::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593341)

<a id="sym-1596210"></a>

## Verse::Vst::TypeSpec::TypeSpec

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1629 · function

```
Verse::Vst::TypeSpec::TypeSpec(const SLocus & Whence,const TNodeRef<Node> & Lhs,const TNodeRef<Node> & Rhs)
```

AST · строки 1629–1636

```
1630 Инициализирует — : Node(NodeType::TypeSpec, Whence) , _TypeSpecComments()
1633 Вызывает _Children.Reserve(2)
1634 Вызывает AppendChildInternal(Lhs)
1635 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596211"></a>

## Verse::Vst::TypeSpec::TypeSpec

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1638 · function

```
Verse::Vst::TypeSpec::TypeSpec(const SLocus & Whence,const TNodeRef<Node> & Rhs)
```

AST · строки 1638–1644

```
1639 Инициализирует — : Node(NodeType::TypeSpec, Whence) , _TypeSpecComments()
1642 Вызывает _Children.Reserve(1)
1643 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596212"></a>

## Verse::Vst::TypeSpec::TypeSpec

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1647 · function

```
Verse::Vst::TypeSpec::TypeSpec(const SLocus & Whence)
```

AST · строки 1647–1652

```
1648 Инициализирует — : Node(NodeType::TypeSpec, Whence) , _TypeSpecComments()
1650 Пустое тело функции.
```

<a id="sym-1596213"></a>

## Verse::Vst::TypeSpec::HasLhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1654 · function

```
bool Verse::Vst::TypeSpec::HasLhs() const
```

AST · строки 1654–1654

```
1654 Возвращает _Children.Num() == 2
```

<a id="sym-1596214"></a>

## Verse::Vst::TypeSpec::GetLhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1655 · function

```
TNodeRef<Node> Verse::Vst::TypeSpec::GetLhs() const
```

AST · строки 1655–1655

```
1655 Вызывает ULANG_ASSERTF(HasLhs(), "Lhs assumes we have at least two children.")
1655 Возвращает _Children[0]
```

<a id="sym-1596215"></a>

## Verse::Vst::TypeSpec::TakeLhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1656 · function

```
TNodeRef<Node> Verse::Vst::TypeSpec::TakeLhs()
```

AST · строки 1656–1656

```
1656 Вызывает ULANG_ASSERTF(HasLhs(), "Lhs assumes we have at least two children.")
1656 Возвращает TakeChildAt(0, MakeStub(Whence()))
```

<a id="sym-1596216"></a>

## Verse::Vst::TypeSpec::GetRhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1657 · function

```
TNodeRef<Node> Verse::Vst::TypeSpec::GetRhs() const
```

AST · строки 1657–1657

```
1657 Возвращает _Children[_Children.Num()-1]
```

<a id="sym-1596217"></a>

## Verse::Vst::TypeSpec::TakeRhs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1658 · function

```
TNodeRef<Node> Verse::Vst::TypeSpec::TakeRhs()
```

AST · строки 1658–1658

```
1658 Возвращает TakeChildAt(_Children.Num()-1, MakeStub(Whence()))
```

<a id="sym-1596218"></a>

## Verse::Vst::TypeSpec::AppendTypeSpecComment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1660 · function

```
void Verse::Vst::TypeSpec::AppendTypeSpecComment(const TNodeRef<Node> & NewComment)
```

AST · строки 1660–1664

```
1662 Вызывает NewComment->SetParentInternal(GetSharedSelf())
1663 Вызывает _TypeSpecComments.Add(NewComment)
```

<a id="sym-1596219"></a>

## Verse::Vst::TypeSpec::AppendTypeSpecComment

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1666 · function

```
void Verse::Vst::TypeSpec::AppendTypeSpecComment(TNodeRef<Node> && NewComment)
```

AST · строки 1666–1670

```
1668 Вызывает NewComment->SetParentInternal(GetSharedSelf())
1669 Вызывает _TypeSpecComments.Emplace(NewComment)
```

<a id="sym-1596220"></a>

## Verse::Vst::TypeSpec::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1672 · prototype

```
TNodeRef<Node> Verse::Vst::TypeSpec::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593338)

<a id="sym-1596221"></a>

## Verse::Vst::TypeSpec::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1673 · prototype

```
void Verse::Vst::TypeSpec::CloneNodeFields(TypeSpec * DestNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593339)

<a id="sym-1596222"></a>

## Verse::Vst::Identifier::Identifier

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1686 · function

```
Verse::Vst::Identifier::Identifier(const CUTF8StringView & InName,const SLocus & Whence,const bool bCanBeQualified)
```

AST · строки 1686–1690

```
1687 Инициализирует — : CAtom(InName, StaticType, Whence) , _QualifierPostComments() , _QualifierPreComments() , _bCanBeQualified(bCanBeQualified)
1690 Пустое тело функции.
```

<a id="sym-1596223"></a>

## Verse::Vst::Identifier::Identifier

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1691 · function

```
Verse::Vst::Identifier::Identifier(const CUTF8StringView & InName,const SLocus & Whence)
```

AST · строки 1691–1695

```
1692 Инициализирует — : CAtom(InName, StaticType, Whence) , _QualifierPostComments() , _QualifierPreComments() , _bCanBeQualified(true)
1695 Пустое тело функции.
```

<a id="sym-1596224"></a>

## Verse::Vst::Identifier::SetCanBeQualified

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1697 · function

```
void Verse::Vst::Identifier::SetCanBeQualified(const bool bCanBeQualified)
```

Выполняет присваивание _bCanBeQualified из bCanBeQualified. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1697–1697

```
1697 Записывает в _bCanBeQualified значение bCanBeQualified
```

<a id="sym-1596225"></a>

## Verse::Vst::Identifier::CanBeQualified

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1698 · function

```
bool Verse::Vst::Identifier::CanBeQualified() const
```

AST · строки 1698–1698

```
1698 Возвращает _bCanBeQualified
```

<a id="sym-1596226"></a>

## Verse::Vst::Identifier::IsQualified

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1699 · function

```
bool Verse::Vst::Identifier::IsQualified() const
```

AST · строки 1699–1699

```
1699 Возвращает _Children.Num() > 0
```

<a id="sym-1596227"></a>

## Verse::Vst::Identifier::GetQualification

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1700 · function

```
const TNodeRef<Node> & Verse::Vst::Identifier::GetQualification() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 1700–1700

```
1700 Возвращает _Children[0]
```

<a id="sym-1596228"></a>

## Verse::Vst::Identifier::AddQualifier

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1709 · prototype

```
bool Verse::Vst::Identifier::AddQualifier(const uLang::CUTF8StringView & InQualifier)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593313)

Комментарий исходника

```
Adds a qualifier if un-qualified.

@param InQualifier 	The text of the qualification to add.

@return 			`true` if the qualification succeeded, or `false` if a qualifier was already present.
```

<a id="sym-1596229"></a>

## Verse::Vst::Identifier::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1711 · prototype

```
TNodeRef<Node> Verse::Vst::Identifier::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593314)

<a id="sym-1596230"></a>

## Verse::Vst::Identifier::CloneNodeFields

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1712 · prototype

```
void Verse::Vst::Identifier::CloneNodeFields(Identifier * DestNode) const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593315)

<a id="sym-1596231"></a>

## Verse::Vst::Operator::Operator

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1722 · function

```
Verse::Vst::Operator::Operator(const CUTF8StringView & InSourceText,const SLocus & Whence)
```

AST · строки 1722–1724

```
1723 Инициализирует — : CAtom(InSourceText, StaticType, Whence)
1724 Пустое тело функции.
```

<a id="sym-1596232"></a>

## Verse::Vst::Operator::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1725 · prototype

```
TNodeRef<Node> Verse::Vst::Operator::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593324)

<a id="sym-1596233"></a>

## Verse::Vst::BinaryOp::BinaryOp

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1732 · function

```
Verse::Vst::BinaryOp::BinaryOp(const SLocus & Whence,Vst::NodeType NodeType)
```

AST · строки 1732–1732

```
1732 Инициализирует — : Node(NodeType, Whence)
1732 Пустое тело функции.
```

<a id="sym-1596234"></a>

## Verse::Vst::BinaryOp::BinaryOp

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1733 · function

```
Verse::Vst::BinaryOp::BinaryOp(const SLocus & Whence,const TNodeRef<Node> & LhsOperand,Vst::NodeType NodeType)
```

AST · строки 1733–1738

```
1734 Инициализирует — : Node(NodeType, Whence)
1736 Вызывает LhsOperand->SetTag((uint8_t)op::Operand)
1737 Вызывает AppendChildInternal(LhsOperand)
```

<a id="sym-1596235"></a>

## Verse::Vst::BinaryOp::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1740 · function

```
void Verse::Vst::BinaryOp::AppendChild(op in_op,const TNodeRef<Node> in_child)
```

AST · строки 1740–1744

```
1742 Вызывает in_child->SetTag(static_cast<uint8_t>(in_op))
1743 Вызывает AppendChildInternal(in_child)
```

<a id="sym-1596236"></a>

## Verse::Vst::BinaryOp::AppendOperation_Internal

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1747 · function

```
void Verse::Vst::BinaryOp::AppendOperation_Internal(const TNodeRef<Node> & InOperator,const TNodeRef<Node> & Operand)
```

AST · строки 1747–1754

```
1749 Вызывает InOperator->SetTag((uint8_t)op::Operator)
1750 Вызывает AppendChildInternal(InOperator)
1752 Вызывает Operand->SetTag((uint8_t)op::Operand)
1753 Вызывает AppendChildInternal(Operand)
```

<a id="sym-1596237"></a>

## Verse::Vst::BinaryOpAddSub::BinaryOpAddSub

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1761 · function

```
Verse::Vst::BinaryOpAddSub::BinaryOpAddSub(const SLocus & Whence)
```

AST · строки 1761–1761

```
1761 Инициализирует — : BinaryOp(Whence, StaticType)
1761 Пустое тело функции.
```

<a id="sym-1596238"></a>

## Verse::Vst::BinaryOpAddSub::BinaryOpAddSub

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1762 · function

```
Verse::Vst::BinaryOpAddSub::BinaryOpAddSub(const SLocus & Whence,const TNodeRef<Node> & LhsOperand)
```

AST · строки 1762–1765

```
1763 Инициализирует — : BinaryOp(Whence, LhsOperand, StaticType)
1764 Пустое тело функции.
```

<a id="sym-1596239"></a>

## Verse::Vst::BinaryOpAddSub::AppendAddOperation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1767 · prototype

```
void Verse::Vst::BinaryOpAddSub::AppendAddOperation(const SLocus & AddWhence,const TNodeRef<Node> & RhsOperand)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593298)

<a id="sym-1596240"></a>

## Verse::Vst::BinaryOpAddSub::AppendSubOperation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1768 · prototype

```
void Verse::Vst::BinaryOpAddSub::AppendSubOperation(const SLocus & SubWhence,const TNodeRef<Node> & RhsOperand)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593299)

<a id="sym-1596241"></a>

## Verse::Vst::BinaryOpAddSub::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1770 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpAddSub::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593300)

<a id="sym-1596242"></a>

## Verse::Vst::BinaryOpMulDivInfix::BinaryOpMulDivInfix

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1777 · function

```
Verse::Vst::BinaryOpMulDivInfix::BinaryOpMulDivInfix(const SLocus & Whence)
```

AST · строки 1777–1777

```
1777 Инициализирует — : BinaryOp(Whence, StaticType)
1777 Пустое тело функции.
```

<a id="sym-1596243"></a>

## Verse::Vst::BinaryOpMulDivInfix::BinaryOpMulDivInfix

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1778 · function

```
Verse::Vst::BinaryOpMulDivInfix::BinaryOpMulDivInfix(const SLocus & Whence,const TNodeRef<Node> & LhsOperand)
```

AST · строки 1778–1781

```
1779 Инициализирует — : BinaryOp(Whence, LhsOperand, StaticType)
1780 Пустое тело функции.
```

<a id="sym-1596244"></a>

## Verse::Vst::BinaryOpMulDivInfix::AppendInfixOperation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1783 · function

```
void Verse::Vst::BinaryOpMulDivInfix::AppendInfixOperation(const TNodeRef<Identifier> & OpIdentifier,const TNodeRef<Node> & RhsOperand)
```

Передаёт управление AppendOperation_Internal с аргументами OpIdentifier, RhsOperand. Сам вызов записан как отдельная инструкция.

AST · строки 1783–1786

```
1785 Вызывает AppendOperation_Internal(OpIdentifier, RhsOperand)
```

<a id="sym-1596245"></a>

## Verse::Vst::BinaryOpMulDivInfix::AppendMulOperation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1788 · prototype

```
void Verse::Vst::BinaryOpMulDivInfix::AppendMulOperation(const SLocus & MulWhence,const TNodeRef<Node> & RhsOperand)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593301)

<a id="sym-1596246"></a>

## Verse::Vst::BinaryOpMulDivInfix::AppendDivOperation

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1789 · prototype

```
void Verse::Vst::BinaryOpMulDivInfix::AppendDivOperation(const SLocus & DivWhence,const TNodeRef<Node> & RhsOperand)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593302)

<a id="sym-1596247"></a>

## Verse::Vst::BinaryOpMulDivInfix::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1791 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpMulDivInfix::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593303)

<a id="sym-1596248"></a>

## Verse::Vst::BinaryOpRange::BinaryOpRange

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1797 · function

```
Verse::Vst::BinaryOpRange::BinaryOpRange(const SLocus & Whence,const TNodeRef<Node> & Lhs,const TNodeRef<Node> & Rhs)
```

AST · строки 1797–1803

```
1798 Инициализирует — : Node(StaticType, Whence)
1800 Вызывает _Children.Reserve(2)
1801 Вызывает AppendChild(Lhs)
1802 Вызывает AppendChild(Rhs)
```

<a id="sym-1596249"></a>

## Verse::Vst::BinaryOpRange::BinaryOpRange

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1806 · function

```
Verse::Vst::BinaryOpRange::BinaryOpRange(const SLocus & Whence)
```

AST · строки 1806–1809

```
1807 Инициализирует — : Node(StaticType, Whence)
1808 Пустое тело функции.
```

<a id="sym-1596250"></a>

## Verse::Vst::BinaryOpRange::AppendChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1811 · function

```
void Verse::Vst::BinaryOpRange::AppendChild(const TNodeRef<Node> & Rhs)
```

Передаёт управление AppendChildInternal с аргументами Rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1811–1811

```
1811 Вызывает AppendChildInternal(Rhs)
```

<a id="sym-1596251"></a>

## Verse::Vst::BinaryOpRange::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1813 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpRange::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593345)

<a id="sym-1596252"></a>

## Verse::Vst::BinaryOpArrow::BinaryOpArrow

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1819 · function

```
Verse::Vst::BinaryOpArrow::BinaryOpArrow(const SLocus & Whence,const TNodeRef<Node> & Lhs,const TNodeRef<Node> & Rhs)
```

AST · строки 1819–1825

```
1820 Инициализирует — : Node(StaticType, Whence)
1822 Вызывает _Children.Reserve(2)
1823 Вызывает AppendChild(Lhs)
1824 Вызывает AppendChild(Rhs)
```

<a id="sym-1596253"></a>

## Verse::Vst::BinaryOpArrow::BinaryOpArrow

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1828 · function

```
Verse::Vst::BinaryOpArrow::BinaryOpArrow(const SLocus & Whence)
```

AST · строки 1828–1830

```
1828 Инициализирует — : Node(StaticType, Whence)
1829 Пустое тело функции.
```

<a id="sym-1596254"></a>

## Verse::Vst::BinaryOpArrow::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1832 · prototype

```
TNodeRef<Node> Verse::Vst::BinaryOpArrow::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593346)

<a id="sym-1596255"></a>

## Verse::Vst::PrePostCall::PrePostCall

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1841 · function

```
Verse::Vst::PrePostCall::PrePostCall(const TNodeRef<Node> & FirstChild,const SLocus & Whence)
```

AST · строки 1841–1844

```
1841 Инициализирует — : Node(StaticType, Whence)
1843 Вызывает AppendChild(FirstChild)
```

<a id="sym-1596256"></a>

## Verse::Vst::PrePostCall::PrePostCall

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1846 · function

```
Verse::Vst::PrePostCall::PrePostCall(const SLocus & Whence)
```

AST · строки 1846–1848

```
1846 Инициализирует — : Node(StaticType, Whence)
1847 Пустое тело функции.
```

<a id="sym-1596257"></a>

## Verse::Vst::PrePostCall::IsSimpleCall

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1850 · function

```
bool Verse::Vst::PrePostCall::IsSimpleCall() const
```

AST · строки 1850–1855

```
1852 Возвращает (GetChildCount() == 2) && (GetChildren()[0]->GetTag<Op>() == Expression) && ((GetChildren()[1]->GetTag<Op>() == SureCall) || (GetChildren()[1]->GetTag<Op>() == FailCall))
```

<a id="sym-1596258"></a>

## Verse::Vst::PrePostCall::IsPostHat

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1857 · function

```
bool Verse::Vst::PrePostCall::IsPostHat() const
```

AST · строки 1857–1862

```
1859 Возвращает (GetChildCount() == 2) && (GetChildren()[0]->GetTag<Op>() == Expression) && (GetChildren()[1]->GetTag<Op>() == Pointer)
```

<a id="sym-1596259"></a>

## Verse::Vst::PrePostCall::IsPreQMark

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1864 · function

```
bool Verse::Vst::PrePostCall::IsPreQMark() const
```

AST · строки 1864–1869

```
1866 Возвращает (GetChildCount() == 2) && (GetChildren()[0]->GetTag<Op>() == Option) && (GetChildren()[1]->GetTag<Op>() == Expression)
```

<a id="sym-1596260"></a>

## Verse::Vst::PrePostCall::PrependQMark

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1872 · prototype

```
TNodeRef<Clause> Verse::Vst::PrePostCall::PrependQMark(const SLocus & Whence)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593304)

<a id="sym-1596261"></a>

## Verse::Vst::PrePostCall::PrependHat

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1875 · prototype

```
TNodeRef<Clause> Verse::Vst::PrePostCall::PrependHat(const SLocus & Whence)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593305)

<a id="sym-1596262"></a>

## Verse::Vst::PrePostCall::PrependCallArgs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1878 · prototype

```
void Verse::Vst::PrePostCall::PrependCallArgs(bool bCanFail,const TNodeRef<Clause> & Args)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593306)

<a id="sym-1596263"></a>

## Verse::Vst::PrePostCall::AppendQMark

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1881 · prototype

```
void Verse::Vst::PrePostCall::AppendQMark(const SLocus & Whence)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593307)

<a id="sym-1596264"></a>

## Verse::Vst::PrePostCall::AppendHat

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1884 · prototype

```
void Verse::Vst::PrePostCall::AppendHat(const SLocus & Whence)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593308)

<a id="sym-1596265"></a>

## Verse::Vst::PrePostCall::AppendCallArgs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1887 · prototype

```
void Verse::Vst::PrePostCall::AppendCallArgs(bool bCanFail,const TNodeRef<Clause> & Args)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593309)

<a id="sym-1596266"></a>

## Verse::Vst::PrePostCall::AppendDotIdent

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1890 · prototype

```
void Verse::Vst::PrePostCall::AppendDotIdent(const SLocus & Whence,const TNodeRef<Identifier> & Ident)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593310)

<a id="sym-1596267"></a>

## Verse::Vst::PrePostCall::TakeLastArgs

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1893 · prototype

```
TNodePtr<Clause> Verse::Vst::PrePostCall::TakeLastArgs()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593311)

<a id="sym-1596268"></a>

## Verse::Vst::PrePostCall::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1895 · prototype

```
TNodeRef<Node> Verse::Vst::PrePostCall::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593312)

<a id="sym-1596269"></a>

## Verse::Vst::IntLiteral::IntLiteral

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1902 · function

```
Verse::Vst::IntLiteral::IntLiteral(const CUTF8StringView & InSourceText,const SLocus & Whence)
```

AST · строки 1902–1902

```
1902 Инициализирует — : CAtom(InSourceText, StaticType, Whence)
1902 Пустое тело функции.
```

<a id="sym-1596270"></a>

## Verse::Vst::IntLiteral::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1904 · prototype

```
TNodeRef<Node> Verse::Vst::IntLiteral::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593328)

<a id="sym-1596271"></a>

## Verse::Vst::FloatLiteral::FloatLiteral

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1921 · function

```
Verse::Vst::FloatLiteral::FloatLiteral(const CUTF8StringView & InSourceText,EFormat Format,const SLocus & Whence)
```

AST · строки 1921–1924

```
1922 Инициализирует — : CAtom(InSourceText, StaticType, Whence) , _Format(Format)
1924 Пустое тело функции.
```

<a id="sym-1596272"></a>

## Verse::Vst::FloatLiteral::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1926 · prototype

```
TNodeRef<Node> Verse::Vst::FloatLiteral::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593329)

<a id="sym-1596273"></a>

## Verse::Vst::CharLiteral::CharLiteral

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1945 · function

```
Verse::Vst::CharLiteral::CharLiteral(EFormat Format,char32_t Value,const SLocus & Whence)
```

AST · строки 1945–1949

```
1946 Инициализирует — : Node(StaticType, Whence) , _Format(Format) , _Value(Value)
1949 Пустое тело функции.
```

<a id="sym-1596274"></a>

## Verse::Vst::CharLiteral::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1951 · prototype

```
TNodeRef<Node> Verse::Vst::CharLiteral::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593332)

<a id="sym-1596275"></a>

## Verse::Vst::CharLiteral::ToString

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1953 · prototype

```
CUTF8String Verse::Vst::CharLiteral::ToString() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593354)

<a id="sym-1596276"></a>

## Verse::Vst::StringLiteral::StringLiteral

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1960 · function

```
Verse::Vst::StringLiteral::StringLiteral(const SLocus & Whence,const CUTF8StringView & SyntaxSource)
```

AST · строки 1960–1962

```
1961 Инициализирует — : CAtom(SyntaxSource, StaticType, Whence)
1962 Пустое тело функции.
```

<a id="sym-1596277"></a>

## Verse::Vst::StringLiteral::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1964 · prototype

```
TNodeRef<Node> Verse::Vst::StringLiteral::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593334)

<a id="sym-1596278"></a>

## Verse::Vst::PathLiteral::PathLiteral

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1971 · function

```
Verse::Vst::PathLiteral::PathLiteral(const CUTF8StringView & InPath,const SLocus & Whence)
```

AST · строки 1971–1971

```
1971 Инициализирует — : CAtom(InPath, StaticType, Whence)
1971 Пустое тело функции.
```

<a id="sym-1596279"></a>

## Verse::Vst::PathLiteral::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1973 · prototype

```
TNodeRef<Node> Verse::Vst::PathLiteral::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593325)

<a id="sym-1596280"></a>

## Verse::Vst::Interpolant::Interpolant

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1980 · function

```
Verse::Vst::Interpolant::Interpolant(const SLocus & Whence,const CUTF8StringView & SyntaxSource)
```

AST · строки 1980–1982

```
1981 Инициализирует — : CAtom(SyntaxSource, StaticType, Whence)
1982 Пустое тело функции.
```

<a id="sym-1596281"></a>

## Verse::Vst::Interpolant::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1984 · prototype

```
TNodeRef<Node> Verse::Vst::Interpolant::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593336)

<a id="sym-1596282"></a>

## Verse::Vst::InterpolatedString::InterpolatedString

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1991 · function

```
Verse::Vst::InterpolatedString::InterpolatedString(const SLocus & Whence,const CUTF8StringView & SyntaxSource)
```

AST · строки 1991–1993

```
1992 Инициализирует — : CAtom(SyntaxSource, StaticType, Whence)
1993 Пустое тело функции.
```

<a id="sym-1596283"></a>

## Verse::Vst::InterpolatedString::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 1995 · prototype

```
TNodeRef<Node> Verse::Vst::InterpolatedString::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593335)

<a id="sym-1596284"></a>

## Verse::Vst::Lambda::Lambda

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2002 · function

```
Verse::Vst::Lambda::Lambda(const SLocus & Whence,const TNodeRef<Node> & Domain,const TNodeRef<Node> & Range)
```

AST · строки 2002–2008

```
2003 Инициализирует — : Node(StaticType, Whence)
2005 Вызывает _Children.Reserve(2)
2006 Вызывает AppendChild(Domain)
2007 Вызывает AppendChild(Range)
```

<a id="sym-1596285"></a>

## Verse::Vst::Lambda::Lambda

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2011 · function

```
Verse::Vst::Lambda::Lambda(const SLocus & Whence)
```

AST · строки 2011–2014

```
2012 Инициализирует — : Node(StaticType, Whence)
2013 Пустое тело функции.
```

<a id="sym-1596286"></a>

## Verse::Vst::Lambda::GetDomain

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2016 · function

```
const TNodeRef<Node> & Verse::Vst::Lambda::GetDomain() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 2016–2016

```
2016 Возвращает _Children[0]
```

<a id="sym-1596287"></a>

## Verse::Vst::Lambda::GetRange

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2017 · function

```
const TNodeRef<Clause> & Verse::Vst::Lambda::GetRange() const
```

Границы Ctags · строки 2017–2017

```
2017 Возвращает _Children[1].As<Clause>()
```

<a id="sym-1596288"></a>

## Verse::Vst::Lambda::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2019 · prototype

```
TNodeRef<Node> Verse::Vst::Lambda::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593348)

<a id="sym-1596289"></a>

## Verse::Vst::Control::Control

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2034 · function

```
Verse::Vst::Control::Control(const SLocus & Whence,Control::EKeyword Keyword)
```

AST · строки 2034–2036

```
2034 Инициализирует — : Node(StaticType, Whence), _Keyword(Keyword)
2035 Пустое тело функции.
```

<a id="sym-1596290"></a>

## Verse::Vst::Control::Control

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2038 · function

```
Verse::Vst::Control::Control(const TNodeRef<Node> & Child,const SLocus & Whence,EKeyword Keyword)
```

AST · строки 2038–2042

```
2039 Инициализирует — : Control(Whence, Keyword)
2041 Вызывает AppendChild(Child)
```

<a id="sym-1596291"></a>

## Verse::Vst::Control::GetReturnExpression

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2044 · function

```
const TNodeRef<Node> & Verse::Vst::Control::GetReturnExpression() const
```

Возвращает результат индексирования _Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Children.

Границы Ctags · строки 2044–2044

```
2044 Возвращает _Children[0]
```

<a id="sym-1596292"></a>

## Verse::Vst::Control::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2046 · prototype

```
TNodeRef<Node> Verse::Vst::Control::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593337)

<a id="sym-1596293"></a>

## Verse::Vst::Macro::Macro

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2057 · function

```
Verse::Vst::Macro::Macro(SLocus Whence,const TNodeRef<Node> & MacroName,const uLang::TArray<TNodeRef<Clause>> & InChildren)
```

AST · строки 2057–2065

```
2057 Инициализирует — : Node(StaticType, Whence)
2059 Вызывает _Children.Empty(InChildren.Num() + 1)
2060 Вызывает AppendChildInternal(MacroName)
2061 Перебор — for (const auto& Child : InChildren)
2063   Вызывает AppendChildInternal(Child)
```

<a id="sym-1596294"></a>

## Verse::Vst::Macro::Macro

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2068 · function

```
Verse::Vst::Macro::Macro(SLocus Whence)
```

AST · строки 2068–2070

```
2068 Инициализирует — : Node(StaticType, Whence)
2069 Пустое тело функции.
```

<a id="sym-1596295"></a>

## Verse::Vst::Macro::GetName

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2072 · function

```
const TNodeRef<Node> & Verse::Vst::Macro::GetName() const
```

Границы Ctags · строки 2072–2072

```
2072 Возвращает GetChildren()[0]
```

<a id="sym-1596296"></a>

## Verse::Vst::Macro::GetClause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2073 · function

```
const TNodeRef<Clause> & Verse::Vst::Macro::GetClause(int32_t ClauseIndex) const
```

Границы Ctags · строки 2073–2073

```
2073 Возвращает GetChildren()[ClauseIndex + 1].As<Clause>()
```

<a id="sym-1596297"></a>

## Verse::Vst::Macro::TakeClause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2074 · function

```
TNodeRef<Clause> Verse::Vst::Macro::TakeClause(int32_t ClauseIndex,const TNodePtr<Node> Replacement=TNodePtr<Clause> ())
```

AST · строки 2074–2077

```
2076 Возвращает TakeChildAt(ClauseIndex + 1, Replacement).As<Clause>()
```

<a id="sym-1596298"></a>

## Verse::Vst::Macro::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2079 · prototype

```
TNodeRef<Node> Verse::Vst::Macro::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593330)

<a id="sym-1596299"></a>

## Verse::Vst::Macro::ReplaceWith

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2081 · function

```
void Verse::Vst::Macro::ReplaceWith(const TNodeRef<Node> & MacroName,const TNodeRef<Clause> & Child)
```

AST · строки 2081–2085

```
2082 Вызывает _Children.Empty(2)
2083 Вызывает AppendChildInternal(MacroName)
2084 Вызывает AppendChildInternal(Child)
```

<a id="sym-1596300"></a>

## Verse::Vst::Parens::Parens

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2092 · function

```
Verse::Vst::Parens::Parens(SLocus Whence,Clause::EForm Form,const NodeArray & InChildren={})
```

AST · строки 2092–2100

```
2093 Инициализирует — : Node(StaticType, Whence), _Form(Form)
2095 Вызывает _Children.Reserve(InChildren.Num())
2096 Перебор — for (const auto& Child : InChildren)
2098   Вызывает AppendChild(Child)
```

<a id="sym-1596301"></a>

## Verse::Vst::Parens::GetForm

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2102 · function

```
Clause::EForm Verse::Vst::Parens::GetForm() const
```

AST · строки 2102–2102

```
2102 Возвращает _Form
```

<a id="sym-1596302"></a>

## Verse::Vst::Parens::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2104 · prototype

```
TNodeRef<Node> Verse::Vst::Parens::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593352)

<a id="sym-1596303"></a>

## Verse::Vst::Commas::Commas

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2114 · function

```
Verse::Vst::Commas::Commas(SLocus Whence,const NodeArray & InChildren={})
```

AST · строки 2114–2118

```
2115 Инициализирует — : Node(StaticType, Whence)
2117 Вызывает AppendChildren(InChildren)
```

<a id="sym-1596304"></a>

## Verse::Vst::Commas::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2120 · prototype

```
TNodeRef<Node> Verse::Vst::Commas::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593353)

<a id="sym-1596305"></a>

## Verse::Vst::Placeholder::Placeholder

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2127 · function

```
Verse::Vst::Placeholder::Placeholder(const SLocus & Whence)
```

AST · строки 2127–2127

```
2127 Инициализирует — : CAtom("", StaticType, Whence)
2127 Пустое тело функции.
```

<a id="sym-1596306"></a>

## Verse::Vst::Placeholder::Placeholder

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2128 · function

```
Verse::Vst::Placeholder::Placeholder(const uLang::CUTF8StringView & CodeStr,const SLocus & Whence)
```

AST · строки 2128–2128

```
2128 Инициализирует — : CAtom(CodeStr, StaticType, Whence)
2128 Пустое тело функции.
```

<a id="sym-1596307"></a>

## Verse::Vst::Placeholder::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2130 · prototype

```
TNodeRef<Node> Verse::Vst::Placeholder::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593320)

<a id="sym-1596308"></a>

## Verse::Vst::ParseError::ParseError

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2138 · function

```
Verse::Vst::ParseError::ParseError(const char * Error,const SLocus & Whence)
```

AST · строки 2138–2142

```
2139 Инициализирует — : Node(NodeType::ParseError, Whence) , _Error(Error)
2141 Пустое тело функции.
```

<a id="sym-1596309"></a>

## Verse::Vst::ParseError::GetError

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2144 · function

```
const char * Verse::Vst::ParseError::GetError() const
```

AST · строки 2144–2144

```
2144 Возвращает _Error
```

<a id="sym-1596310"></a>

## Verse::Vst::ParseError::AddChild

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2146 · function

```
void Verse::Vst::ParseError::AddChild(const TNodeRef<Node> & InnerError)
```

Передаёт управление AppendChildInternal с аргументами InnerError. Сам вызов записан как отдельная инструкция.

AST · строки 2146–2146

```
2146 Вызывает AppendChildInternal(InnerError)
```

<a id="sym-1596311"></a>

## Verse::Vst::ParseError::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2148 · prototype

```
TNodeRef<Node> Verse::Vst::ParseError::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593321)

<a id="sym-1596312"></a>

## Verse::Vst::Escape::Escape

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2159 · function

```
Verse::Vst::Escape::Escape(const SLocus & Whence,const TNodeRef<Node> & Child)
```

AST · строки 2159–2163

```
2160 Инициализирует — : Node(StaticType, Whence)
2162 Вызывает AppendChild(Child)
```

<a id="sym-1596313"></a>

## Verse::Vst::Escape::Escape

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2166 · function

```
Verse::Vst::Escape::Escape(const SLocus & Whence)
```

AST · строки 2166–2169

```
2167 Инициализирует — : Node(StaticType, Whence)
2168 Пустое тело функции.
```

<a id="sym-1596314"></a>

## Verse::Vst::Escape::CloneNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2171 · prototype

```
TNodeRef<Node> Verse::Vst::Escape::CloneNode() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593333)

<a id="sym-1596315"></a>

## Verse::Vst::Node::VisitWith

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2202 · function

```
void Verse::Vst::Node::VisitWith(const TNodeRef<Node> & node,VisitPolicy & visit_policy)
```

AST с фрагментами · строки 2202–2217

```
2204 Объявляет — const Vst::NodeType node_type = node->GetElementType();
2205 Выбор ветви — switch (node_type)
2207   Операция — #define VISIT_VSTNODE(NodeName, RequiredChildren, SupportsManyChildren, Precedence, ChildDeletionBehavior, IsCAtom) \ case Vst::NodeType::NodeName: \ return visit_policy.visit(node->As<Vst::NodeName>()); \ break;
2211   Вызывает VERSE_ENUM_VSTNODES(VISIT_VSTNODE)
2212   Операция — #undef VISIT_VSTNODE
2213   Ветка default
2214     Возвращает ReturnType()
2215     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1596316"></a>

## Verse::ULANG_ENUM_BIT_FLAGS

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2244 · prototype

```
Verse::ULANG_ENUM_BIT_FLAGS(EPrettyPrintBehaviour,inline)
```

[Одноимённые определения макроса](macros.md#macro-2001)

<a id="sym-1596317"></a>

## Verse::VstPrintAppend

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2251 · prototype

```
void Verse::VstPrintAppend(const Vst::TNodeRef<Vst::Node> & VstNode,CUTF8StringBuilder & Source)
```

Комментарий исходника

```
Appends the text code version of this syntax snippet as compilable source. 
@param Source string to append to
@see VstSnippetAsCodeSourceChain(), VstSnippetAsCodeSource(), VstAsCodeSourceAppend()
```

<a id="sym-1596318"></a>

## Verse::PrintVst

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2252 · function

```
CUTF8String Verse::PrintVst(const Vst::TNodeRef<Vst::Node> & VstNode)
```

AST · строки 2252–2255

```
2254 Объявляет — CUTF8StringBuilder Source;
2254 Вызывает VstPrintAppend(VstNode, Source)
2254 Возвращает Source.MoveToString()
```

<a id="sym-1596319"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2265 · prototype

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::Node> & VstNode,CUTF8StringBuilder & Source)
```

Употребления имени в той же области · [строка 2272](symbols-1597.md#sym-1596323) · [строка 2277](symbols-1597.md#sym-1596324) · [строка 2282](symbols-1597.md#sym-1596325) · [строка 2288](symbols-1597.md#sym-1596326)

Комментарий исходника

```
Appends the text code version of this syntax snippet as closely as possible to how it
was originally authored and if it was not authored in text originally (such as added
via a VPL) then in as human readable canonical form as possible.

@param Source string to append to
@see VstSnippetAsCodeSourceChain(), VstSnippetAsCodeSource(), VstAsCodeSourceAppend()
```

<a id="sym-1596320"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2266 · prototype

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::Node> & VstNode,const EPrettyPrintBehaviour Flags,CUTF8StringBuilder & Source)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2272](symbols-1597.md#sym-1596323) · [строка 2277](symbols-1597.md#sym-1596324) · [строка 2282](symbols-1597.md#sym-1596325) · [строка 2288](symbols-1597.md#sym-1596326)

<a id="sym-1596321"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2267 · prototype

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::PrePostCall> & VstNode,CUTF8StringBuilder & OutSource,int32_t FirstChildIndex,int32_t LastChildIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2272](symbols-1597.md#sym-1596323) · [строка 2277](symbols-1597.md#sym-1596324) · [строка 2282](symbols-1597.md#sym-1596325) · [строка 2288](symbols-1597.md#sym-1596326)

<a id="sym-1596322"></a>

## Verse::VstAsCodeSourceAppend

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2268 · prototype

```
void Verse::VstAsCodeSourceAppend(const Vst::TNodeRef<Vst::Clause> & VstClause,CUTF8StringBuilder & OutSource,int32_t InitialIndent,CUTF8String const & Separator)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593257)

<a id="sym-1596323"></a>

## Verse::PrettyPrintVst

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2270 · function

```
CUTF8String Verse::PrettyPrintVst(const Vst::TNodeRef<Vst::Node> & VstNode)
```

AST · строки 2270–2273

```
2272 Объявляет — CUTF8StringBuilder Source;
2272 Вызывает VstAsCodeSourceAppend(VstNode, Source)
2272 Возвращает Source.MoveToString()
```

<a id="sym-1596324"></a>

## Verse::PrettyPrintVst

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2275 · function

```
CUTF8String Verse::PrettyPrintVst(const Vst::TNodeRef<Vst::Node> & VstNode,const EPrettyPrintBehaviour Flags)
```

AST · строки 2275–2278

```
2277 Объявляет — CUTF8StringBuilder Source;
2277 Вызывает VstAsCodeSourceAppend(VstNode, Flags, Source)
2277 Возвращает Source.MoveToString()
```

<a id="sym-1596325"></a>

## Verse::PrettyPrintVst

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2280 · function

```
CUTF8String Verse::PrettyPrintVst(const Vst::TNodeRef<Vst::PrePostCall> & VstNode,int32_t FirstChildIndex,int32_t LastChildIndex)
```

AST · строки 2280–2283

```
2282 Объявляет — CUTF8StringBuilder Source;
2282 Вызывает VstAsCodeSourceAppend(VstNode, Source, FirstChildIndex, LastChildIndex)
2282 Возвращает Source.MoveToString()
```

<a id="sym-1596326"></a>

## Verse::PrettyPrintClause

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2285 · function

```
CUTF8String Verse::PrettyPrintClause(const Vst::TNodeRef<Vst::Clause> & VstClause,int32_t InitialIndent,CUTF8String const & Separator)
```

AST · строки 2285–2290

```
2287 Объявляет — CUTF8StringBuilder OutSource;
2288 Вызывает VstAsCodeSourceAppend(VstClause, OutSource, InitialIndent, Separator)
2289 Возвращает OutSource.MoveToString()
```

<a id="sym-1596327"></a>

## Verse::GeneratePathToNode

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2292 · prototype

```
bool Verse::GeneratePathToNode(const Vst::TNodeRef<Vst::Node> & Node,const Vst::TNodeRef<Vst::Snippet> & VstSnippet,SPathToNode & PathToNode)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593262)

<a id="sym-1596328"></a>

## Verse::GetNodeFromPath

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2293 · prototype

```
Vst::TNodePtr<Vst::Node> Verse::GetNodeFromPath(const Vst::TNodeRef<Vst::Snippet> & VstSnippet,const SPathToNode & Path,bool bReturnParent=false)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593263)

<a id="sym-1596329"></a>

## Verse::GetSignedDistanceBetweenPositionAndLocus

Source/Runtime/VerseCompiler/Public/uLang/Syntax/VstNode.h, строка 2304 · prototype

```
int32_t Verse::GetSignedDistanceBetweenPositionAndLocus(const SLocus & A,const SPosition & B,const SIndexedSourceText & SourceText)
```

Комментарий исходника

```
Gets the signed distance between a locus and a row/column text position. The closest distance to the locus range is used.

@param A 			The locus range to compare.
@param B 			The text position to compare.
@param SourceText 	The original source text that both the locus and position refer to ranges of.

@return 			The signed distance between the two. If A comes before B, the result is positive and vice versa.
```

<a id="sym-1596330"></a>

## vsyntax::scan_reserved_t::operator []

Source/Runtime/VerseCompiler/Public/uLang/Syntax/vsyntax_types.h, строка 12 · function

```
const char * vsyntax::scan_reserved_t::operator [](uint8_t res) const
```

AST · строки 12–18

```
14 Объявляет — constexpr const char* strings[] = { "", "of", "if", "else", "upon", "where", "catch", "do", "then", "until", "return", "yield", "break", "continue", "at", "var", "set", "and", "or", "not", 0};
16 Операция — static_assert(sizeof(strings) / sizeof(char*) == res_max + 1, "scan_reserved string table must match res_t");
17 Возвращает strings[res]
```

<a id="sym-1596331"></a>

## uLang::CAvailableAttributeVstFilter::CAvailableAttributeVstFilter

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/AvailableAttributeVstFilter.h, строка 23 · function

```
uLang::CAvailableAttributeVstFilter::CAvailableAttributeVstFilter()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1596332"></a>

## uLang::CAvailableAttributeVstFilter::Filter

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/AvailableAttributeVstFilter.h, строка 26 · function

```
void uLang::CAvailableAttributeVstFilter::Filter(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & VstSnippet,const SBuildContext & BuildContext)
```

AST · строки 26–29

```
28 Вызывает StaticFilter(VstSnippet.As<Verse::Vst::Node>(), BuildContext)
```

<a id="sym-1596333"></a>

## uLang::CAvailableAttributeVstFilter::StaticFilter

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/AvailableAttributeVstFilter.h, строка 32 · prototype

```
UE_API void uLang::CAvailableAttributeVstFilter::StaticFilter(const Verse::Vst::TNodeRef<Verse::Vst::Node> & VstNode,const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593359)

<a id="sym-1596334"></a>

## uLang::CAvailableAttributeVstFilter::StaticFilterHelper

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/AvailableAttributeVstFilter.h, строка 35 · prototype

```
UE_API void uLang::CAvailableAttributeVstFilter::StaticFilterHelper(const Verse::Vst::TNodeRef<Verse::Vst::Node> & VstNode,const SBuildContext & BuildContext,const SBuildVersionInfo & BuildVersion)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593360)

<a id="sym-1596335"></a>

## uLang::CommandLine::Init

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/CommandLine.h, строка 12 · prototype

```
void uLang::CommandLine::Init(int ArgC,char * ArgV[])
```

[Разбор связанной реализации](symbols-1594.md#sym-1593365)

<a id="sym-1596336"></a>

## uLang::CommandLine::Init

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/CommandLine.h, строка 13 · prototype

```
void uLang::CommandLine::Init(const SCommandLine & Rhs)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593366)

<a id="sym-1596337"></a>

## uLang::CommandLine::IsSet

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/CommandLine.h, строка 15 · prototype

```
bool uLang::CommandLine::IsSet()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593367)

<a id="sym-1596338"></a>

## uLang::CommandLine::Get

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/CommandLine.h, строка 16 · prototype

```
const SCommandLine & uLang::CommandLine::Get()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593368)

<a id="sym-1596339"></a>

## uLang::Private::IModularFeature::~IModularFeature

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeature.h, строка 20 · prototype

```
uLang::Private::IModularFeature::~IModularFeature()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596340"></a>

## uLang::Private::IModularFeature::GetPriority

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeature.h, строка 21 · prototype

```
int32_t uLang::Private::IModularFeature::GetPriority() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596341"></a>

## uLang::TModularFeature::GetPriority

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeature.h, строка 34 · function

```
int32_t uLang::TModularFeature::GetPriority() const
```

AST · строки 34–34

```
34 Возвращает 0
```

<a id="sym-1596342"></a>

## uLang::TModularFeatureRegHandle::TModularFeatureRegHandle

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 22 · prototype

```
uLang::TModularFeatureRegHandle::TModularFeatureRegHandle(Args_t &&...Args)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596370)

<a id="sym-1596343"></a>

## uLang::TModularFeatureRegHandle::~TModularFeatureRegHandle

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 24 · prototype

```
uLang::TModularFeatureRegHandle::~TModularFeatureRegHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1596344"></a>

## uLang::TModularFeatureRegHandle::TModularFeatureRegHandle

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 27 · prototype

```
uLang::TModularFeatureRegHandle::TModularFeatureRegHandle(const TModularFeatureRegHandle &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1596345"></a>

## uLang::TModularFeatureRegHandle::operator =

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 28 · prototype

```
TModularFeatureRegHandle & uLang::TModularFeatureRegHandle::operator =(const TModularFeatureRegHandle &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1596346"></a>

## uLang::TModularFeatureRegHandle::TModularFeatureRegHandle

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 30 · function

```
uLang::TModularFeatureRegHandle::TModularFeatureRegHandle(TModularFeatureRegHandle && Other)
```

AST · строки 30–33

```
31 Инициализирует — : _ModularFeatureRef(Move(Other._ModularFeatureRef))
32 Пустое тело функции.
```

<a id="sym-1596347"></a>

## uLang::TModularFeatureRegHandle::operator =

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 35 · function

```
TModularFeatureRegHandle & uLang::TModularFeatureRegHandle::operator =(TModularFeatureRegHandle && Other)
```

Границы Ctags · строки 35–39

```
37 Записывает в _ModularFeatureRef значение Move(Other._ModularFeatureRef)
38 Возвращает *this
```

<a id="sym-1596348"></a>

## uLang::TModularFeatureRegHandle::operator TSRef<FeatureType>

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 42 · function

```
uLang::TModularFeatureRegHandle::operator TSRef<FeatureType>() const
```

Границы Ctags · строки 42–42

```
42 Возвращает _ModularFeatureRef
```

<a id="sym-1596349"></a>

## uLang::TModularFeatureRegHandle::operator FeatureType*

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 43 · function

```
uLang::TModularFeatureRegHandle::operator FeatureType*() const
```

Границы Ctags · строки 43–43

```
43 Возвращает (FeatureType*)_ModularFeatureRef
```

<a id="sym-1596350"></a>

## uLang::TModularFeatureRegHandle::operator *

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 44 · function

```
FeatureType & uLang::TModularFeatureRegHandle::operator *() const
```

Границы Ctags · строки 44–44

```
44 Возвращает *_ModularFeatureRef
```

<a id="sym-1596351"></a>

## uLang::TModularFeatureRegHandle::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 45 · function

```
FeatureType * uLang::TModularFeatureRegHandle::operator ->() const
```

AST с фрагментами · строки 45–45

```
45 Возвращает _ModularFeatureRef.operator->()
```

<a id="sym-1596352"></a>

## uLang::TModularFeatureRegHandle::ToSharedRef

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 49 · function

```
TSRef<FeatureType> & uLang::TModularFeatureRegHandle::ToSharedRef()
```

Границы Ctags · строки 49–49

```
49 Возвращает _ModularFeatureRef
```

<a id="sym-1596353"></a>

## uLang::TModularFeatureRegHandle::ToSharedRef

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 50 · function

```
const TSRef<FeatureType> & uLang::TModularFeatureRegHandle::ToSharedRef() const
```

Границы Ctags · строки 50–50

```
50 Возвращает _ModularFeatureRef
```

<a id="sym-1596354"></a>

## uLang::GetModularFeatureCount

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 63 · prototype

```
int32_t uLang::GetModularFeatureCount()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596375)

Комментарий исходника

```
Returns the number of registered implementations of the specified feature type.
```

<a id="sym-1596355"></a>

## uLang::GetModularFeature

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 73 · prototype

```
TOptional<TSRef<FeatureType>> uLang::GetModularFeature(const int32_t Index=0)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596376)

Комментарий исходника

```
Queries for a specific modular feature. Returns an empty TOptional<> if the
feature is not available. Does not assert.

@return An optional (which could be empty if no features of the specified type
        are registered), wrapping a shared ModularFeature pointer.
```

<a id="sym-1596356"></a>

## uLang::GetModularFeaturesOfType

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 82 · prototype

```
TSRefArray<FeatureType> uLang::GetModularFeaturesOfType()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596377)

Комментарий исходника

```
Queries for a specific modular feature. Returns an empty array if the
feature is not available. Does not assert.

@return An array of all registered features of a single type -- sorted in priority order.
```

<a id="sym-1596357"></a>

## uLang::TModularFeatureIterator::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 94 · prototype

```
uLang::TModularFeatureIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596378)

<a id="sym-1596358"></a>

## uLang::TModularFeatureIterator::operator !

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 95 · prototype

```
bool uLang::TModularFeatureIterator::operator !() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596379)

<a id="sym-1596359"></a>

## uLang::TModularFeatureIterator::Get

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 97 · prototype

```
TSRef<FeatureType> uLang::TModularFeatureIterator::Get() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596380)

<a id="sym-1596360"></a>

## uLang::TModularFeatureIterator::operator *

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 98 · prototype

```
FeatureType & uLang::TModularFeatureIterator::operator *() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596381)

<a id="sym-1596361"></a>

## uLang::TModularFeatureIterator::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 99 · prototype

```
FeatureType * uLang::TModularFeatureIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596382)

<a id="sym-1596362"></a>

## uLang::TModularFeatureIterator::operator ++

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.h, строка 101 · prototype

```
void uLang::TModularFeatureIterator::operator ++()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596383)

<a id="sym-1596363"></a>

## uLang::Private::IModularFeatureRegistry::IModularFeatureRegistry

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 25 · function

```
uLang::Private::IModularFeatureRegistry::IModularFeatureRegistry()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1596364"></a>

## uLang::Private::CModularFeatureRegistrar::GetRegistry

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 34 · prototype

```
const TSRef<IModularFeatureRegistry> & uLang::Private::CModularFeatureRegistrar::GetRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1596365"></a>

## uLang::Private::CModularFeatureRegistrar::SetRegistry

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 35 · prototype

```
void uLang::Private::CModularFeatureRegistrar::SetRegistry(const TSRef<IModularFeatureRegistry> & NewRegistry)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593385)

<a id="sym-1596366"></a>

## uLang::Private::CModularFeatureRegistrar::Register

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 37 · prototype

```
void uLang::Private::CModularFeatureRegistrar::Register(const TSRef<IModularFeature> & NewFeature,const RegistryId FeatureId)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593386)

<a id="sym-1596367"></a>

## uLang::Private::CModularFeatureRegistrar::Unregister

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 38 · prototype

```
bool uLang::Private::CModularFeatureRegistrar::Unregister(const TSRef<IModularFeature> & Feature)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593387)

<a id="sym-1596368"></a>

## uLang::Private::CModularFeatureRegistrar::GetRegistryId

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 40 · prototype

```
RegistryId uLang::Private::CModularFeatureRegistrar::GetRegistryId(const char * FeatureName)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593388)

<a id="sym-1596369"></a>

## uLang::Private::GetUidForFeature

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 64 · function

```
RegistryId uLang::Private::GetUidForFeature()
```

AST · строки 64–69

```
66 Операция — static_assert(Private::TFeatureHasUid<FeatureType>::Value, "Your ModularFeature class is missing its UID -- You must add ULANG_FEATURE_ID_DECL() to the class body.");
68 Возвращает CModularFeatureRegistrar::GetRegistryId(FeatureType::FeatureName)
```

<a id="sym-1596370"></a>

## uLang::TModularFeatureRegHandle::TModularFeatureRegHandle

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 73 · function

```
uLang::TModularFeatureRegHandle::TModularFeatureRegHandle(Args_t &&...Args)
```

AST · строки 73–77

```
74 Инициализирует — : _ModularFeatureRef(TSRef<FeatureType>::New(uLang::ForwardArg<Args_t>(Args)...))
76 Вызывает Private::CModularFeatureRegistrar::Register(_ModularFeatureRef, Private::GetUidForFeature<FeatureType>())
```

<a id="sym-1596371"></a>

## uLang::uLang::TModularFeatureRegHandle::~TModularFeatureRegHandle

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 80 · function

```
uLang::uLang::TModularFeatureRegHandle::~TModularFeatureRegHandle()
```

Передаёт управление Private::CModularFeatureRegistrar::Unregister с аргументами _ModularFeatureRef. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 80–83

```
82 Вызывает Private::CModularFeatureRegistrar::Unregister(_ModularFeatureRef)
```

<a id="sym-1596372"></a>

## uLang::Private::GetModularFeatureCount

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 90 · prototype

```
int32_t uLang::Private::GetModularFeatureCount(const RegistryId FeatureId)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593389)

<a id="sym-1596373"></a>

## uLang::Private::GetModularFeature

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 91 · prototype

```
TSPtr<IModularFeature> uLang::Private::GetModularFeature(const RegistryId FeatureId,const int32_t Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1596374"></a>

## uLang::Private::GetUidForFeatureQuery

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 94 · function

```
RegistryId uLang::Private::GetUidForFeatureQuery()
```

AST · строки 94–100

```
96 Объявляет — RegistryId RegId = GetUidForFeature<FeatureType>();
97 Операция — static_assert(std::is_same_v<FeatureType, typename FeatureType::CFeatureType>, "You cannot use sub-classes when querying for specific ModularFeatures. You must use the base feature class.");
99 Возвращает RegId
```

<a id="sym-1596375"></a>

## uLang::GetModularFeatureCount

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 104 · function

```
int32_t uLang::GetModularFeatureCount()
```

AST · строки 104–107

```
106 Возвращает Private::GetModularFeatureCount(Private::GetUidForFeatureQuery<FeatureType>())
```

<a id="sym-1596376"></a>

## uLang::GetModularFeature

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 110 · function

```
TOptional<TSRef<FeatureType>> uLang::GetModularFeature(const int32_t Index)
```

AST · строки 110–122

```
112 Объявляет — TOptional< TSRef<FeatureType> > Result;
114 Объявляет — TSPtr<Private::IModularFeature> RegisteredFeature = Private::GetModularFeature(Private::GetUidForFeatureQuery<FeatureType>(), Index);
115 Если (RegisteredFeature.IsValid())
119   Записывает в Result значение RegisteredFeature.As<FeatureType>().AsRef()
121 Возвращает Result
```

<a id="sym-1596377"></a>

## uLang::GetModularFeaturesOfType

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 125 · function

```
TSRefArray<FeatureType> uLang::GetModularFeaturesOfType()
```

AST · строки 125–133

```
127 Объявляет — TSRefArray<FeatureType> OutArray;
128 Цикл — for (TModularFeatureIterator<FeatureType> FeatureIt; FeatureIt; ++FeatureIt)
130   Вызывает OutArray.Add(FeatureIt.Get())
132 Возвращает OutArray
```

<a id="sym-1596378"></a>

## uLang::TModularFeatureIterator::operator bool

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 139 · function

```
uLang::TModularFeatureIterator::operator bool() const
```

Границы Ctags · строки 139–142

```
141 Возвращает GetModularFeature<FeatureType>(_Index).IsSet()
```

<a id="sym-1596379"></a>

## uLang::TModularFeatureIterator::operator !

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 145 · function

```
bool uLang::TModularFeatureIterator::operator !() const
```

AST · строки 145–148

```
147 Возвращает !(bool)*this
```

<a id="sym-1596380"></a>

## uLang::TModularFeatureIterator::Get

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 151 · function

```
TSRef<FeatureType> uLang::TModularFeatureIterator::Get() const
```

AST · строки 151–157

```
153 Объявляет — TOptional< TSRef<FeatureType> > Optional = GetModularFeature<FeatureType>(_Index);
154 Вызывает ULANG_ASSERTF(Optional.IsSet(), "Dereferencing an invalid feature iterator -- check validity first.")
156 Возвращает Optional.GetValue()
```

<a id="sym-1596381"></a>

## uLang::TModularFeatureIterator::operator *

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 160 · function

```
FeatureType & uLang::TModularFeatureIterator::operator *() const
```

Границы Ctags · строки 160–163

```
162 Возвращает *Get()
```

<a id="sym-1596382"></a>

## uLang::TModularFeatureIterator::operator ->

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 166 · function

```
FeatureType * uLang::TModularFeatureIterator::operator ->() const
```

AST · строки 166–169

```
168 Возвращает this->Get().Get()
```

<a id="sym-1596383"></a>

## uLang::TModularFeatureIterator::operator ++

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ModularFeatureManager.inl, строка 172 · function

```
void uLang::TModularFeatureIterator::operator ++()
```

AST · строки 172–175

```
174 Операция — ++_Index
```

<a id="sym-1596384"></a>

## uLang::CProgramBuildManager::CProgramBuildManager

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 51 · prototype

```
UE_API uLang::CProgramBuildManager::CProgramBuildManager(const SBuildManagerParams & Params)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593393)

<a id="sym-1596385"></a>

## uLang::CProgramBuildManager::~CProgramBuildManager

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 52 · prototype

```
UE_API uLang::CProgramBuildManager::~CProgramBuildManager()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593400)

<a id="sym-1596386"></a>

## uLang::CProgramBuildManager::SetSourceProject

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 54 · prototype

```
UE_API void uLang::CProgramBuildManager::SetSourceProject(const TSRef<CSourceProject> & Project)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593401)

<a id="sym-1596387"></a>

## uLang::CProgramBuildManager::AddSourceSnippet

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 55 · prototype

```
UE_API void uLang::CProgramBuildManager::AddSourceSnippet(const TSRef<ISourceSnippet> & Snippet,const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593402)

<a id="sym-1596388"></a>

## uLang::CProgramBuildManager::RemoveSourceSnippet

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 56 · prototype

```
UE_API void uLang::CProgramBuildManager::RemoveSourceSnippet(const TSRef<ISourceSnippet> & Snippet)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593403)

<a id="sym-1596389"></a>

## uLang::CProgramBuildManager::FindOrAddSourcePackage

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 57 · prototype

```
UE_API const CSourceProject::SPackage & uLang::CProgramBuildManager::FindOrAddSourcePackage(const CUTF8StringView & PackageName,const CUTF8StringView & PackageVersePath)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593404)

<a id="sym-1596390"></a>

## uLang::CProgramBuildManager::Build

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 59 · prototype

```
UE_API SBuildResults uLang::CProgramBuildManager::Build(const SBuildParams & Params,TSRef<CDiagnostics> Diagnostics)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593407)

<a id="sym-1596391"></a>

## uLang::CProgramBuildManager::GetToolchain

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 61 · function

```
const TSRef<CToolchain> & uLang::CProgramBuildManager::GetToolchain() const
```

Границы Ctags · строки 61–61

```
61 Возвращает _Toolchain
```

<a id="sym-1596392"></a>

## uLang::CProgramBuildManager::GetProgramContext

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 62 · function

```
const SProgramContext & uLang::CProgramBuildManager::GetProgramContext() const
```

Границы Ctags · строки 62–62

```
62 Возвращает _ProgramContext
```

<a id="sym-1596393"></a>

## uLang::CProgramBuildManager::GetSourceProject

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 63 · function

```
const TSRef<CSourceProject> & uLang::CProgramBuildManager::GetSourceProject() const
```

Границы Ctags · строки 63–63

```
63 Возвращает _SourceProject
```

<a id="sym-1596394"></a>

## uLang::CProgramBuildManager::GetPackageUsage

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 64 · function

```
const TUPtr<SPackageUsage> & uLang::CProgramBuildManager::GetPackageUsage() const
```

Границы Ctags · строки 64–64

```
64 Возвращает _PackageUsage
```

<a id="sym-1596395"></a>

## uLang::CProgramBuildManager::TakeLocalizationInfo

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 65 · function

```
TArray<FSolLocalizationInfo> uLang::CProgramBuildManager::TakeLocalizationInfo()
```

Возвращает результат _Toolchain->TakeLocalizationInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает _Toolchain->TakeLocalizationInfo()
```

<a id="sym-1596396"></a>

## uLang::CProgramBuildManager::TakeStringInfo

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 66 · function

```
TArray<FSolLocalizationInfo> uLang::CProgramBuildManager::TakeStringInfo()
```

Возвращает результат _Toolchain->TakeStringInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает _Toolchain->TakeStringInfo()
```

<a id="sym-1596397"></a>

## uLang::CProgramBuildManager::SetPathToSource

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 67 · function

```
void uLang::CProgramBuildManager::SetPathToSource(uLang::TMap<uLang::CUTF8String,uLang::CUTF8String> * PathToSource)
```

Передаёт управление _Toolchain->SetPathToSource с аргументами PathToSource. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает _Toolchain->SetPathToSource(PathToSource)
```

<a id="sym-1596398"></a>

## uLang::CProgramBuildManager::BuildProject

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 69 · prototype

```
UE_API SBuildResults uLang::CProgramBuildManager::BuildProject(const CSourceProject & SourceProject,const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593394)

<a id="sym-1596399"></a>

## uLang::CProgramBuildManager::ParseSnippet

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 70 · prototype

```
UE_API ECompilerResult uLang::CProgramBuildManager::ParseSnippet(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & OutVst,const CUTF8String & TextSnippet,const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593395)

<a id="sym-1596400"></a>

## uLang::CProgramBuildManager::SemanticAnalyzeVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 71 · prototype

```
UE_API ECompilerResult uLang::CProgramBuildManager::SemanticAnalyzeVst(TOptional<TSRef<CSemanticProgram>> & OutProgram,const Verse::Vst::TNodeRef<Verse::Vst::Project> & Vst,const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593396)

<a id="sym-1596401"></a>

## uLang::CProgramBuildManager::IrGenerateProgram

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 72 · prototype

```
UE_API ECompilerResult uLang::CProgramBuildManager::IrGenerateProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593397)

<a id="sym-1596402"></a>

## uLang::CProgramBuildManager::AssembleProgram

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 73 · prototype

```
UE_API ECompilerResult uLang::CProgramBuildManager::AssembleProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593398)

<a id="sym-1596403"></a>

## uLang::CProgramBuildManager::Link

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 74 · prototype

```
UE_API ELinkerResult uLang::CProgramBuildManager::Link(const SBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593399)

<a id="sym-1596404"></a>

## uLang::CProgramBuildManager::ResetSemanticProgram

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 76 · prototype

```
UE_API void uLang::CProgramBuildManager::ResetSemanticProgram()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593405)

<a id="sym-1596405"></a>

## uLang::CProgramBuildManager::GetProjectVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 77 · function

```
const Verse::Vst::TNodePtr<Verse::Vst::Project> & uLang::CProgramBuildManager::GetProjectVst() const
```

Возвращает результат _Toolchain->GetProjectVst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает _Toolchain->GetProjectVst()
```

<a id="sym-1596406"></a>

## uLang::CProgramBuildManager::SetProjectVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 78 · function

```
void uLang::CProgramBuildManager::SetProjectVst(const Verse::Vst::TNodeRef<Verse::Vst::Project> & NewProject)
```

Возвращает результат _Toolchain->SetProjectVst с аргументами NewProject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает _Toolchain->SetProjectVst(NewProject)
```

<a id="sym-1596407"></a>

## uLang::CProgramBuildManager::EnablePackageUsage

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 83 · prototype

```
UE_API void uLang::CProgramBuildManager::EnablePackageUsage(bool bEnable=true)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593406)

<a id="sym-1596408"></a>

## uLang::CProgramBuildManager::OnBuildDiagnostic

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 86 · prototype

```
UE_API void uLang::CProgramBuildManager::OnBuildDiagnostic(const TSRef<SGlitch> & Diagnostic)
```

Реализация для этой записи пока не установлена.

<a id="sym-1596409"></a>

## uLang::CProgramBuildManager::OnBuildStatistic

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/ProgramBuildManager.h, строка 87 · prototype

```
UE_API void uLang::CProgramBuildManager::OnBuildStatistic(const SBuildEventInfo & EventInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1596410"></a>

## uLang::CreateToolchain

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 92 · prototype

```
TSRef<CToolchain> uLang::CreateToolchain(const SToolchainParams & Params)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593413)

<a id="sym-1596411"></a>

## uLang::ULANG_ENUM_BIT_FLAGS

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 117 · prototype

```
uLang::ULANG_ENUM_BIT_FLAGS(ECompilerResult,inline)
```

[Одноимённые определения макроса](macros.md#macro-2001)

<a id="sym-1596412"></a>

## uLang::IsCompileFailure

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 119 · function

```
bool uLang::IsCompileFailure(ECompilerResult E)
```

Возвращает результат Enum_HasAnyFlags с аргументами E, ECompilerResult::CompileMask_Failure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает Enum_HasAnyFlags(E, ECompilerResult::CompileMask_Failure)
```

<a id="sym-1596413"></a>

## uLang::IsAbortedCompile

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 120 · function

```
bool uLang::IsAbortedCompile(ECompilerResult E)
```

Возвращает результат Enum_HasAnyFlags с аргументами E, ECompilerResult::CompileMask_Aborted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Enum_HasAnyFlags(E, ECompilerResult::CompileMask_Aborted)
```

<a id="sym-1596414"></a>

## uLang::IsCompileIncomplete

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 121 · function

```
bool uLang::IsCompileIncomplete(ECompilerResult E)
```

AST · строки 121–121

```
121 Возвращает !E || IsAbortedCompile(E)
```

<a id="sym-1596415"></a>

## uLang::IsCompileComplete

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 122 · function

```
bool uLang::IsCompileComplete(ECompilerResult E)
```

AST · строки 122–122

```
122 Возвращает !IsCompileIncomplete(E)
```

<a id="sym-1596416"></a>

## uLang::SBuildResults::HasFailure

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 126 · prototype

```
bool uLang::SBuildResults::HasFailure() const
```

[Разбор связанной реализации](symbols-1594.md#sym-1593414)

<a id="sym-1596417"></a>

## uLang::SBuildResults::operator |=

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 127 · prototype

```
SBuildResults & uLang::SBuildResults::operator |=(const SBuildResults & Other)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593415)

<a id="sym-1596418"></a>

## uLang::CToolchain::BuildProject

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 155 · prototype

```
UE_API SBuildResults uLang::CToolchain::BuildProject(const CSourceProject & SourceProject,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593423)

Комментарий исходника

```
Compile and link all text snippets in the given project
```

<a id="sym-1596419"></a>

## uLang::CToolchain::ParseSnippet

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 165 · prototype

```
UE_API ECompilerResult uLang::CToolchain::ParseSnippet(const Verse::Vst::TNodeRef<Verse::Vst::Snippet> & OutVst,const CUTF8String & TextSnippet,const SBuildContext & BuildContext,const uint32_t VerseVersion=Verse::Version::Default,const uint32_t UploadedAtFNVersion=VerseFN::UploadedAtFNVersion::Latest)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593424)

Комментарий исходника

```
Parse a snippet of text and return the resulting Vst snippet
Steps:
1. Pre parse injections (from both toolchain and build context)
2. Parse
3. Post Vst filters
4. Post parse injections (from both toolchain and build context)
```

<a id="sym-1596420"></a>

## uLang::CToolchain::CompileVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 174 · prototype

```
UE_API ECompilerResult uLang::CToolchain::CompileVst(const Verse::Vst::TNodeRef<Verse::Vst::Project> & Vst,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593425)

Комментарий исходника

```
Run SemanticAnalyzeVst and AssembleProgram on an Vst.
```

<a id="sym-1596421"></a>

## uLang::CToolchain::SemanticAnalyzeVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 184 · prototype

```
UE_API ECompilerResult uLang::CToolchain::SemanticAnalyzeVst(TOptional<TSRef<CSemanticProgram>> & OutProgram,const Verse::Vst::TNodeRef<Verse::Vst::Project> & Vst,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593426)

Комментарий исходника

```
Run semantic analysis on a given Vst snippet
Steps:
1. Pre semantic analysis injections (from both toolchain and build context)
2. Semantic analysis
3. Post expression filters
4. Post semantic analysis injections (from both toolchain and build context)
```

<a id="sym-1596422"></a>

## uLang::CToolchain::ExtractLocalization

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 189 · prototype

```
UE_API ECompilerResult uLang::CToolchain::ExtractLocalization(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593427)

Комментарий исходника

```
Extract localization information.
```

<a id="sym-1596423"></a>

## uLang::CToolchain::IrGenerateProgram

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 197 · prototype

```
UE_API ECompilerResult uLang::CToolchain::IrGenerateProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593431)

Комментарий исходника

```
Run IR generation on a given Ast snippet.
Steps:
1. IR generation
2. (future lenient analysis)
```

<a id="sym-1596424"></a>

## uLang::CToolchain::AssembleProgram

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 205 · prototype

```
UE_API ECompilerResult uLang::CToolchain::AssembleProgram(const TSRef<CSemanticProgram> & Program,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593432)

Комментарий исходника

```
Run semantic analysis and code generation on a given Vst snippet
Steps:
1. Pre translate injections
2. Assembler (code generation)
```

<a id="sym-1596425"></a>

## uLang::CToolchain::Link

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 210 · prototype

```
UE_API ELinkerResult uLang::CToolchain::Link(const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593433)

Комментарий исходника

```
Run linker (not currently used)
```

<a id="sym-1596426"></a>

## uLang::CToolchain::GetParser

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 217 · function

```
const TOptional<TSRef<IParserPass>> & uLang::CToolchain::GetParser() const
```

Границы Ctags · строки 217–217

```
217 Возвращает _Params.Parser
```

<a id="sym-1596427"></a>

## uLang::CToolchain::GetPostVstFilters

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 218 · function

```
const TSRefArray<IPostVstFilter> & uLang::CToolchain::GetPostVstFilters() const
```

Границы Ctags · строки 218–218

```
218 Возвращает _Params.PostVstFilters
```

<a id="sym-1596428"></a>

## uLang::CToolchain::GetSemanticAnalyzer

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 219 · function

```
const TOptional<TSRef<ISemanticAnalyzerPass>> & uLang::CToolchain::GetSemanticAnalyzer() const
```

Границы Ctags · строки 219–219

```
219 Возвращает _Params.SemanticAnalyzer
```

<a id="sym-1596429"></a>

## uLang::CToolchain::GetPostSemanticAnalysisFilters

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 220 · function

```
const TSRefArray<IPostSemanticAnalysisFilter> & uLang::CToolchain::GetPostSemanticAnalysisFilters() const
```

Границы Ctags · строки 220–220

```
220 Возвращает _Params.PostSemanticAnalysisFilters
```

<a id="sym-1596430"></a>

## uLang::CToolchain::GetPostIrFilters

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 221 · function

```
const TSRefArray<IPostIrFilter> & uLang::CToolchain::GetPostIrFilters() const
```

Границы Ctags · строки 221–221

```
221 Возвращает _Params.PostIrFilters
```

<a id="sym-1596431"></a>

## uLang::CToolchain::GetAssembler

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 222 · function

```
const TOptional<TSRef<IAssemblerPass>> & uLang::CToolchain::GetAssembler() const
```

Границы Ctags · строки 222–222

```
222 Возвращает _Params.Assembler
```

<a id="sym-1596432"></a>

## uLang::CToolchain::GetProjectVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 223 · function

```
const Verse::Vst::TNodePtr<Verse::Vst::Project> & uLang::CToolchain::GetProjectVst() const
```

Границы Ctags · строки 223–223

```
223 Возвращает _ProjectVst
```

<a id="sym-1596433"></a>

## uLang::CToolchain::SetProjectVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 235 · function

```
void uLang::CToolchain::SetProjectVst(const Verse::Vst::TNodeRef<Verse::Vst::Project> & NewProject)
```

Выполняет присваивание this->_ProjectVst из NewProject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в this->_ProjectVst значение NewProject
```

<a id="sym-1596434"></a>

## uLang::CToolchain::TakeLocalizationInfo

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 241 · prototype

```
UE_API TArray<FSolLocalizationInfo> uLang::CToolchain::TakeLocalizationInfo()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593428)

Комментарий исходника

```
Take localization information, i.e, it removes it from this object.
```

<a id="sym-1596435"></a>

## uLang::CToolchain::TakeStringInfo

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 244 · prototype

```
UE_API TArray<FSolLocalizationInfo> uLang::CToolchain::TakeStringInfo()
```

[Разбор связанной реализации](symbols-1594.md#sym-1593429)

Комментарий исходника

```
Take string information, i.e, it removes it from this object.
```

<a id="sym-1596436"></a>

## uLang::CToolchain::SetPathToSource

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 250 · prototype

```
UE_API void uLang::CToolchain::SetPathToSource(uLang::TMap<uLang::CUTF8String,uLang::CUTF8String> * PathToSource)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593430)

Комментарий исходника

```
Add a storage for modified source code, e.g., auto qualified code.
If set then the modified source will be added to the map, keyed by path.
No need to set unless the modified source is needed after compiling,
e.g., by the assert_roundtrip macro in VerseTestScriptCmd.
```

<a id="sym-1596437"></a>

## uLang::CToolchain::CToolchain

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 255 · prototype

```
UE_API uLang::CToolchain::CToolchain(const SToolchainParams & Params)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593417)

<a id="sym-1596438"></a>

## uLang::CToolchain::FillInVst

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 258 · prototype

```
void uLang::CToolchain::FillInVst(Verse::Vst::Project * VstProject,SBuildResults & BuildResults,const CSourceProject & SourceProject,const SBuildContext & BuildContext,const SProgramContext & ProgramContext)
```

[Разбор связанной реализации](symbols-1594.md#sym-1593418)

Комментарий исходника

```
Extend VstProject with the vst created from SourceProject.
```

<a id="sym-1596439"></a>

## uLang::CToolchain::BuildOrderedPackageList

Source/Runtime/VerseCompiler/Public/uLang/Toolchain/Toolchain.h, строка 268 · prototype

```
UE_API bool uLang::CToolchain::BuildOrderedPackageList(const CSourceProject & SourceProject,const SBuildContext & BuildContext,TArray<SOrderedPackage> & OutOrderedPackageList) const
```

Комментарий исходника

```
Build a list of packages ordered by dependency depth
Returns true if successful, or false if glitches were encountered
```

<a id="sym-1596440"></a>

## uLang::FSolLocalizationInfo::FSolLocalizationInfo

Source/Runtime/VerseCompiler/Public/uLang/VerseLocalizationGen.h, строка 12 · function

```
uLang::FSolLocalizationInfo::FSolLocalizationInfo(const CUTF8String & Path,const CUTF8String & Default,const CUTF8String & Where)
```

AST · строки 12–18

```
15 Инициализирует — : Path(Path) , Default(Default) , Where(Where)
18 Пустое тело функции.
```

<a id="sym-1596441"></a>

## uLang::FSolLocalizationInfo::FSolLocalizationInfo

Source/Runtime/VerseCompiler/Public/uLang/VerseLocalizationGen.h, строка 19 · function

```
uLang::FSolLocalizationInfo::FSolLocalizationInfo(const CUTF8String & Default,const CUTF8String & Where)
```

AST · строки 19–24

```
21 Инициализирует — : Path("") , Default(Default) , Where(Where)
24 Пустое тело функции.
```

<a id="sym-1596442"></a>

## uLang::FVerseLocalizationGen::operator ()

Source/Runtime/VerseCompiler/Public/uLang/VerseLocalizationGen.h, строка 32 · prototype

```
void uLang::FVerseLocalizationGen::operator ()(const uLang::CSemanticProgram & Program,uLang::CDiagnostics & Diagnostics,TArray<FSolLocalizationInfo> & LocalizationInfo,TArray<FSolLocalizationInfo> & StringInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1596443"></a>

## IMPLEMENT_MODULE

Source/Runtime/VirtualProduction/StageDataCore/Private/StageDataCoreModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,StageDataCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1596444"></a>

## FCriticalStateProviderMessage::ToString

Source/Runtime/VirtualProduction/StageDataCore/Private/StageMessages.cpp, строка 7 · function

```
FString FCriticalStateProviderMessage::ToString() const
```

AST · строки 7–21

```
9 Выбор ветви — switch (State)
11   Ветка EStageCriticalStateEvent::Enter
13     Возвращает FString::Printf(TEXT("%s: Entered critical state"), *SourceName.ToString())
15   Ветка EStageCriticalStateEvent::Exit
16   Ветка default
18     Возвращает FString::Printf(TEXT("%s: Exited critical state"), *SourceName.ToString())
```

<a id="sym-1596445"></a>

## FAssetLoadingStateProviderMessage::ToString

Source/Runtime/VirtualProduction/StageDataCore/Private/StageMessages.cpp, строка 23 · function

```
FString FAssetLoadingStateProviderMessage::ToString() const
```

AST · строки 23–37

```
25 Выбор ветви — switch (LoadingState)
27   Ветка EStageLoadingState::PreLoad
29     Возвращает FString::Printf(TEXT("Started loading asset: %s"), *AssetName)
31   Ветка EStageLoadingState::PostLoad
32   Ветка default
34     Возвращает FString::Printf(TEXT("Finished loading asset: %s"), *AssetName)
```

<a id="sym-1596446"></a>

## IStageDataProvider::~IStageDataProvider

Source/Runtime/VirtualProduction/StageDataCore/Public/IStageDataProvider.h, строка 26 · function

```
IStageDataProvider::~IStageDataProvider()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1596447"></a>

## IStageDataProvider::SendMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/IStageDataProvider.h, строка 36 · function

```
bool IStageDataProvider::SendMessage(EStageMessageFlags Flags,Args &&...args)
```

AST · строки 36–44

```
38 Ветка препроцессора — #if ENABLE_STAGEMONITOR_LOGGING
39   Объявляет — MessageType TempObj(Forward<Args>(args)...);
40   Возвращает SendMessage(MoveTempIfPossible(TempObj), Flags)
43 Возвращает false
```

<a id="sym-1596448"></a>

## IStageDataProvider::SendMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/IStageDataProvider.h, строка 48 · function

```
bool IStageDataProvider::SendMessage(EStageMessageFlags Flags,MessageType & Message)
```

AST · строки 48–55

```
50 Ветка препроцессора — #if ENABLE_STAGEMONITOR_LOGGING
51   Возвращает SendMessage(Forward<MessageType>(Message), Flags)
54 Возвращает false
```

<a id="sym-1596449"></a>

## IStageDataProvider::SendMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/IStageDataProvider.h, строка 59 · function

```
bool IStageDataProvider::SendMessage(EStageMessageFlags Flags,MessageType && Message)
```

AST · строки 59–66

```
61 Ветка препроцессора — #if ENABLE_STAGEMONITOR_LOGGING
62   Возвращает SendMessage(Forward<MessageType>(Message), Flags)
63   Ветка препроцессора — #else
64     Возвращает false
```

<a id="sym-1596450"></a>

## IStageDataProvider::SendMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/IStageDataProvider.h, строка 72 · function

```
bool IStageDataProvider::SendMessage(MessageType && Message,EStageMessageFlags InFlags)
```

AST с фрагментами · строки 72–102

```
75 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
76 Если (ModularFeatures.IsModularFeatureAvailable(IStageDataProvider::ModularFeatureName))
78   Объявляет — IStageDataProvider* StageDataProvider = &IModularFeatures::Get().GetModularFeature<IStageDataProvider>(IStageDataProvider::ModularFeatureName);
80   Операция — static_assert(TIsDerivedFrom<MessageType, FStageProviderEventMessage>::IsDerived || TIsDerivedFrom<MessageType, FStageProviderPeriodicMessage>::IsDerived, "MessageType must be a FStageProviderEventMessage or FStageProviderPeriodicMessage derived UStruct.");
82   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Timestamp the outgoing message. TOptional<FQualifiedFrameTime> CurrentFrameTime = FAppTime::Get_UnsafeNoCheck().CurrentFrameTime;
85   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Message.DateTime = FDateTime::Now();
89   Если (CurrentFrameTime.IsSet())
91     Записывает в Message.FrameTime значение CurrentFrameTime.GetValue()
93   Иначе
95     Записывает в Message.FrameTime значение UE::StageProviderUtils::InvalidTime
98   Возвращает StageDataProvider->SendMessageInternal(&Message, MessageType::StaticStruct(), InFlags)
101 Возвращает false
```

<a id="sym-1596451"></a>

## IStageDataProvider::SendMessageInternal

Source/Runtime/VirtualProduction/StageDataCore/Public/IStageDataProvider.h, строка 109 · prototype

```
bool IStageDataProvider::SendMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type,EStageMessageFlags InFlags)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596452"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 33 · prototype

```
ENUM_CLASS_FLAGS(EStageMessageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1596453"></a>

## FStageDataBaseMessage::~FStageDataBaseMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 112 · prototype

```
FStageDataBaseMessage::~FStageDataBaseMessage()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596454"></a>

## FStageProviderDiscoveryMessage::FStageProviderDiscoveryMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 150 · prototype

```
FStageProviderDiscoveryMessage::FStageProviderDiscoveryMessage()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596455"></a>

## FStageProviderDiscoveryMessage::FStageProviderDiscoveryMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 151 · function

```
FStageProviderDiscoveryMessage::FStageProviderDiscoveryMessage(FStageInstanceDescriptor && InDescriptor)
```

AST · строки 151–153

```
152 Инициализирует — : Descriptor(MoveTemp(InDescriptor))
153 Пустое тело функции.
```

<a id="sym-1596456"></a>

## FStageProviderMessage::ToString

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 181 · function

```
FString FStageProviderMessage::ToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает FString()
```

<a id="sym-1596457"></a>

## FStageProviderDiscoveryResponseMessage::FStageProviderDiscoveryResponseMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 230 · prototype

```
UE_API FStageProviderDiscoveryResponseMessage::FStageProviderDiscoveryResponseMessage()
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596458"></a>

## FStageProviderDiscoveryResponseMessage::FStageProviderDiscoveryResponseMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 231 · function

```
UE_API FStageProviderDiscoveryResponseMessage::FStageProviderDiscoveryResponseMessage(FStageInstanceDescriptor && InDescriptor)
```

Границы Ctags · строки 231–233

```
233 Пустое тело функции.
```

<a id="sym-1596459"></a>

## FCriticalStateProviderMessage::FCriticalStateProviderMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 253 · prototype

```
FCriticalStateProviderMessage::FCriticalStateProviderMessage()
```

Явное объявление · строки 253–253

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596460"></a>

## FCriticalStateProviderMessage::FCriticalStateProviderMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 255 · function

```
FCriticalStateProviderMessage::FCriticalStateProviderMessage(EStageCriticalStateEvent InEvent,FName InSourceName)
```

AST · строки 255–258

```
256 Инициализирует — : State(InEvent), SourceName(InSourceName)
257 Пустое тело функции.
```

<a id="sym-1596461"></a>

## FCriticalStateProviderMessage::ToString

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 260 · prototype

```
UE_API FString FCriticalStateProviderMessage::ToString() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596444)

<a id="sym-1596462"></a>

## FAssetLoadingStateProviderMessage::FAssetLoadingStateProviderMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 280 · prototype

```
FAssetLoadingStateProviderMessage::FAssetLoadingStateProviderMessage()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596463"></a>

## FAssetLoadingStateProviderMessage::FAssetLoadingStateProviderMessage

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 282 · function

```
FAssetLoadingStateProviderMessage::FAssetLoadingStateProviderMessage(EStageLoadingState InState,const FString & InAssetName)
```

AST · строки 282–284

```
283 Инициализирует — : LoadingState(InState), AssetName(InAssetName)
284 Пустое тело функции.
```

<a id="sym-1596464"></a>

## FAssetLoadingStateProviderMessage::ToString

Source/Runtime/VirtualProduction/StageDataCore/Public/StageMessages.h, строка 286 · prototype

```
UE_API FString FAssetLoadingStateProviderMessage::ToString() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596445)

<a id="sym-1596465"></a>

## IMPLEMENT_MODULE

Source/Runtime/VirtualProduction/VirtualProduction/Private/VirtualProductionModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,VirtualProduction)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1596466"></a>

## UE::VirtualProduction::IUpscalerModularFeature::~IUpscalerModularFeature

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 43 · prototype

```
UE::VirtualProduction::IUpscalerModularFeature::~IUpscalerModularFeature()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596467"></a>

## UE::VirtualProduction::IUpscalerModularFeature::GetName

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 52 · prototype

```
const FName & UE::VirtualProduction::IUpscalerModularFeature::GetName() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596468"></a>

## UE::VirtualProduction::IUpscalerModularFeature::GetDisplayName

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 57 · prototype

```
const FText & UE::VirtualProduction::IUpscalerModularFeature::GetDisplayName() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596469"></a>

## UE::VirtualProduction::IUpscalerModularFeature::GetTooltipText

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 62 · prototype

```
const FText & UE::VirtualProduction::IUpscalerModularFeature::GetTooltipText() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596470"></a>

## UE::VirtualProduction::IUpscalerModularFeature::IsFeatureEnabled

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 69 · prototype

```
bool UE::VirtualProduction::IUpscalerModularFeature::IsFeatureEnabled() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596471"></a>

## UE::VirtualProduction::IUpscalerModularFeature::AddSceneViewExtensionIsActiveFunctor

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 78 · prototype

```
bool UE::VirtualProduction::IUpscalerModularFeature::AddSceneViewExtensionIsActiveFunctor(const FSceneViewExtensionIsActiveFunctor & IsActiveFunction)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596472"></a>

## UE::VirtualProduction::IUpscalerModularFeature::RemoveSceneViewExtensionIsActiveFunctor

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 87 · prototype

```
bool UE::VirtualProduction::IUpscalerModularFeature::RemoveSceneViewExtensionIsActiveFunctor(const FGuid & FunctorGuid)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596473"></a>

## UE::VirtualProduction::IUpscalerModularFeature::GetSettings

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 96 · function

```
bool UE::VirtualProduction::IUpscalerModularFeature::GetSettings(FInstancedPropertyBag & OuUpscalerSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-1596474"></a>

## UE::VirtualProduction::IUpscalerModularFeature::SetupSceneView

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 108 · prototype

```
void UE::VirtualProduction::IUpscalerModularFeature::SetupSceneView(const FInstancedPropertyBag & InUpscalerSettings,FSceneView & InOutView)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596475"></a>

## UE::VirtualProduction::IUpscalerModularFeature::PostConfigureViewFamily

Source/Runtime/VirtualProduction/VirtualProduction/Public/IUpscalerModularFeature.h, строка 124 · prototype

```
bool UE::VirtualProduction::IUpscalerModularFeature::PostConfigureViewFamily(const FInstancedPropertyBag & InUpscalerSettings,const FUpscalerModularFeatureParameters & InUpscalerParam,FSceneViewFamilyContext & InOutViewFamily)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1596476"></a>

## FVorbisFileWrapper::FVorbisFileWrapper

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 64 · function

```
FVorbisFileWrapper::FVorbisFileWrapper()
```

AST · строки 64–69

```
66 Ветка препроцессора — #if WITH_OGGVORBIS
67   Вызывает FMemory::Memzero( &vf, sizeof( OggVorbis_File ) )
```

<a id="sym-1596477"></a>

## FVorbisFileWrapper::~FVorbisFileWrapper

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 71 · function

```
FVorbisFileWrapper::~FVorbisFileWrapper()
```

AST · строки 71–80

```
73 Ветка препроцессора — #if WITH_OGGVORBIS
75   Если (bDllLoaded)
77     Вызывает ov_clear(&vf)
```

<a id="sym-1596478"></a>

## FVorbisAudioInfo::FVorbisAudioInfo

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 92 · function

```
FVorbisAudioInfo::FVorbisAudioInfo()
```

AST · строки 92–107

```
93 Инициализирует — : VFWrapper(new FVorbisFileWrapper()) , SrcBufferData(NULL) , SrcBufferDataSize(0) , BufferOffset(0) , CurrentBufferChunkOffset(0) , TimesLoopedWithoutDecompressedAudio(0) , CurrentStreamingChunkData(nullptr) , CurrentStreamingChunkIndex(INDEX_NONE) , NextStreamingChunkIndex(0) , CurrentStreamingChunksSize(0) , bHeaderParsed(false)
106 Вызывает check(VFWrapper != NULL)
```

<a id="sym-1596479"></a>

## FVorbisAudioInfo::~FVorbisAudioInfo

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 109 · function

```
FVorbisAudioInfo::~FVorbisAudioInfo()
```

AST · строки 109–115

```
111 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
112 Вызывает check(VFWrapper != nullptr)
113 Операция — delete VFWrapper
114 Записывает в VFWrapper значение nullptr
```

<a id="sym-1596480"></a>

## FVorbisAudioInfo::ReadMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 118 · function

```
size_t FVorbisAudioInfo::ReadMemory(void * Ptr,uint32 Size)
```

AST · строки 118–125

```
120 Вызывает check(Ptr)
121 Объявляет — size_t BytesToRead = FMath::Min(Size, SrcBufferDataSize - BufferOffset);
122 Вызывает FMemory::Memcpy( Ptr, SrcBufferData + BufferOffset, BytesToRead )
123 Обновляет BufferOffset операцией += с BytesToRead
124 Возвращает ( BytesToRead )
```

<a id="sym-1596481"></a>

## OggReadMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 127 · function

```
size_t OggReadMemory(void * ptr,size_t size,size_t nmemb,void * datasource)
```

AST · строки 127–133

```
129 Вызывает check(ptr)
130 Вызывает check(datasource)
131 Объявляет — FVorbisAudioInfo* OggInfo = (FVorbisAudioInfo*)datasource;
132 Возвращает ( OggInfo->ReadMemory( ptr, size * nmemb ) )
```

<a id="sym-1596482"></a>

## FVorbisAudioInfo::SeekMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 135 · function

```
int FVorbisAudioInfo::SeekMemory(uint32 offset,int whence)
```

AST · строки 135–158

```
137 Выбор ветви — switch( whence )
139   Ветка SEEK_SET
140     Записывает в BufferOffset значение offset
141     Выходит из ближайшего цикла или switch — break;
143   Ветка SEEK_CUR
144     Обновляет BufferOffset операцией += с offset
145     Выходит из ближайшего цикла или switch — break;
147   Ветка SEEK_END
148     Записывает в BufferOffset значение SrcBufferDataSize - offset
149     Выходит из ближайшего цикла или switch — break;
151   Ветка default
152     Вызывает checkf(false, TEXT("Uknown seek type"))
153     Выходит из ближайшего цикла или switch — break;
156 Записывает в BufferOffset значение FMath::Clamp<uint32>(BufferOffset, 0, SrcBufferDataSize)
157 Возвращает ( BufferOffset )
```

<a id="sym-1596483"></a>

## OggSeekMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 160 · function

```
int OggSeekMemory(void * datasource,ogg_int64_t offset,int whence)
```

AST · строки 160–164

```
162 Объявляет — FVorbisAudioInfo* OggInfo = ( FVorbisAudioInfo* )datasource;
163 Возвращает ( OggInfo->SeekMemory( offset, whence ) )
```

<a id="sym-1596484"></a>

## FVorbisAudioInfo::CloseMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 166 · function

```
int FVorbisAudioInfo::CloseMemory(void)
```

AST · строки 166–169

```
168 Возвращает ( 0 )
```

<a id="sym-1596485"></a>

## OggCloseMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 171 · function

```
int OggCloseMemory(void * datasource)
```

AST · строки 171–175

```
173 Объявляет — FVorbisAudioInfo* OggInfo = ( FVorbisAudioInfo* )datasource;
174 Возвращает ( OggInfo->CloseMemory() )
```

<a id="sym-1596486"></a>

## FVorbisAudioInfo::TellMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 177 · function

```
long FVorbisAudioInfo::TellMemory(void)
```

AST · строки 177–180

```
179 Возвращает ( BufferOffset )
```

<a id="sym-1596487"></a>

## OggTellMemory

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 182 · function

```
long OggTellMemory(void * datasource)
```

AST · строки 182–186

```
184 Объявляет — FVorbisAudioInfo *OggInfo = ( FVorbisAudioInfo* )datasource;
185 Возвращает ( OggInfo->TellMemory() )
```

<a id="sym-1596488"></a>

## FVorbisAudioInfo::ReadStreaming

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 189 · function

```
size_t FVorbisAudioInfo::ReadStreaming(void * Ptr,uint32 Size)
```

AST · строки 189–257

```
191 Объявляет — size_t NumBytesRead = 0;
193 Цикл с условием — while (NumBytesRead < Size)
195   Если (!CurrentStreamingChunkData || CurrentStreamingChunkIndex != NextStreamingChunkIndex)
197     Записывает в CurrentStreamingChunkIndex значение NextStreamingChunkIndex
199     Вызывает check(CurrentStreamingChunkIndex >= 0)
201     Если (static_cast<uint32>(CurrentStreamingChunkIndex) >= StreamingSoundWaveData->GetNumChunks())
203       Записывает в CurrentStreamingChunkData значение nullptr
204       Записывает в CurrentStreamingChunksSize значение 0
206     Иначе
208       Записывает в CurrentStreamingChunkData значение GetLoadedChunk(StreamingSoundWaveData.ToSharedRef(), CurrentStreamingChunkIndex, CurrentStreamingChunksSize)
211     Если (CurrentStreamingChunkData)
213       Вызывает check(CurrentStreamingChunkIndex < (int32)StreamingSoundWaveData->GetNumChunks())
214       Записывает в CurrentBufferChunkOffset значение 0
219   Если (!CurrentStreamingChunkData)
221     Возвращает NumBytesRead
224   Вызывает check(CurrentStreamingChunksSize >= CurrentBufferChunkOffset)
226   Объявляет — uint32 BytesLeftInCurrentChunk = CurrentStreamingChunksSize - CurrentBufferChunkOffset;
228   Вызывает check(Size >= NumBytesRead)
230   Объявляет — uint32 NumBytesLeftToRead = Size - NumBytesRead;
233   Объявляет — size_t BytesToCopy = FMath::Min(BytesLeftInCurrentChunk, NumBytesLeftToRead);
234   Если (BytesToCopy > 0)
236     Объявляет — void* WriteBufferLocation = (void*)((uint8*)Ptr + NumBytesRead);
237     Вызывает FMemory::Memcpy(WriteBufferLocation, CurrentStreamingChunkData + CurrentBufferChunkOffset, BytesToCopy)
240     Обновляет BufferOffset операцией += с BytesToCopy
243     Обновляет CurrentBufferChunkOffset операцией += с BytesToCopy
246     Обновляет NumBytesRead операцией += с BytesToCopy
250   Если (NumBytesLeftToRead >= BytesLeftInCurrentChunk)
252     Операция — NextStreamingChunkIndex++
256 Возвращает NumBytesRead
```

<a id="sym-1596489"></a>

## OggReadStreaming

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 259 · function

```
size_t OggReadStreaming(void * ptr,size_t size,size_t nmemb,void * datasource)
```

AST · строки 259–269

```
261 Вызывает check(ptr)
262 Вызывает check(datasource)
263 Если (FVorbisAudioInfo* OggInfo = (FVorbisAudioInfo*)datasource)
265   Возвращает OggInfo->ReadStreaming(ptr, size * nmemb)
267 Вызывает UE_LOGF(LogAudio, Error, "OggReadStreaming had null audio info datasource.")
268 Возвращает 0
```

<a id="sym-1596490"></a>

## FVorbisAudioInfo::CloseStreaming

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 271 · function

```
int FVorbisAudioInfo::CloseStreaming(void)
```

AST · строки 271–274

```
273 Возвращает ( 0 )
```

<a id="sym-1596491"></a>

## OggCloseStreaming

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 276 · function

```
int OggCloseStreaming(void * datasource)
```

AST · строки 276–280

```
278 Объявляет — FVorbisAudioInfo* OggInfo = ( FVorbisAudioInfo* )datasource;
279 Возвращает ( OggInfo->CloseStreaming() )
```

<a id="sym-1596492"></a>

## GetVorbisError

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 284 · function

```
const TCHAR * GetVorbisError(const int32 InErrorCode)
```

AST · строки 284–307

```
286 Выбор ветви — switch (InErrorCode)
288   Вызывает CASE_AND_STRING(OV_FALSE)
289   Вызывает CASE_AND_STRING(OV_EOF)
290   Вызывает CASE_AND_STRING(OV_HOLE)
292   Вызывает CASE_AND_STRING(OV_EREAD)
293   Вызывает CASE_AND_STRING(OV_EFAULT)
294   Вызывает CASE_AND_STRING(OV_EIMPL)
295   Вызывает CASE_AND_STRING(OV_EINVAL)
296   Вызывает CASE_AND_STRING(OV_ENOTVORBIS)
297   Вызывает CASE_AND_STRING(OV_EBADHEADER)
298   Вызывает CASE_AND_STRING(OV_EVERSION)
299   Вызывает CASE_AND_STRING(OV_ENOTAUDIO)
300   Вызывает CASE_AND_STRING(OV_EBADPACKET)
301   Вызывает CASE_AND_STRING(OV_EBADLINK)
302   Вызывает CASE_AND_STRING(OV_ENOSEEK)
303   Ветка default
304     Выходит из ближайшего цикла или switch — break;
306 Возвращает TEXT("Unknown")
```

<a id="sym-1596493"></a>

## FVorbisAudioInfo::GetCompressedInfoCommon

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 311 · function

```
bool FVorbisAudioInfo::GetCompressedInfoCommon(void * Callbacks,FSoundQualityInfo * QualityInfo)
```

AST · строки 311–351

```
313 Если (!bDllLoaded)
315   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::GetCompressedInfoCommon failed due to vorbis DLL not being loaded.")
316   Записывает в bHasError значение true
317   Возвращает false
321 Объявляет — int Result = ov_open_callbacks(this, &VFWrapper->vf, NULL, 0, (*(ov_callbacks*)Callbacks));
322 Если (Result < 0)
324   Вызывает UE_LOGF(LogAudio, Warning, "FVorbisAudioInfo::ReadCompressedInfo, ov_open_callbacks error code: %d : %ls", Result,GetVorbisError(Result))
325   Записывает в bHasError значение true
326   Записывает в LastErrorCode значение Result
327   Возвращает false
330 Если ( QualityInfo )
333   Объявляет — vorbis_info* vi = ov_info( &VFWrapper->vf, -1 );
334   Записывает в QualityInfo->SampleRate значение vi->rate
335   Записывает в QualityInfo->NumChannels значение vi->channels
336   Объявляет — ogg_int64_t PCMTotal = ov_pcm_total( &VFWrapper->vf, -1 );
337   Если (PCMTotal >= 0)
339     Записывает в QualityInfo->SampleDataSize значение PCMTotal * QualityInfo->NumChannels * sizeof( int16 )
340     Записывает в QualityInfo->Duration значение ( float )ov_time_total( &VFWrapper->vf, -1 )
342   Иначе
342     Если (PCMTotal == OV_EINVAL)
345       Записывает в QualityInfo->SampleDataSize значение 0
346       Записывает в QualityInfo->Duration значение 0.0f
350 Возвращает true
```

<a id="sym-1596494"></a>

## FVorbisAudioInfo::ReadCompressedInfo

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 358 · function

```
bool FVorbisAudioInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

AST · строки 358–401

```
360 Если (!bDllLoaded)
362   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::ReadCompressedInfo failed due to vorbis DLL not being loaded.")
363   Возвращает false
366 Если (bHeaderParsed)
368   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::ReadCompressedInfo failed due to the header being parsed already.")
369   Возвращает false
372 Если (!VFWrapper)
374   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::ReadCompressedInfo failed due to not having vorbis wrapper.")
375   Возвращает false
379 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
381 Объявляет — ov_callbacks Callbacks;
383 Записывает в SrcBufferData значение InSrcBufferData
384 Записывает в SrcBufferDataSize значение InSrcBufferDataSize
385 Записывает в BufferOffset значение 0
387 Записывает в Callbacks.read_func значение OggReadMemory
388 Записывает в Callbacks.seek_func значение OggSeekMemory
389 Записывает в Callbacks.close_func значение OggCloseMemory
390 Записывает в Callbacks.tell_func значение OggTellMemory
392 Записывает в bHeaderParsed значение GetCompressedInfoCommon(&Callbacks, QualityInfo)
394 Если (!bHeaderParsed)
396   Вызывает UE_LOGF(LogAudio, Error, "Failed to parse header for compressed vorbis file.")
400 Возвращает bHeaderParsed
```

<a id="sym-1596495"></a>

## FVorbisAudioInfo::ExpandFile

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 407 · function

```
void FVorbisAudioInfo::ExpandFile(uint8 * DstBuffer,FSoundQualityInfo * QualityInfo)
```

AST · строки 407–448

```
409 Если (!bDllLoaded)
411   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::ExpandFile failed due to vorbis DLL not being loaded.")
412   Завершает вызов без значения
415 Объявляет — uint32 TotalBytesRead, BytesToRead;
417 Вызывает check( VFWrapper != NULL )
418 Вызывает check( DstBuffer )
419 Вызывает check( QualityInfo )
421 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
423 Если (!bHeaderParsed)
425   Вызывает UE_LOGF(LogAudio, Error, "Failed to expand vorbis file to not parsing header first.")
426   Завершает вызов без значения
430 Записывает в TotalBytesRead значение 0
431 Записывает в BytesToRead значение QualityInfo->SampleDataSize
433 Объявляет — char* Destination = ( char* )DstBuffer;
434 Цикл с условием — while( TotalBytesRead < BytesToRead )
436   Объявляет — long BytesRead = ov_read( &VFWrapper->vf, Destination, BytesToRead - TotalBytesRead, 0, 2, 1, NULL );
438   Если (BytesRead < 0)
441     Вызывает FMemory::Memzero(Destination, BytesToRead - TotalBytesRead)
442     Завершает вызов без значения
445   Обновляет TotalBytesRead операцией += с BytesRead
446   Обновляет Destination операцией += с BytesRead
```

<a id="sym-1596496"></a>

## FVorbisAudioInfo::ReadCompressedData

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 462 · function

```
bool FVorbisAudioInfo::ReadCompressedData(uint8 * InDestination,bool bLooping,uint32 BufferSize)
```

AST · строки 462–528

```
464 Если (!bDllLoaded)
466   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::ReadCompressedData failed due to vorbis DLL not being loaded.")
467   Возвращает true
470 Объявляет — bool bLooped;
471 Объявляет — uint32 TotalBytesRead;
475 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
477 Если (!bHeaderParsed)
479   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::ReadCompressedData failed due to not parsing header first.")
480   Возвращает true
483 Записывает в bLooped значение false
486 Записывает в TotalBytesRead значение 0
487 Объявляет — char* Destination = ( char* )InDestination;
489 Вызывает check( VFWrapper != NULL )
491 Цикл с условием — while( TotalBytesRead < BufferSize )
493   Объявляет — long BytesRead = ov_read( &VFWrapper->vf, Destination, BufferSize - TotalBytesRead, 0, 2, 1, NULL );
494   Если ( !BytesRead )
497     Записывает в bLooped значение true
498     Если ( bLooping )
500       Объявляет — int Result = ov_pcm_seek_page( &VFWrapper->vf, 0 );
501       Если (Result < 0)
504         Вызывает FMemory::Memzero(Destination, BufferSize - TotalBytesRead)
505         Возвращает true
508     Иначе
510       Объявляет — int32 Count = ( BufferSize - TotalBytesRead );
511       Вызывает FMemory::Memzero( Destination, Count )
513       Обновляет BytesRead операцией += с BufferSize - TotalBytesRead
516   Иначе
516     Если (BytesRead < 0)
519       Вызывает FMemory::Memzero(Destination, BufferSize - TotalBytesRead)
520       Возвращает false
523   Обновляет TotalBytesRead операцией += с BytesRead
524   Обновляет Destination операцией += с BytesRead
527 Возвращает ( bLooped )
```

<a id="sym-1596497"></a>

## FVorbisAudioInfo::SeekToTime

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 530 · function

```
void FVorbisAudioInfo::SeekToTime(const float SeekTime)
```

AST · строки 530–554

```
532 Если (!bDllLoaded)
534   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::SeekToTime failed due to vorbis DLL not being loaded.")
535   Завершает вызов без значения
538 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
540 Если (!bHeaderParsed)
542   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::SeekToTime failed due to not parsing header first.")
543   Завершает вызов без значения
546 Если (!VFWrapper->vf.seekable)
548   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::SeekToTime failed due to vorbis file not being seekable")
549   Завершает вызов без значения
552 Объявляет — const float TargetTime = FMath::Min(SeekTime, (float)ov_time_total(&VFWrapper->vf, -1));
553 Вызывает ov_time_seek( &VFWrapper->vf, TargetTime )
```

<a id="sym-1596498"></a>

## FVorbisAudioInfo::SeekToFrame

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 556 · function

```
void FVorbisAudioInfo::SeekToFrame(const uint32 SeekFrames)
```

AST · строки 556–582

```
558 Если (!bDllLoaded)
560   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::SeekToTime failed due to vorbis DLL not being loaded.")
561   Завершает вызов без значения
564 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
566 Если (!bHeaderParsed)
568   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::SeekToTime failed due to not parsing header first.")
569   Завершает вызов без значения
572 Если (!VFWrapper->vf.seekable)
574   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::SeekToTime failed due to vorbis file not being seekable")
575   Завершает вызов без значения
578 Объявляет — vorbis_info* vi = ov_info(&VFWrapper->vf, -1);
579 Объявляет — int64 SeekSamples = SeekFrames * vi->channels;
580 Объявляет — const int64 TargetSample = FMath::Min(SeekSamples, (int64)ov_pcm_total(&VFWrapper->vf, -1));
581 Вызывает ov_pcm_seek(&VFWrapper->vf, TargetSample)
```

<a id="sym-1596499"></a>

## FVorbisAudioInfo::EnableHalfRate

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 584 · function

```
void FVorbisAudioInfo::EnableHalfRate(bool HalfRate)
```

AST · строки 584–601

```
586 Если (!bDllLoaded)
588   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::EnableHalfRate failed due to vorbis DLL not being loaded.")
589   Завершает вызов без значения
592 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
594 Если (!bHeaderParsed)
596   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::EnableHalfRate failed due to not parsing header first.")
597   Завершает вызов без значения
600 Вызывает ov_halfrate(&VFWrapper->vf, int32(HalfRate))
```

<a id="sym-1596500"></a>

## FVorbisAudioInfo::StreamCompressedInfoInternal

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 603 · function

```
bool FVorbisAudioInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 603–638

```
605 Если (!bDllLoaded)
607   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::StreamCompressedInfoInternal failed to parse header due to vorbis DLL not being loaded for sound '%ls'.", *InWaveData->GetFName().ToString())
608   Возвращает false
611 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
613 Если (!VFWrapper)
615   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::StreamCompressedInfoInternal failed due to no vorbis wrapper for sound '%ls'.", *InWaveData->GetFName().ToString())
616   Возвращает false
619 Объявляет — ov_callbacks Callbacks;
621 Записывает в SrcBufferData значение NULL
622 Записывает в SrcBufferDataSize значение 0
623 Записывает в BufferOffset значение 0
625 Записывает в Callbacks.read_func значение OggReadStreaming
626 Записывает в Callbacks.close_func значение OggCloseStreaming
627 Записывает в Callbacks.seek_func значение NULL
628 Записывает в Callbacks.tell_func значение NULL
630 Записывает в bHeaderParsed значение GetCompressedInfoCommon(&Callbacks, QualityInfo)
631 Если (!bHeaderParsed)
633   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::StreamCompressedInfoInternal failed to parse header for '%ls'. LastError=%ls", *InWaveData->GetFName().ToString(), GetVorbisError(LastErrorCode))
637 Возвращает bHeaderParsed
```

<a id="sym-1596501"></a>

## FVorbisAudioInfo::GetAudioDataStartOffset

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 640 · function

```
int32 FVorbisAudioInfo::GetAudioDataStartOffset() const
```

AST · строки 640–649

```
642 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
644 Если (VFWrapper && VFWrapper->vf.dataoffsets)
646   Возвращает VFWrapper->vf.dataoffsets[0]
648 Возвращает -1
```

<a id="sym-1596502"></a>

## FVorbisAudioInfo::GetLoadedChunk

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 652 · function

```
const uint8 * FVorbisAudioInfo::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & InSoundWaveData,uint32 ChunkIndex,uint32 & OutChunkSize)
```

AST · строки 652–671

```
654 Если (ChunkIndex >= InSoundWaveData->GetNumChunks())
656   Записывает в OutChunkSize значение 0
657   Возвращает nullptr
659 Иначе
659   Если (ChunkIndex == 0)
661     Объявляет — TArrayView<const uint8> ZerothChunk = InSoundWaveData->GetZerothChunk(true);
662     Записывает в OutChunkSize значение ZerothChunk.Num()
663     Возвращает ZerothChunk.GetData()
665   Иначе
667     Записывает в CurCompressedChunkHandle значение IStreamingManager::Get().GetAudioStreamingManager().GetLoadedChunk(InSoundWaveData, ChunkIndex, /* bBlockForLoad */ true, true)
668     Записывает в OutChunkSize значение CurCompressedChunkHandle.Num()
669     Возвращает CurCompressedChunkHandle.GetData()
```

<a id="sym-1596503"></a>

## FVorbisAudioInfo::StreamCompressedData

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 673 · function

```
bool FVorbisAudioInfo::StreamCompressedData(uint8 * InDestination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

AST · строки 673–770

```
675 Объявляет — const uint32 DestinationSize = BufferSize;
676 Записывает в OutNumBytesStreamed значение 0
678 Если (!bDllLoaded)
680   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::StreamCompressedData failed due to vorbis DLL not being loaded.")
681   Возвращает true
684 Вызывает check( VFWrapper != NULL )
687 Объявляет — FScopeLock ScopeLock(&VorbisCriticalSection);
689 Если (!bHeaderParsed)
691   Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::StreamCompressedData failed due to not parsing header first.")
692   Возвращает true
695 Объявляет — bool bLooped = false;
697 Цикл с условием — while( BufferSize > 0 )
699   Объявляет — long BytesActuallyRead = ov_read( &VFWrapper->vf, (char*)InDestination, (int)BufferSize, 0, 2, 1, NULL );
701   Если ( BytesActuallyRead <= 0 )
706     Вызывает check(StreamingSoundWaveData->GetNumChunks() < ((uint32)TNumericLimits<int32>::Max()))
708     Если (NextStreamingChunkIndex < static_cast<int32>(StreamingSoundWaveData->GetNumChunks()))
711       Вызывает FMemory::Memzero(InDestination, BufferSize)
712       Возвращает false
716     Записывает в bLooped значение true
717     Операция — TimesLoopedWithoutDecompressedAudio++
720     Записывает в BufferOffset значение 0
721     Вызывает ov_clear(&VFWrapper->vf)
722     Вызывает FMemory::Memzero(&VFWrapper->vf, sizeof(OggVorbis_File))
724     Объявляет — constexpr int32 NumReadFailiuresUntilTimeout = 64;
725     Объявляет — const bool bDidTimeoutOnDecompressionFailiures = (VorbisReadFailiureTimeoutCVar > 0) && (TimesLoopedWithoutDecompressedAudio >= NumReadFailiuresUntilTimeout);
727     Вызывает UE_CLOGF(bDidTimeoutOnDecompressionFailiures, LogAudio, Error, "Timed out trying to decompress a looping sound after %d attempts; aborting.", VorbisReadFailiureTimeoutCVar)
730     Если (bLooping && !bDidTimeoutOnDecompressionFailiures)
732       Записывает в NextStreamingChunkIndex значение 0
734     Иначе
737       Вызывает FMemory::Memzero(InDestination, BufferSize)
738       Выходит из ближайшего цикла или switch — break;
742     Объявляет — ov_callbacks Callbacks;
743     Записывает в Callbacks.read_func значение OggReadStreaming
744     Записывает в Callbacks.close_func значение OggCloseStreaming
745     Записывает в Callbacks.seek_func значение NULL
746     Записывает в Callbacks.tell_func значение NULL
747     Объявляет — int Result = ov_open_callbacks(this, &VFWrapper->vf, NULL, 0, Callbacks);
748     Если (Result < 0)
750       Записывает в LastErrorCode значение Result
751       Записывает в bHasError значение true
752       Вызывает UE_LOGF(LogAudio, Error, "FVorbisAudioInfo::StreamCompressedData, ov_open_callbacks error code: %d : %ls", Result, GetVorbisError(Result))
753       Выходит из ближайшего цикла или switch — break;
757     Переходит к следующей итерации — continue;
759   Иначе
761     Записывает в TimesLoopedWithoutDecompressedAudio значение 0
764   Обновляет InDestination операцией += с BytesActuallyRead
765   Обновляет BufferSize операцией -= с BytesActuallyRead
768 Записывает в OutNumBytesStreamed значение DestinationSize - BufferSize
769 Возвращает ( bLooped )
```

<a id="sym-1596504"></a>

## FVorbisAudioInfo::HasError

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 772 · function

```
bool FVorbisAudioInfo::HasError() const
```

AST · строки 772–775

```
774 Возвращает Super::HasError() | bHasError
```

<a id="sym-1596505"></a>

## LoadVorbisLibraries

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 777 · function

```
void LoadVorbisLibraries()
```

AST · строки 777–837

```
779 Объявляет — static const bool bDone = []() -> bool { #if WITH_OGGVORBIS_DLL && WITH_OGGVORBIS //@todo if ogg is every ported to another platform, then use the platform abstraction to load these DLLs // Load the Ogg dlls # if _MSC_VER >= 1900 FString VSVersion = "VS2015/"; # else # error "Unsupported Visual Studio version." # endif FString PlatformString = "Win64"; FString DLLNameStub = "_64.dll"; // vorbis winarm64 libs are static for now, so no need to load anything #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC FString RootOggPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Ogg/") / PlatformString / VSVersion / TEXT("arm64/"); FString DLLToLoad = RootOggPath + TEXT("libogg") + DLLNameStub; void* LibOggHandle = FPlatformProcess::GetDllHandle(*DLLToLoad); verifyf(LibOggHandle, TEXT("Failed to load DLL %s"), *DLLToLoad); // Set that we successfully loaded everything so we can do nothing if it fails and avoid a crash bDllLoaded = !!LibOggHandle; #else FString RootOggPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Ogg/") / PlatformString / VSVersion; FString RootVorbisPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Vorbis/") / PlatformString / VSVersion; FString DLLToLoad = RootOggPath + TEXT("libogg") + DLLNameStub; void* LibOggHandle = FPlatformProcess::GetDllHandle(*DLLToLoad); verifyf(LibOggHandle, TEXT("Failed to load DLL %s"), *DLLToLoad); // Load the Vorbis dlls DLLToLoad = RootVorbisPath + TEXT("libvorbis") + DLLNameStub; void* LibVorbisHandle = FPlatformProcess::GetDllHandle(*DLLToLoad); verifyf(LibVorbisHandle, TEXT("Failed to load DLL %s"), *DLLToLoad); DLLToLoad = RootVorbisPath + TEXT("libvorbisfile") + DLLNameStub; void* LibVorbisFileHandle = FPlatformProcess::GetDllHandle(*DLLToLoad); verifyf(LibVorbisFileHandle, TEXT("Failed to load DLL %s"), *DLLToLoad); // Set that we successfully loaded everything so we can do nothing if it fails and avoid a crash bDllLoaded = LibOggHandle && LibVorbisHandle && LibVorbisFileHandle; #endif if (!bDllLoaded) { UE_LOGF(LogAudio, Error, "Failed to load lib vorbis libraries."); } else { UE_LOGF(LogAudioDebug, Display, "Lib vorbis DLL was dynamically loaded."); } #elif WITH_OGGVORBIS bDllLoaded = true; #endif //WITH_OGGVORBIS_DLL return true; }();
836 Операция — (void)bDone
```

<a id="sym-1596506"></a>

## LoadVorbisLibraries::__anone49c7b470102

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 780 · function

```
bool LoadVorbisLibraries::__anone49c7b470102()
```

Лямбда AST · строки 780–835

```
779 Захват лямбды — []
781 Ветка препроцессора — #if WITH_OGGVORBIS_DLL && WITH_OGGVORBIS
784   Ветка препроцессора — # if _MSC_VER >= 1900
785     Объявляет — FString VSVersion = "VS2015/";
786     Ветка препроцессора — # else
787       Операция — # error "Unsupported Visual Studio version."
789   Объявляет — FString PlatformString = "Win64";
790   Объявляет — FString DLLNameStub = "_64.dll";
793   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
794     Объявляет — FString RootOggPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Ogg/") / PlatformString / VSVersion / TEXT("arm64/");
795     Объявляет — FString DLLToLoad = RootOggPath + TEXT("libogg") + DLLNameStub;
796     Объявляет — void* LibOggHandle = FPlatformProcess::GetDllHandle(*DLLToLoad);
797     Вызывает verifyf(LibOggHandle, TEXT("Failed to load DLL %s"), *DLLToLoad)
800     Записывает в bDllLoaded значение !!LibOggHandle
802     Ветка препроцессора — #else
803       Объявляет — FString RootOggPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Ogg/") / PlatformString / VSVersion;
804       Объявляет — FString RootVorbisPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Vorbis/") / PlatformString / VSVersion;
806       Объявляет — FString DLLToLoad = RootOggPath + TEXT("libogg") + DLLNameStub;
807       Объявляет — void* LibOggHandle = FPlatformProcess::GetDllHandle(*DLLToLoad);
808       Вызывает verifyf(LibOggHandle, TEXT("Failed to load DLL %s"), *DLLToLoad)
810       Записывает в DLLToLoad значение RootVorbisPath + TEXT("libvorbis") + DLLNameStub
812       Объявляет — void* LibVorbisHandle = FPlatformProcess::GetDllHandle(*DLLToLoad);
813       Вызывает verifyf(LibVorbisHandle, TEXT("Failed to load DLL %s"), *DLLToLoad)
814       Записывает в DLLToLoad значение RootVorbisPath + TEXT("libvorbisfile") + DLLNameStub
816       Объявляет — void* LibVorbisFileHandle = FPlatformProcess::GetDllHandle(*DLLToLoad);
817       Вызывает verifyf(LibVorbisFileHandle, TEXT("Failed to load DLL %s"), *DLLToLoad)
820       Записывает в bDllLoaded значение LibOggHandle && LibVorbisHandle && LibVorbisFileHandle
823   Если (!bDllLoaded)
825     Вызывает UE_LOGF(LogAudio, Error, "Failed to load lib vorbis libraries.")
827   Иначе
829     Вызывает UE_LOGF(LogAudioDebug, Display, "Lib vorbis DLL was dynamically loaded.")
831   Ветка препроцессора — #elif WITH_OGGVORBIS
832     Записывает в bDllLoaded значение true
834 Возвращает true
```

<a id="sym-1596507"></a>

## FVorbisAudioDecoderModule::StartupModule

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 846 · function

```
void FVorbisAudioDecoderModule::StartupModule()
```

AST · строки 846–856

```
848 Вызывает LoadVorbisLibraries()
850 Объявляет — constexpr FSimpleAudioInfoFactory::FCapabilities Caps = { /*bSupportsSeeking*/ true, /*bSupportsSeekableStreaming*/ false, };
855 Записывает в Factory значение MakeUnique<FSimpleAudioInfoFactory>([] { return new FVorbisAudioInfo(); }, Audio::NAME_OGG, Caps)
```

<a id="sym-1596508"></a>

## FVorbisAudioDecoderModule::StartupModule::__anone49c7b470202

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 855 · function

```
FVorbisAudioDecoderModule::StartupModule::__anone49c7b470202
```

Лямбда AST · строки 855–855

```
855 Захват лямбды — []
855 Возвращает new FVorbisAudioInfo()
```

<a id="sym-1596509"></a>

## FVorbisAudioDecoderModule::ShutdownModule

Source/Runtime/VorbisAudioDecoder/Module/Private/VorbisAudioInfo.cpp, строка 858 · function

```
void FVorbisAudioDecoderModule::ShutdownModule()
```

AST · строки 858–858

```
858 Пустое тело функции.
```

<a id="sym-1596510"></a>

## LoadVorbisLibraries

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 36 · prototype

```
void LoadVorbisLibraries()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596505)

Комментарий исходника

```
Loads vorbis dlls
```

<a id="sym-1596511"></a>

## FVorbisAudioInfo::FVorbisAudioInfo

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 45 · prototype

```
FVorbisAudioInfo::FVorbisAudioInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1596512"></a>

## FVorbisAudioInfo::~FVorbisAudioInfo

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 46 · prototype

```
FVorbisAudioInfo::~FVorbisAudioInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1596513"></a>

## FVorbisAudioInfo::ReadMemory

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 48 · prototype

```
size_t FVorbisAudioInfo::ReadMemory(void * ptr,uint32 size)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596480)

Комментарий исходника

```
Emulate read from memory functionality
```

<a id="sym-1596514"></a>

## FVorbisAudioInfo::SeekMemory

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 49 · prototype

```
int FVorbisAudioInfo::SeekMemory(uint32 offset,int whence)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596482)

<a id="sym-1596515"></a>

## FVorbisAudioInfo::CloseMemory

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 50 · prototype

```
int FVorbisAudioInfo::CloseMemory(void)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596484)

<a id="sym-1596516"></a>

## FVorbisAudioInfo::TellMemory

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 51 · prototype

```
long FVorbisAudioInfo::TellMemory(void)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596486)

<a id="sym-1596517"></a>

## FVorbisAudioInfo::ReadStreaming

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 54 · prototype

```
size_t FVorbisAudioInfo::ReadStreaming(void * ptr,uint32 size)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596488)

Комментарий исходника

```
Emulate read from streaming functionality
```

<a id="sym-1596518"></a>

## FVorbisAudioInfo::CloseStreaming

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 55 · prototype

```
int FVorbisAudioInfo::CloseStreaming(void)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596490)

<a id="sym-1596519"></a>

## FVorbisAudioInfo::GetCompressedInfoCommon

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 59 · prototype

```
bool FVorbisAudioInfo::GetCompressedInfoCommon(void * Callbacks,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596493)

Комментарий исходника

```
Can't use ov_callbacks here so we have to pass in a void* for the callbacks instead
```

<a id="sym-1596520"></a>

## FVorbisAudioInfo::ReadCompressedInfo

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 66 · prototype

```
bool FVorbisAudioInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596494)

Комментарий исходника

```
Reads the header information of an ogg vorbis file

@param	Resource		Info about vorbis data
```

<a id="sym-1596521"></a>

## FVorbisAudioInfo::ReadCompressedData

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 76 · prototype

```
bool FVorbisAudioInfo::ReadCompressedData(uint8 * InDestination,bool bLooping,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596496)

Комментарий исходника

```
Decompresses ogg data to raw PCM data. 

@param	Destination	where to place the decompressed sound
@param	bLooping	whether to loop the sound by seeking to the start, or pad the buffer with zeroes
@param	BufferSize	number of bytes of PCM data to create

@return	bool		true if the end of the data was reached (for both single shot and looping sounds)
```

<a id="sym-1596522"></a>

## FVorbisAudioInfo::SeekToTime

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 77 · prototype

```
void FVorbisAudioInfo::SeekToTime(const float SeekTime)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596497)

<a id="sym-1596523"></a>

## FVorbisAudioInfo::SeekToFrame

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 78 · prototype

```
void FVorbisAudioInfo::SeekToFrame(const uint32 SeekFrame)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596498)

<a id="sym-1596524"></a>

## FVorbisAudioInfo::ExpandFile

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 82 · prototype

```
void FVorbisAudioInfo::ExpandFile(uint8 * DstBuffer,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596495)

Комментарий исходника

```
Decompress an entire ogg data file to a TArray
```

<a id="sym-1596525"></a>

## FVorbisAudioInfo::EnableHalfRate

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 88 · prototype

```
void FVorbisAudioInfo::EnableHalfRate(bool HalfRate)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596499)

Комментарий исходника

```
Sets ogg to decode to half-rate

@param	Resource		Info about vorbis data
```

<a id="sym-1596526"></a>

## FVorbisAudioInfo::GetSourceBufferSize

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 89 · function

```
uint32 FVorbisAudioInfo::GetSourceBufferSize() const
```

AST · строки 89–89

```
89 Возвращает SrcBufferDataSize
```

<a id="sym-1596527"></a>

## FVorbisAudioInfo::UsesVorbisChannelOrdering

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 91 · function

```
bool FVorbisAudioInfo::UsesVorbisChannelOrdering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1596528"></a>

## FVorbisAudioInfo::GetStreamBufferSize

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 92 · function

```
int FVorbisAudioInfo::GetStreamBufferSize() const
```

AST · строки 92–92

```
92 Возвращает MONO_PCM_BUFFER_SIZE
```

<a id="sym-1596529"></a>

## FVorbisAudioInfo::SupportsStreaming

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 95 · function

```
bool FVorbisAudioInfo::SupportsStreaming() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-1596530"></a>

## FVorbisAudioInfo::StreamCompressedData

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 96 · prototype

```
bool FVorbisAudioInfo::StreamCompressedData(uint8 * InDestination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596503)

<a id="sym-1596531"></a>

## FVorbisAudioInfo::GetCurrentChunkIndex

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 97 · function

```
int32 FVorbisAudioInfo::GetCurrentChunkIndex() const
```

AST · строки 97–97

```
97 Возвращает CurrentStreamingChunkIndex
```

<a id="sym-1596532"></a>

## FVorbisAudioInfo::GetCurrentChunkOffset

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 98 · function

```
int32 FVorbisAudioInfo::GetCurrentChunkOffset() const
```

AST · строки 98–98

```
98 Возвращает (CurrentStreamingChunksSize > 0)? BufferOffset % CurrentStreamingChunksSize : -1
```

<a id="sym-1596533"></a>

## FVorbisAudioInfo::HasError

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 99 · prototype

```
bool FVorbisAudioInfo::HasError() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596504)

<a id="sym-1596534"></a>

## FVorbisAudioInfo::StreamCompressedInfoInternal

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 103 · prototype

```
bool FVorbisAudioInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596500)

<a id="sym-1596535"></a>

## FVorbisAudioInfo::GetAudioDataStartOffset

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 106 · prototype

```
int32 FVorbisAudioInfo::GetAudioDataStartOffset() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596501)

<a id="sym-1596536"></a>

## FVorbisAudioInfo::GetLoadedChunk

Source/Runtime/VorbisAudioDecoder/Module/Public/Decoders/VorbisAudioInfo.h, строка 109 · prototype

```
const uint8 * FVorbisAudioInfo::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & InSoundWaveData,uint32 ChunkIndex,uint32 & OutChunkSize)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596502)

<a id="sym-1596537"></a>

## AndroidVulkan::VKSwappyPostWaitCallback

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 36 · function

```
void AndroidVulkan::VKSwappyPostWaitCallback(void *,int64_t cpu_time_ns,int64_t gpu_time_ns)
```

AST · строки 36–41

```
38 Объявляет — const double GPUTimeInSeconds = (double)gpu_time_ns / 1000000000.0;
39 Объявляет — uint64 Cycles = GPUTimeInSeconds / FPlatformTime::GetSecondsPerCycle64();
40 Записывает в GetDynamicRHI<FVulkanDynamicRHI>()->ExternalGPUTime значение Cycles
```

<a id="sym-1596538"></a>

## AndroidVulkan::SetSwappyPostWaitCallback

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 43 · function

```
void AndroidVulkan::SetSwappyPostWaitCallback()
```

AST · строки 43–55

```
45 Вызывает UE_CALL_ONCE([] { SwappyTracer Tracer = { 0 }; Tracer.postWait = VKSwappyPostWaitCallback; SwappyVk_injectTracer(&Tracer); })
52 Объявляет — int32 FrameTimeFenceInMillis = FAndroidPlatformRHIFramePacer::CVarSwappyGPUFrameTimeFence.GetValueOnAnyThread();
54 Вызывает SwappyVk_setFenceTimeoutNS(FrameTimeFenceInMillis * 1000000)
```

<a id="sym-1596539"></a>

## AndroidVulkan::SetSwappyPostWaitCallback::__anon00cb233d0102

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 46 · function

```
AndroidVulkan::SetSwappyPostWaitCallback::__anon00cb233d0102
```

Лямбда AST · строки 46–50

```
45 Захват лямбды — []
47 Объявляет — SwappyTracer Tracer = { 0 };
48 Записывает в Tracer.postWait значение VKSwappyPostWaitCallback
49 Вызывает SwappyVk_injectTracer(&Tracer)
```

<a id="sym-1596540"></a>

## ENUM_VK_ENTRYPOINTS_ALL

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 102 · prototype

```
ENUM_VK_ENTRYPOINTS_ALL(DEFINE_VK_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-516)

<a id="sym-1596541"></a>

## FGDTimingFramePacer::FGDTimingFramePacer

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 137 · function

```
FGDTimingFramePacer::FGDTimingFramePacer(VkDevice InDevice,VkSwapchainKHR InSwapChain)
```

AST · строки 137–146

```
138 Инициализирует — : Device(InDevice) , SwapChain(InSwapChain)
141 Вызывает FMemory::Memzero(PresentTime)
143 Вызывает ZeroVulkanStruct(PresentTimesInfo, VK_STRUCTURE_TYPE_PRESENT_TIMES_INFO_GOOGLE)
144 Записывает в PresentTimesInfo.swapchainCount значение 1
145 Записывает в PresentTimesInfo.pTimes значение &PresentTime
```

<a id="sym-1596542"></a>

## TimeNanoseconds

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 151 · function

```
uint64 TimeNanoseconds()
```

AST · строки 151–160

```
153 Ветка препроцессора — #if PLATFORM_ANDROID || PLATFORM_LINUX
154   Объявляет — struct timespec ts;
155   Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
156   Возвращает ts.tv_sec * 1000000000ull + ts.tv_nsec
157   Ветка препроцессора — #else
158     Операция — #error VK_GOOGLE_display_timing requires TimeNanoseconds() implementation for this platform
```

<a id="sym-1596543"></a>

## FGDTimingFramePacer::ScheduleNextFrame

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 162 · function

```
void FGDTimingFramePacer::ScheduleNextFrame(uint32 InPresentID,int32 InFramePace,int32 InRefreshRate)
```

AST · строки 162–208

```
164 Вызывает UpdateSyncDuration(InFramePace, InRefreshRate)
165 Если (SyncDuration == 0)
167   Если (GPrintVulkanVsyncDebug != 0)
169     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" -- SyncDuration == 0"))
171   Завершает вызов без значения
174 Объявляет — const uint64 CpuPresentTime = TimeNanoseconds();
176 Записывает в PresentTime.presentID значение InPresentID
178 Вызывает PollPastFrameInfo()
179 Если (!LastKnownFrameInfo.bValid)
181   Если (GPrintVulkanVsyncDebug != 0)
183     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" -- LastKnownFrameInfo not valid"))
185   Завершает вызов без значения
188 Объявляет — const uint64 CpuTargetPresentTimeMin = CalculateMinPresentTime(CpuPresentTime);
189 Объявляет — const uint64 CpuTargetPresentTimeMax = CalculateMaxPresentTime(CpuPresentTime);
190 Объявляет — const uint64 GpuTargetPresentTime = (PredictLastScheduledFramePresentTime(InPresentID) + SyncDuration);
192 Объявляет — const uint64 TargetPresentTime = CalculateNearestVsTime(LastKnownFrameInfo.ActualPresentTime, FMath::Clamp(GpuTargetPresentTime, CpuTargetPresentTimeMin, CpuTargetPresentTimeMax));
193 Записывает в LastScheduledPresentTime значение TargetPresentTime
195 Записывает в PresentTime.desiredPresentTime значение (TargetPresentTime - HalfRefreshDuration)
197 Если (GPrintVulkanVsyncDebug != 0)
199   Объявляет — double cpuPMin = CpuTargetPresentTimeMin / 1000000000.0;
200   Объявляет — double cpuPMax = CpuTargetPresentTimeMax / 1000000000.0;
201   Объявляет — double gpuP = GpuTargetPresentTime / 1000000000.0;
202   Объявляет — double desP = PresentTime.desiredPresentTime / 1000000000.0;
203   Объявляет — double lastP = LastKnownFrameInfo.ActualPresentTime / 1000000000.0;
204   Объявляет — double cpuDelta = 0.0;
205   Объявляет — double cpuNow = CpuPresentTime / 1000000000.0;
206   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" -- ID: %u, desired %.3f, pred-gpu %.3f, pred-cpu-min %.3f, pred-cpu-max %.3f, last: %.3f, cpu-gpu-delta: %.3f, now-cpu %.3f"), PresentTime.presentID, desP, gpuP, cpuPMin, cpuPMax, lastP, cpuDelta, cpuNow)
```

<a id="sym-1596544"></a>

## FGDTimingFramePacer::UpdateSyncDuration

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 210 · function

```
void FGDTimingFramePacer::UpdateSyncDuration(int32 InFramePace,int32 InRefreshRate)
```

AST · строки 210–236

```
212 Если (FramePace == InFramePace)
214   Завершает вызов без значения
220 Записывает в RefreshDuration значение InRefreshRate > 0 ? FMath::DivideAndRoundNearest(1000000000ull, (uint64)InRefreshRate) : 0
221 Вызывает ensure(RefreshDuration > 0)
222 Если (RefreshDuration == 0)
224   Записывает в RefreshDuration значение 16666667
226 Записывает в HalfRefreshDuration значение (RefreshDuration / 2)
229 Записывает в FramePace значение InFramePace
230 Записывает в SyncDuration значение InFramePace > 0 ? FMath::DivideAndRoundNearest(1000000000ull, (uint64)FramePace) : 0
232 Если (SyncDuration > 0)
234   Записывает в SyncDuration значение (FMath::Max((SyncDuration + HalfRefreshDuration) / RefreshDuration, 1llu) * RefreshDuration)
```

<a id="sym-1596545"></a>

## FGDTimingFramePacer::PredictLastScheduledFramePresentTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 238 · function

```
uint64 FGDTimingFramePacer::PredictLastScheduledFramePresentTime(uint32 CurrentPresentID) const
```

AST · строки 238–245

```
240 Объявляет — const uint32 PredictFrameCount = (CurrentPresentID - LastKnownFrameInfo.PresentID - 1);
244 Возвращает FMath::Max(LastScheduledPresentTime, LastKnownFrameInfo.ActualPresentTime + (RefreshDuration * PredictFrameCount))
```

<a id="sym-1596546"></a>

## FGDTimingFramePacer::CalculateMinPresentTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 247 · function

```
uint64 FGDTimingFramePacer::CalculateMinPresentTime(uint64 CpuPresentTime) const
```

AST · строки 247–255

```
254 Возвращает (CpuPresentTime + HalfRefreshDuration)
```

<a id="sym-1596547"></a>

## FGDTimingFramePacer::CalculateMaxPresentTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 257 · function

```
uint64 FGDTimingFramePacer::CalculateMaxPresentTime(uint64 CpuPresentTime) const
```

AST · строки 257–260

```
259 Возвращает (CpuPresentTime + GMaxAheadSchedulingTimeNanosec)
```

<a id="sym-1596548"></a>

## FGDTimingFramePacer::CalculateNearestVsTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 262 · function

```
uint64 FGDTimingFramePacer::CalculateNearestVsTime(uint64 ActualPresentTime,uint64 TargetTime) const
```

AST · строки 262–269

```
264 Если (TargetTime > ActualPresentTime)
266   Возвращает (ActualPresentTime + ((TargetTime - ActualPresentTime) + HalfRefreshDuration) / RefreshDuration * RefreshDuration)
268 Возвращает ActualPresentTime
```

<a id="sym-1596549"></a>

## FGDTimingFramePacer::PollPastFrameInfo

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 271 · function

```
void FGDTimingFramePacer::PollPastFrameInfo()
```

AST · строки 271–302

```
273 Цикл — for (;;)
276   Объявляет — uint32 Count = 0;
277   Объявляет — VkResult Result = VulkanDynamicAPI::vkGetPastPresentationTimingGOOGLE(Device, SwapChain, &Count, nullptr);
278   Вызывает checkf(Result == VK_SUCCESS, TEXT("vkGetPastPresentationTimingGOOGLE failed: %i"), Result)
280   Если (Count == 0)
282     Выходит из ближайшего цикла или switch — break;
285   Записывает в Count значение 1
286   Объявляет — VkPastPresentationTimingGOOGLE PastPresentationTiming;
287   Записывает в Result значение VulkanDynamicAPI::vkGetPastPresentationTimingGOOGLE(Device, SwapChain, &Count, &PastPresentationTiming)
288   Вызывает checkf(Result == VK_SUCCESS || Result == VK_INCOMPLETE, TEXT("vkGetPastPresentationTimingGOOGLE failed: %i"), Result)
292   Если (PastPresentationTiming.actualPresentTime < PastPresentationTiming.desiredPresentTime)
294     Вызывает UE_LOGF(LogVulkanRHI, Warning, "PastPresentationTiming actualPresentTime is less than desiredPresentTime! Resetting LastScheduledPresentTime...")
295     Записывает в LastScheduledPresentTime значение 0
298   Записывает в LastKnownFrameInfo.PresentID значение PastPresentationTiming.presentID
299   Записывает в LastKnownFrameInfo.ActualPresentTime значение PastPresentationTiming.actualPresentTime
300   Записывает в LastKnownFrameInfo.bValid значение true
```

<a id="sym-1596550"></a>

## FVulkanAndroidPlatform::LoadVulkanLibrary

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 305 · function

```
bool FVulkanAndroidPlatform::LoadVulkanLibrary()
```

AST · строки 305–346

```
307 Если (bAttemptedLoad)
309   Возвращает (VulkanLib != nullptr)
311 Записывает в bAttemptedLoad значение true
314 Записывает в VulkanLib значение dlopen("libvulkan.so", RTLD_NOW | RTLD_LOCAL)
316 Если (VulkanLib == nullptr)
318   Возвращает false
321 Объявляет — bool bFoundAllEntryPoints = true;
323 Операция — #define GET_VK_ENTRYPOINTS(Type,Func) VulkanDynamicAPI::Func = (Type)dlsym(VulkanLib, #Func);
325 Вызывает ENUM_VK_ENTRYPOINTS_BASE(GET_VK_ENTRYPOINTS)
326 Вызывает ENUM_VK_ENTRYPOINTS_BASE(CHECK_VK_ENTRYPOINTS)
327 Если (!bFoundAllEntryPoints)
329   Вызывает dlclose(VulkanLib)
330   Записывает в VulkanLib значение nullptr
331   Возвращает false
334 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_BASE(GET_VK_ENTRYPOINTS)
335 Ветка препроцессора — #if UE_BUILD_DEBUG
336   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_BASE(CHECK_VK_ENTRYPOINTS)
339 Операция — #undef GET_VK_ENTRYPOINTS
342 Записывает в FramePacer значение MakeUnique<FAndroidVulkanFramePacer>()
343 Вызывает FPlatformRHIFramePacer::Init(FramePacer.Get())
345 Возвращает true
```

<a id="sym-1596551"></a>

## FVulkanAndroidPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 348 · function

```
bool FVulkanAndroidPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

AST · строки 348–384

```
350 Объявляет — bool bFoundAllEntryPoints = true;
352 Операция — #define GETINSTANCE_VK_ENTRYPOINTS(Type, Func) VulkanDynamicAPI::Func = (Type)VulkanDynamicAPI::vkGetInstanceProcAddr(inInstance, #Func);
354 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
355 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(CHECK_VK_ENTRYPOINTS)
357 Вызывает ENUM_VK_ENTRYPOINTS_SURFACE_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
358 Вызывает ENUM_VK_ENTRYPOINTS_SURFACE_INSTANCE(CHECK_VK_ENTRYPOINTS)
360 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
361 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_INSTANCE(CHECK_VK_ENTRYPOINTS)
363 Объявляет — const bool bFoundRayTracingEntries = FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions(inInstance);
364 Если (!bFoundRayTracingEntries)
366   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Vulkan RHI ray tracing is enabled, but failed to load instance functions.")
369 Если (!bFoundAllEntryPoints)
371   Возвращает false
374 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
375 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_PLATFORM_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
376 Ветка препроцессора — #if UE_BUILD_DEBUG
377   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(CHECK_VK_ENTRYPOINTS)
378   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_PLATFORM_INSTANCE(CHECK_VK_ENTRYPOINTS)
381 Операция — #undef GETINSTANCE_VK_ENTRYPOINTS
383 Возвращает true
```

<a id="sym-1596552"></a>

## FVulkanAndroidPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 386 · function

```
void FVulkanAndroidPlatform::FreeVulkanLibrary()
```

AST · строки 386–397

```
388 Если (VulkanLib != nullptr)
390   Операция — #define CLEAR_VK_ENTRYPOINTS(Type,Func) VulkanDynamicAPI::Func = nullptr;
391   Вызывает ENUM_VK_ENTRYPOINTS_ALL(CLEAR_VK_ENTRYPOINTS)
393   Вызывает dlclose(VulkanLib)
394   Записывает в VulkanLib значение nullptr
396 Записывает в bAttemptedLoad значение false
```

<a id="sym-1596553"></a>

## FVulkanAndroidPlatform::InitDevice

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 401 · function

```
void FVulkanAndroidPlatform::InitDevice(FVulkanDevice * InDevice)
```

AST · строки 401–411

```
403 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
404   Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit)
406     Объявляет — FVulkanQueue* GfxQueue = InDevice->GetGraphicsQueue();
407     Вызывает check(GfxQueue)
408     Вызывает SwappyVk_setQueueFamilyIndex(InDevice->GetHandle(), GfxQueue->GetHandle(), GfxQueue->GetFamilyIndex())
```

<a id="sym-1596554"></a>

## FVulkanAndroidPlatform::GetHardwareWindowHandle

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 413 · function

```
void * FVulkanAndroidPlatform::GetHardwareWindowHandle()
```

AST · строки 413–431

```
416 Объявляет — void* WindowHandle = FAndroidWindow::GetHardwareWindow_EventThread();
417 Если (WindowHandle == nullptr)
421   Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Waiting for Native window in FVulkanAndroidPlatform::CreateSurface"))
422   Записывает в WindowHandle значение FAndroidWindow::WaitForHardwareWindow()
424   Если (WindowHandle == nullptr)
426     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Aborting FVulkanAndroidPlatform::CreateSurface, FAndroidWindow::WaitForHardwareWindow() returned null"))
430 Возвращает WindowHandle
```

<a id="sym-1596555"></a>

## FVulkanAndroidPlatform::SupportsBCTextureFormats

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 433 · function

```
bool FVulkanAndroidPlatform::SupportsBCTextureFormats()
```

AST · строки 433–436

```
435 Возвращает (CVarVulkanSupportsBCTextureFormats.GetValueOnAnyThread() == 1)
```

<a id="sym-1596556"></a>

## FVulkanAndroidPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 438 · function

```
void FVulkanAndroidPlatform::CreateSurface(FVulkanPlatformWindowContext & WindowContext,VkInstance Instance,VkSurfaceKHR * OutSurface)
```

AST · строки 438–447

```
440 Объявляет — ANativeWindow* Handle = FAndroidMisc::UseNewWindowBehavior() ? WindowContext.GetANativeWindow() : (ANativeWindow*)GetHardwareWindowHandle();
441 Вызывает check(Handle)
443 Объявляет — VkAndroidSurfaceCreateInfoKHR SurfaceCreateInfo;
444 Вызывает ZeroVulkanStruct(SurfaceCreateInfo, VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR)
445 Записывает в SurfaceCreateInfo.window значение Handle
446 Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkCreateAndroidSurfaceKHR(Instance, &SurfaceCreateInfo, VULKAN_CPU_ALLOCATOR, OutSurface))
```

<a id="sym-1596557"></a>

## FVulkanAndroidPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 450 · function

```
void FVulkanAndroidPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

AST · строки 450–460

```
452 Вызывает OutExtensions.Add(MakeUnique<FVulkanInstanceExtension>(VK_KHR_ANDROID_SURFACE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
455 Если (FAndroidPlatformRHIFramePacer::CVarAllowFrameTimestamps.GetValueOnAnyThread() != 0)
457   Вызывает OutExtensions.Add( MakeUnique<FVulkanInstanceExtension>(VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
```

<a id="sym-1596558"></a>

## FVulkanAndroidPlatform::GetInstanceLayers

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 462 · function

```
void FVulkanAndroidPlatform::GetInstanceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 462–486

```
464 Ветка препроцессора — #if !UE_BUILD_SHIPPING
465   Если (DebugVulkanInstanceLayers.IsEmpty())
467     Объявляет — TArray<FString> LayerNames;
468     Вызывает GConfig->GetArray(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("DebugVulkanInstanceLayers"), LayerNames, GEngineIni)
470     Если (!LayerNames.IsEmpty())
472       Объявляет — uint32 Index = 0;
473       Перебор — for (auto& LayerName : LayerNames)
475         Объявляет — TArray<ANSICHAR> LayerNameANSI{ TCHAR_TO_ANSI(*LayerName), LayerName.Len() + 1 };
476         Вызывает DebugVulkanInstanceLayers.Add(LayerNameANSI)
481   Перебор — for (const TArray<ANSICHAR>& LayerName : DebugVulkanInstanceLayers)
483     Вызывает OutLayers.Add(LayerName.GetData())
```

<a id="sym-1596559"></a>

## FVulkanAndroidPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 496 · function

```
void FVulkanAndroidPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

AST · строки 496–533

```
498 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_KHR_ANDROID_SURFACE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
499 Если (FAndroidPlatformRHIFramePacer::CVarAllowFrameTimestamps.GetValueOnAnyThread() != 0)
501   Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>( Device, VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
504 Если (GVulkanUseASTCDecodeMode)
506   Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_EXT_ASTC_DECODE_MODE_EXTENSION_NAME, VULKAN_SUPPORTS_ASTC_DECODE_MODE, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasEXTASTCDecodeMode)))
508 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_EXT_TEXTURE_COMPRESSION_ASTC_HDR_EXTENSION_NAME, VULKAN_SUPPORTS_TEXTURE_COMPRESSION_ASTC_HDR, VK_API_VERSION_1_3, DEVICE_EXT_FLAG_SETTER(HasEXTTextureCompressionASTCHDR)))
509 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_EXT_QUEUE_FAMILY_FOREIGN_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED))
510 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME, VULKAN_SUPPORTS_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasANDROIDExternalMemoryHardwareBuffer)))
512 Ветка препроцессора — #if !UE_BUILD_SHIPPING
514   Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VULKAN_MALI_LAYER_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
517 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
518   Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit)
521     Перебор — for (const TArray<ANSICHAR>& SwappyRequiredExtension : SwappyRequiredExtensions)
523       Если (FVulkanExtensionBase::FindExtension(OutExtensions, SwappyRequiredExtension.GetData()) != INDEX_NONE)
525         Переходит к следующей итерации — continue;
528       Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, SwappyRequiredExtension.GetData(), VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
```

<a id="sym-1596560"></a>

## FVulkanAndroidPlatform::GetDeviceLayers

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 535 · function

```
void FVulkanAndroidPlatform::GetDeviceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 535–559

```
537 Ветка препроцессора — #if !UE_BUILD_SHIPPING
538   Если (DebugVulkanDeviceLayers.IsEmpty())
540     Объявляет — TArray<FString> LayerNames;
541     Вызывает GConfig->GetArray(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("DebugVulkanDeviceLayers"), LayerNames, GEngineIni)
543     Если (!LayerNames.IsEmpty())
545       Объявляет — uint32 Index = 0;
546       Перебор — for (auto& LayerName : LayerNames)
548         Объявляет — TArray<ANSICHAR> LayerNameANSI{ TCHAR_TO_ANSI(*LayerName), LayerName.Len() + 1 };
549         Вызывает DebugVulkanDeviceLayers.Add(LayerNameANSI)
554   Перебор — for (auto& LayerName : DebugVulkanDeviceLayers)
556     Вызывает OutLayers.Add(LayerName.GetData())
```

<a id="sym-1596561"></a>

## FVulkanAndroidPlatform::NotifyFoundDeviceLayersAndExtensions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 561 · function

```
void FVulkanAndroidPlatform::NotifyFoundDeviceLayersAndExtensions(VkPhysicalDevice PhysicalDevice,const TArray<const ANSICHAR * > & Layers,const TArray<const ANSICHAR * > & Extensions)
```

AST · строки 561–624

```
563 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
564   Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit)
568     Объявляет — uint32 PropertyCount = 0;
569     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkEnumerateDeviceExtensionProperties(PhysicalDevice, nullptr, &PropertyCount, nullptr))
570     Если (PropertyCount > 0)
572       Объявляет — TArray<VkExtensionProperties> Properties;
573       Вызывает Properties.AddZeroed(PropertyCount)
574       Вызывает VERIFYVULKANRESULT(VulkanRHI::vkEnumerateDeviceExtensionProperties(PhysicalDevice, nullptr, &PropertyCount, Properties.GetData()))
575       Вызывает check(PropertyCount == Properties.Num())
577       Объявляет — uint32 SwappyRequiredExtensionCount = 0;
578       Вызывает SwappyVk_determineDeviceExtensions(PhysicalDevice, PropertyCount, Properties.GetData(), &SwappyRequiredExtensionCount, nullptr)
580       Если (SwappyRequiredExtensionCount > 0)
582         Вызывает UE_LOGF(LogVulkanRHI, Log, "Swappy requires %d extensions:", SwappyRequiredExtensionCount)
584         Вызывает SwappyRequiredExtensions.Empty(SwappyRequiredExtensionCount)
585         Вызывает SwappyRequiredExtensions.AddDefaulted(SwappyRequiredExtensionCount)
587         Объявляет — TArray<ANSICHAR*> SwappyRequiredExtensionPtrs;
588         Вызывает SwappyRequiredExtensionPtrs.Empty(SwappyRequiredExtensionCount)
589         Цикл — for (int32 i = 0; i < SwappyRequiredExtensionCount; i++)
591           Вызывает SwappyRequiredExtensions[i].AddZeroed(VK_MAX_EXTENSION_NAME_SIZE + 1)
592           Вызывает SwappyRequiredExtensionPtrs.Add(SwappyRequiredExtensions[i].GetData())
595         Вызывает SwappyVk_determineDeviceExtensions(PhysicalDevice, PropertyCount, Properties.GetData(), &SwappyRequiredExtensionCount, SwappyRequiredExtensionPtrs.GetData())
597         Вызывает check(SwappyRequiredExtensionCount == SwappyRequiredExtensions.Num())
599         Цикл — for (int32 i = 0; i < SwappyRequiredExtensionCount; i++)
601           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("  %s\n"), ANSI_TO_TCHAR(SwappyRequiredExtensions[i].GetData()))
604       Иначе
606         Вызывает UE_LOGF(LogVulkanRHI, Log, "Swappy didn't ask for any extensions")
609     Иначе
611       Вызывает UE_LOGF(LogVulkanRHI, Log, "No extensions available for Swappy")
617 Ветка препроцессора — #if VULKAN_SUPPORTS_GOOGLE_DISPLAY_TIMING
618   Записывает в FVulkanAndroidPlatform::bHasGoogleDisplayTiming значение Extensions.ContainsByPredicate([](const ANSICHAR* Key) { return Key && !FCStringAnsi::Strcmp(Key, VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME); })
622   Вызывает UE_LOGF(LogVulkanRHI, Log, "bHasGoogleDisplayTiming = %d", FVulkanAndroidPlatform::bHasGoogleDisplayTiming)
```

<a id="sym-1596562"></a>

## FVulkanAndroidPlatform::NotifyFoundDeviceLayersAndExtensions::__anon00cb233d0202

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 619 · function

```
FVulkanAndroidPlatform::NotifyFoundDeviceLayersAndExtensions::__anon00cb233d0202(const ANSICHAR* Key)
```

Лямбда AST · строки 619–621

```
618 Захват лямбды — []
620 Возвращает Key && !FCStringAnsi::Strcmp(Key, VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME)
```

<a id="sym-1596563"></a>

## FVulkanAndroidPlatform::SupportsTimestampRenderQueries

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 626 · function

```
bool FVulkanAndroidPlatform::SupportsTimestampRenderQueries()
```

AST · строки 626–633

```
628 Объявляет — static const auto CVarAndroidSupportsTimestampQueries = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Android.SupportsTimestampQueries"));
631 Возвращает CVarAndroidSupportsTimestampQueries != nullptr && CVarAndroidSupportsTimestampQueries->GetBool()
```

<a id="sym-1596564"></a>

## FVulkanAndroidPlatform::SupportsDynamicResolution

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 635 · function

```
bool FVulkanAndroidPlatform::SupportsDynamicResolution()
```

AST · строки 635–653

```
639 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
641   Объявляет — static const auto CVarAndroidSupportsDynamicResolution = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Android.SupportsDynamicResolution"));
643   Возвращает FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit && CVarAndroidSupportsDynamicResolution != nullptr && CVarAndroidSupportsDynamicResolution->GetBool()
647   Ветка препроцессора — #else // USE_ANDROID_VULKAN_SWAPPY
650     Возвращает SupportsTimestampRenderQueries()
```

<a id="sym-1596565"></a>

## IsInAndroidEventThread

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 655 · prototype

```
bool IsInAndroidEventThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1596566"></a>

## AndroidVulkan::OnLostWindow

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 663 · function

```
void AndroidVulkan::OnLostWindow(TOptional<FAndroidWindow::FNativeAccessor> WindowContainer)
```

AST · строки 663–711

```
665 Вызывает check(IsInAndroidEventThread())
666 Вызывает check(FAndroidMisc::UseNewWindowBehavior())
667 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Event thread")
668 Объявляет — FVulkanPlatformWindowContext WindowContext(MoveTemp(WindowContainer));
669 Объявляет — FGraphEventRef OnComplete = FGraphEvent::CreateGraphEvent();
671 Вызывает ENQUEUE_RENDER_COMMAND(OnAndroidLostWindow)([OnComplete, &WindowContext](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RT"); RHICmdList.EnqueueLambda([&WindowContext](FRHICommandListImmediate& ExecutingCmdList) mutable { check(IsInRHIThread() || IsRunningRHIInSeparateThread()); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RHI"); // cannot just throw out this command buffer (needs to be submitted or other checks fail) FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission); bool bFound = false; TArray<FVulkanViewport*> Viewports = GVulkanRHI->GetViewports(); for (FVulkanViewport* Viewport : Viewports) { if (Viewport->GetWindowHandle() == WindowContext.GetWindowHandle()) { UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Destroying viewport swapchain (window %p -> null)", WindowContext.GetANativeWindow() ); Viewport->DestroySwapchain(nullptr); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Destroying viewport swapchain done."); bFound = true; break; } } check(bFound); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RHI done"); }); // Swapchain creation pushes some commands - flush the command buffers now to begin with a fresh state RHICmdList.RHIThreadFence(true); RHICmdList.SubmitAndBlockUntilGPUIdle(); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow:RT done"); OnComplete->DispatchSubsequents(); })
708 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: wait RT")
709 Вызывает OnComplete->Wait()
710 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: done")
```

<a id="sym-1596567"></a>

## AndroidVulkan::OnLostWindow::__anon00cb233d0302

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 672 · function

```
AndroidVulkan::OnLostWindow::__anon00cb233d0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 672–706

```
671 Захват лямбды — [OnComplete, &WindowContext]
673 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RT")
674 Вызывает RHICmdList.EnqueueLambda([&WindowContext](FRHICommandListImmediate& ExecutingCmdList) mutable { check(IsInRHIThread() || IsRunningRHIInSeparateThread()); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RHI"); // cannot just throw out this command buffer (needs to be submitted or other checks fail) FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission); bool bFound = false; TArray<FVulkanViewport*> Viewports = GVulkanRHI->GetViewports(); for (FVulkanViewport* Viewport : Viewports) { if (Viewport->GetWindowHandle() == WindowContext.GetWindowHandle()) { UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Destroying viewport swapchain (window %p -> null)", WindowContext.GetANativeWindow() ); Viewport->DestroySwapchain(nullptr); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Destroying viewport swapchain done."); bFound = true; break; } } check(bFound); UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RHI done"); })
701 Вызывает RHICmdList.RHIThreadFence(true)
702 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
704 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow:RT done")
705 Вызывает OnComplete->DispatchSubsequents()
```

<a id="sym-1596568"></a>

## AndroidVulkan::OnLostWindow::__anon00cb233d0302::__anon00cb233d0402

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 675 · function

```
AndroidVulkan::OnLostWindow::__anon00cb233d0302::__anon00cb233d0402(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 675–698

```
674 Захват лямбды — [&WindowContext]
676 Вызывает check(IsInRHIThread() || IsRunningRHIInSeparateThread())
677 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RHI")
680 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
681 Вызывает Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission)
683 Объявляет — bool bFound = false;
684 Объявляет — TArray<FVulkanViewport*> Viewports = GVulkanRHI->GetViewports();
685 Перебор — for (FVulkanViewport* Viewport : Viewports)
687   Если (Viewport->GetWindowHandle() == WindowContext.GetWindowHandle())
689     Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Destroying viewport swapchain (window %p -> null)", WindowContext.GetANativeWindow() )
690     Вызывает Viewport->DestroySwapchain(nullptr)
691     Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: Destroying viewport swapchain done.")
692     Записывает в bFound значение true
693     Выходит из ближайшего цикла или switch — break;
696 Вызывает check(bFound)
697 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnLostWindow: RHI done")
```

<a id="sym-1596569"></a>

## AndroidVulkan::OnFoundWindow

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 713 · function

```
void AndroidVulkan::OnFoundWindow(TOptional<FAndroidWindow::FNativeAccessor> WindowContainer)
```

AST · строки 713–765

```
715 Вызывает check(IsInAndroidEventThread())
716 Вызывает check(FAndroidMisc::UseNewWindowBehavior())
718 Объявляет — FVulkanPlatformWindowContext WindowContext(MoveTemp(WindowContainer));
720 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow:")
722 Ветка препроцессора — #if USE_ANDROID_STANDALONE
723   Вызывает bWaitingForWindowCreated.store(true)
725 Объявляет — FGraphEventRef OnComplete = FGraphEvent::CreateGraphEvent();
726 Вызывает ENQUEUE_RENDER_COMMAND(OnAndroidFoundWindow)([OnComplete, &WindowContext](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RT"); RHICmdList.EnqueueLambda([&WindowContext](FRHICommandListImmediate& ExecutingCmdList) mutable { check(IsInRHIThread() || IsRunningRHIInSeparateThread()); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI"); FVulkanDevice* Device = FVulkanDynamicRHI::Get().GetDevice(); // cannot just throw out this command buffer (needs to be submitted or other checks fail) FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission); bool bFound = false; TArray<FVulkanViewport*> Viewports = GVulkanRHI->GetViewports(); for (FVulkanViewport* Viewport : Viewports) { if (Viewport->GetWindowHandle() == WindowContext.GetWindowHandle()) { UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI RecreateSwapchain (window %p)", WindowContext.GetANativeWindow()); Viewport->RecreateSwapchain(Context, WindowContext); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI RecreateSwapchain done (window %p)", WindowContext.GetANativeWindow()); bFound = true; break; } } check(bFound); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI done"); }); // Swapchain creation pushes some commands - flush the command buffers now to begin with a fresh state RHICmdList.RHIThreadFence(true); RHICmdList.SubmitAndBlockUntilGPUIdle(); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RT done"); OnComplete->DispatchSubsequents(); })
762 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: wait RT")
763 Вызывает OnComplete->Wait()
764 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: done")
```

<a id="sym-1596570"></a>

## AndroidVulkan::OnFoundWindow::__anon00cb233d0502

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 727 · function

```
AndroidVulkan::OnFoundWindow::__anon00cb233d0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 727–761

```
726 Захват лямбды — [OnComplete, &WindowContext]
728 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RT")
729 Вызывает RHICmdList.EnqueueLambda([&WindowContext](FRHICommandListImmediate& ExecutingCmdList) mutable { check(IsInRHIThread() || IsRunningRHIInSeparateThread()); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI"); FVulkanDevice* Device = FVulkanDynamicRHI::Get().GetDevice(); // cannot just throw out this command buffer (needs to be submitted or other checks fail) FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission); bool bFound = false; TArray<FVulkanViewport*> Viewports = GVulkanRHI->GetViewports(); for (FVulkanViewport* Viewport : Viewports) { if (Viewport->GetWindowHandle() == WindowContext.GetWindowHandle()) { UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI RecreateSwapchain (window %p)", WindowContext.GetANativeWindow()); Viewport->RecreateSwapchain(Context, WindowContext); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI RecreateSwapchain done (window %p)", WindowContext.GetANativeWindow()); bFound = true; break; } } check(bFound); UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI done"); })
757 Вызывает RHICmdList.RHIThreadFence(true)
758 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
759 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RT done")
760 Вызывает OnComplete->DispatchSubsequents()
```

<a id="sym-1596571"></a>

## AndroidVulkan::OnFoundWindow::__anon00cb233d0502::__anon00cb233d0602

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 730 · function

```
AndroidVulkan::OnFoundWindow::__anon00cb233d0502::__anon00cb233d0602(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 730–755

```
729 Захват лямбды — [&WindowContext]
731 Вызывает check(IsInRHIThread() || IsRunningRHIInSeparateThread())
732 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI")
734 Объявляет — FVulkanDevice* Device = FVulkanDynamicRHI::Get().GetDevice();
737 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
738 Вызывает Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission)
740 Объявляет — bool bFound = false;
741 Объявляет — TArray<FVulkanViewport*> Viewports = GVulkanRHI->GetViewports();
742 Перебор — for (FVulkanViewport* Viewport : Viewports)
744   Если (Viewport->GetWindowHandle() == WindowContext.GetWindowHandle())
746     Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI RecreateSwapchain (window %p)", WindowContext.GetANativeWindow())
747     Вызывает Viewport->RecreateSwapchain(Context, WindowContext)
748     Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI RecreateSwapchain done (window %p)", WindowContext.GetANativeWindow())
749     Записывает в bFound значение true
750     Выходит из ближайшего цикла или switch — break;
753 Вызывает check(bFound)
754 Вызывает UE_LOGF(LogVulkanRHI, Log, "OnFoundWindow: RHI done")
```

<a id="sym-1596572"></a>

## FVulkanAndroidPlatform::IsWaitingForWindowCreated

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 769 · function

```
bool FVulkanAndroidPlatform::IsWaitingForWindowCreated()
```

Возвращает результат AndroidVulkan::bWaitingForWindowCreated.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает AndroidVulkan::bWaitingForWindowCreated.load()
```

<a id="sym-1596573"></a>

## FVulkanAndroidPlatform::RecreateSwapChain

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 777 · function

```
void FVulkanAndroidPlatform::RecreateSwapChain(void * NewNativeWindow)
```

AST · строки 777–810

```
779 Вызывает check(!FAndroidMisc::UseNewWindowBehavior())
781 Если (NewNativeWindow)
783   Если (IsInGameThread())
785     Вызывает FlushRenderingCommands()
788   Объявляет — TArray<FVulkanViewport*> Viewports = FVulkanDynamicRHI::Get().GetViewports();
789   Вызывает ENQUEUE_RENDER_COMMAND(VulkanRecreateSwapChain)( [Viewports = MoveTemp(Viewports), NewNativeWindow](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogVulkanRHI, Log, "Recreate swapchain ... "); RHICmdList.EnqueueLambda(TEXT("RecreateSwapchain"), [Viewports = MoveTemp(Viewports), NewNativeWindow](FRHICommandListImmediate& ExecutingCmdList) { for (FVulkanViewport* Viewport : Viewports) { FVulkanPlatformWindowContext WindowContext(NewNativeWindow); Viewport->RecreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), WindowContext); } }); RHICmdList.SubmitAndBlockUntilGPUIdle(); })
805   Если (IsInGameThread())
807     Вызывает FlushRenderingCommands()
```

<a id="sym-1596574"></a>

## FVulkanAndroidPlatform::RecreateSwapChain::__anon00cb233d0702

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 791 · function

```
FVulkanAndroidPlatform::RecreateSwapChain::__anon00cb233d0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 791–803

```
790 Захват лямбды — [Viewports = MoveTemp(Viewports), NewNativeWindow]
792 Вызывает UE_LOGF(LogVulkanRHI, Log, "Recreate swapchain ... ")
793 Вызывает RHICmdList.EnqueueLambda(TEXT("RecreateSwapchain"), [Viewports = MoveTemp(Viewports), NewNativeWindow](FRHICommandListImmediate& ExecutingCmdList) { for (FVulkanViewport* Viewport : Viewports) { FVulkanPlatformWindowContext WindowContext(NewNativeWindow); Viewport->RecreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), WindowContext); } })
802 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1596575"></a>

## FVulkanAndroidPlatform::RecreateSwapChain::__anon00cb233d0702::__anon00cb233d0802

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 794 · function

```
FVulkanAndroidPlatform::RecreateSwapChain::__anon00cb233d0702::__anon00cb233d0802(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 794–800

```
793 Захват лямбды — [Viewports = MoveTemp(Viewports), NewNativeWindow]
795 Перебор — for (FVulkanViewport* Viewport : Viewports)
797   Объявляет — FVulkanPlatformWindowContext WindowContext(NewNativeWindow);
798   Вызывает Viewport->RecreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), WindowContext)
```

<a id="sym-1596576"></a>

## FVulkanAndroidPlatform::DestroySwapChain

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 814 · function

```
void FVulkanAndroidPlatform::DestroySwapChain()
```

AST · строки 814–843

```
816 Вызывает check(!FAndroidMisc::UseNewWindowBehavior())
818 Если (IsInGameThread())
820   Вызывает FlushRenderingCommands()
823 Объявляет — TArray<FVulkanViewport*> Viewports = FVulkanDynamicRHI::Get().GetViewports();
824 Вызывает ENQUEUE_RENDER_COMMAND(VulkanDestroySwapChain)( [Viewports = MoveTemp(Viewports)](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogVulkanRHI, Log, "Destroy swapchain ... "); RHICmdList.EnqueueLambda(TEXT("FVulkanDynamicRHI::DestroySwapChain"), [Viewports = MoveTemp(Viewports)](FRHICommandListBase& ExecutingCmdList) { for (FVulkanViewport* Viewport : Viewports) { Viewport->DestroySwapchain(nullptr); } }); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
839 Если (IsInGameThread())
841   Вызывает FlushRenderingCommands()
```

<a id="sym-1596577"></a>

## FVulkanAndroidPlatform::DestroySwapChain::__anon00cb233d0902

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 826 · function

```
FVulkanAndroidPlatform::DestroySwapChain::__anon00cb233d0902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 826–837

```
825 Захват лямбды — [Viewports = MoveTemp(Viewports)]
827 Вызывает UE_LOGF(LogVulkanRHI, Log, "Destroy swapchain ... ")
829 Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanDynamicRHI::DestroySwapChain"), [Viewports = MoveTemp(Viewports)](FRHICommandListBase& ExecutingCmdList) { for (FVulkanViewport* Viewport : Viewports) { Viewport->DestroySwapchain(nullptr); } })
836 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1596578"></a>

## FVulkanAndroidPlatform::DestroySwapChain::__anon00cb233d0902::__anon00cb233d0a02

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 830 · function

```
FVulkanAndroidPlatform::DestroySwapChain::__anon00cb233d0902::__anon00cb233d0a02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 830–835

```
829 Захват лямбды — [Viewports = MoveTemp(Viewports)]
831 Перебор — for (FVulkanViewport* Viewport : Viewports)
833   Вызывает Viewport->DestroySwapchain(nullptr)
```

<a id="sym-1596579"></a>

## FVulkanAndroidPlatform::OverridePlatformHandlers

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 846 · function

```
void FVulkanAndroidPlatform::OverridePlatformHandlers(bool bInit)
```

AST · строки 846–890

```
848 Если (bInit)
850   Если (FAndroidMisc::UseNewWindowBehavior())
852     Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback(AndroidVulkan::OnLostWindow)
853     Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback(AndroidVulkan::OnFoundWindow)
854     Ветка препроцессора — #if USE_ANDROID_STANDALONE
855       Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnWindowCreatedCallback( []() { // Enqueue on the render thread so this executes AFTER the viewport resize // render command (triggered by OnWindowSizeChanged) has completed. // Unblocking immediately here would race with the resize, allowing a frame // to present with the old swapchain size. ENQUEUE_RENDER_COMMAND(OnVulkanWindowCreated)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([](FRHICommandListImmediate&) { AndroidVulkan::bWaitingForWindowCreated.store(false); UE_LOGF(LogVulkanRHI, Display, "OnWindowCreatedProcessed: rendering unblocked"); }); }); })
873   Иначе
875     Вызывает FPlatformMisc::SetOnReInitWindowCallback(FVulkanAndroidPlatform::RecreateSwapChain)
876     Вызывает FPlatformMisc::SetOnReleaseWindowCallback(FVulkanAndroidPlatform::DestroySwapChain)
878   Вызывает FPlatformMisc::SetOnPauseCallback(FVulkanDynamicRHI::SavePipelineCache)
880 Иначе
882   Вызывает FPlatformMisc::SetOnReInitWindowCallback(nullptr)
883   Вызывает FPlatformMisc::SetOnReleaseWindowCallback(nullptr)
884   Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback(nullptr)
885   Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback(nullptr)
886   Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnWindowCreatedCallback(nullptr)
888   Вызывает FPlatformMisc::SetOnPauseCallback(nullptr)
```

<a id="sym-1596580"></a>

## FVulkanAndroidPlatform::OverridePlatformHandlers::__anon00cb233d0b02

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 857 · function

```
FVulkanAndroidPlatform::OverridePlatformHandlers::__anon00cb233d0b02()
```

Лямбда AST · строки 857–870

```
856 Захват лямбды — []
862 Вызывает ENQUEUE_RENDER_COMMAND(OnVulkanWindowCreated)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([](FRHICommandListImmediate&) { AndroidVulkan::bWaitingForWindowCreated.store(false); UE_LOGF(LogVulkanRHI, Display, "OnWindowCreatedProcessed: rendering unblocked"); }); })
```

<a id="sym-1596581"></a>

## FVulkanAndroidPlatform::OverridePlatformHandlers::__anon00cb233d0b02::__anon00cb233d0c02

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 863 · function

```
FVulkanAndroidPlatform::OverridePlatformHandlers::__anon00cb233d0b02::__anon00cb233d0c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 863–869

```
862 Захват лямбды — []
864 Вызывает RHICmdList.EnqueueLambda([](FRHICommandListImmediate&) { AndroidVulkan::bWaitingForWindowCreated.store(false); UE_LOGF(LogVulkanRHI, Display, "OnWindowCreatedProcessed: rendering unblocked"); })
```

<a id="sym-1596582"></a>

## FVulkanAndroidPlatform::OverridePlatformHandlers::__anon00cb233d0b02::__anon00cb233d0c02::__anon00cb233d0d02

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 865 · function

```
FVulkanAndroidPlatform::OverridePlatformHandlers::__anon00cb233d0b02::__anon00cb233d0c02::__anon00cb233d0d02(FRHICommandListImmediate&)
```

Лямбда AST · строки 865–868

```
864 Захват лямбды — []
866 Вызывает AndroidVulkan::bWaitingForWindowCreated.store(false)
867 Вызывает UE_LOGF(LogVulkanRHI, Display, "OnWindowCreatedProcessed: rendering unblocked")
```

<a id="sym-1596583"></a>

## FVulkanAndroidPlatform::HasUnifiedMemory

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 893 · function

```
bool FVulkanAndroidPlatform::HasUnifiedMemory()
```

Возвращает результат CVarVulkanHasUnifiedMemory.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает CVarVulkanHasUnifiedMemory.GetValueOnAnyThread()
```

<a id="sym-1596584"></a>

## FVulkanAndroidPlatform::SetupRequiresDepthStencilFullWriteWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 899 · function

```
void FVulkanAndroidPlatform::SetupRequiresDepthStencilFullWriteWorkaround(const FVulkanDevice & Device)
```

AST · строки 899–911

```
901 Записывает в bRequiresDepthStencilFullWrite значение false
902 Если (Device.GetVendorId() == EGpuVendorId::Arm)
904   Объявляет — const uint32_t DriverVersion = Device.GetDeviceProperties().driverVersion;
905   Если (DriverVersion >= VK_MAKE_API_VERSION(0, 16, 0, 0) && DriverVersion < VK_MAKE_API_VERSION(0, 24, 0, 0))
907     Записывает в bRequiresDepthStencilFullWrite значение true
908     Вызывает UE_LOGF(LogRHI, Display, "Enabling workaround that changes partial depth/stencil attachment stores into full depth/stencil stores.")
```

<a id="sym-1596585"></a>

## FVulkanAndroidPlatform::SetupRequiresMergedDepthStencilLayoutWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 913 · function

```
void FVulkanAndroidPlatform::SetupRequiresMergedDepthStencilLayoutWorkaround(const FVulkanDevice & Device)
```

AST · строки 913–925

```
915 Записывает в bRequiresMergedRenderPassDepthStencilLayout значение false
916 Если (Device.GetVendorId() == EGpuVendorId::Arm)
918   Объявляет — const uint32_t DriverVersion = Device.GetDeviceProperties().driverVersion;
919   Если (DriverVersion < VK_MAKE_API_VERSION(0, 54, 1, 0))
921     Записывает в bRequiresMergedRenderPassDepthStencilLayout значение true
922     Вызывает UE_LOGF(LogRHI, Display, "Enabling workaround that avoids usage of dedicated stencil layout via VkAttachmentDescriptionStencilLayout.")
```

<a id="sym-1596586"></a>

## FVulkanAndroidPlatform::FramePace

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 927 · function

```
bool FVulkanAndroidPlatform::FramePace(FVulkanDevice & Device,void * WindowHandle,VkSwapchainKHR Swapchain,uint32 PresentID,VkPresentInfoKHR & Info)
```

AST · строки 927–974

```
929 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanAndroid_FramePace)
931 Объявляет — bool bVsyncMultiple = (CachedSyncInterval != 0);
932 Объявляет — int32 CurrentFramePace = FAndroidPlatformRHIFramePacer::GetFramePace();
934 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
935   Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit && CurrentFramePace != 0)
938     Если (CurrentFramePace != CachedFramePace)
940       Записывает в CachedFramePace значение CurrentFramePace
941       Вызывает FramePacer->SupportsFramePaceInternal(CurrentFramePace, CachedRefreshRate, CachedSyncInterval)
942       Вызывает SwappyVk_resetFramePacing(Swapchain)
944       Если (CachedSyncInterval != 0)
947         Вызывает SwappyVk_setSwapIntervalNS(Device.GetHandle(), Swapchain, (1000000000L) / (int64)CurrentFramePace)
948         Записывает в bVsyncMultiple значение true
950       Иначе
953         Вызывает SwappyVk_setSwapIntervalNS(Device.GetHandle(), Swapchain, (1000000000L) / (int64)CachedRefreshRate)
955         Записывает в bVsyncMultiple значение false
959     Возвращает bVsyncMultiple
963 Ветка препроцессора — #if VULKAN_SUPPORTS_GOOGLE_DISPLAY_TIMING
964   Если (GVulkanExtensionFramePacer && bHasGoogleDisplayTiming)
966     Вызывает check(GDTimingFramePacer)
967     Вызывает GDTimingFramePacer->ScheduleNextFrame(PresentID, CurrentFramePace, CachedRefreshRate)
968     Записывает в Info.pNext значение GDTimingFramePacer->GetPresentTimesInfo()
970   Ветка препроцессора — #else
973 Возвращает bVsyncMultiple
```

<a id="sym-1596587"></a>

## FVulkanAndroidPlatform::Present

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 976 · function

```
VkResult FVulkanAndroidPlatform::Present(VkQueue Queue,VkPresentInfoKHR & PresentInfo)
```

AST с фрагментами · строки 976–988

```
978 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
979   Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit)
981     Возвращает SwappyVk_queuePresent(Queue, &PresentInfo)
983   Фрагмент с неоднозначным синтаксисом — else
986 Возвращает VulkanRHI::vkQueuePresentKHR(Queue, &PresentInfo)
```

<a id="sym-1596588"></a>

## FVulkanAndroidPlatform::CreateSwapchainKHR

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 990 · function

```
VkResult FVulkanAndroidPlatform::CreateSwapchainKHR(FVulkanPlatformWindowContext & WindowContext,VkPhysicalDevice PhysicalDevice,VkDevice Device,const VkSwapchainCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSwapchainKHR * Swapchain)
```

AST с фрагментами · строки 990–1027

```
992 Объявляет — VkResult Result = VulkanRHI::vkCreateSwapchainKHR(Device, CreateInfo, Allocator, Swapchain);
994 Если (Result == VK_SUCCESS)
996   Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
997     Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit)
999       Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1000       Если (ensure(Env))
1002         Объявляет — ANativeWindow* WindowHandle = FAndroidMisc::UseNewWindowBehavior() ? WindowContext.GetANativeWindow() : (ANativeWindow*)GetHardwareWindowHandle();
1003         Вызывает check(WindowHandle)
1005         Объявляет — uint64_t RefreshDuration;
1006         Вызывает SwappyVk_initAndGetRefreshCycleDuration(Env, FJavaWrapper::GameActivityThis, PhysicalDevice, Device, *Swapchain, &RefreshDuration)
1007         Вызывает SwappyVk_setWindow(Device, *Swapchain, WindowHandle)
1008         Вызывает SwappyVk_setAutoSwapInterval(false)
1009         Вызывает AndroidVulkan::SetSwappyPostWaitCallback()
1010         Вызывает UE_LOGF(LogVulkanRHI, Log, "SwappyVk_initAndGetRefreshCycleDuration: %llu", RefreshDuration)
1013       Записывает в GVulkanExtensionFramePacer значение 0
1015     Фрагмент с неоднозначным синтаксисом — else
1017   Ветка препроцессора — #if VULKAN_SUPPORTS_GOOGLE_DISPLAY_TIMING
1018     Если (GVulkanExtensionFramePacer && FVulkanAndroidPlatform::bHasGoogleDisplayTiming)
1020       Записывает в GDTimingFramePacer значение MakeUnique<FGDTimingFramePacer>(Device, *Swapchain)
1022     Ветка препроцессора — #else
1026 Возвращает Result
```

<a id="sym-1596589"></a>

## FVulkanAndroidPlatform::DestroySwapchainKHR

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1029 · function

```
void FVulkanAndroidPlatform::DestroySwapchainKHR(VkDevice Device,VkSwapchainKHR Swapchain,const VkAllocationCallbacks * Allocator)
```

AST · строки 1029–1044

```
1031 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
1032   Если (FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit)
1034     Вызывает SwappyVk_destroySwapchain(Device, Swapchain)
1035     Вызывает UE_LOGF(LogVulkanRHI, Log, "SwappyVk_destroySwapchain")
1039 Вызывает VulkanRHI::vkDestroySwapchainKHR(Device, Swapchain, Allocator)
1043 Записывает в CachedFramePace значение 0
```

<a id="sym-1596590"></a>

## FAndroidVulkanFramePacer::SupportsFramePaceInternal

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1047 · function

```
bool FAndroidVulkanFramePacer::SupportsFramePaceInternal(int32 QueryFramePace,int32 & OutRefreshRate,int32 & OutSyncInterval)
```

AST · строки 1047–1088

```
1049 Объявляет — TArray<int32> RefreshRates = FAndroidMisc::GetSupportedNativeDisplayRefreshRates();
1050 Вызывает RefreshRates.Sort()
1052 Объявляет — FString DebugString = "FAndroidVulkanFramePacer -> Supported Refresh Rates:";
1053 Перебор — for (int32 RefreshRate : RefreshRates)
1055   Обновляет DebugString операцией += с FString::Printf(TEXT(" %d"), RefreshRate)
1057 Вызывает UE_LOGF(LogRHI, Log, "%ls", *DebugString)
1059 Перебор — for (int32 Rate : RefreshRates)
1061   Если ((Rate % QueryFramePace) == 0)
1063     Вызывает UE_LOGF(LogRHI, Log, "Supports %d using refresh rate %d and sync interval %d", QueryFramePace, Rate, Rate / QueryFramePace)
1064     Записывает в OutRefreshRate значение Rate
1065     Записывает в OutSyncInterval значение Rate / QueryFramePace
1066     Возвращает true
1071 Если (FAndroidPlatformRHIFramePacer::CVarSupportNonVSyncMultipleFrameRates.GetValueOnAnyThread() == 1)
1073   Перебор — for (int32 Rate : RefreshRates)
1075     Если (Rate > QueryFramePace)
1077       Вызывает UE_LOGF(LogRHI, Log, "Supports %d using refresh rate %d with CPU frame pacing", QueryFramePace, Rate)
1078       Записывает в OutRefreshRate значение Rate
1079       Записывает в OutSyncInterval значение 0
1080       Возвращает true
1085 Записывает в OutRefreshRate значение QueryFramePace
1086 Записывает в OutSyncInterval значение 0
1087 Возвращает false
```

<a id="sym-1596591"></a>

## CharArrayToBuffer

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1111 · function

```
void CharArrayToBuffer(const TArray<const ANSICHAR * > & CharArray,TArray<char> & MemoryStream)
```

AST · строки 1111–1121

```
1113 Объявляет — uint32_t Count = CharArray.Num();
1114 Вызывает COPY_TO_BUFFER(MemoryStream, &Count, sizeof(uint32_t))
1115 Цикл — for (uint32_t Idx = 0; Idx < Count; ++Idx)
1117   Объявляет — uint32_t StrLength = strlen(CharArray[Idx])+1;
1118   Вызывает COPY_TO_BUFFER(MemoryStream, &StrLength, sizeof(uint32_t))
1119   Вызывает COPY_TO_BUFFER(MemoryStream, CharArray[Idx], StrLength)
```

<a id="sym-1596592"></a>

## GetVKStructsFromPNext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1123 · function

```
void GetVKStructsFromPNext(const void * InNext,TMap<VkStructureType,const void * > & VkStructs,const TArray<VkStructureType> & ValidTypes)
```

AST · строки 1123–1136

```
1125 Объявляет — const VkBaseInStructure* Next = reinterpret_cast<const VkBaseInStructure*>(InNext);
1126 Цикл с условием — while (Next != nullptr)
1128   Если (!ValidTypes.Contains(Next->sType))
1130     Вызывает UE_LOGF(LogRHI, Warning, "GetVKStructsFromPNext: Unexpected type found when reading pNext->sType %d, Valid Types: ", (uint32_t)Next->sType)
1133   Записывает в VkStructs.FindOrAdd(Next->sType) значение Next
1134   Записывает в Next значение reinterpret_cast<const VkBaseInStructure*>(Next->pNext)
```

<a id="sym-1596593"></a>

## HandleGraphicsPipelineCreatePNext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1138 · function

```
void HandleGraphicsPipelineCreatePNext(const VkGraphicsPipelineCreateInfo * PipelineCreateInfo,TArray<char> & MemoryStream)
```

AST · строки 1138–1163

```
1140 Объявляет — TMap<VkStructureType, const void*> VkStructs;
1141 Вызывает GetVKStructsFromPNext(PipelineCreateInfo->pNext, VkStructs, { VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR })
1143 Объявляет — int32_t HandledCount = 0;
1146 Объявляет — bool bHasFSRCreateInfo = false;
1148 Объявляет — const void** Struct = VkStructs.Find(VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR);
1149 Записывает в bHasFSRCreateInfo значение Struct != nullptr
1150 Вызывает COPY_TO_BUFFER(MemoryStream, &bHasFSRCreateInfo, sizeof(bool))
1152 Если (bHasFSRCreateInfo)
1154   Объявляет — VkPipelineFragmentShadingRateStateCreateInfoKHR* FSRCreateInfo = (VkPipelineFragmentShadingRateStateCreateInfoKHR*)*Struct;
1155   Вызывает check(FSRCreateInfo->pNext == nullptr)
1156   Записывает в FSRCreateInfo->pNext значение nullptr
1158   Вызывает COPY_TO_BUFFER(MemoryStream, FSRCreateInfo, sizeof(VkPipelineFragmentShadingRateStateCreateInfoKHR))
1159   Операция — HandledCount++
1162 Вызывает check(HandledCount == VkStructs.Num())
```

<a id="sym-1596594"></a>

## HandlePipelineShaderStagePNext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1165 · function

```
void HandlePipelineShaderStagePNext(const VkPipelineShaderStageCreateInfo * CreateInfo,TArray<char> & MemoryStream)
```

AST · строки 1165–1189

```
1167 Объявляет — TMap<VkStructureType, const void*> VkStructs;
1168 Вызывает GetVKStructsFromPNext(CreateInfo->pNext, VkStructs, { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO })
1170 Объявляет — int32_t HandledCount = 0;
1173 Объявляет — bool bHasSubGroupSizeInfo = false;
1175 Объявляет — const void** Struct = VkStructs.Find(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO);
1176 Записывает в bHasSubGroupSizeInfo значение Struct != nullptr
1177 Вызывает COPY_TO_BUFFER(MemoryStream, &bHasSubGroupSizeInfo, sizeof(bool))
1179 Если (bHasSubGroupSizeInfo)
1181   Объявляет — VkPipelineShaderStageRequiredSubgroupSizeCreateInfo* SubgroupSizeCreateInfo = (VkPipelineShaderStageRequiredSubgroupSizeCreateInfo*)*Struct;
1182   Вызывает check(SubgroupSizeCreateInfo->pNext == nullptr)
1184   Вызывает COPY_TO_BUFFER(MemoryStream, SubgroupSizeCreateInfo, sizeof(VkPipelineShaderStageRequiredSubgroupSizeCreateInfo))
1185   Операция — HandledCount++
1188 Вызывает check(HandledCount == VkStructs.Num())
```

<a id="sym-1596595"></a>

## HandleSubpassDescriptionPNext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1191 · function

```
void HandleSubpassDescriptionPNext(VkSubpassDescription2 * SubpassDescription,TArray<char> & MemoryStream)
```

AST · строки 1191–1216

```
1193 Объявляет — TMap<VkStructureType, const void*> VkStructs;
1194 Вызывает GetVKStructsFromPNext(SubpassDescription->pNext, VkStructs, { VK_STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR })
1196 Объявляет — int32_t HandledCount = 0;
1199 Объявляет — bool bHasFSRAttachmentCreateInfo = false;
1201 Объявляет — const void** Struct = VkStructs.Find(VK_STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR);
1202 Записывает в bHasFSRAttachmentCreateInfo значение Struct != nullptr
1203 Вызывает COPY_TO_BUFFER(MemoryStream, &bHasFSRAttachmentCreateInfo, sizeof(bool))
1205 Если (bHasFSRAttachmentCreateInfo)
1207   Объявляет — VkFragmentShadingRateAttachmentInfoKHR* FragmentShadingRateCreateInfo = (VkFragmentShadingRateAttachmentInfoKHR*)*Struct;
1209   Вызывает check(FragmentShadingRateCreateInfo->pFragmentShadingRateAttachment->pNext == nullptr)
1210   Вызывает COPY_TO_BUFFER(MemoryStream, FragmentShadingRateCreateInfo->pFragmentShadingRateAttachment, sizeof(VkAttachmentReference2))
1211   Вызывает COPY_TO_BUFFER(MemoryStream, &FragmentShadingRateCreateInfo->shadingRateAttachmentTexelSize, sizeof(VkExtent2D))
1212   Операция — HandledCount++
1215 Вызывает check(HandledCount == VkStructs.Num())
```

<a id="sym-1596596"></a>

## HandleDepthStencilAttachmentPNext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1218 · function

```
void HandleDepthStencilAttachmentPNext(const VkAttachmentReference2 * Attachment,TArray<char> & MemoryStream)
```

AST · строки 1218–1240

```
1220 Объявляет — TMap<VkStructureType, const void*> VkStructs;
1221 Вызывает GetVKStructsFromPNext(Attachment->pNext, VkStructs, { VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT })
1223 Объявляет — int32_t HandledCount = 0;
1225 Объявляет — bool bHasStencilLayout = false;
1227 Объявляет — const void** Struct = VkStructs.Find(VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT);
1228 Записывает в bHasStencilLayout значение Struct != nullptr
1229 Вызывает COPY_TO_BUFFER(MemoryStream, &bHasStencilLayout, sizeof(bool))
1231 Если (bHasStencilLayout)
1233   Объявляет — VkAttachmentReferenceStencilLayout* StencilLayout = (VkAttachmentReferenceStencilLayout*)*Struct;
1234   Вызывает check(StencilLayout->pNext == nullptr)
1235   Вызывает COPY_TO_BUFFER(MemoryStream, StencilLayout, sizeof(VkAttachmentReferenceStencilLayout))
1236   Операция — HandledCount++
1239 Вызывает check(HandledCount == VkStructs.Num())
```

<a id="sym-1596597"></a>

## HandleAttachmentDescriptionPNext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1242 · function

```
void HandleAttachmentDescriptionPNext(const VkAttachmentDescription2 & Description,TArray<char> & MemoryStream)
```

AST · строки 1242–1262

```
1244 Объявляет — TMap<VkStructureType, const void*> VkStructs;
1245 Вызывает GetVKStructsFromPNext(Description.pNext, VkStructs, { VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT })
1247 Объявляет — int32_t HandledCount = 0;
1249 Объявляет — const void** Struct = VkStructs.Find(VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT);
1250 Объявляет — const bool bHasStencilLayout = Struct != nullptr;
1251 Вызывает COPY_TO_BUFFER(MemoryStream, &bHasStencilLayout, sizeof(bool))
1253 Если (bHasStencilLayout)
1255   Объявляет — VkAttachmentDescriptionStencilLayout* StencilLayout = (VkAttachmentDescriptionStencilLayout*)*Struct;
1256   Вызывает check(StencilLayout->pNext == nullptr)
1257   Вызывает COPY_TO_BUFFER(MemoryStream, StencilLayout, sizeof(VkAttachmentDescriptionStencilLayout))
1258   Операция — HandledCount++
1261 Вызывает check(HandledCount == VkStructs.Num())
```

<a id="sym-1596598"></a>

## PipelineToBinary

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1264 · function

```
void PipelineToBinary(FVulkanDevice * Device,const VkGraphicsPipelineCreateInfo * PipelineInfo,const FGfxPipelineDesc * GfxEntry,const FVulkanRenderTargetLayout * RTLayout,TArray<char> & MemoryStream)
```

AST с фрагментами · строки 1264–1688

```
1266 Объявляет — static const unsigned int INITIAL_PSO_STREAM_SIZE = 64 * 1024;
1267 Вызывает MemoryStream.Reserve(INITIAL_PSO_STREAM_SIZE)
1269 Объявляет — GraphicsPipelineCreateInfo pipelineCreateInfo;
1271 Записывает в pipelineCreateInfo.PipelineCreateFlags значение PipelineInfo->flags
1272 Записывает в pipelineCreateInfo.StageCount значение PipelineInfo->stageCount
1274 Записывает в pipelineCreateInfo.bHasVkPipelineVertexInputStateCreateInfo значение PipelineInfo->pVertexInputState != nullptr
1275 Записывает в pipelineCreateInfo.bHasVkPipelineInputAssemblyStateCreateInfo значение PipelineInfo->pInputAssemblyState != nullptr
1276 Записывает в pipelineCreateInfo.bHasVkPipelineTessellationStateCreateInfo значение PipelineInfo->pTessellationState != nullptr
1277 Записывает в pipelineCreateInfo.bHasVkPipelineViewportStateCreateInfo значение PipelineInfo->pViewportState != nullptr
1278 Записывает в pipelineCreateInfo.bHasVkPipelineRasterizationStateCreateInfo значение PipelineInfo->pRasterizationState != nullptr
1279 Записывает в pipelineCreateInfo.bHasVkPipelineMultisampleStateCreateInfo значение PipelineInfo->pMultisampleState != nullptr
1280 Записывает в pipelineCreateInfo.bHasVkPipelineDepthStencilStateCreateInfo значение PipelineInfo->pDepthStencilState != nullptr
1281 Записывает в pipelineCreateInfo.bHasVkPipelineColorBlendStateCreateInfo значение PipelineInfo->pColorBlendState != nullptr
1282 Записывает в pipelineCreateInfo.bHasVkPipelineDynamicStateCreateInfo значение PipelineInfo->pDynamicState != nullptr
1284 Записывает в pipelineCreateInfo.subpass значение PipelineInfo->subpass
1286 Объявляет — TArray<const ANSICHAR*> InstanceLayers = GVulkanRHI->GetInstanceLayers();
1287 Вызывает CharArrayToBuffer(InstanceLayers, MemoryStream)
1288 Объявляет — TArray<const ANSICHAR*> InstanceExtensions = GVulkanRHI->GetInstanceExtensions();
1289 Вызывает CharArrayToBuffer(InstanceExtensions, MemoryStream)
1290 Объявляет — TArray<const ANSICHAR*> DeviceExtensions = Device->GetDeviceExtensions();
1291 Вызывает CharArrayToBuffer(DeviceExtensions, MemoryStream)
1292 Вызывает COPY_TO_BUFFER(MemoryStream, &pipelineCreateInfo, sizeof(GraphicsPipelineCreateInfo))
1294 Вызывает HandleGraphicsPipelineCreatePNext(PipelineInfo, MemoryStream)
1297 Цикл — for (int32_t Idx = 0; Idx < PipelineInfo->stageCount; ++Idx)
1299   Объявляет — VkPipelineShaderStageCreateInfo ShaderStage;
1300   Вызывает FMemory::Memzero(ShaderStage)
1302   Записывает в ShaderStage.sType значение PipelineInfo->pStages[Idx].sType
1303   Записывает в ShaderStage.flags значение PipelineInfo->pStages[Idx].flags
1304   Записывает в ShaderStage.stage значение PipelineInfo->pStages[Idx].stage
1306   Вызывает HandlePipelineShaderStagePNext(&PipelineInfo->pStages[Idx], MemoryStream)
1308   Вызывает COPY_TO_BUFFER(MemoryStream, &ShaderStage, sizeof(VkPipelineShaderStageCreateInfo))
1310   Объявляет — uint32_t NameLength = static_cast<uint32_t>(strlen(PipelineInfo->pStages[Idx].pName)+1);
1312   Вызывает COPY_TO_BUFFER(MemoryStream, &NameLength, sizeof(uint32_t))
1313   Вызывает COPY_TO_BUFFER(MemoryStream, PipelineInfo->pStages[Idx].pName, NameLength)
1315   Объявляет — const bool bHasSpecializationInfo = PipelineInfo->pStages[Idx].pSpecializationInfo != nullptr;
1316   Вызывает COPY_TO_BUFFER(MemoryStream, &bHasSpecializationInfo, sizeof(bHasSpecializationInfo))
1317   Если (bHasSpecializationInfo)
1319     Объявляет — const VkSpecializationInfo SpecializationInfo = { .mapEntryCount = PipelineInfo->pStages[Idx].pSpecializationInfo->mapEntryCount, .pMapEntries = nullptr, .dataSize = PipelineInfo->pStages[Idx].pSpecializationInfo->dataSize, .pData = nullptr };
1325     Вызывает COPY_TO_BUFFER(MemoryStream, &SpecializationInfo, sizeof(VkSpecializationInfo))
1326     Вызывает COPY_TO_BUFFER(MemoryStream, PipelineInfo->pStages[Idx].pSpecializationInfo->pMapEntries, SpecializationInfo.mapEntryCount * sizeof(VkSpecializationMapEntry))
1327     Вызывает COPY_TO_BUFFER(MemoryStream, PipelineInfo->pStages[Idx].pSpecializationInfo->pData, SpecializationInfo.dataSize)
1331 Если (pipelineCreateInfo.bHasVkPipelineVertexInputStateCreateInfo)
1333   Объявляет — const VkPipelineVertexInputStateCreateInfo* VertexInputState = PipelineInfo->pVertexInputState;
1334   Вызывает check(VertexInputState->pNext == nullptr)
1336   Объявляет — VkPipelineVertexInputStateCreateInfo CopyVertexInputState;
1337   Вызывает FMemory::Memzero(CopyVertexInputState)
1339   Записывает в CopyVertexInputState.sType значение VertexInputState->sType
1340   Записывает в CopyVertexInputState.flags значение VertexInputState->flags
1341   Записывает в CopyVertexInputState.vertexBindingDescriptionCount значение VertexInputState->vertexBindingDescriptionCount
1342   Записывает в CopyVertexInputState.vertexAttributeDescriptionCount значение VertexInputState->vertexAttributeDescriptionCount
1344   Вызывает COPY_TO_BUFFER(MemoryStream, &CopyVertexInputState, sizeof(VkPipelineVertexInputStateCreateInfo))
1346   Если (VertexInputState->vertexBindingDescriptionCount > 0)
1348     Объявляет — uint32_t Length = sizeof(VkVertexInputBindingDescription) * VertexInputState->vertexBindingDescriptionCount;
1349     Вызывает COPY_TO_BUFFER(MemoryStream, VertexInputState->pVertexBindingDescriptions, Length)
1352   Если (VertexInputState->vertexAttributeDescriptionCount > 0)
1354     Объявляет — uint32_t Length = sizeof(VkVertexInputAttributeDescription) * VertexInputState->vertexAttributeDescriptionCount;
1355     Вызывает COPY_TO_BUFFER(MemoryStream, VertexInputState->pVertexAttributeDescriptions, Length)
1359 Если (pipelineCreateInfo.bHasVkPipelineInputAssemblyStateCreateInfo)
1361   Объявляет — VkPipelineInputAssemblyStateCreateInfo InputAssemblyCreateInfo = *PipelineInfo->pInputAssemblyState;
1362   Вызывает check(PipelineInfo->pInputAssemblyState->pNext == nullptr)
1364   Записывает в InputAssemblyCreateInfo.pNext значение nullptr
1365   Вызывает COPY_TO_BUFFER(MemoryStream, &InputAssemblyCreateInfo, sizeof(VkPipelineInputAssemblyStateCreateInfo))
1368 Если (pipelineCreateInfo.bHasVkPipelineTessellationStateCreateInfo)
1370   Объявляет — VkPipelineTessellationStateCreateInfo TesselationCreateInfo = *PipelineInfo->pTessellationState;
1371   Вызывает check(TesselationCreateInfo.pNext == nullptr)
1373   Записывает в TesselationCreateInfo.pNext значение nullptr
1374   Вызывает COPY_TO_BUFFER(MemoryStream, &TesselationCreateInfo, sizeof(VkPipelineTessellationStateCreateInfo))
1377 Если (pipelineCreateInfo.bHasVkPipelineViewportStateCreateInfo)
1379   Объявляет — VkPipelineViewportStateCreateInfo ViewportState = *PipelineInfo->pViewportState;
1380   Вызывает check(ViewportState.pNext == nullptr)
1382   Записывает в ViewportState.pNext значение nullptr
1383   Вызывает COPY_TO_BUFFER(MemoryStream, &ViewportState, sizeof(VkPipelineViewportStateCreateInfo))
1385   Объявляет — uint32_t ViewportCount = ViewportState.viewportCount && ViewportState.pViewports ? ViewportState.viewportCount : 0;
1386   Вызывает COPY_TO_BUFFER(MemoryStream, &ViewportCount, sizeof(uint32_t))
1388   Если (ViewportCount > 0)
1390     Вызывает COPY_TO_BUFFER(MemoryStream, ViewportState.pViewports, sizeof(VkViewport) * ViewportCount)
1393   Объявляет — uint32_t ScissorCount = ViewportState.scissorCount && ViewportState.pScissors ? ViewportState.scissorCount : 0;
1394   Вызывает COPY_TO_BUFFER(MemoryStream, &ScissorCount, sizeof(uint32_t))
1396   Если (ScissorCount > 0)
1398     Вызывает COPY_TO_BUFFER(MemoryStream, ViewportState.pScissors, sizeof(VkRect2D) * ScissorCount)
1402 Если (pipelineCreateInfo.bHasVkPipelineRasterizationStateCreateInfo)
1404   Объявляет — VkPipelineRasterizationStateCreateInfo RasterizationState = *PipelineInfo->pRasterizationState;
1405   Вызывает check(RasterizationState.pNext == nullptr)
1407   Вызывает COPY_TO_BUFFER(MemoryStream, &RasterizationState, sizeof(VkPipelineRasterizationStateCreateInfo))
1410 Если (pipelineCreateInfo.bHasVkPipelineMultisampleStateCreateInfo)
1412   Объявляет — VkPipelineMultisampleStateCreateInfo MultiSampleState = *PipelineInfo->pMultisampleState;
1413   Вызывает check(MultiSampleState.pNext == nullptr)
1415   Вызывает COPY_TO_BUFFER(MemoryStream, &MultiSampleState, sizeof(VkPipelineMultisampleStateCreateInfo))
1418 Если (pipelineCreateInfo.bHasVkPipelineDepthStencilStateCreateInfo)
1420   Объявляет — VkPipelineDepthStencilStateCreateInfo DepthStencilState = *PipelineInfo->pDepthStencilState;
1421   Вызывает check(DepthStencilState.pNext == nullptr)
1423   Вызывает COPY_TO_BUFFER(MemoryStream, &DepthStencilState, sizeof(VkPipelineDepthStencilStateCreateInfo))
1426 Если (pipelineCreateInfo.bHasVkPipelineColorBlendStateCreateInfo)
1428   Объявляет — VkPipelineColorBlendStateCreateInfo ColorBlendState = *PipelineInfo->pColorBlendState;
1429   Вызывает check(ColorBlendState.pNext == nullptr)
1431   Записывает в ColorBlendState.pAttachments значение nullptr
1433   Вызывает COPY_TO_BUFFER(MemoryStream, &ColorBlendState, sizeof(VkPipelineColorBlendStateCreateInfo))
1435   Если (ColorBlendState.attachmentCount > 0)
1437     Вызывает COPY_TO_BUFFER(MemoryStream, PipelineInfo->pColorBlendState->pAttachments, sizeof(VkPipelineColorBlendAttachmentState)* ColorBlendState.attachmentCount)
1441 Если (pipelineCreateInfo.bHasVkPipelineDynamicStateCreateInfo)
1443   Объявляет — VkPipelineDynamicStateCreateInfo DynamicState = *PipelineInfo->pDynamicState;
1444   Вызывает check(DynamicState.pNext == nullptr)
1446   Записывает в DynamicState.pDynamicStates значение nullptr
1448   Вызывает COPY_TO_BUFFER(MemoryStream, &DynamicState, sizeof(VkPipelineDynamicStateCreateInfo))
1450   Если (DynamicState.dynamicStateCount > 0)
1452     Вызывает COPY_TO_BUFFER(MemoryStream, PipelineInfo->pDynamicState->pDynamicStates, sizeof(VkDynamicState) * DynamicState.dynamicStateCount)
1456 Объявляет — VkPipelineLayoutCreateInfo PipelineLayout;
1457 Вызывает FMemory::Memzero(PipelineLayout)
1459 Записывает в PipelineLayout.sType значение VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO
1460 Записывает в PipelineLayout.setLayoutCount значение GfxEntry->DescriptorSetLayoutBindings.Num()
1462 Вызывает COPY_TO_BUFFER(MemoryStream, &PipelineLayout, sizeof(VkPipelineLayoutCreateInfo))
1464 Цикл — for (uint32_t Idx = 0; Idx < GfxEntry->DescriptorSetLayoutBindings.Num(); ++Idx)
1466   Объявляет — uint32_t SetBindingsCount = GfxEntry->DescriptorSetLayoutBindings[Idx].Num();
1467   Вызывает COPY_TO_BUFFER(MemoryStream, &SetBindingsCount, sizeof(uint32_t))
1469   Перебор — for (auto DescriptorSetBinding : GfxEntry->DescriptorSetLayoutBindings[Idx])
1471     Объявляет — VkDescriptorSetLayoutBinding binding;
1472     Записывает в binding.descriptorType значение (VkDescriptorType)DescriptorSetBinding.DescriptorType
1473     Записывает в binding.binding значение DescriptorSetBinding.Binding
1474     Записывает в binding.stageFlags значение DescriptorSetBinding.StageFlags
1475     Записывает в binding.descriptorCount значение 1
1476     Записывает в binding.pImmutableSamplers значение 0
1478     Вызывает COPY_TO_BUFFER(MemoryStream, &binding, sizeof(VkDescriptorSetLayoutBinding))
1483 Объявляет — bool bUseRenderPass2 = false;
1485 Записывает в bUseRenderPass2 значение Device->GetOptionalExtensions().HasKHRRenderPass2
1487 Вызывает COPY_TO_BUFFER(MemoryStream, &bUseRenderPass2, sizeof(bool))
1489 Ветка препроцессора — #if VULKAN_SUPPORTS_RENDERPASS2
1490   Если (bUseRenderPass2)
1492     Объявляет — FVulkanRenderPassBuilder<FVulkanSubpassDescription<VkSubpassDescription2>, FVulkanSubpassDependency<VkSubpassDependency2>, FVulkanAttachmentReference<VkAttachmentReference2>, FVulkanAttachmentDescription<VkAttachmentDescription2>, FVulkanRenderPassCreateInfo<VkRenderPassCreateInfo2>> Creator(*Device);
1494     Вызывает Creator.BuildCreateInfo(*RTLayout)
1496     Объявляет — FVulkanRenderPassCreateInfo<VkRenderPassCreateInfo2>& CreateInfo = Creator.GetCreateInfo();
1498     Объявляет — VkRenderPassCreateInfo2 RenderPassCreateInfo;
1499     Вызывает FMemory::Memzero(RenderPassCreateInfo)
1501     Записывает в RenderPassCreateInfo.sType значение CreateInfo.sType
1502     Записывает в RenderPassCreateInfo.flags значение CreateInfo.flags
1503     Записывает в RenderPassCreateInfo.attachmentCount значение CreateInfo.attachmentCount
1504     Записывает в RenderPassCreateInfo.subpassCount значение CreateInfo.subpassCount
1505     Записывает в RenderPassCreateInfo.dependencyCount значение CreateInfo.dependencyCount
1506     Записывает в RenderPassCreateInfo.correlatedViewMaskCount значение CreateInfo.correlatedViewMaskCount
1508     Вызывает COPY_TO_BUFFER(MemoryStream, &RenderPassCreateInfo, sizeof(VkRenderPassCreateInfo2))
1511     Объявляет — bool bHasCreateInfoNext = RenderPassCreateInfo.pNext != nullptr;
1512     Вызывает COPY_TO_BUFFER(MemoryStream, &bHasCreateInfoNext, sizeof(bool))
1514     Если (bHasCreateInfoNext)
1516       Объявляет — VkStructureType NextType = *(VkStructureType*)RenderPassCreateInfo.pNext;
1517       Вызывает check(NextType == VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT)
1519       Объявляет — VkRenderPassFragmentDensityMapCreateInfoEXT* FragmentDensityMap = (VkRenderPassFragmentDensityMapCreateInfoEXT*)RenderPassCreateInfo.pNext;
1520       Вызывает COPY_TO_BUFFER(MemoryStream, FragmentDensityMap, sizeof(VkRenderPassFragmentDensityMapCreateInfoEXT))
1522       Вызывает check(FragmentDensityMap->pNext == nullptr)
1525     Если (RenderPassCreateInfo.attachmentCount > 0)
1527       Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pAttachments, sizeof(VkAttachmentDescription2) * RenderPassCreateInfo.attachmentCount)
1529       Цикл — for (uint32_t AttachmentIndex = 0; AttachmentIndex < RenderPassCreateInfo.attachmentCount; ++AttachmentIndex)
1531         Вызывает HandleAttachmentDescriptionPNext(CreateInfo.pAttachments[AttachmentIndex], MemoryStream)
1535     Если (RenderPassCreateInfo.dependencyCount > 0)
1537       Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pDependencies, sizeof(VkSubpassDependency2) * RenderPassCreateInfo.dependencyCount)
1540     Цикл — for (uint32_t Idx = 0; Idx < RenderPassCreateInfo.subpassCount; ++Idx)
1542       Объявляет — VkSubpassDescription2 SubpassDescription = CreateInfo.pSubpasses[Idx];
1543       Записывает в SubpassDescription.pColorAttachments значение nullptr
1544       Записывает в SubpassDescription.pDepthStencilAttachment значение nullptr
1545       Записывает в SubpassDescription.pPreserveAttachments значение nullptr
1546       Записывает в SubpassDescription.pInputAttachments значение nullptr
1547       Записывает в SubpassDescription.pResolveAttachments значение nullptr
1549       Вызывает COPY_TO_BUFFER(MemoryStream, &SubpassDescription, sizeof(VkSubpassDescription2))
1551       Вызывает HandleSubpassDescriptionPNext(&SubpassDescription, MemoryStream)
1553       Если (SubpassDescription.colorAttachmentCount > 0)
1555         Цикл — for (uint32_t n = 0; n < SubpassDescription.colorAttachmentCount; ++n)
1557           Вызывает check(CreateInfo.pSubpasses[Idx].pColorAttachments[n].pNext == nullptr)
1559         Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pColorAttachments, sizeof(VkAttachmentReference2) * SubpassDescription.colorAttachmentCount)
1562       Если (SubpassDescription.inputAttachmentCount > 0)
1564         Цикл — for (uint32_t n = 0; n < SubpassDescription.inputAttachmentCount; ++n)
1566           Вызывает check(CreateInfo.pSubpasses[Idx].pInputAttachments[n].pNext == nullptr)
1568         Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pInputAttachments, sizeof(VkAttachmentReference2) * SubpassDescription.inputAttachmentCount)
1571       Объявляет — bool bHasResolveAttachment = CreateInfo.pSubpasses[Idx].pResolveAttachments != nullptr;
1572       Вызывает COPY_TO_BUFFER(MemoryStream, &bHasResolveAttachment, sizeof(bool))
1574       Если (bHasResolveAttachment)
1576         Если (SubpassDescription.colorAttachmentCount > 0)
1578           Цикл — for (uint32_t n = 0; n < SubpassDescription.colorAttachmentCount; ++n)
1580             Вызывает check(CreateInfo.pSubpasses[Idx].pResolveAttachments[n].pNext == nullptr)
1582           Вызывает check(CreateInfo.pSubpasses[Idx].pResolveAttachments == nullptr)
1583           Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pResolveAttachments, sizeof(VkAttachmentReference2)* SubpassDescription.colorAttachmentCount)
1587       Объявляет — bool bHasDepthStencilAttachment = CreateInfo.pSubpasses[Idx].pDepthStencilAttachment != nullptr;
1588       Вызывает COPY_TO_BUFFER(MemoryStream, &bHasDepthStencilAttachment, sizeof(bool))
1590       Если (bHasDepthStencilAttachment)
1592         Вызывает HandleDepthStencilAttachmentPNext(CreateInfo.pSubpasses[Idx].pDepthStencilAttachment, MemoryStream)
1593         Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pDepthStencilAttachment, sizeof(VkAttachmentReference2))
1597     Если (RenderPassCreateInfo.correlatedViewMaskCount > 0)
1599       Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pCorrelatedViewMasks, sizeof(uint32_t) * RenderPassCreateInfo.correlatedViewMaskCount)
1602   Фрагмент с неоднозначным синтаксисом — else
1605 Объявляет — FVulkanRenderPassBuilder<FVulkanSubpassDescription<VkSubpassDescription>, FVulkanSubpassDependency<VkSubpassDependency>, FVulkanAttachmentReference<VkAttachmentReference>, FVulkanAttachmentDescription<VkAttachmentDescription>, FVulkanRenderPassCreateInfo<VkRenderPassCreateInfo>> Creator(*Device);
1607 Вызывает Creator.BuildCreateInfo(*RTLayout)
1609 Объявляет — FVulkanRenderPassCreateInfo<VkRenderPassCreateInfo>& CreateInfo = Creator.GetCreateInfo();
1611 Объявляет — VkRenderPassCreateInfo RenderPassCreateInfo;
1612 Вызывает FMemory::Memzero(RenderPassCreateInfo)
1614 Записывает в RenderPassCreateInfo.sType значение CreateInfo.sType
1615 Записывает в RenderPassCreateInfo.flags значение CreateInfo.flags
1616 Записывает в RenderPassCreateInfo.attachmentCount значение CreateInfo.attachmentCount
1617 Записывает в RenderPassCreateInfo.subpassCount значение CreateInfo.subpassCount
1618 Записывает в RenderPassCreateInfo.dependencyCount значение CreateInfo.dependencyCount
1620 Вызывает COPY_TO_BUFFER(MemoryStream, &RenderPassCreateInfo, sizeof(VkRenderPassCreateInfo))
1622 Объявляет — bool bHasCreateInfoNext = RenderPassCreateInfo.pNext != nullptr;
1623 Вызывает COPY_TO_BUFFER(MemoryStream, &bHasCreateInfoNext, sizeof(bool))
1625 Если (bHasCreateInfoNext)
1627   Объявляет — VkStructureType NextType = *(VkStructureType*)RenderPassCreateInfo.pNext;
1628   Вызывает check(NextType == VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT)
1630   Объявляет — VkRenderPassFragmentDensityMapCreateInfoEXT* FragmentDensityMap = (VkRenderPassFragmentDensityMapCreateInfoEXT*)RenderPassCreateInfo.pNext;
1631   Вызывает COPY_TO_BUFFER(MemoryStream, FragmentDensityMap, sizeof(VkRenderPassFragmentDensityMapCreateInfoEXT))
1633   Вызывает check(FragmentDensityMap->pNext == nullptr)
1637 Если (RenderPassCreateInfo.attachmentCount > 0)
1639   Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pAttachments, sizeof(VkAttachmentDescription) * RenderPassCreateInfo.attachmentCount)
1642 Если (RenderPassCreateInfo.dependencyCount > 0)
1644   Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pDependencies, sizeof(VkSubpassDependency) * RenderPassCreateInfo.dependencyCount)
1647 Цикл — for (uint32_t Idx = 0; Idx < RenderPassCreateInfo.subpassCount; ++Idx)
1649   Объявляет — VkSubpassDescription SubpassDescription = CreateInfo.pSubpasses[Idx];
1650   Записывает в SubpassDescription.pColorAttachments значение nullptr
1651   Записывает в SubpassDescription.pDepthStencilAttachment значение nullptr
1652   Записывает в SubpassDescription.pPreserveAttachments значение nullptr
1653   Записывает в SubpassDescription.pInputAttachments значение nullptr
1654   Записывает в SubpassDescription.pResolveAttachments значение nullptr
1656   Вызывает COPY_TO_BUFFER(MemoryStream, &SubpassDescription, sizeof(VkSubpassDescription))
1658   Если (SubpassDescription.colorAttachmentCount > 0)
1660     Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pColorAttachments, sizeof(VkAttachmentReference) * SubpassDescription.colorAttachmentCount)
1663   Если (SubpassDescription.inputAttachmentCount > 0)
1665     Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pInputAttachments, sizeof(VkAttachmentReference) * SubpassDescription.inputAttachmentCount)
1668   Объявляет — bool bHasResolveAttachment = CreateInfo.pSubpasses[Idx].pResolveAttachments != nullptr;
1669   Вызывает COPY_TO_BUFFER(MemoryStream, &bHasResolveAttachment, sizeof(bool))
1671   Если (bHasResolveAttachment)
1673     Если (SubpassDescription.colorAttachmentCount > 0)
1675       Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pResolveAttachments, sizeof(VkAttachmentReference)* SubpassDescription.colorAttachmentCount)
1679   Объявляет — bool bHasDepthStencilAttachment = CreateInfo.pSubpasses[Idx].pDepthStencilAttachment != nullptr;
1680   Вызывает COPY_TO_BUFFER(MemoryStream, &bHasDepthStencilAttachment, sizeof(bool))
1682   Если (bHasDepthStencilAttachment)
1684     Вызывает COPY_TO_BUFFER(MemoryStream, CreateInfo.pSubpasses[Idx].pDepthStencilAttachment, sizeof(VkAttachmentReference))
```

<a id="sym-1596599"></a>

## FVKRemoteProgramCompileJNI::Init

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1723 · function

```
void FVKRemoteProgramCompileJNI::Init(JNIEnv * Env)
```

AST · строки 1723–1776

```
1733 Если (PSOServiceAccessor)
1735   Завершает вызов без значения
1738 Вызывает check(PSOServiceAccessor == 0)
1739 Записывает в PSOServiceAccessor значение AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/psoservices/PSOProgramServiceAccessor")
1740 Вызывает CHECK_JNI_EXCEPTIONS(Env)
1741 Если (PSOServiceAccessor)
1743   Записывает в DispatchPSOCompile значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_VKPSOGFXCompile", "([BJ[B[B[B[BZ)Lcom/epicgames/unreal/psoservices/PSOProgramServiceAccessor$JNIProgramLinkResponse;", false)
1744   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1745   Записывает в DispatchPSOCompileShm значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_VKPSOGFXCompileShm", "([BJIJJJJZ)Lcom/epicgames/unreal/psoservices/PSOProgramServiceAccessor$JNIProgramLinkResponse;", false)
1746   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1747   Записывает в StartRemoteProgramLink значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_StartRemoteProgramLink", "(IZZ)Z", false)
1748   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1749   Записывает в HaveServicesFailed значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_HaveServicesFailed", "()Z", false)
1750   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1751   Записывает в AreProgramServicesReady значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_AreProgramServicesReady", "()Z", false)
1752   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1753   Записывает в StopRemoteProgramLink значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_StopRemoteProgramLink", "()V", false)
1754   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1755   Записывает в SetProgramInitDataRetainLimit значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_SetProgramInitDataRetainLimit", "(I)V", false)
1756   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1757   Записывает в GetRetainedProgramInitDataPath значение FJavaWrapper::FindStaticMethod(Env, PSOServiceAccessor, "AndroidThunkJava_GetRetainedProgramInitDataPath", "()Ljava/lang/String;", false)
1758   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1759   Записывает в ProgramResponseClass значение AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/psoservices/PSOProgramServiceAccessor$JNIProgramLinkResponse")
1760   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1761   Записывает в ProgramResponse_SuccessField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "bCompileSuccess", "Z", true)
1762   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1763   Записывает в ProgramResponse_CompiledBinaryField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "CompiledProgram", "[B", true)
1764   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1765   Записывает в ProgramResponse_ErrorField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "ErrorMessage", "Ljava/lang/String;", true)
1766   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1767   Записывает в ProgramResponse_SHMOutputHandleField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "SHMOutputHandle", "I", true)
1768   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1769   Записывает в ProgramResponse_CompilationDurationField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "CompilationDuration", "F", true)
1770   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1773 Записывает в bAllFound значение PSOServiceAccessor && DispatchPSOCompile && DispatchPSOCompileShm && StartRemoteProgramLink && HaveServicesFailed && AreProgramServicesReady && StopRemoteProgramLink && SetProgramInitDataRetainLimit && GetRetainedProgramInitDataPath && ProgramResponseClass && ProgramResponse_SuccessField && ProgramResponse_CompiledBinaryField && ProgramResponse_ErrorField && ProgramResponse_SHMOutputHandleField && ProgramResponse_CompilationDurationField
1775 Вызывает UE_CLOGF(!bAllFound, LogRHI, Fatal, "Failed to find JNI Vulkan remote program compiler.")
```

<a id="sym-1596600"></a>

## AreAndroidVulkanRemoteCompileServicesAvailable

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1779 · function

```
bool AreAndroidVulkanRemoteCompileServicesAvailable()
```

AST · строки 1779–1795

```
1781 Объявляет — static int RemoteCompileService = -1;
1782 Если (RemoteCompileService == -1)
1784   Объявляет — const FString* ConfigRulesDisableProgramCompileServices = FAndroidMisc::GetConfigRulesVariable(TEXT("DisableProgramCompileServices"));
1785   Объявляет — bool bConfigRulesDisableProgramCompileServices = ConfigRulesDisableProgramCompileServices && ConfigRulesDisableProgramCompileServices->Equals("true", ESearchCase::IgnoreCase);
1786   Объявляет — static const auto CVarProgramLRU = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Vulkan.EnablePipelineLRUCache"));
1787   Объявляет — static const auto CVarNumRemoteProgramCompileServices = IConsoleManager::Get().FindConsoleVariable(TEXT("Android.Vulkan.NumRemoteProgramCompileServices"));
1789   Записывает в RemoteCompileService значение !bConfigRulesDisableProgramCompileServices && VKRemoteProgramCompileJNI.bAllFound && (CVarProgramLRU->GetInt() != 0) && (CVarNumRemoteProgramCompileServices->GetInt() > 0)
1790   Вызывает FGenericCrashContext::SetEngineData(TEXT("Android.PSOService"), RemoteCompileService == 0 ? TEXT("disabled") : TEXT("enabled"))
1792   Вызывает UE_LOGF(LogRHI, Log, "External PSO compilers = %ls", RemoteCompileService == 0 ? TEXT("disabled") : TEXT("enabled"))
1794 Возвращает RemoteCompileService
```

<a id="sym-1596601"></a>

## FVulkanAndroidPlatform::AreRemoteCompileServicesActive

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1797 · function

```
bool FVulkanAndroidPlatform::AreRemoteCompileServicesActive()
```

AST · строки 1797–1824

```
1802 Если (AndroidVulkanService::GRemoteCompileServicesStarted && AreAndroidVulkanRemoteCompileServicesAvailable())
1804   Если (!AndroidVulkanService::GRemoteCompileServicesActive)
1806     Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1807     Записывает в AndroidVulkanService::GRemoteCompileServicesActive значение (bool)Env->CallStaticBooleanMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.AreProgramServicesReady)
1808     Если (!AndroidVulkanService::GRemoteCompileServicesActive)
1810       Если ((bool)Env->CallStaticBooleanMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.HaveServicesFailed))
1812         Вызывает UE_LOGF(LogRHI, Error, "Remote compile services failed to start.")
1813         Вызывает StopRemoteCompileServices()
1816     Иначе
1818       Вызывает UE_LOGF(LogRHI, Log, "Remote compile services are active.")
1821   Возвращает AndroidVulkanService::GRemoteCompileServicesActive
1823 Возвращает false
```

<a id="sym-1596602"></a>

## AndroidVulkan::PSOCapture::OnCrashDumpPSOHistoryInfo

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1844 · function

```
void AndroidVulkan::PSOCapture::OnCrashDumpPSOHistoryInfo(FCrashContextExtendedWriter & Writer)
```

AST · строки 1844–1859

```
1846 Если (GPSOInitHistoryLimit > 0 && FVulkanAndroidPlatform::AreRemoteCompileServicesActive())
1848   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("OnCrashDumpPSOHistoryInfo"))
1849   Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectory(*PSOCrashHistoryDir, [&Writer](const TCHAR* Pathname, bool bIsDirectory) { if(!bIsDirectory) { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("OnCrashDumpPSOHistoryInfo: %s -> %s"), Pathname, *FPaths::GetCleanFilename(Pathname)); Writer.MoveFile(Pathname); } return true; })
```

<a id="sym-1596603"></a>

## AndroidVulkan::PSOCapture::OnCrashDumpPSOHistoryInfo::__anon00cb233d0e02

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1850 · function

```
AndroidVulkan::PSOCapture::OnCrashDumpPSOHistoryInfo::__anon00cb233d0e02(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 1850–1857

```
1849 Захват лямбды — [&Writer]
1851 Если (!bIsDirectory)
1853   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("OnCrashDumpPSOHistoryInfo: %s -> %s"), Pathname, *FPaths::GetCleanFilename(Pathname))
1854   Вызывает Writer.MoveFile(Pathname)
1856 Возвращает true
```

<a id="sym-1596604"></a>

## AndroidVulkan::PSOCapture::InitCrashDataCapture

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1861 · function

```
void AndroidVulkan::PSOCapture::InitCrashDataCapture()
```

AST · строки 1861–1876

```
1863 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
1864   Вызывает UE_LOGF(LogRHI, Log, "Retaining remote compile services history, limit = %d", AndroidVulkan::PSOCapture::GPSOInitHistoryLimit)
1866   Если (AndroidVulkan::PSOCapture::GPSOInitHistoryLimit > 0)
1868     Вызывает check(IsInRenderingThread())
1869     Вызывает check(PSOCrashHistoryDir.IsEmpty())
1870     Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1871     Вызывает Env->CallStaticVoidMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.SetProgramInitDataRetainLimit, (jint)AndroidVulkan::PSOCapture::GPSOInitHistoryLimit)
1872     Записывает в PSOCrashHistoryDir значение FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->CallStaticObjectMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.GetRetainedProgramInitDataPath))
1873     Вызывает CHECK_JNI_EXCEPTIONS(Env)
```

<a id="sym-1596605"></a>

## FVulkanAndroidPlatform::OnCreatePipelineCrash

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1881 · function

```
void FVulkanAndroidPlatform::OnCreatePipelineCrash(FCrashContextExtendedWriter & Writer,TConstArrayView<FVulkanShader * > Shaders,TStringView<TCHAR> ExtraInfo,bool bIsPrecache)
```

AST · строки 1881–1896

```
1883 Если (bIsPrecache)
1887   Объявляет — static std::atomic_bool bDoneOnce = false;
1888   Если (bDoneOnce.exchange(true) == false)
1890     Вызывает AndroidVulkan::PSOCapture::OnCrashDumpPSOHistoryInfo(Writer)
1895 Вызывает FVulkanGenericPlatform::OnCreatePipelineCrash(Writer, Shaders, ExtraInfo, bIsPrecache)
```

<a id="sym-1596606"></a>

## FVulkanAndroidPlatform::StartRemoteCompileServices

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1899 · function

```
bool FVulkanAndroidPlatform::StartRemoteCompileServices(int NumServices)
```

AST · строки 1899–1913

```
1901 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1903 Вызывает VKRemoteProgramCompileJNI.Init(Env)
1905 Если (Env && AreAndroidVulkanRemoteCompileServicesAvailable() && !AndroidVulkanService::GRemoteCompileServicesStarted)
1907   Записывает в AndroidVulkanService::GRemoteCompileServicesStarted значение (bool)Env->CallStaticBooleanMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.StartRemoteProgramLink, (jint)NumServices, /*bUseRobustEGLContext*/(jboolean)false, /*bUseVulkan*/(jboolean)true)
1909   Вызывает AndroidVulkan::PSOCapture::InitCrashDataCapture()
1912 Возвращает AndroidVulkanService::GRemoteCompileServicesStarted
```

<a id="sym-1596607"></a>

## FVulkanAndroidPlatform::StopRemoteCompileServices

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1915 · function

```
void FVulkanAndroidPlatform::StopRemoteCompileServices()
```

AST · строки 1915–1929

```
1917 Объявляет — bool bExpected = true;
1918 Если (AndroidVulkanService::GRemoteCompileServicesStarted.compare_exchange_strong(bExpected, false) )
1920   Вызывает UE_LOGF(LogVulkanRHI, Log, "Stopping Remote Compile Services")
1921   Записывает в AndroidVulkanService::GRemoteCompileServicesActive значение false
1922   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1924   Если (Env && ensure(AreAndroidVulkanRemoteCompileServicesAvailable()))
1926     Вызывает Env->CallStaticVoidMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.StopRemoteProgramLink)
```

<a id="sym-1596608"></a>

## FVulkanAndroidPlatform::GetCompiledPSOCacheTopFolderPath

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1931 · function

```
FString FVulkanAndroidPlatform::GetCompiledPSOCacheTopFolderPath()
```

AST · строки 1931–1939

```
1933 Ветка препроцессора — #if USE_ANDROID_FILE
1934   Объявляет — extern FString GExternalFilePath;
1935   Возвращает GExternalFilePath / TEXT("VulkanProgramBinaryCache")
1936   Ветка препроцессора — #else
1937     Возвращает FVulkanGenericPlatform::GetCompiledPSOCacheTopFolderPath()
```

<a id="sym-1596609"></a>

## FVulkanAndroidPlatform::PrecompilePSO

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1941 · function

```
VkPipelineCache FVulkanAndroidPlatform::PrecompilePSO(FVulkanDevice * Device,const TArrayView<const uint8> ContextData,const TArrayView<const uint8> OptionalPSOCacheData,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,const VkGraphicsPipelineCreateInfo * PipelineInfo,const FGfxPipelineDesc * GfxEntry,const FVulkanRenderTargetLayout * RTLayout,TArrayView<const uint32_t> VS,TArrayView<const uint32_t> PS,size_t & AfterSize,FString * FailureMessageOUT)
```

AST с фрагментами · строки 1941–2122

```
1955 Если (!ensure(AreRemoteCompileServicesActive()))
1957   Возвращает VK_NULL_HANDLE
1959 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanAndroid_PrecompilePSO)
1961 Объявляет — auto SetFailureMessage = [FailureMessageOUT](FString&& Msg) { if (FailureMessageOUT) { *FailureMessageOUT = Msg; }};
1963 Объявляет — VkPipelineCache ReturnPipelineCache = VK_NULL_HANDLE;
1964 Объявляет — FPlatformDynamicRHI::FPSOServicePriInfo PriorityInfo(PSOCompileType);
1968 Объявляет — TArray<char> MemoryStream;
1969 Вызывает PipelineToBinary(Device, PipelineInfo, GfxEntry, RTLayout, MemoryStream)
1971 Объявляет — bool bResult = false;
1972 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1973 Объявляет — FString ErrorMessage;
1975 Если (Env && ensure(VKRemoteProgramCompileJNI.bAllFound))
1978   Объявляет — auto ArrayByteSize = [](const auto& ArrayToSize) {return ArrayToSize.GetTypeSize() * ArrayToSize.Num(); };
1980   Объявляет — const uint64 VSSize = ArrayByteSize(VS);
1981   Объявляет — const uint64 PSSize = ArrayByteSize(PS);
1982   Объявляет — const uint64 PSOParamsSize = ArrayByteSize(MemoryStream);
1983   Объявляет — const uint64 PreSuppliedCacheSize = ArrayByteSize(OptionalPSOCacheData);
1984   Объявляет — const uint64 TotalOutputSize = VSSize + PSSize + PSOParamsSize + PreSuppliedCacheSize;
1986   Объявляет — auto ContextJavaArray = NewScopedJavaObject(Env, Env->NewByteArray(ContextData.Num()));
1987   Вызывает Env->SetByteArrayRegion(*ContextJavaArray, 0, ContextData.Num(), reinterpret_cast<const jbyte*>(ContextData.GetData()))
1988   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1991   Объявляет — FScopedJavaObject<_jobject*> ProgramResponseObj;
1993   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanAndroid_PrecompilePSO1)
1995   Объявляет — const uint64 TotalSHMSize = TotalOutputSize;
1996   Объявляет — const uint64 TotalSHMSizeAligned = Align(TotalSHMSize, FPlatformMemory::GetConstants().PageSize);
1997   Объявляет — int SharedMemFD = ASharedMemory_create("", TotalSHMSizeAligned);
1998   Если (ensure(SharedMemFD > -1))
2001     Объявляет — size_t memSize = ASharedMemory_getSize(SharedMemFD);
2002     Объявляет — char* SharedBuffer = (char*)mmap(NULL, memSize, PROT_READ | PROT_WRITE, MAP_SHARED, SharedMemFD, 0);
2003     Если (ensure(SharedBuffer))
2005       Объявляет — char* AppendPtr = SharedBuffer;
2006       Объявляет — auto AppendBuffer = [&AppendPtr,&SharedBuffer,&TotalSHMSize](const auto& AppendMe) { const size_t NumBytes = AppendMe.Num() * AppendMe.GetTypeSize(); if( ensure(AppendPtr>=SharedBuffer && ((AppendPtr+NumBytes) <= (SharedBuffer+TotalSHMSize))) ) { FMemory::Memcpy(AppendPtr, (const char*)AppendMe.GetData(), NumBytes); AppendPtr += NumBytes; } };
2016       Вызывает AppendBuffer(VS)
2017       Вызывает AppendBuffer(PS)
2018       Вызывает AppendBuffer(MemoryStream)
2019       Вызывает AppendBuffer(OptionalPSOCacheData)
2022       Вызывает ASharedMemory_setProt(SharedMemFD, PROT_READ)
2025       Объявляет — bool bEnableTimeOuts = !FPlatformMisc::IsDebuggerPresent();
2027       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanAndroid_PrecompilePSOJAVA)
2028       Записывает в ProgramResponseObj значение NewScopedJavaObject(Env, Env->CallStaticObjectMethod(VKRemoteProgramCompileJNI.PSOServiceAccessor, VKRemoteProgramCompileJNI.DispatchPSOCompileShm, *ContextJavaArray, PriorityInfo.GetPriorityInfo(), SharedMemFD, VSSize, PSSize, PSOParamsSize, PreSuppliedCacheSize, bEnableTimeOuts))
2030       Вызывает CHECK_JNI_EXCEPTIONS(Env)
2031       Вызывает munmap(SharedBuffer, memSize)
2033     Иначе
2035       Вызывает UE_LOGF(LogRHI, Error, "Failed to alloc %lld bytes for external PSO compile: %d", TotalSHMSizeAligned, errno )
2040     Вызывает close(SharedMemFD)
2042   Иначе
2044     Вызывает UE_LOGF(LogRHI, Error, "Failed to alloc %lld bytes for external PSO compile: %d (%ls)", TotalSHMSizeAligned, errno, (errno == EMFILE) ? TEXT("too many open file descriptors") : TEXT("unknown") )
2052   Если (ProgramResponseObj)
2054     Объявляет — const bool bSucceeded = (bool)Env->GetBooleanField(*ProgramResponseObj, VKRemoteProgramCompileJNI.ProgramResponse_SuccessField);
2055     Если (bSucceeded)
2057       Объявляет — const int ProgramResultSharedHandle = Env->GetIntField(*ProgramResponseObj, VKRemoteProgramCompileJNI.ProgramResponse_SHMOutputHandleField);
2058       Объявляет — const float ProgramResultCompilationDuration = Env->GetFloatField(*ProgramResponseObj, VKRemoteProgramCompileJNI.ProgramResponse_CompilationDurationField);
2059       Вызывает AccumulatePSOMetrics(ProgramResultCompilationDuration)
2060       Если (ensure(ProgramResultSharedHandle > -1))
2062         Объявляет — const uint32 ResultMemSize = (uint32)ASharedMemory_getSize(ProgramResultSharedHandle);
2063         Объявляет — char* ResultSharedBuffer = (char*)mmap(NULL, ResultMemSize, PROT_READ, MAP_SHARED, ProgramResultSharedHandle, 0);
2064         Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT{ if (ResultSharedBuffer) { munmap(ResultSharedBuffer, ResultMemSize)
2064         Операция — ;
2064       Вызывает close(ProgramResultSharedHandle)
2064     Операция — ;
2065     Если (ensure(ResultSharedBuffer))
2068       Объявляет — const uint32 ResultSize = *(uint32*)ResultSharedBuffer;
2070       Если (ensure(ResultMemSize > 0))
2072         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanAndroid_PrecompilePSOCreateCache)
2073         Объявляет — VkPipelineCacheCreateInfo PipelineCacheCreateInfo;
2074         Вызывает memset(&PipelineCacheCreateInfo, 0, sizeof(VkPipelineCacheCreateInfo))
2075         Записывает в PipelineCacheCreateInfo.sType значение VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO
2076         Записывает в PipelineCacheCreateInfo.flags значение 0
2077         Записывает в PipelineCacheCreateInfo.pInitialData значение ResultSharedBuffer + sizeof(ResultMemSize)
2078         Записывает в PipelineCacheCreateInfo.initialDataSize значение ResultSize
2079         Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheCreateInfo, VULKAN_CPU_ALLOCATOR, &ReturnPipelineCache))
2080         Записывает в AfterSize значение ResultSize - OptionalPSOCacheData.Num()
2085 Иначе
2087   Если (AndroidVulkanService::bOneTimeErrorEncountered.exchange(true) == false)
2089     Вызывает FGenericCrashContext::SetEngineData(TEXT("Android.PSOService"), TEXT("ec"))
2092   Вызывает SetFailureMessage( FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->GetObjectField(*ProgramResponseObj, VKRemoteProgramCompileJNI.ProgramResponse_ErrorField)))
```

<a id="sym-1596610"></a>

## FVulkanAndroidPlatform::PrecompilePSO::__anon00cb233d0f02

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1961 · function

```
FVulkanAndroidPlatform::PrecompilePSO::__anon00cb233d0f02(FString&& Msg)
```

Лямбда AST · строки 1961–1961

```
1961 Захват лямбды — [FailureMessageOUT]
1961 Если (FailureMessageOUT)
1961   Записывает в *FailureMessageOUT значение Msg
```

<a id="sym-1596611"></a>

## FVulkanAndroidPlatform::PrecompilePSO::__anon00cb233d1002

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 1978 · function

```
FVulkanAndroidPlatform::PrecompilePSO::__anon00cb233d1002(const auto& ArrayToSize)
```

Лямбда AST · строки 1978–1978

```
1978 Захват лямбды — []
1978 Возвращает ArrayToSize.GetTypeSize() * ArrayToSize.Num()
```

<a id="sym-1596612"></a>

## FVulkanAndroidPlatform::PrecompilePSO::__anon00cb233d1102

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2007 · function

```
FVulkanAndroidPlatform::PrecompilePSO::__anon00cb233d1102(const auto& AppendMe)
```

Лямбда AST · строки 2007–2014

```
2006 Захват лямбды — [&AppendPtr,&SharedBuffer,&TotalSHMSize]
2008 Объявляет — const size_t NumBytes = AppendMe.Num() * AppendMe.GetTypeSize();
2009 Если ( ensure(AppendPtr>=SharedBuffer && ((AppendPtr+NumBytes) <= (SharedBuffer+TotalSHMSize))) )
2011   Вызывает FMemory::Memcpy(AppendPtr, (const char*)AppendMe.GetData(), NumBytes)
2012   Обновляет AppendPtr операцией += с NumBytes
```

<a id="sym-1596613"></a>

## FAndroidVulkanFramePacer::Init

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2124 · function

```
void FAndroidVulkanFramePacer::Init()
```

AST · строки 2124–2140

```
2126 Ветка препроцессора — #if USE_ANDROID_VULKAN_SWAPPY
2127   Если (FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.GetValueOnAnyThread() != 0)
2129     Записывает в FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit значение true
2130     Объявляет — extern void LoadSwappy();
2131     Вызывает LoadSwappy()
2133   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2134     Вызывает FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* InVariable) { UE_LOGF(LogRHI, Warning, "In Vulkan mode, changing a.UseSwappyForFramePacing after the RHI is initialized has no effect. Swappy is %ls.", FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit ? TEXT("Enabledd") : TEXT("Disabled")); }))
```

<a id="sym-1596614"></a>

## FAndroidVulkanFramePacer::Init::__anon00cb233d1202

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2135 · function

```
FAndroidVulkanFramePacer::Init::__anon00cb233d1202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 2135–2137

```
2134 Захват лямбды — []
2136 Вызывает UE_LOGF(LogRHI, Warning, "In Vulkan mode, changing a.UseSwappyForFramePacing after the RHI is initialized has no effect. Swappy is %ls.", FVulkanAndroidPlatform::bSwappyEnabledAtRHIInit ? TEXT("Enabledd") : TEXT("Disabled"))
```

<a id="sym-1596615"></a>

## FAndroidVulkanFramePacer::SupportsFramePace

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2142 · function

```
bool FAndroidVulkanFramePacer::SupportsFramePace(int32 QueryFramePace)
```

AST · строки 2142–2146

```
2144 Объявляет — int32 TempRefreshRate, TempSyncInterval;
2145 Возвращает SupportsFramePaceInternal(QueryFramePace, TempRefreshRate, TempSyncInterval)
```

<a id="sym-1596616"></a>

## FVulkanAndroidPlatform::PostInitGPU

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2148 · function

```
void FVulkanAndroidPlatform::PostInitGPU(const FVulkanDevice & InDevice)
```

AST · строки 2148–2167

```
2150 Вызывает SetupImageMemoryRequirementWorkaround(InDevice)
2151 Вызывает SetupRequiresDepthStencilFullWriteWorkaround(InDevice)
2152 Вызывает SetupRequiresMergedDepthStencilLayoutWorkaround(InDevice)
2156 Записывает в GRHIGlobals.SupportsTexture3DAnisotropicFiltering значение false
2159 Объявляет — static const auto CVarChunkedPSOCache = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Vulkan.UseChunkedPSOCache"));
2160 Объявляет — static const auto CVarNumRemoteProgramCompileServices = IConsoleManager::Get().FindConsoleVariable(TEXT("Android.Vulkan.NumRemoteProgramCompileServices"));
2161 Объявляет — static const auto CVarPSOPrecaching = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PSOPrecaching"));
2162 Объявляет — static const auto CVarVulkanPSOPrecaching = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Vulkan.AllowPSOPrecaching"));
2163 Если (CVarNumRemoteProgramCompileServices->GetInt() && CVarChunkedPSOCache->GetInt() && CVarPSOPrecaching->GetInt() && CVarVulkanPSOPrecaching->GetInt())
2165   Вызывает FVulkanAndroidPlatform::StartRemoteCompileServices(CVarNumRemoteProgramCompileServices->GetInt())
```

<a id="sym-1596617"></a>

## FVulkanAndroidPlatform::SetupImageMemoryRequirementWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2175 · function

```
void FVulkanAndroidPlatform::SetupImageMemoryRequirementWorkaround(const FVulkanDevice & InDevice)
```

AST · строки 2175–2284

```
2177 Записывает в AFBCWorkaroundOption значение 0
2178 Записывает в ASTCWorkaroundOption значение 0
2180 Объявляет — VkImageCreateInfo ImageCreateInfo;
2181 Вызывает ZeroVulkanStruct(ImageCreateInfo, VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO)
2182 Записывает в ImageCreateInfo.imageType значение VK_IMAGE_TYPE_2D
2183 Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_1_BIT
2184 Записывает в ImageCreateInfo.format значение VK_FORMAT_B8G8R8A8_UNORM
2185 Записывает в ImageCreateInfo.tiling значение VK_IMAGE_TILING_OPTIMAL
2186 Записывает в ImageCreateInfo.arrayLayers значение 1
2187 Записывает в ImageCreateInfo.extent значение {128, 128, 1}
2188 Записывает в ImageCreateInfo.mipLevels значение 8
2189 Записывает в ImageCreateInfo.flags значение 0
2190 Записывает в ImageCreateInfo.usage значение VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_SAMPLED_BIT
2191 Записывает в ImageCreateInfo.sharingMode значение VK_SHARING_MODE_EXCLUSIVE
2192 Записывает в ImageCreateInfo.queueFamilyIndexCount значение 0
2193 Записывает в ImageCreateInfo.pQueueFamilyIndices значение nullptr
2194 Записывает в ImageCreateInfo.initialLayout значение VK_IMAGE_LAYOUT_UNDEFINED
2198 Объявляет — const VkFormatFeatureFlags FormatFlags = InDevice.GetFormatProperties(VK_FORMAT_B8G8R8A8_UNORM).optimalTilingFeatures;
2200 Объявляет — VkImage Image0;
2201 Объявляет — VkMemoryRequirements Image0Mem;
2202 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &Image0))
2203 Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), Image0, &Image0Mem)
2204 Вызывает VulkanRHI::vkDestroyImage(InDevice.GetHandle(), Image0, VULKAN_CPU_ALLOCATOR)
2206 Объявляет — VkImage ImageMutable;
2207 Объявляет — VkMemoryRequirements ImageMutableMem;
2208 Записывает в ImageCreateInfo.flags значение VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT
2209 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &ImageMutable))
2210 Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), ImageMutable, &ImageMutableMem)
2211 Вызывает VulkanRHI::vkDestroyImage(InDevice.GetHandle(), ImageMutable, VULKAN_CPU_ALLOCATOR)
2213 Объявляет — VkImage ImageStorage;
2214 Объявляет — VkMemoryRequirements ImageStorageMem;
2215 Если ((FormatFlags & VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT) != 0)
2217   Обновляет ImageCreateInfo.usage операцией |= с VK_IMAGE_USAGE_STORAGE_BIT
2218   Записывает в ImageCreateInfo.flags значение 0
2220 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &ImageStorage))
2221 Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), ImageStorage, &ImageStorageMem)
2222 Вызывает VulkanRHI::vkDestroyImage(InDevice.GetHandle(), ImageStorage, VULKAN_CPU_ALLOCATOR)
2224 Объявляет — const float MEM_SIZE_THRESHOLD = 1.5f;
2225 Объявляет — const float IMAGE0_SIZE = (float)Image0Mem.size;
2227 Если (ImageMutableMem.size * MEM_SIZE_THRESHOLD < IMAGE0_SIZE)
2229   Записывает в AFBCWorkaroundOption значение 1
2231 Иначе
2231   Если (ImageStorageMem.size * MEM_SIZE_THRESHOLD < IMAGE0_SIZE)
2233     Записывает в AFBCWorkaroundOption значение 2
2236 Если (AFBCWorkaroundOption != 0)
2238   Вызывает UE_LOGF(LogRHI, Display, "Enabling workaround to reduce memory requirement for BGRA textures (%ls flag). 128x128 - 8 Mips BGRA texture: %llu KiB -> %llu KiB", AFBCWorkaroundOption == 1 ? TEXT("MUTABLE") : TEXT("STORAGE"), Image0Mem.size / 1024, AFBCWorkaroundOption == 1 ? ImageMutableMem.size / 1024 : ImageStorageMem.size / 1024 )
2247 Объявляет — VkFormatProperties formatProperties{};
2248 Вызывает VulkanRHI::vkGetPhysicalDeviceFormatProperties(InDevice.GetPhysicalHandle(), VK_FORMAT_ASTC_8x8_UNORM_BLOCK, &formatProperties)
2249 Если ((formatProperties.linearTilingFeatures & (VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT | VK_FORMAT_FEATURE_TRANSFER_DST_BIT)) == (VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT | VK_FORMAT_FEATURE_TRANSFER_DST_BIT))
2251   Записывает в ImageCreateInfo.flags значение 0
2252   Записывает в ImageCreateInfo.format значение VK_FORMAT_ASTC_8x8_UNORM_BLOCK
2253   Записывает в ImageCreateInfo.tiling значение VK_IMAGE_TILING_OPTIMAL
2254   Записывает в ImageCreateInfo.usage значение VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_SAMPLED_BIT
2256   Объявляет — VkImage ImageOptimal_ASTC;
2257   Объявляет — VkMemoryRequirements ImageOptimalMem_ASTC;
2258   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &ImageOptimal_ASTC))
2259   Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), ImageOptimal_ASTC, &ImageOptimalMem_ASTC)
2260   Вызывает VulkanRHI::vkDestroyImage(InDevice.GetHandle(), ImageOptimal_ASTC, VULKAN_CPU_ALLOCATOR)
2262   Записывает в ImageCreateInfo.tiling значение VK_IMAGE_TILING_LINEAR
2264   Объявляет — VkImage ImageLinear_ASTC;
2265   Объявляет — VkMemoryRequirements ImageLinearMem_ASTC;
2266   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &ImageLinear_ASTC))
2267   Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), ImageLinear_ASTC, &ImageLinearMem_ASTC)
2268   Вызывает VulkanRHI::vkDestroyImage(InDevice.GetHandle(), ImageLinear_ASTC, VULKAN_CPU_ALLOCATOR)
2271   Объявляет — const float MEM_SIZE_THRESHOLD = 2.0f;
2272   Объявляет — const float ImageOptimal_SIZE = (float)ImageOptimalMem_ASTC.size;
2274   Если (ImageLinearMem_ASTC.size * MEM_SIZE_THRESHOLD <= ImageOptimal_SIZE)
2276     Записывает в ASTCWorkaroundOption значение 1
2278     Вызывает UE_LOGF(LogRHI, Display, "Enabling workaround to reduce memory requirement for ASTC textures (VK_IMAGE_TILING_LINEAR). 128x128 - 8 Mips ASTC_8x8 texture: %llu KiB -> %llu KiB", ImageOptimalMem_ASTC.size / 1024, ImageLinearMem_ASTC.size / 1024 )
```

<a id="sym-1596618"></a>

## FVulkanAndroidPlatform::SetImageMemoryRequirementWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2286 · function

```
void FVulkanAndroidPlatform::SetImageMemoryRequirementWorkaround(VkImageCreateInfo & ImageCreateInfo)
```

AST · строки 2286–2311

```
2288 Если (AFBCWorkaroundOption != 0 && ImageCreateInfo.imageType == VK_IMAGE_TYPE_2D && ImageCreateInfo.format == VK_FORMAT_B8G8R8A8_UNORM && ImageCreateInfo.mipLevels >= 8)
2293   Если (AFBCWorkaroundOption == 1)
2295     Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT
2297   Иначе
2297     Если (AFBCWorkaroundOption == 2)
2299       Обновляет ImageCreateInfo.usage операцией |= с VK_IMAGE_USAGE_STORAGE_BIT
2304 Если (ASTCWorkaroundOption != 0 && ImageCreateInfo.imageType == VK_IMAGE_TYPE_2D && (ImageCreateInfo.format >= VK_FORMAT_ASTC_6x6_UNORM_BLOCK && ImageCreateInfo.format <= VK_FORMAT_ASTC_8x8_SRGB_BLOCK) && (ImageCreateInfo.mipLevels > 1 && ImageCreateInfo.extent.width <= 128 && ImageCreateInfo.extent.height <= 128))
2309   Записывает в ImageCreateInfo.tiling значение VK_IMAGE_TILING_LINEAR
```

<a id="sym-1596619"></a>

## FVulkanAndroidPlatform::GetVulkanProfileNameForFeatureLevel

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2313 · function

```
FString FVulkanAndroidPlatform::GetVulkanProfileNameForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bRaytracing)
```

AST · строки 2313–2322

```
2316 Объявляет — FString ProfileName = FVulkanGenericPlatform::GetVulkanProfileNameForFeatureLevel(FeatureLevel, false) + TEXT("_Android");
2317 Если (bRaytracing)
2319   Обновляет ProfileName операцией += с TEXT("_RT")
2321 Возвращает ProfileName
```

<a id="sym-1596620"></a>

## FVulkanAndroidPlatform::OnGPUCrash

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.cpp, строка 2324 · function

```
void FVulkanAndroidPlatform::OnGPUCrash(const TCHAR * Message)
```

AST · строки 2324–2329

```
2327 Вызывает GLog->Panic()
2328 Вызывает UE_LOGF(LogVulkanRHI, Fatal, "%ls", Message)
```

<a id="sym-1596621"></a>

## IsInAndroidEventThread

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 53 · prototype

```
bool IsInAndroidEventThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1596622"></a>

## FVulkanAndroidPlatformWindowContext::FVulkanAndroidPlatformWindowContext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 58 · function

```
FVulkanAndroidPlatformWindowContext::FVulkanAndroidPlatformWindowContext(void * InWindowHandle)
```

AST · строки 58–72

```
60 Записывает в AndroidWindow значение (FAndroidWindow*)InWindowHandle
62 Если (InWindowHandle)
64   Если (FAndroidMisc::UseNewWindowBehavior())
67     Вызывает check(IsInGameThread())
68     Записывает в WindowContainer значение AndroidWindow->GetANativeAccessor(false)
69     Записывает в NativeWindow значение WindowContainer.IsSet() ? WindowContainer->GetANativeWindow() : nullptr
```

<a id="sym-1596623"></a>

## FVulkanAndroidPlatformWindowContext::FVulkanAndroidPlatformWindowContext

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 74 · function

```
FVulkanAndroidPlatformWindowContext::FVulkanAndroidPlatformWindowContext(TOptional<FAndroidWindow::FNativeAccessor> WindowContainerIn)
```

AST · строки 74–86

```
77 Если (WindowContainerIn.IsSet())
79   Вызывает check(FAndroidMisc::UseNewWindowBehavior())
81   Вызывает check(IsInAndroidEventThread())
82   Записывает в WindowContainer значение MoveTemp(WindowContainerIn)
83   Записывает в NativeWindow значение WindowContainer->GetANativeWindow()
84   Записывает в AndroidWindow значение WindowContainer.GetValue().Get()
```

<a id="sym-1596624"></a>

## FVulkanAndroidPlatformWindowContext::CanCreateSwapchainOnDemand

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 90 · function

```
bool FVulkanAndroidPlatformWindowContext::CanCreateSwapchainOnDemand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1596625"></a>

## FVulkanAndroidPlatformWindowContext::IsValid

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 91 · function

```
bool FVulkanAndroidPlatformWindowContext::IsValid() const
```

AST · строки 91–94

```
93 Возвращает FAndroidMisc::UseNewWindowBehavior() ? GetANativeWindow() != nullptr : true
```

<a id="sym-1596626"></a>

## FVulkanAndroidPlatformWindowContext::GetANativeWindow

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 96 · function

```
ANativeWindow * FVulkanAndroidPlatformWindowContext::GetANativeWindow() const
```

AST · строки 96–99

```
98 Возвращает NativeWindow
```

<a id="sym-1596627"></a>

## FVulkanAndroidPlatformWindowContext::GetWindowHandle

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 101 · function

```
void * FVulkanAndroidPlatformWindowContext::GetWindowHandle() const
```

AST · строки 101–104

```
103 Возвращает AndroidWindow
```

<a id="sym-1596628"></a>

## FVulkanAndroidPlatformWindowContext::GetWindowId

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 107 · function

```
uint32 FVulkanAndroidPlatformWindowContext::GetWindowId() const
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-1596629"></a>

## FVulkanAndroidPlatform::LoadVulkanLibrary

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 120 · prototype

```
bool FVulkanAndroidPlatform::LoadVulkanLibrary()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596550)

<a id="sym-1596630"></a>

## FVulkanAndroidPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 121 · prototype

```
bool FVulkanAndroidPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596551)

<a id="sym-1596631"></a>

## FVulkanAndroidPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 122 · prototype

```
void FVulkanAndroidPlatform::FreeVulkanLibrary()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596552)

<a id="sym-1596632"></a>

## FVulkanAndroidPlatform::InitDevice

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 124 · prototype

```
void FVulkanAndroidPlatform::InitDevice(FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596553)

<a id="sym-1596633"></a>

## FVulkanAndroidPlatform::PostInitGPU

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 125 · prototype

```
void FVulkanAndroidPlatform::PostInitGPU(const FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596616)

<a id="sym-1596634"></a>

## FVulkanAndroidPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 127 · prototype

```
void FVulkanAndroidPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596557)

<a id="sym-1596635"></a>

## FVulkanAndroidPlatform::GetInstanceLayers

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 128 · prototype

```
void FVulkanAndroidPlatform::GetInstanceLayers(TArray<const ANSICHAR * > & OutLayers)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596558)

<a id="sym-1596636"></a>

## FVulkanAndroidPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 129 · prototype

```
void FVulkanAndroidPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596559)

<a id="sym-1596637"></a>

## FVulkanAndroidPlatform::GetDeviceLayers

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 130 · prototype

```
void FVulkanAndroidPlatform::GetDeviceLayers(TArray<const ANSICHAR * > & OutLayers)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596560)

<a id="sym-1596638"></a>

## FVulkanAndroidPlatform::NotifyFoundDeviceLayersAndExtensions

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 131 · prototype

```
void FVulkanAndroidPlatform::NotifyFoundDeviceLayersAndExtensions(VkPhysicalDevice PhysicalDevice,const TArray<const ANSICHAR * > & Layers,const TArray<const ANSICHAR * > & Extensions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596561)

<a id="sym-1596639"></a>

## FVulkanAndroidPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 133 · prototype

```
void FVulkanAndroidPlatform::CreateSurface(FVulkanPlatformWindowContext & WindowContext,VkInstance Instance,VkSurfaceKHR * OutSurface)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596556)

<a id="sym-1596640"></a>

## FVulkanAndroidPlatform::GetHardwareWindowHandle

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 135 · prototype

```
void * FVulkanAndroidPlatform::GetHardwareWindowHandle()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596554)

<a id="sym-1596641"></a>

## FVulkanAndroidPlatform::SupportsBCTextureFormats

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 137 · prototype

```
bool FVulkanAndroidPlatform::SupportsBCTextureFormats()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596555)

<a id="sym-1596642"></a>

## FVulkanAndroidPlatform::SupportsASTCTextureFormats

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 138 · function

```
bool FVulkanAndroidPlatform::SupportsASTCTextureFormats()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–138

```
138 Возвращает true
```

<a id="sym-1596643"></a>

## FVulkanAndroidPlatform::SupportsETC2TextureFormats

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 139 · function

```
bool FVulkanAndroidPlatform::SupportsETC2TextureFormats()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-1596644"></a>

## FVulkanAndroidPlatform::SupportsR16UnormTextureFormat

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 141 · function

```
bool FVulkanAndroidPlatform::SupportsR16UnormTextureFormat()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1596645"></a>

## FVulkanAndroidPlatform::SupportsQuerySurfaceProperties

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 143 · function

```
bool FVulkanAndroidPlatform::SupportsQuerySurfaceProperties()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-1596646"></a>

## FVulkanAndroidPlatform::SetupFeatureLevels

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 145 · function

```
void FVulkanAndroidPlatform::SetupFeatureLevels(TArrayView<EShaderPlatform> ShaderPlatformForFeatureLevel)
```

AST · строки 145–163

```
147 Если (RequiresMobileRenderer())
149   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
150   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_VULKAN_ES3_1_ANDROID
151   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
152   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_NumPlatforms
153   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_NumPlatforms
155 Иначе
157   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
158   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_VULKAN_ES3_1_ANDROID
159   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_VULKAN_SM5_ANDROID
160   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_VULKAN_SM5_ANDROID
161   Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_NumPlatforms
```

<a id="sym-1596647"></a>

## FVulkanAndroidPlatform::SupportsTimestampRenderQueries

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 165 · prototype

```
bool FVulkanAndroidPlatform::SupportsTimestampRenderQueries()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596563)

<a id="sym-1596648"></a>

## FVulkanAndroidPlatform::SupportsDynamicResolution

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 167 · prototype

```
bool FVulkanAndroidPlatform::SupportsDynamicResolution()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596564)

<a id="sym-1596649"></a>

## FVulkanAndroidPlatform::RequiresMobileRenderer

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 169 · function

```
bool FVulkanAndroidPlatform::RequiresMobileRenderer()
```

AST · строки 169–176

```
171 Ветка препроцессора — #if USE_STATIC_FEATURE_LEVEL_ENUMS
172   Возвращает (UE_ANDROID_STATIC_FEATURE_LEVEL == ERHIFeatureLevel::ES3_1)
173   Ветка препроцессора — #else
174     Возвращает !FAndroidMisc::ShouldUseDesktopVulkan()
```

<a id="sym-1596650"></a>

## FVulkanAndroidPlatform::GetFeatureLevel

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 178 · function

```
ERHIFeatureLevel::Type FVulkanAndroidPlatform::GetFeatureLevel(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST · строки 178–185

```
180 Ветка препроцессора — #if USE_STATIC_FEATURE_LEVEL_ENUMS
181   Возвращает UE_ANDROID_STATIC_FEATURE_LEVEL
182   Ветка препроцессора — #else
183     Возвращает FVulkanGenericPlatform::GetFeatureLevel(RequestedFeatureLevel)
```

<a id="sym-1596651"></a>

## FVulkanAndroidPlatform::SupportsVolumeTextureRendering

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 187 · function

```
bool FVulkanAndroidPlatform::SupportsVolumeTextureRendering()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–187

```
187 Возвращает false
```

<a id="sym-1596652"></a>

## FVulkanAndroidPlatform::OverridePlatformHandlers

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 189 · prototype

```
void FVulkanAndroidPlatform::OverridePlatformHandlers(bool bInit)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596579)

<a id="sym-1596653"></a>

## FVulkanAndroidPlatform::IsWaitingForWindowCreated

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 191 · prototype

```
bool FVulkanAndroidPlatform::IsWaitingForWindowCreated()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596572)

<a id="sym-1596654"></a>

## FVulkanAndroidPlatform::RequiresPresentLayoutFix

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 195 · function

```
bool FVulkanAndroidPlatform::RequiresPresentLayoutFix()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 195–195

```
195 Возвращает true
```

<a id="sym-1596655"></a>

## FVulkanAndroidPlatform::HasUnifiedMemory

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 198 · prototype

```
bool FVulkanAndroidPlatform::HasUnifiedMemory()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596583)

<a id="sym-1596656"></a>

## FVulkanAndroidPlatform::HasUnifiedMemory

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 200 · function

```
bool FVulkanAndroidPlatform::HasUnifiedMemory()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-1596657"></a>

## FVulkanAndroidPlatform::SupportParallelRenderingTasks

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 204 · function

```
bool FVulkanAndroidPlatform::SupportParallelRenderingTasks()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-1596658"></a>

## FVulkanAndroidPlatform::RequiresSwapchainGeneralInitialLayout

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 207 · function

```
bool FVulkanAndroidPlatform::RequiresSwapchainGeneralInitialLayout()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–207

```
207 Возвращает true
```

<a id="sym-1596659"></a>

## FVulkanAndroidPlatform::RequiresWaitingForFrameCompletionEvent

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 209 · function

```
bool FVulkanAndroidPlatform::RequiresWaitingForFrameCompletionEvent()
```

AST · строки 209–209

```
209 Возвращает bRequiresWaitingForFrameCompletionEvent
```

<a id="sym-1596660"></a>

## FVulkanAndroidPlatform::SupportsNullPixelShader

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 212 · function

```
bool FVulkanAndroidPlatform::SupportsNullPixelShader()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–212

```
212 Возвращает false
```

<a id="sym-1596661"></a>

## FVulkanAndroidPlatform::RequiresDepthStencilFullWrite

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 215 · function

```
bool FVulkanAndroidPlatform::RequiresDepthStencilFullWrite()
```

AST · строки 215–215

```
215 Возвращает bRequiresDepthStencilFullWrite
```

<a id="sym-1596662"></a>

## FVulkanAndroidPlatform::SetupRequiresDepthStencilFullWriteWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 216 · prototype

```
void FVulkanAndroidPlatform::SetupRequiresDepthStencilFullWriteWorkaround(const FVulkanDevice & Device)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596584)

<a id="sym-1596663"></a>

## FVulkanAndroidPlatform::RequiresMergedDepthStencilLayout

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 219 · function

```
bool FVulkanAndroidPlatform::RequiresMergedDepthStencilLayout()
```

AST · строки 219–219

```
219 Возвращает bRequiresMergedRenderPassDepthStencilLayout
```

<a id="sym-1596664"></a>

## FVulkanAndroidPlatform::SetupRequiresMergedDepthStencilLayoutWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 220 · prototype

```
void FVulkanAndroidPlatform::SetupRequiresMergedDepthStencilLayoutWorkaround(const FVulkanDevice & Device)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596585)

<a id="sym-1596665"></a>

## FVulkanAndroidPlatform::FramePace

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 222 · prototype

```
bool FVulkanAndroidPlatform::FramePace(FVulkanDevice & Device,void * WindowHandle,VkSwapchainKHR Swapchain,uint32 PresentID,VkPresentInfoKHR & Info)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596586)

<a id="sym-1596666"></a>

## FVulkanAndroidPlatform::Present

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 224 · prototype

```
VkResult FVulkanAndroidPlatform::Present(VkQueue Queue,VkPresentInfoKHR & PresentInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596587)

<a id="sym-1596667"></a>

## FVulkanAndroidPlatform::CreateSwapchainKHR

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 226 · prototype

```
VkResult FVulkanAndroidPlatform::CreateSwapchainKHR(FVulkanPlatformWindowContext & WindowContext,VkPhysicalDevice PhysicalDevice,VkDevice Device,const VkSwapchainCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSwapchainKHR * Swapchain)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596588)

<a id="sym-1596668"></a>

## FVulkanAndroidPlatform::DestroySwapchainKHR

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 228 · prototype

```
void FVulkanAndroidPlatform::DestroySwapchainKHR(VkDevice Device,VkSwapchainKHR Swapchain,const VkAllocationCallbacks * Allocator)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596589)

<a id="sym-1596669"></a>

## FVulkanAndroidPlatform::PrecompilePSO

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 231 · prototype

```
VkPipelineCache FVulkanAndroidPlatform::PrecompilePSO(FVulkanDevice * Device,const TArrayView<const uint8> ContextData,const TArrayView<const uint8> OptionalPSOCacheData,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,const VkGraphicsPipelineCreateInfo * PipelineInfo,const FGfxPipelineDesc * GfxEntry,const FVulkanRenderTargetLayout * RTLayout,TArrayView<const uint32_t> VS,TArrayView<const uint32_t> PS,size_t & AfterSize,FString * FailureMessageOUT=nullptr)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596609)

Комментарий исходника

```
handle precompile of PSOs, send to an android specific precompile external process.
```

<a id="sym-1596670"></a>

## FVulkanAndroidPlatform::GetCompiledPSOCacheTopFolderPath

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 233 · prototype

```
FString FVulkanAndroidPlatform::GetCompiledPSOCacheTopFolderPath()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596608)

<a id="sym-1596671"></a>

## FVulkanAndroidPlatform::AreRemoteCompileServicesActive

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 235 · prototype

```
bool FVulkanAndroidPlatform::AreRemoteCompileServicesActive()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596601)

<a id="sym-1596672"></a>

## FVulkanAndroidPlatform::StartRemoteCompileServices

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 236 · prototype

```
bool FVulkanAndroidPlatform::StartRemoteCompileServices(int NumServices)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596606)

<a id="sym-1596673"></a>

## FVulkanAndroidPlatform::StopRemoteCompileServices

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 237 · prototype

```
void FVulkanAndroidPlatform::StopRemoteCompileServices()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596607)

<a id="sym-1596674"></a>

## FVulkanAndroidPlatform::RecreateSwapchainOnFail

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 240 · function

```
bool FVulkanAndroidPlatform::RecreateSwapchainOnFail()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–240

```
240 Возвращает false
```

<a id="sym-1596675"></a>

## FVulkanAndroidPlatform::RecreateSwapChain

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 244 · prototype

```
void FVulkanAndroidPlatform::RecreateSwapChain(void * NewNativeWindow)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596573)

Комментарий исходника

```
original window behavior swapchain functions.
ignored with the new window method.
```

<a id="sym-1596676"></a>

## FVulkanAndroidPlatform::DestroySwapChain

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 245 · prototype

```
void FVulkanAndroidPlatform::DestroySwapChain()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596576)

<a id="sym-1596677"></a>

## FVulkanAndroidPlatform::GetPlatform5551FormatWithFallback

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 247 · function

```
VkFormat FVulkanAndroidPlatform::GetPlatform5551FormatWithFallback(VkFormat & OutFallbackFormat0,VkFormat & OutFallbackFormat1)
```

AST · строки 247–252

```
249 Записывает в OutFallbackFormat0 значение VK_FORMAT_A1R5G5B5_UNORM_PACK16
250 Записывает в OutFallbackFormat1 значение VK_FORMAT_B8G8R8A8_UNORM
251 Возвращает VK_FORMAT_R5G5B5A1_UNORM_PACK16
```

<a id="sym-1596678"></a>

## FVulkanAndroidPlatform::SetupImageMemoryRequirementWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 255 · prototype

```
void FVulkanAndroidPlatform::SetupImageMemoryRequirementWorkaround(const FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596617)

Комментарий исходника

```
Setup platform to use a workaround to reduce textures memory requirements
```

<a id="sym-1596679"></a>

## FVulkanAndroidPlatform::SetImageMemoryRequirementWorkaround

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 256 · prototype

```
void FVulkanAndroidPlatform::SetImageMemoryRequirementWorkaround(VkImageCreateInfo & ImageCreateInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596618)

<a id="sym-1596680"></a>

## FVulkanAndroidPlatform::GetVulkanProfileNameForFeatureLevel

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 259 · prototype

```
FString FVulkanAndroidPlatform::GetVulkanProfileNameForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bRaytracing)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596619)

Комментарий исходника

```
Returns the profile name to look up for a given feature level on a platform
```

<a id="sym-1596681"></a>

## FVulkanAndroidPlatform::RequiredWaveOpsShaderStageFlags

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 261 · function

```
VkShaderStageFlags FVulkanAndroidPlatform::RequiredWaveOpsShaderStageFlags(VkShaderStageFlags VulkanDeviceShaderStageFlags)
```

AST · строки 261–265

```
264 Возвращает VK_SHADER_STAGE_FRAGMENT_BIT | VK_SHADER_STAGE_COMPUTE_BIT
```

<a id="sym-1596682"></a>

## FVulkanAndroidPlatform::OnGPUCrash

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 267 · prototype

```
void FVulkanAndroidPlatform::OnGPUCrash(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596620)

<a id="sym-1596683"></a>

## FVulkanAndroidPlatform::GetTimeDomain

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 269 · function

```
VkTimeDomainKHR FVulkanAndroidPlatform::GetTimeDomain()
```

AST · строки 269–269

```
269 Возвращает VK_TIME_DOMAIN_CLOCK_MONOTONIC_KHR
```

<a id="sym-1596684"></a>

## FVulkanAndroidPlatform::OnCreatePipelineCrash

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 272 · prototype

```
void FVulkanAndroidPlatform::OnCreatePipelineCrash(struct FCrashContextExtendedWriter & Writer,TConstArrayView<FVulkanShader * > Shaders,TStringView<TCHAR> ExtraInfo,bool bIsPrecache)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596605)

<a id="sym-1596685"></a>

## FGDTimingFramePacer::FGDTimingFramePacer

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 312 · prototype

```
FGDTimingFramePacer::FGDTimingFramePacer(VkDevice InDevice,VkSwapchainKHR InSwapChain)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596541)

<a id="sym-1596686"></a>

## FGDTimingFramePacer::GetPresentTimesInfo

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 314 · function

```
const VkPresentTimesInfoGOOGLE * FGDTimingFramePacer::GetPresentTimesInfo() const
```

AST · строки 314–317

```
316 Возвращает ((SyncDuration > 0) ? &PresentTimesInfo : nullptr)
```

<a id="sym-1596687"></a>

## FGDTimingFramePacer::ScheduleNextFrame

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 319 · prototype

```
void FGDTimingFramePacer::ScheduleNextFrame(uint32 InPresentID,int32 FramePace,int32 RefreshRate)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596543)

<a id="sym-1596688"></a>

## FGDTimingFramePacer::UpdateSyncDuration

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 322 · prototype

```
void FGDTimingFramePacer::UpdateSyncDuration(int32 FramePace,int32 RefreshRate)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596544)

<a id="sym-1596689"></a>

## FGDTimingFramePacer::PredictLastScheduledFramePresentTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 324 · prototype

```
uint64 FGDTimingFramePacer::PredictLastScheduledFramePresentTime(uint32 CurrentPresentID) const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596545)

<a id="sym-1596690"></a>

## FGDTimingFramePacer::CalculateMinPresentTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 325 · prototype

```
uint64 FGDTimingFramePacer::CalculateMinPresentTime(uint64 CpuPresentTime) const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596546)

<a id="sym-1596691"></a>

## FGDTimingFramePacer::CalculateMaxPresentTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 326 · prototype

```
uint64 FGDTimingFramePacer::CalculateMaxPresentTime(uint64 CpuPresentTime) const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596547)

<a id="sym-1596692"></a>

## FGDTimingFramePacer::CalculateNearestVsTime

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 327 · prototype

```
uint64 FGDTimingFramePacer::CalculateNearestVsTime(uint64 ActualPresentTime,uint64 TargetTime) const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596548)

<a id="sym-1596693"></a>

## FGDTimingFramePacer::PollPastFrameInfo

Source/Runtime/VulkanRHI/Private/Android/VulkanAndroidPlatform.h, строка 328 · prototype

```
void FGDTimingFramePacer::PollPastFrameInfo()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596549)

<a id="sym-1596694"></a>

## ENUM_VK_ENTRYPOINTS_ALL

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 16 · prototype

```
ENUM_VK_ENTRYPOINTS_ALL(DEFINE_VK_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-516)

<a id="sym-1596695"></a>

## FVulkanLinuxPlatform::IsSupported

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 24 · function

```
bool FVulkanLinuxPlatform::IsSupported()
```

AST · строки 24–46

```
26 Если (!FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")))
29   Объявляет — bool bHasX11Display = (getenv("DISPLAY") != nullptr);
31   Если (!bHasX11Display)
34     Объявляет — bool bHasWaylandSession = (getenv("WAYLAND_DISPLAY") != nullptr);
36     Если (!bHasWaylandSession)
38       Вызывает UE_LOGF(LogRHI, Warning, "Could not detect DISPLAY or WAYLAND_DISPLAY environment variables")
39       Возвращает false
45 Возвращает LoadVulkanLibrary()
```

<a id="sym-1596696"></a>

## GetVulkanInstanceVersion

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 50 · function

```
uint32_t GetVulkanInstanceVersion(void * VulkanLoader,const ANSICHAR * LoaderFilename)
```

AST · строки 50–110

```
52 Объявляет — FAnsiString FullPath;
54 Объявляет — ANSICHAR LoaderPath[PATH_MAX+1];
55 Вызывает FMemory::Memzero(LoaderPath)
56 Объявляет — const int32 RetVal = dlinfo(VulkanLoader, RTLD_DI_ORIGIN, LoaderPath);
57 Если (RetVal < 0)
59   Возвращает MAX_uint32
61 Вызывает UE_LOGF(LogVulkanRHI, Display, "Installed Vulkan Loader Path: %ls", ANSI_TO_TCHAR(LoaderPath))
62 Записывает в FullPath значение LoaderPath
64 Обновляет FullPath операцией += с "/"
65 Обновляет FullPath операцией += с LoaderFilename
67 Объявляет — auto IsSymLink = [](const ANSICHAR* Path) { struct stat PathStat; if (lstat(Path, &PathStat) == -1) { return false; } return S_ISLNK(PathStat.st_mode); };
78 Объявляет — auto FollowLinkTarget = [](FAnsiString& LinkPath) { ANSICHAR TargetPath[PATH_MAX+1]; FMemory::Memzero(TargetPath); if (readlink(*LinkPath, TargetPath, PATH_MAX) > 0) { LinkPath = TargetPath; return true; } return false; };
91 Цикл с условием — while (IsSymLink(*FullPath))
93   Вызывает FollowLinkTarget(FullPath)
96 Объявляет — TArray<FAnsiString> SplitStrings;
97 Вызывает FullPath.ParseIntoArray(SplitStrings, ".", true)
98 Если (SplitStrings.Num() >= 4 && SplitStrings[SplitStrings.Num()-3].IsNumeric() && SplitStrings[SplitStrings.Num()-2].IsNumeric() && SplitStrings[SplitStrings.Num()-1].IsNumeric())
103   Возвращает VK_MAKE_API_VERSION(0, FCStringAnsi::Atoi(*SplitStrings[SplitStrings.Num()-3]), FCStringAnsi::Atoi(*SplitStrings[SplitStrings.Num()-2]), FCStringAnsi::Atoi(*SplitStrings[SplitStrings.Num()-1]))
109 Возвращает MAX_uint32
```

<a id="sym-1596697"></a>

## GetVulkanInstanceVersion::__anoneda7375b0102

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 68 · function

```
GetVulkanInstanceVersion::__anoneda7375b0102(const ANSICHAR* Path)
```

Лямбда AST · строки 68–76

```
67 Захват лямбды — []
69 Объявляет — struct stat PathStat;
70 Если (lstat(Path, &PathStat) == -1)
72   Возвращает false
75 Возвращает S_ISLNK(PathStat.st_mode)
```

<a id="sym-1596698"></a>

## GetVulkanInstanceVersion::__anoneda7375b0202

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 79 · function

```
GetVulkanInstanceVersion::__anoneda7375b0202(FAnsiString& LinkPath)
```

Лямбда AST · строки 79–88

```
78 Захват лямбды — []
80 Объявляет — ANSICHAR TargetPath[PATH_MAX+1];
81 Вызывает FMemory::Memzero(TargetPath)
82 Если (readlink(*LinkPath, TargetPath, PATH_MAX) > 0)
84   Записывает в LinkPath значение TargetPath
85   Возвращает true
87 Возвращает false
```

<a id="sym-1596699"></a>

## FVulkanLinuxPlatform::LoadVulkanLibrary

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 112 · function

```
bool FVulkanLinuxPlatform::LoadVulkanLibrary()
```

AST · строки 112–244

```
114 Если (bAttemptedLoad)
116   Возвращает (VulkanLib != nullptr)
118 Записывает в bAttemptedLoad значение true
120 Объявляет — const FString UEVulkanBinariesPath = FPaths::EngineDir() + TEXT("Binaries/ThirdParty/Vulkan/Linux");
122 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
123   Объявляет — const FString VulkanSDK = FPlatformMisc::GetEnvironmentVariable(TEXT("VULKAN_SDK"));
124   Вызывает UE_LOGF(LogVulkanRHI, Display, "Found VULKAN_SDK=%ls", *VulkanSDK)
125   Объявляет — const bool bHasVulkanSDK = !VulkanSDK.IsEmpty();
127   Вызывает UE_LOGF(LogVulkanRHI, Display, "Registering provided Vulkan validation layers")
133   Объявляет — FString VarToUse = (bHasVulkanSDK)?TEXT("VK_ADD_LAYER_PATH"):TEXT("VK_LAYER_PATH");
134   Объявляет — FString PreviousEnvVar = FPlatformMisc::GetEnvironmentVariable(*VarToUse);
136   Если (!PreviousEnvVar.IsEmpty())
138     Вызывает PreviousEnvVar.Append(TEXT(":"))
141   Вызывает PreviousEnvVar.Append(*UEVulkanBinariesPath)
142   Вызывает FPlatformMisc::SetEnvironmentVar(*VarToUse, *PreviousEnvVar)
143   Вызывает UE_LOGF(LogVulkanRHI, Display, "Updated %ls=%ls", *VarToUse, *PreviousEnvVar)
145   Объявляет — FString PreviousLibPath = FPlatformMisc::GetEnvironmentVariable(TEXT("LD_LIBRARY_PATH"));
146   Если (!PreviousLibPath.IsEmpty())
148     Вызывает PreviousLibPath.Append(TEXT(":"))
151   Вызывает PreviousLibPath.Append(*UEVulkanBinariesPath)
152   Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("LD_LIBRARY_PATH"), *PreviousLibPath)
153   Вызывает UE_LOGF(LogVulkanRHI, Display, "Updated LD_LIBRARY_PATH=%ls", *PreviousLibPath)
156 Объявляет — FAnsiString FinalVulkanLoaderPath;
158 Если (!FParse::Param(FCommandLine::Get(), TEXT("UseLocalVulkanLoader")))
160   Объявляет — const ANSICHAR* LoaderFilename = "libvulkan.so.1";
163   Объявляет — void* GlobalVulkanLib = dlopen(LoaderFilename, RTLD_NOW | RTLD_LOCAL);
164   Записывает в FinalVulkanLoaderPath значение LoaderFilename
166   Если (FParse::Param(FCommandLine::Get(), TEXT("UseGlobalVulkanLoader")))
168     Записывает в VulkanLib значение GlobalVulkanLib
169     Записывает в GlobalVulkanLib значение nullptr
171   Иначе
171     Если (GlobalVulkanLib)
174       Объявляет — const uint32_t ApiVersion = GetVulkanInstanceVersion(GlobalVulkanLib, LoaderFilename);
175       Вызывает UE_LOGF(LogVulkanRHI, Display, "Installed Vulkan Loader instance version %u.%u.%u.", VK_API_VERSION_MAJOR(ApiVersion), VK_API_VERSION_MINOR(ApiVersion), VK_API_VERSION_PATCH(ApiVersion))
178       Если (ApiVersion > VK_MAKE_API_VERSION(0, 1, 3, 204))
180         Записывает в VulkanLib значение GlobalVulkanLib
181         Записывает в GlobalVulkanLib значение nullptr
185   Если (GlobalVulkanLib)
187     Вызывает dlclose(GlobalVulkanLib)
192 Если ((VulkanLib == nullptr) && (!FPlatformProperties::IsArm64()))
194   Вызывает UE_LOGF(LogVulkanRHI, Display, "Using included Vulkan loader.")
195   Объявляет — FAnsiString VulkanLoaderPath(UEVulkanBinariesPath);
196   Вызывает VulkanLoaderPath.Append("/libvulkan.so")
197   Записывает в VulkanLib значение dlopen(*VulkanLoaderPath, RTLD_NOW | RTLD_LOCAL)
198   Записывает в FinalVulkanLoaderPath значение *VulkanLoaderPath
202 Если (VulkanLib == nullptr)
205   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Unable to load Vulkan library and/or acquire the necessary function pointers. Make sure an up-to-date libvulkan.so.1 is installed."), TEXT("Unable to initialize Vulkan."))
209   Возвращает false
212 Записывает в bLoadedSDLVulkanLibrary значение SDL_Vulkan_LoadLibrary(*FinalVulkanLoaderPath)
214 Объявляет — bool bFoundAllEntryPoints = true;
215 Операция — #define CHECK_VK_ENTRYPOINTS(Type,Func) if (VulkanDynamicAPI::Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
218 Операция — #define GET_VK_ENTRYPOINTS(Type,Func) VulkanDynamicAPI::Func = (Type)dlsym(VulkanLib, #Func);
219 Вызывает ENUM_VK_ENTRYPOINTS_BASE(GET_VK_ENTRYPOINTS)
220 Вызывает ENUM_VK_ENTRYPOINTS_BASE(CHECK_VK_ENTRYPOINTS)
221 Если (!bFoundAllEntryPoints)
223   Вызывает dlclose(VulkanLib)
224   Записывает в VulkanLib значение nullptr
225   Если (bLoadedSDLVulkanLibrary)
227     Вызывает SDL_Vulkan_UnloadLibrary()
228     Записывает в bLoadedSDLVulkanLibrary значение false
230   Возвращает false
233 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_BASE(GET_VK_ENTRYPOINTS)
234 Ветка препроцессора — #if UE_BUILD_DEBUG
235   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_BASE(CHECK_VK_ENTRYPOINTS)
238 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_BASE(GET_VK_ENTRYPOINTS)
239 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_BASE(CHECK_VK_ENTRYPOINTS)
241 Операция — #undef GET_VK_ENTRYPOINTS
243 Возвращает true
```

<a id="sym-1596700"></a>

## FVulkanLinuxPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 246 · function

```
bool FVulkanLinuxPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

AST · строки 246–280

```
248 Объявляет — bool bFoundAllEntryPoints = true;
249 Операция — #define CHECK_VK_ENTRYPOINTS(Type,Func) if (VulkanDynamicAPI::Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
251 Операция — #define GETINSTANCE_VK_ENTRYPOINTS(Type, Func) VulkanDynamicAPI::Func = (Type)VulkanDynamicAPI::vkGetInstanceProcAddr(inInstance, #Func);
252 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
253 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(CHECK_VK_ENTRYPOINTS)
254 Вызывает ENUM_VK_ENTRYPOINTS_SURFACE_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
255 Вызывает ENUM_VK_ENTRYPOINTS_SURFACE_INSTANCE(CHECK_VK_ENTRYPOINTS)
257 Если (!bFoundAllEntryPoints && !FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")))
259   Возвращает false
262 Объявляет — const bool bFoundRayTracingEntries = FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions(inInstance);
263 Если (!bFoundRayTracingEntries)
265   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Vulkan RHI ray tracing is enabled, but failed to load instance functions.")
268 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
269 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_PLATFORM_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
270 Ветка препроцессора — #if UE_BUILD_DEBUG
271   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(CHECK_VK_ENTRYPOINTS)
272   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_PLATFORM_INSTANCE(CHECK_VK_ENTRYPOINTS)
275 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
276 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_INSTANCE(CHECK_VK_ENTRYPOINTS)
277 Операция — #undef GET_VK_ENTRYPOINTS
279 Возвращает true
```

<a id="sym-1596701"></a>

## FVulkanLinuxPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 282 · function

```
void FVulkanLinuxPlatform::FreeVulkanLibrary()
```

AST · строки 282–299

```
284 Если (VulkanLib != nullptr)
286   Операция — #define CLEAR_VK_ENTRYPOINTS(Type,Func) VulkanDynamicAPI::Func = nullptr;
287   Вызывает ENUM_VK_ENTRYPOINTS_ALL(CLEAR_VK_ENTRYPOINTS)
289   Вызывает dlclose(VulkanLib)
290   Записывает в VulkanLib значение nullptr
292   Если (bLoadedSDLVulkanLibrary)
294     Вызывает SDL_Vulkan_UnloadLibrary()
295     Записывает в bLoadedSDLVulkanLibrary значение false
298 Записывает в bAttemptedLoad значение false
```

<a id="sym-1596702"></a>

## __anoneda7375b0311::EnsureSDLIsInited

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 303 · function

```
void __anoneda7375b0311::EnsureSDLIsInited()
```

AST · строки 303–310

```
305 Если (!FLinuxPlatformApplicationMisc::InitSDL())
307   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Vulkan InitSDL() failed, cannot initialize SDL."), TEXT("InitSDL Failed"))
308   Вызывает UE_LOGF(LogInit, Error, "Vulkan InitSDL() failed, cannot initialize SDL.")
```

<a id="sym-1596703"></a>

## FVulkanLinuxPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 313 · function

```
void FVulkanLinuxPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

AST · строки 313–349

```
315 Вызывает EnsureSDLIsInited()
329 Объявляет — const char *SDLDriver = SDL_GetCurrentVideoDriver();
330 Если (SDLDriver == NULL)
333   Завершает вызов без значения
336 Если (strcmp(SDLDriver, "x11") == 0)
338   Вызывает OutExtensions.Add(MakeUnique<FVulkanInstanceExtension>("VK_KHR_xlib_surface", VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
340 Иначе
340   Если (strcmp(SDLDriver, "wayland") == 0)
342     Вызывает OutExtensions.Add(MakeUnique<FVulkanInstanceExtension>("VK_KHR_wayland_surface", VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
345   Иначе
345     Если (strcmp(SDLDriver, "dummy") != 0)
347       Вызывает UE_LOGF(LogRHI, Warning, "Could not detect SDL video driver!")
```

<a id="sym-1596704"></a>

## FVulkanLinuxPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 351 · function

```
void FVulkanLinuxPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

AST · строки 351–355

```
353 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_KHR_EXTERNAL_SEMAPHORE_FD_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
354 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_KHR_EXTERNAL_MEMORY_FD_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
```

<a id="sym-1596705"></a>

## FVulkanLinuxPlatformWindowContext::FVulkanLinuxPlatformWindowContext

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 357 · function

```
FVulkanLinuxPlatformWindowContext::FVulkanLinuxPlatformWindowContext(void * InWindowHandle)
```

AST · строки 357–366

```
358 Инициализирует — : FVulkanGenericPlatformWindowContext(InWindowHandle)
362 Если (InWindowHandle)
364   Записывает в WindowId значение SDL_GetWindowID(static_cast<SDL_Window*>(InWindowHandle))
```

<a id="sym-1596706"></a>

## FVulkanLinuxPlatformWindowContext::IsValid

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 368 · function

```
bool FVulkanLinuxPlatformWindowContext::IsValid() const
```

AST · строки 368–371

```
370 Возвращает FVulkanLinuxPlatform::IsWindowValid(GetWindowHandle())
```

<a id="sym-1596707"></a>

## FVulkanLinuxPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 373 · function

```
void FVulkanLinuxPlatform::CreateSurface(FVulkanPlatformWindowContext & WindowContext,VkInstance Instance,VkSurfaceKHR * OutSurface)
```

AST · строки 373–390

```
375 Вызывает EnsureSDLIsInited()
377 Вызывает UE_LOGF(LogInit, Verbose, "FVulkanLinuxPlatform::CreateSurface: Window=%p, IsValid=%d", WindowContext.GetWindowHandle(), IsWindowValid(WindowContext.GetWindowHandle()) ? 1 : 0)
379 Если (SDL_Vulkan_CreateSurface((SDL_Window*)WindowContext.GetWindowHandle(), Instance, VulkanRHI::GetMemoryAllocator(nullptr), OutSurface) == false)
381   Вызывает UE_LOGF(LogInit, Error, "Error initializing SDL Vulkan Surface: %s", SDL_GetError())
382   Вызывает check(0)
389 Вызывает FLinuxPlatformApplicationMisc::AcquireWindowForRHI(WindowContext.GetWindowHandle())
```

<a id="sym-1596708"></a>

## FVulkanLinuxPlatform::DestroySurface

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 392 · function

```
void FVulkanLinuxPlatform::DestroySurface(uint32 WindowId,VkInstance Instance,VkSurfaceKHR Surface)
```

AST · строки 392–399

```
397 Вызывает VulkanRHI::vkDestroySurfaceKHR(Instance, Surface, VULKAN_CPU_ALLOCATOR)
398 Вызывает FLinuxPlatformApplicationMisc::ReleaseWindowForRHI(WindowId)
```

<a id="sym-1596709"></a>

## FVulkanLinuxPlatform::IsWindowValid

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 401 · function

```
bool FVulkanLinuxPlatform::IsWindowValid(void * WindowHandle)
```

AST · строки 401–451

```
403 Если (!WindowHandle)
405   Возвращает false
408 Объявляет — SDL_Window* Window = static_cast<SDL_Window*>(WindowHandle);
411 Если (SDL_GetWindowID(Window) == 0)
413   Возвращает false
419 Если (!SDL_GetBooleanProperty(SDL_GetWindowProperties(Window), "UE.window.present_enabled", true))
421   Возвращает false
425 Если (SDL_GetWindowFlags(Window) & SDL_WINDOW_HIDDEN)
427   Возвращает false
435 Если (FLinuxPlatformApplicationMisc::IsUsingWayland() && (SDL_GetWindowFlags(Window) & (SDL_WINDOW_POPUP_MENU | SDL_WINDOW_TOOLTIP)) != 0 && SDL_GetPointerProperty(SDL_GetWindowProperties(Window), SDL_PROP_WINDOW_WAYLAND_XDG_SURFACE_POINTER, nullptr) == nullptr)
439   Возвращает false
445 Если (SDL_HasEvent(SDL_EVENT_QUIT))
447   Возвращает false
450 Возвращает true
```

<a id="sym-1596710"></a>

## FVulkanLinuxPlatform::TryConsumeSwapchainRecreateRequest

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.cpp, строка 453 · function

```
bool FVulkanLinuxPlatform::TryConsumeSwapchainRecreateRequest(void * WindowHandle)
```

AST · строки 453–476

```
455 Если (!WindowHandle)
457   Возвращает false
460 Объявляет — SDL_Window* Window = static_cast<SDL_Window*>(WindowHandle);
463 Если (SDL_GetWindowID(Window) == 0)
465   Возвращает false
468 Объявляет — SDL_PropertiesID Props = SDL_GetWindowProperties(Window);
469 Если (!SDL_GetBooleanProperty(Props, "UE.window.swapchain_needs_recreate", false))
471   Возвращает false
474 Вызывает SDL_SetBooleanProperty(Props, "UE.window.swapchain_needs_recreate", false)
475 Возвращает true
```

<a id="sym-1596711"></a>

## FVulkanLinuxPlatformWindowContext::FVulkanLinuxPlatformWindowContext

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 41 · prototype

```
FVulkanLinuxPlatformWindowContext::FVulkanLinuxPlatformWindowContext(void * InWindowHandle)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596705)

<a id="sym-1596712"></a>

## FVulkanLinuxPlatformWindowContext::GetWindowId

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 42 · function

```
uint32 FVulkanLinuxPlatformWindowContext::GetWindowId() const
```

AST · строки 42–42

```
42 Возвращает WindowId
```

<a id="sym-1596713"></a>

## FVulkanLinuxPlatformWindowContext::IsValid

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 43 · prototype

```
bool FVulkanLinuxPlatformWindowContext::IsValid() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596706)

<a id="sym-1596714"></a>

## FVulkanLinuxPlatform::IsSupported

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 53 · prototype

```
bool FVulkanLinuxPlatform::IsSupported()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596695)

<a id="sym-1596715"></a>

## FVulkanLinuxPlatform::LoadVulkanLibrary

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 55 · prototype

```
bool FVulkanLinuxPlatform::LoadVulkanLibrary()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596699)

<a id="sym-1596716"></a>

## FVulkanLinuxPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 56 · prototype

```
bool FVulkanLinuxPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596700)

<a id="sym-1596717"></a>

## FVulkanLinuxPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 57 · prototype

```
void FVulkanLinuxPlatform::FreeVulkanLibrary()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596701)

<a id="sym-1596718"></a>

## FVulkanLinuxPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 59 · prototype

```
void FVulkanLinuxPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596703)

<a id="sym-1596719"></a>

## FVulkanLinuxPlatform::GetInstanceLayers

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 60 · function

```
void FVulkanLinuxPlatform::GetInstanceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1596720"></a>

## FVulkanLinuxPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 61 · prototype

```
void FVulkanLinuxPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596704)

<a id="sym-1596721"></a>

## FVulkanLinuxPlatform::GetDeviceLayers

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 62 · function

```
void FVulkanLinuxPlatform::GetDeviceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1596722"></a>

## FVulkanLinuxPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 64 · prototype

```
void FVulkanLinuxPlatform::CreateSurface(FVulkanPlatformWindowContext & WindowContext,VkInstance Instance,VkSurfaceKHR * OutSurface)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596707)

<a id="sym-1596723"></a>

## FVulkanLinuxPlatform::DestroySurface

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 65 · prototype

```
void FVulkanLinuxPlatform::DestroySurface(uint32 WindowId,VkInstance Instance,VkSurfaceKHR Surface)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596708)

<a id="sym-1596724"></a>

## FVulkanLinuxPlatform::IsWindowValid

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 68 · prototype

```
bool FVulkanLinuxPlatform::IsWindowValid(void * WindowHandle)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596709)

Комментарий исходника

```
Returns false if the native window handle has been destroyed (e.g. Wayland surface invalidated).
```

<a id="sym-1596725"></a>

## FVulkanLinuxPlatform::TryConsumeSwapchainRecreateRequest

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 71 · prototype

```
bool FVulkanLinuxPlatform::TryConsumeSwapchainRecreateRequest(void * WindowHandle)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596710)

Комментарий исходника

```
Test-and-clear the swapchain-recreate request set by FLinuxWindow::Show() after a Hide/Show cycle.
```

<a id="sym-1596726"></a>

## FVulkanLinuxPlatform::GetTimeDomain

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 73 · function

```
VkTimeDomainKHR FVulkanLinuxPlatform::GetTimeDomain()
```

AST · строки 73–73

```
73 Возвращает VK_TIME_DOMAIN_CLOCK_MONOTONIC_KHR
```

<a id="sym-1596727"></a>

## FVulkanLinuxPlatform::SupportsASTCTextureFormats

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 75 · function

```
bool FVulkanLinuxPlatform::SupportsASTCTextureFormats()
```

AST · строки 75–75

```
75 Возвращает PLATFORM_LINUXARM64
```

<a id="sym-1596728"></a>

## FVulkanLinuxPlatform::SupportsETC2TextureFormats

Source/Runtime/VulkanRHI/Private/Linux/VulkanLinuxPlatform.h, строка 76 · function

```
bool FVulkanLinuxPlatform::SupportsETC2TextureFormats()
```

AST · строки 76–76

```
76 Возвращает PLATFORM_LINUXARM64
```

<a id="sym-1596729"></a>

## GetVkAccessMaskForLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 50 · function

```
VkAccessFlags GetVkAccessMaskForLayout(const VkImageLayout Layout)
```

AST · строки 50–121

```
52 Объявляет — VkAccessFlags Flags = 0;
54 Выбор ветви — switch (Layout)
56   Ветка VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
57     Записывает в Flags значение VK_ACCESS_TRANSFER_READ_BIT
58     Выходит из ближайшего цикла или switch — break;
59   Ветка VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
60     Записывает в Flags значение VK_ACCESS_TRANSFER_WRITE_BIT
61     Выходит из ближайшего цикла или switch — break;
62   Ветка VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
63     Записывает в Flags значение VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
64     Выходит из ближайшего цикла или switch — break;
66   Ветка VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
67   Ветка VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL
68   Ветка VK_IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL
69     Записывает в Flags значение VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
70     Выходит из ближайшего цикла или switch — break;
72   Ветка VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL
73   Ветка VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL
74     Записывает в Flags значение VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
75     Выходит из ближайшего цикла или switch — break;
77   Ветка VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
78     Записывает в Flags значение VK_ACCESS_SHADER_READ_BIT
79     Выходит из ближайшего цикла или switch — break;
81   Ветка VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
82   Ветка VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_OPTIMAL
83   Ветка VK_IMAGE_LAYOUT_STENCIL_READ_ONLY_OPTIMAL
84     Записывает в Flags значение VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT
85     Выходит из ближайшего цикла или switch — break;
87   Ветка VK_IMAGE_LAYOUT_PRESENT_SRC_KHR
88     Записывает в Flags значение 0
89     Выходит из ближайшего цикла или switch — break;
91   Ветка VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
92     Записывает в Flags значение VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT
93     Выходит из ближайшего цикла или switch — break;
95   Ветка VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
96     Записывает в Flags значение VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR
97     Выходит из ближайшего цикла или switch — break;
99   Ветка VK_IMAGE_LAYOUT_GENERAL
101   Ветка VK_IMAGE_LAYOUT_UNDEFINED
102     Записывает в Flags значение 0
103     Выходит из ближайшего цикла или switch — break;
105   Ветка VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
107     Записывает в Flags значение VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
108     Выходит из ближайшего цикла или switch — break;
110   Ветка VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
112     Записывает в Flags значение VK_ACCESS_SHADER_READ_BIT
113     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает checkNoEntry()
117     Выходит из ближайшего цикла или switch — break;
120 Возвращает Flags
```

<a id="sym-1596730"></a>

## GetVkStageFlagsForLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 123 · function

```
VkPipelineStageFlags GetVkStageFlagsForLayout(VkImageLayout Layout)
```

AST · строки 123–192

```
125 Объявляет — VkPipelineStageFlags Flags = 0;
127 Выбор ветви — switch (Layout)
129   Ветка VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
130     Записывает в Flags значение VK_PIPELINE_STAGE_TRANSFER_BIT
131     Выходит из ближайшего цикла или switch — break;
133   Ветка VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
134     Записывает в Flags значение VK_PIPELINE_STAGE_TRANSFER_BIT
135     Выходит из ближайшего цикла или switch — break;
137   Ветка VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
138     Записывает в Flags значение VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
139     Выходит из ближайшего цикла или switch — break;
141   Ветка VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
142   Ветка VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL
143   Ветка VK_IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL
144     Записывает в Flags значение VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
145     Выходит из ближайшего цикла или switch — break;
147   Ветка VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
148     Записывает в Flags значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
149     Выходит из ближайшего цикла или switch — break;
151   Ветка VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
152   Ветка VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL
153   Ветка VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL
154   Ветка VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_OPTIMAL
155   Ветка VK_IMAGE_LAYOUT_STENCIL_READ_ONLY_OPTIMAL
156     Записывает в Flags значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
157     Выходит из ближайшего цикла или switch — break;
159   Ветка VK_IMAGE_LAYOUT_PRESENT_SRC_KHR
160     Записывает в Flags значение VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT
161     Выходит из ближайшего цикла или switch — break;
163   Ветка VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
164     Записывает в Flags значение VK_PIPELINE_STAGE_FRAGMENT_DENSITY_PROCESS_BIT_EXT
165     Выходит из ближайшего цикла или switch — break;
167   Ветка VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
168     Записывает в Flags значение VK_PIPELINE_STAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
169     Выходит из ближайшего цикла или switch — break;
171   Ветка VK_IMAGE_LAYOUT_GENERAL
172   Ветка VK_IMAGE_LAYOUT_UNDEFINED
173     Записывает в Flags значение VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT
174     Выходит из ближайшего цикла или switch — break;
176   Ветка VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
178     Записывает в Flags значение VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
179     Выходит из ближайшего цикла или switch — break;
181   Ветка VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
183     Записывает в Flags значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
184     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Вызывает checkNoEntry()
188     Выходит из ближайшего цикла или switch — break;
191 Возвращает Flags
```

<a id="sym-1596731"></a>

## GetVkStageAndAccessFlags

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 197 · function

```
void GetVkStageAndAccessFlags(ERHIAccess RHIAccess,FRHITransitionInfo::EType ResourceType,uint32 UsageFlags,bool bIsDepthStencil,bool bSupportsReadOnlyOptimal,VkPipelineStageFlags & StageFlags,VkAccessFlags & AccessFlags,VkImageLayout & Layout,bool bIsSourceState)
```

AST · строки 197–470

```
202 Объявляет — const ERHIAccess ResolveAttachmentAccess = (ERHIAccess)(ERHIAccess::RTV | ERHIAccess::ResolveDst);
203 Если (RHIAccess == ResolveAttachmentAccess)
205   Записывает в RHIAccess значение ERHIAccess::RTV
209 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::BVHRead))
211   Обновляет RHIAccess операцией &= с ~ERHIAccess::SRVMask
214 Записывает в Layout значение VK_IMAGE_LAYOUT_UNDEFINED
218 Объявляет — const VkImageLayout SRVLayout = bIsDepthStencil ? VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL : bSupportsReadOnlyOptimal ? VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL : VK_IMAGE_LAYOUT_GENERAL;
223 Выбор ветви — switch (RHIAccess)
225   Ветка ERHIAccess::Discard
227     Записывает в StageFlags значение VK_PIPELINE_STAGE_ALL_COMMANDS_BIT
228     Записывает в AccessFlags значение VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT
229     Записывает в Layout значение bIsSourceState ? VK_IMAGE_LAYOUT_UNDEFINED : SRVLayout
230     Завершает вызов без значения
232   Ветка ERHIAccess::Unknown
234     Записывает в StageFlags значение VK_PIPELINE_STAGE_ALL_COMMANDS_BIT
235     Записывает в AccessFlags значение VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT
236     Завершает вызов без значения
238   Ветка ERHIAccess::CPURead
239     Записывает в StageFlags значение VK_PIPELINE_STAGE_HOST_BIT
240     Записывает в AccessFlags значение VK_ACCESS_HOST_READ_BIT
241     Записывает в Layout значение VK_IMAGE_LAYOUT_GENERAL
242     Завершает вызов без значения
244   Ветка ERHIAccess::Present
245     Записывает в StageFlags значение bIsSourceState ? VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT : VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT
248     Записывает в AccessFlags значение 0
249     Записывает в Layout значение VK_IMAGE_LAYOUT_PRESENT_SRC_KHR
250     Завершает вызов без значения
252   Ветка ERHIAccess::RTV
253     Записывает в StageFlags значение VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
254     Записывает в AccessFlags значение VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
255     Записывает в Layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
256     Завершает вызов без значения
258   Ветка ERHIAccess::CopyDest
259     Записывает в StageFlags значение VK_PIPELINE_STAGE_TRANSFER_BIT
260     Записывает в AccessFlags значение VK_ACCESS_TRANSFER_WRITE_BIT
261     Записывает в Layout значение VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
262     Завершает вызов без значения
264   Ветка ERHIAccess::ResolveDst
266     Записывает в StageFlags значение VK_PIPELINE_STAGE_TRANSFER_BIT
267     Записывает в AccessFlags значение VK_ACCESS_TRANSFER_WRITE_BIT
268     Записывает в Layout значение VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
269     Завершает вызов без значения
271   Ветка ERHIAccess::BVHRead
273     Записывает в StageFlags значение VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR | VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
274     Если (GRHISupportsRayTracingShaders)
275       Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR
277     Записывает в AccessFlags значение VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR
278     Завершает вызов без значения
280   Ветка ERHIAccess::BVHWrite
282     Записывает в StageFlags значение VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR | VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
283     Если (GRHISupportsRayTracingShaders)
284       Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR
286     Записывает в AccessFlags значение VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR
287     Завершает вызов без значения
291 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::DSVWrite))
293   Вызывает check(bIsDepthStencil)
294   Записывает в StageFlags значение VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
295   Записывает в AccessFlags значение VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
296   Записывает в Layout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
297   Завершает вызов без значения
301 Записывает в StageFlags значение 0
302 Записывает в AccessFlags значение 0
303 Объявляет — uint32 ProcessedRHIFlags = 0;
305 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::IndirectArgs))
307   Вызывает check(ResourceType != FRHITransitionInfo::EType::Texture)
308   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT
309   Обновляет AccessFlags операцией |= с VK_ACCESS_INDIRECT_COMMAND_READ_BIT
311   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::IndirectArgs
314 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::VertexOrIndexBuffer))
316   Вызывает check(ResourceType != FRHITransitionInfo::EType::Texture)
317   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_VERTEX_INPUT_BIT
318   Выбор ветви — switch (ResourceType)
320     Ветка FRHITransitionInfo::EType::Buffer
321       Если ((UsageFlags & VK_BUFFER_USAGE_INDEX_BUFFER_BIT) != 0)
323         Обновляет AccessFlags операцией |= с VK_ACCESS_INDEX_READ_BIT
325       Если ((UsageFlags & VK_BUFFER_USAGE_VERTEX_BUFFER_BIT) != 0)
327         Обновляет AccessFlags операцией |= с VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT
329       Выходит из ближайшего цикла или switch — break;
330     Ветка default
331       Вызывает checkNoEntry()
332       Выходит из ближайшего цикла или switch — break;
335   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::VertexOrIndexBuffer
338 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::DSVRead))
340   Вызывает check(bIsDepthStencil)
341   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
342   Обновляет AccessFlags операцией |= с VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT
346   Записывает в Layout значение VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
348   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::DSVRead
351 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::SRVGraphicsNonPixel))
353   Обновляет StageFlags операцией |= с (GVulkanDeviceGraphicsPipelineStageBits & ~VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT)
354   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT
355   Если ((UsageFlags & VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT) != 0)
357     Обновляет AccessFlags операцией |= с VK_ACCESS_UNIFORM_READ_BIT
359   Если ((UsageFlags & VK_BUFFER_USAGE_INDEX_BUFFER_BIT) != 0)
361     Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_VERTEX_INPUT_BIT
362     Обновляет AccessFlags операцией |= с VK_ACCESS_INDEX_READ_BIT
364   Если ((UsageFlags & VK_BUFFER_USAGE_VERTEX_BUFFER_BIT) != 0)
366     Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_VERTEX_INPUT_BIT
367     Обновляет AccessFlags операцией |= с VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT
369   Записывает в Layout значение SRVLayout
371   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::SRVGraphicsNonPixel
374 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::SRVGraphicsPixel))
376   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
377   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT
378   Если ((UsageFlags & VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT) != 0)
380     Обновляет AccessFlags операцией |= с VK_ACCESS_UNIFORM_READ_BIT
382   Записывает в Layout значение SRVLayout
384   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::SRVGraphicsPixel
387 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::SRVCompute))
389   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
390   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT
394   Записывает в Layout значение SRVLayout
396   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::SRVCompute
399 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::UAVGraphics))
401   Обновляет StageFlags операцией |= с GVulkanDeviceGraphicsPipelineStageBits
402   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT
403   Записывает в Layout значение VK_IMAGE_LAYOUT_GENERAL
405   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::UAVGraphics
408 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::UAVCompute))
410   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
411   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT
412   Записывает в Layout значение VK_IMAGE_LAYOUT_GENERAL
414   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::UAVCompute
418 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::CopySrc | ERHIAccess::ResolveSrc))
421   Если (ResourceType == FRHITransitionInfo::EType::Texture)
424     Если (Layout == VK_IMAGE_LAYOUT_UNDEFINED)
426       Записывает в Layout значение VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
427       Записывает в StageFlags значение VK_PIPELINE_STAGE_TRANSFER_BIT
428       Записывает в AccessFlags значение VK_ACCESS_TRANSFER_READ_BIT
430     Иначе
433       Записывает в Layout значение VK_IMAGE_LAYOUT_GENERAL
434       Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_TRANSFER_BIT
435       Обновляет AccessFlags операцией |= с VK_ACCESS_TRANSFER_READ_BIT
438   Иначе
440     Записывает в StageFlags значение VK_PIPELINE_STAGE_TRANSFER_BIT
441     Записывает в AccessFlags значение VK_ACCESS_TRANSFER_READ_BIT
444   Обновляет ProcessedRHIFlags операцией |= с (uint32)(ERHIAccess::CopySrc | ERHIAccess::ResolveSrc)
447 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::ShadingRateSource) && ValidateShadingRateDataType())
449   Вызывает checkf(ResourceType == FRHITransitionInfo::EType::Texture, TEXT("A non-texture resource was tagged as a shading rate source; only textures (Texture2D and Texture2DArray) can be used for this purpose."))
451   Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
453     Записывает в StageFlags значение VK_PIPELINE_STAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
454     Записывает в AccessFlags значение VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR
455     Записывает в Layout значение VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
458   Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
460     Записывает в StageFlags значение VK_PIPELINE_STAGE_FRAGMENT_DENSITY_PROCESS_BIT_EXT
461     Записывает в AccessFlags значение VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT
462     Записывает в Layout значение VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
465   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::ShadingRateSource
468 Объявляет — uint32 RemainingFlags = (uint32)RHIAccess & (~ProcessedRHIFlags);
469 Вызывает ensureMsgf(RemainingFlags == 0, TEXT("Some access flags were not processed. RHIAccess=%x, ProcessedRHIFlags=%x, RemainingFlags=%x"), EnumToUnderlyingType(RHIAccess), ProcessedRHIFlags, RemainingFlags)
```

<a id="sym-1596732"></a>

## GetDepthStencilAspectMask

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 473 · function

```
VkImageAspectFlags GetDepthStencilAspectMask(uint32 PlaneSlice)
```

AST · строки 473–493

```
475 Объявляет — VkImageAspectFlags AspectFlags = 0;
477 Если (PlaneSlice == FRHISubresourceRange::kAllSubresources)
479   Записывает в AspectFlags значение VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT
482 Если (PlaneSlice == FRHISubresourceRange::kDepthPlaneSlice)
484   Записывает в AspectFlags значение VK_IMAGE_ASPECT_DEPTH_BIT
487 Если (PlaneSlice == FRHISubresourceRange::kStencilPlaneSlice)
489   Записывает в AspectFlags значение VK_IMAGE_ASPECT_STENCIL_BIT
492 Возвращает AspectFlags
```

<a id="sym-1596733"></a>

## FVulkanPipelineBarrier::GetDepthOrStencilLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 497 · function

```
VkImageLayout FVulkanPipelineBarrier::GetDepthOrStencilLayout(ERHIAccess Access)
```

AST · строки 497–525

```
499 Объявляет — VkImageLayout Layout;
500 Если (Access == ERHIAccess::Unknown)
502   Записывает в Layout значение VK_IMAGE_LAYOUT_UNDEFINED
504 Иначе
504   Если (Access == ERHIAccess::Discard)
506     Записывает в Layout значение VK_IMAGE_LAYOUT_UNDEFINED
508   Иначе
508     Если (EnumHasAnyFlags(Access, ERHIAccess::CopySrc))
510       Записывает в Layout значение VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
512     Иначе
512       Если (EnumHasAnyFlags(Access, ERHIAccess::CopyDest))
514         Записывает в Layout значение VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
516       Иначе
516         Если (EnumHasAnyFlags(Access, ERHIAccess::DSVWrite))
518           Записывает в Layout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
520         Иначе
522           Записывает в Layout значение VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
524 Возвращает Layout
```

<a id="sym-1596734"></a>

## GetDepthOrStencilStageAndAccessFlags

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 527 · function

```
void GetDepthOrStencilStageAndAccessFlags(ERHIAccess Access,VkPipelineStageFlags & StageFlags,VkAccessFlags & AccessFlags)
```

AST · строки 527–606

```
529 Если (Access == ERHIAccess::Unknown || Access == ERHIAccess::Discard)
531   Записывает в StageFlags значение VK_PIPELINE_STAGE_ALL_COMMANDS_BIT
532   Записывает в AccessFlags значение VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT
533   Завершает вызов без значения
536 Записывает в StageFlags значение 0
537 Записывает в AccessFlags значение 0
538 Объявляет — uint32 ProcessedRHIFlags = 0;
540 Если (EnumHasAllFlags(Access, ERHIAccess::ResolveDst))
543   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
544   Обновляет AccessFlags операцией |= с VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
545   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::ResolveDst
548 Если (EnumHasAnyFlags(Access, ERHIAccess::DSVWrite))
550   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
551   Обновляет AccessFlags операцией |= с VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
552   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::DSVWrite
555 Если (EnumHasAnyFlags(Access, ERHIAccess::DSVRead))
557   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
558   Обновляет AccessFlags операцией |= с VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT
559   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::DSVRead
562 Если (EnumHasAnyFlags(Access, ERHIAccess::SRVGraphics))
564   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
565   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT
566   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::SRVGraphics
569 Если (EnumHasAnyFlags(Access, ERHIAccess::UAVGraphics))
571   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
572   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT
573   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::UAVGraphics
576 Если (EnumHasAnyFlags(Access, ERHIAccess::SRVCompute))
578   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
579   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT
580   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::SRVCompute
583 Если (EnumHasAnyFlags(Access, ERHIAccess::UAVCompute))
585   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
586   Обновляет AccessFlags операцией |= с VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT
587   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::UAVCompute
590 Если (EnumHasAnyFlags(Access, ERHIAccess::CopySrc))
592   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_TRANSFER_BIT
593   Обновляет AccessFlags операцией |= с VK_ACCESS_TRANSFER_READ_BIT
594   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::CopySrc
597 Если (EnumHasAnyFlags(Access, ERHIAccess::CopyDest))
599   Обновляет StageFlags операцией |= с VK_PIPELINE_STAGE_TRANSFER_BIT
600   Обновляет AccessFlags операцией |= с VK_ACCESS_TRANSFER_WRITE_BIT
601   Обновляет ProcessedRHIFlags операцией |= с (uint32)ERHIAccess::CopyDest
604 Объявляет — const uint32 RemainingFlags = (uint32)Access & (~ProcessedRHIFlags);
605 Вызывает ensureMsgf(RemainingFlags == 0, TEXT("Some access flags were not processed. Access=%x, ProcessedRHIFlags=%x, RemainingFlags=%x"), EnumToUnderlyingType(Access), ProcessedRHIFlags, RemainingFlags)
```

<a id="sym-1596735"></a>

## SetupImageBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 613 · function

```
void SetupImageBarrier(VkImageMemoryBarrier2 & ImgBarrier,VkImage Image,VkPipelineStageFlags SrcStageFlags,VkPipelineStageFlags DstStageFlags,VkAccessFlags SrcAccessFlags,VkAccessFlags DstAccessFlags,VkImageLayout SrcLayout,VkImageLayout DstLayout,const VkImageSubresourceRange & SubresRange)
```

AST · строки 613–628

```
616 Записывает в ImgBarrier.sType значение VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2
617 Записывает в ImgBarrier.pNext значение nullptr
618 Записывает в ImgBarrier.srcStageMask значение SrcStageFlags
619 Записывает в ImgBarrier.dstStageMask значение DstStageFlags
620 Записывает в ImgBarrier.srcAccessMask значение SrcAccessFlags
621 Записывает в ImgBarrier.dstAccessMask значение DstAccessFlags
622 Записывает в ImgBarrier.oldLayout значение SrcLayout
623 Записывает в ImgBarrier.newLayout значение DstLayout
624 Записывает в ImgBarrier.srcQueueFamilyIndex значение VK_QUEUE_FAMILY_IGNORED
625 Записывает в ImgBarrier.dstQueueFamilyIndex значение VK_QUEUE_FAMILY_IGNORED
626 Записывает в ImgBarrier.image значение Image
627 Записывает в ImgBarrier.subresourceRange значение SubresRange
```

<a id="sym-1596736"></a>

## SetupImageBarrierEntireRes

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 630 · function

```
void SetupImageBarrierEntireRes(VkImageMemoryBarrier2 & ImgBarrier,VkImage Image,VkPipelineStageFlags SrcStageFlags,VkPipelineStageFlags DstStageFlags,VkAccessFlags SrcAccessFlags,VkAccessFlags DstAccessFlags,VkImageLayout SrcLayout,VkImageLayout DstLayout,VkImageAspectFlags AspectMask)
```

AST · строки 630–640

```
633 Объявляет — VkImageSubresourceRange SubresRange;
634 Записывает в SubresRange.aspectMask значение AspectMask
635 Записывает в SubresRange.baseMipLevel значение 0
636 Записывает в SubresRange.levelCount значение VK_REMAINING_MIP_LEVELS
637 Записывает в SubresRange.baseArrayLayer значение 0
638 Записывает в SubresRange.layerCount значение VK_REMAINING_ARRAY_LAYERS
639 Вызывает SetupImageBarrier(ImgBarrier, Image, SrcStageFlags, DstStageFlags, SrcAccessFlags, DstAccessFlags, SrcLayout, DstLayout, SubresRange)
```

<a id="sym-1596737"></a>

## FVulkanDynamicRHI::RHICreateTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 643 · function

```
void FVulkanDynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 643–679

```
645 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHICreateTransition)
647 Объявляет — const ERHIPipeline SrcPipelines = CreateInfo.SrcPipelines;
648 Объявляет — const ERHIPipeline DstPipelines = CreateInfo.DstPipelines;
650 Объявляет — FVulkanTransitionData* Data = new (Transition->GetPrivateData<FVulkanTransitionData>()) FVulkanTransitionData;
651 Записывает в Data->TransitionInfos значение CreateInfo.TransitionInfos
652 Записывает в Data->SrcPipelines значение SrcPipelines
653 Записывает в Data->DstPipelines значение DstPipelines
656 Если ((SrcPipelines != DstPipelines) && (Device->NeedsQueueFamilyOwnershipTransfers() || !EnumHasAnyFlags(CreateInfo.Flags, ERHITransitionCreateFlags::NoFence)))
658   Записывает в Data->Semaphore значение new FVulkanSemaphore(*Device)
662 Если (GVulkanAllowSplitBarriers && (GVulkanMaxBarriersPerBatch <= 0) && Device->SupportsParallelRendering() && (SrcPipelines == DstPipelines) && !EnumHasAnyFlags(CreateInfo.Flags, ERHITransitionCreateFlags::NoSplit))
666   Объявляет — bool bIncludesHostSync = false;
667   Перебор — for (const FRHITransitionInfo& Info : Data->TransitionInfos)
669     Если (EnumHasAnyFlags(Info.AccessBefore, ERHIAccess::CPURead) || EnumHasAnyFlags(Info.AccessAfter, ERHIAccess::CPURead))
671       Записывает в bIncludesHostSync значение true
672       Выходит из ближайшего цикла или switch — break;
677   Записывает в Data->EventHandle значение !bIncludesHostSync ? Device->GetBarrierEvent() : VK_NULL_HANDLE
```

<a id="sym-1596738"></a>

## FVulkanDynamicRHI::RHIReleaseTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 681 · function

```
void FVulkanDynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

AST · строки 681–684

```
683 Вызывает Transition->GetPrivateData<FVulkanTransitionData>()->~FVulkanTransitionData()
```

<a id="sym-1596739"></a>

## ConvertTransitionToBarriers

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 716 · function

```
void ConvertTransitionToBarriers(FVulkanCommandListContext & Context,const FVulkanTransitionData & Data,BarrierArrayType & OutBarriers)
```

AST · строки 716–992

```
718 Операция — using MemoryBarrierType = typename decltype(OutBarriers.MemoryBarriers)::ElementType;
719 Операция — using BufferBarrierType = typename decltype(OutBarriers.BufferBarriers)::ElementType;
720 Операция — using ImageBarrierType = typename decltype(OutBarriers.ImageBarriers)::ElementType;
723 Объявляет — constexpr bool bIsLegacyBarrier = std::is_same_v<FLegacyBarrierArrays, BarrierArrayType>;
726 Объявляет — int32 NumTextures = 0, NumBuffers = 0;
727 Перебор — for (const FRHITransitionInfo& Info : Data.TransitionInfos)
729   Если (!Info.Resource)
731     Переходит к следующей итерации — continue;
734   Если (EnumHasAnyFlags(Info.AccessAfter, ERHIAccess::Discard))
737     Переходит к следующей итерации — continue;
740   Если (Info.Type == FRHITransitionInfo::EType::Texture)
743     Объявляет — FVulkanTexture* Texture = ResourceCast(Info.Texture);
744     Если (Texture->GetCpuReadbackBuffer() == nullptr)
746       Операция — ++NumTextures
748     Переходит к следующей итерации — continue;
751   Если (Info.Type == FRHITransitionInfo::EType::UAV)
753     Объявляет — FVulkanUnorderedAccessView* UAV = ResourceCast(Info.UAV);
754     Если (UAV->IsTexture())
756       Операция — ++NumTextures
757       Переходит к следующей итерации — continue;
761   Если (Data.SrcPipelines != Data.DstPipelines)
763     Операция — ++NumBuffers
769 Если (!GVulkanUseMemoryBarrierOpt)
771   Вызывает OutBarriers.BufferBarriers.Reserve(OutBarriers.BufferBarriers.Num() + NumBuffers)
773 Вызывает OutBarriers.ImageBarriers.Reserve(OutBarriers.ImageBarriers.Num() + NumTextures)
776 Объявляет — const ERHIAccess DepthStencilFlags = ERHIAccess::DSVRead | ERHIAccess::DSVWrite;
778 Перебор — for (const FRHITransitionInfo& Info : Data.TransitionInfos)
780   Если (!Info.Resource)
782     Переходит к следующей итерации — continue;
785   Если (Info.AccessAfter == ERHIAccess::Discard)
788     Переходит к следующей итерации — continue;
791   Объявляет — const UE::RHICore::FResourceState ResourceState(Context, Data.SrcPipelines, Data.DstPipelines, Info);
793   Объявляет — FVulkanBuffer* Buffer = nullptr;
794   Объявляет — FVulkanTexture* Texture = nullptr;
795   Объявляет — FRHITransitionInfo::EType UnderlyingType = Info.Type;
796   Объявляет — uint32 UsageFlags = 0;
798   Выбор ветви — switch (Info.Type)
800     Ветка FRHITransitionInfo::EType::Texture
802       Записывает в Texture значение ResourceCast(Info.Texture)
803       Если (Texture->GetCpuReadbackBuffer())
805         Записывает в Texture значение nullptr
807       Выходит из ближайшего цикла или switch — break;
810     Ветка FRHITransitionInfo::EType::Buffer
812       Записывает в Buffer значение ResourceCast(Info.Buffer)
813       Записывает в UsageFlags значение Buffer->GetBufferUsageFlags()
814       Выходит из ближайшего цикла или switch — break;
817     Ветка FRHITransitionInfo::EType::UAV
819       Объявляет — FVulkanUnorderedAccessView* UAV = ResourceCast(Info.UAV);
820       Если (UAV->IsTexture())
822         Записывает в Texture значение ResourceCast(UAV->GetTexture())
823         Записывает в UnderlyingType значение FRHITransitionInfo::EType::Texture
825       Иначе
827         Записывает в Buffer значение ResourceCast(UAV->GetBuffer())
828         Записывает в UnderlyingType значение FRHITransitionInfo::EType::Buffer
829         Записывает в UsageFlags значение Buffer->GetBufferUsageFlags()
831       Выходит из ближайшего цикла или switch — break;
834     Ветка FRHITransitionInfo::EType::BVH
837       Выходит из ближайшего цикла или switch — break;
840     Ветка default
841       Вызывает checkNoEntry()
842       Переходит к следующей итерации — continue;
845   Объявляет — VkPipelineStageFlags SrcStageMask, DstStageMask;
846   Объявляет — VkAccessFlags SrcAccessFlags, DstAccessFlags;
847   Объявляет — VkImageLayout SrcLayout, DstLayout;
849   Объявляет — const bool bIsDepthStencil = Texture && Texture->IsDepthOrStencilAspect();
851   Если (bIsDepthStencil)
854     Записывает в SrcLayout значение FVulkanPipelineBarrier::GetDepthOrStencilLayout(ResourceState.AccessBefore)
855     Записывает в DstLayout значение FVulkanPipelineBarrier::GetDepthOrStencilLayout(ResourceState.AccessAfter)
856     Вызывает GetDepthOrStencilStageAndAccessFlags(ResourceState.AccessBefore, SrcStageMask, SrcAccessFlags)
857     Вызывает GetDepthOrStencilStageAndAccessFlags(ResourceState.AccessAfter, DstStageMask, DstAccessFlags)
859   Иначе
862     Объявляет — const bool bSupportsReadOnlyOptimal = (Texture == nullptr) || Texture->SupportsSampling();
864     Вызывает GetVkStageAndAccessFlags(ResourceState.AccessBefore, UnderlyingType, UsageFlags, bIsDepthStencil, bSupportsReadOnlyOptimal, SrcStageMask, SrcAccessFlags, SrcLayout, true)
865     Вызывает GetVkStageAndAccessFlags(ResourceState.AccessAfter, UnderlyingType, UsageFlags, bIsDepthStencil, bSupportsReadOnlyOptimal, DstStageMask, DstAccessFlags, DstLayout, false)
868     Если (!GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess)
872       Объявляет — const bool bKeepVertex = Texture && EnumHasAnyFlags(ResourceState.AccessAfter, ERHIAccess::SRVGraphicsNonPixel) && !EnumHasAnyFlags(ResourceState.AccessAfter, ERHIAccess::SRVGraphicsPixel);
873       Если (!bKeepVertex && !VKHasAllFlags(SrcStageMask, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT))
875         Обновляет DstStageMask операцией &= с ~(VK_PIPELINE_STAGE_VERTEX_SHADER_BIT | VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT)
881   Если (bIsLegacyBarrier)
883     Обновляет OutBarriers.SrcStageMask операцией |= с SrcStageMask
884     Обновляет OutBarriers.DstStageMask операцией |= с DstStageMask
888   Если ((Data.SrcPipelines == Data.DstPipelines) && (Texture == nullptr || (SrcLayout == DstLayout)) && GVulkanUseMemoryBarrierOpt)
890     Если (OutBarriers.MemoryBarriers.Num() == 0)
892       Объявляет — MemoryBarrierType& NewBarrier = OutBarriers.MemoryBarriers.AddZeroed_GetRef();
893       Записывает в NewBarrier.sType значение bIsLegacyBarrier ? VK_STRUCTURE_TYPE_MEMORY_BARRIER : VK_STRUCTURE_TYPE_MEMORY_BARRIER_2
896     Объявляет — const VkAccessFlags ReadMask = VK_ACCESS_INDIRECT_COMMAND_READ_BIT | VK_ACCESS_INDEX_READ_BIT | VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT | VK_ACCESS_UNIFORM_READ_BIT | VK_ACCESS_INPUT_ATTACHMENT_READ_BIT | VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_MEMORY_READ_BIT;
901     Объявляет — MemoryBarrierType& MemoryBarrier = OutBarriers.MemoryBarriers[0];
904     Объявляет — const bool SrcAccessIsRead = ((SrcAccessFlags & (~ReadMask)) == 0);
905     Если (!SrcAccessIsRead)
907       Обновляет MemoryBarrier.srcAccessMask операцией |= с SrcAccessFlags
908       Обновляет MemoryBarrier.dstAccessMask операцией |= с DstAccessFlags
911     Если (!bIsLegacyBarrier)
913       Обновляет MemoryBarrier.srcStageMask операцией |= с SrcStageMask
914       Обновляет MemoryBarrier.dstStageMask операцией |= с DstStageMask
917   Иначе
917     Если (Buffer != nullptr)
919       Объявляет — BufferBarrierType& BufferBarrier = OutBarriers.BufferBarriers.AddZeroed_GetRef();
920       Записывает в BufferBarrier.sType значение bIsLegacyBarrier ? VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER : VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2
921       Записывает в BufferBarrier.srcAccessMask значение SrcAccessFlags
922       Записывает в BufferBarrier.dstAccessMask значение DstAccessFlags
923       Записывает в BufferBarrier.srcQueueFamilyIndex значение VK_QUEUE_FAMILY_IGNORED
924       Записывает в BufferBarrier.dstQueueFamilyIndex значение VK_QUEUE_FAMILY_IGNORED
926       Объявляет — const VulkanRHI::FVulkanAllocation& BufferAlloc = Buffer->GetCurrentAllocation();
927       Записывает в BufferBarrier.buffer значение BufferAlloc.GetBufferHandle()
928       Записывает в BufferBarrier.offset значение BufferAlloc.Offset
929       Записывает в BufferBarrier.size значение BufferAlloc.Size
931       Если (!bIsLegacyBarrier)
933         Записывает в BufferBarrier.srcStageMask значение SrcStageMask
934         Записывает в BufferBarrier.dstStageMask значение DstStageMask
937     Иначе
937       Если (Texture != nullptr)
939         Объявляет — const VkImageAspectFlags AspectFlags = bIsDepthStencil ? GetDepthStencilAspectMask(Info.PlaneSlice) : Texture->GetFullAspectMask();
941         Объявляет — ImageBarrierType& ImageBarrier = OutBarriers.ImageBarriers.AddZeroed_GetRef();
942         Записывает в ImageBarrier.sType значение bIsLegacyBarrier ? VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER : VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2
943         Записывает в ImageBarrier.srcAccessMask значение SrcAccessFlags
944         Записывает в ImageBarrier.dstAccessMask значение DstAccessFlags
945         Записывает в ImageBarrier.oldLayout значение SrcLayout
946         Записывает в ImageBarrier.newLayout значение DstLayout
947         Записывает в ImageBarrier.srcQueueFamilyIndex значение VK_QUEUE_FAMILY_IGNORED
948         Записывает в ImageBarrier.dstQueueFamilyIndex значение VK_QUEUE_FAMILY_IGNORED
949         Записывает в ImageBarrier.image значение Texture->Image
954         Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
955         Объявляет — const bool bUseAllSlices = (Desc.Dimension == ETextureDimension::Texture3D) && Context.Device.GetOptionalExtensions().HasKHRMaintenance9 && !EnumHasAnyFlags(Desc.Flags, TexCreate_ReservedResource);
961         Записывает в ImageBarrier.subresourceRange значение { .aspectMask = AspectFlags, .baseMipLevel = Info.IsAllMips() ? 0u : Info.MipIndex, .levelCount = Info.IsAllMips() ? VK_REMAINING_MIP_LEVELS : 1u, .baseArrayLayer = Info.IsAllArraySlices() ? 0u : Info.ArraySlice, .layerCount = (Info.IsAllArraySlices() || bUseAllSlices) ? VK_REMAINING_ARRAY_LAYERS : 1u }
969         Если (bIsLegacyBarrier)
971           Объявляет — FImageBarrierExtraData& ExtraData = OutBarriers.ImageExtraData.AddDefaulted_GetRef();
971           Операция — ;
972           Записывает в ExtraData.BaseTexture значение Texture
973           Записывает в ExtraData.IsAliasingBarrier значение (ResourceState.AccessBefore == ERHIAccess::Discard)
975           Если (Texture->IsDepthOrStencilAspect())
977             Записывает в ExtraData.PlaneAccess значение ResourceState.AccessAfter
978             Записывает в ExtraData.PlaneSlice значение Info.PlaneSlice
981         Иначе
983           Записывает в ImageBarrier.srcStageMask значение SrcStageMask
984           Записывает в ImageBarrier.dstStageMask значение DstStageMask
987       Иначе
989         Вызывает checkf(false, TEXT("Transition with no resource!"))
```

<a id="sym-1596740"></a>

## MergeBarrierAccessMask

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 995 · function

```
void MergeBarrierAccessMask(MemoryBarrierType & MemoryBarrier,VkAccessFlags InSrcAccessFlags,VkAccessFlags InDstAccessFlags)
```

AST · строки 995–1008

```
997 Объявляет — const VkAccessFlags ReadMask = VK_ACCESS_INDIRECT_COMMAND_READ_BIT | VK_ACCESS_INDEX_READ_BIT | VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT | VK_ACCESS_UNIFORM_READ_BIT | VK_ACCESS_INPUT_ATTACHMENT_READ_BIT | VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_MEMORY_READ_BIT;
1002 Объявляет — const bool SrcAccessIsRead = ((InSrcAccessFlags & (~ReadMask)) == 0);
1003 Если (!SrcAccessIsRead)
1005   Обновляет MemoryBarrier.srcAccessMask операцией |= с InSrcAccessFlags
1006   Обновляет MemoryBarrier.dstAccessMask операцией |= с InDstAccessFlags
```

<a id="sym-1596741"></a>

## DowngradeBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1010 · function

```
void DowngradeBarrier(VkMemoryBarrier & OutBarrier,const VkMemoryBarrier2 & InBarrier)
```

AST · строки 1010–1016

```
1012 Записывает в OutBarrier.sType значение VK_STRUCTURE_TYPE_MEMORY_BARRIER
1013 Записывает в OutBarrier.pNext значение InBarrier.pNext
1014 Записывает в OutBarrier.srcAccessMask значение InBarrier.srcAccessMask
1015 Записывает в OutBarrier.dstAccessMask значение InBarrier.dstAccessMask
```

<a id="sym-1596742"></a>

## DowngradeBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1018 · function

```
void DowngradeBarrier(VkBufferMemoryBarrier & OutBarrier,const VkBufferMemoryBarrier2 & InBarrier)
```

AST · строки 1018–1029

```
1020 Записывает в OutBarrier.sType значение VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER
1021 Записывает в OutBarrier.pNext значение InBarrier.pNext
1022 Записывает в OutBarrier.srcAccessMask значение InBarrier.srcAccessMask
1023 Записывает в OutBarrier.dstAccessMask значение InBarrier.dstAccessMask
1024 Записывает в OutBarrier.srcQueueFamilyIndex значение InBarrier.srcQueueFamilyIndex
1025 Записывает в OutBarrier.dstQueueFamilyIndex значение InBarrier.dstQueueFamilyIndex
1026 Записывает в OutBarrier.buffer значение InBarrier.buffer
1027 Записывает в OutBarrier.offset значение InBarrier.offset
1028 Записывает в OutBarrier.size значение InBarrier.size
```

<a id="sym-1596743"></a>

## DowngradeBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1031 · function

```
void DowngradeBarrier(VkImageMemoryBarrier & OutBarrier,const VkImageMemoryBarrier2 & InBarrier)
```

AST · строки 1031–1043

```
1033 Записывает в OutBarrier.sType значение VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER
1034 Записывает в OutBarrier.pNext значение InBarrier.pNext
1035 Записывает в OutBarrier.srcAccessMask значение InBarrier.srcAccessMask
1036 Записывает в OutBarrier.dstAccessMask значение InBarrier.dstAccessMask
1037 Записывает в OutBarrier.oldLayout значение InBarrier.oldLayout
1038 Записывает в OutBarrier.newLayout значение InBarrier.newLayout
1039 Записывает в OutBarrier.srcQueueFamilyIndex значение InBarrier.srcQueueFamilyIndex
1040 Записывает в OutBarrier.dstQueueFamilyIndex значение InBarrier.dstQueueFamilyIndex
1041 Записывает в OutBarrier.image значение InBarrier.image
1042 Записывает в OutBarrier.subresourceRange значение InBarrier.subresourceRange
```

<a id="sym-1596744"></a>

## DowngradeBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1046 · function

```
void DowngradeBarrier(DstArrayType & TargetArray,const BarrierType & SrcBarrier,VkPipelineStageFlags & MergedSrcStageMask,VkPipelineStageFlags & MergedDstStageMask)
```

AST · строки 1046–1052

```
1048 Объявляет — auto& DstBarrier = TargetArray.AddDefaulted_GetRef();
1049 Вызывает DowngradeBarrier(DstBarrier, SrcBarrier)
1050 Обновляет MergedSrcStageMask операцией |= с SrcBarrier.srcStageMask
1051 Обновляет MergedDstStageMask операцией |= с SrcBarrier.dstStageMask
```

<a id="sym-1596745"></a>

## DowngradeBarrierArray

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1055 · function

```
void DowngradeBarrierArray(DstArrayType & TargetArray,const SrcArrayType & SrcArray,VkPipelineStageFlags & MergedSrcStageMask,VkPipelineStageFlags & MergedDstStageMask)
```

AST · строки 1055–1065

```
1057 Вызывает TargetArray.Reserve(TargetArray.Num() + SrcArray.Num())
1058 Перебор — for (const auto& SrcBarrier : SrcArray)
1060   Объявляет — auto& DstBarrier = TargetArray.AddDefaulted_GetRef();
1061   Вызывает DowngradeBarrier(DstBarrier, SrcBarrier)
1062   Обновляет MergedSrcStageMask операцией |= с SrcBarrier.srcStageMask
1063   Обновляет MergedDstStageMask операцией |= с SrcBarrier.dstStageMask
```

<a id="sym-1596746"></a>

## MergeDepthStencilLayouts

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1069 · function

```
void MergeDepthStencilLayouts(BarrierArrayType & TargetArray)
```

AST · строки 1069–1094

```
1071 Перебор — for (auto& Barrier : TargetArray)
1073   Если (VKHasAnyFlags(Barrier.subresourceRange.aspectMask, (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT)))
1075     Если (Barrier.newLayout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL)
1077       Записывает в Barrier.newLayout значение VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
1079     Иначе
1079       Если (Barrier.newLayout == VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL)
1081         Записывает в Barrier.newLayout значение VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
1084     Если (Barrier.oldLayout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL)
1086       Записывает в Barrier.oldLayout значение VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
1088     Иначе
1088       Если (Barrier.oldLayout == VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL)
1090         Записывает в Barrier.oldLayout значение VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
```

<a id="sym-1596747"></a>

## MergePlanes

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1106 · function

```
void MergePlanes(VkImageMemoryBarrier * ImageBarriers,const FImageBarrierExtraData * RemainingExtras,int32 RemainingCount)
```

AST · строки 1106–1179

```
1108 Объявляет — VkImageMemoryBarrier& ImageBarrier = ImageBarriers[0];
1109 Объявляет — FVulkanTexture* Texture = RemainingExtras->BaseTexture;
1110 Вызывает check(Texture->Image == ImageBarrier.image)
1111 Вызывает check(ImageBarrier.newLayout != VK_IMAGE_LAYOUT_UNDEFINED)
1112 Вызывает check((ImageBarrier.oldLayout != VK_IMAGE_LAYOUT_UNDEFINED) || RemainingExtras->IsAliasingBarrier)
1115 Если (Texture->IsDepthOrStencilAspect())
1117   Если (Texture->GetFullAspectMask() != ImageBarrier.subresourceRange.aspectMask)
1119     Вызывает check(VKHasAnyFlags(ImageBarrier.subresourceRange.aspectMask, VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT))
1121     Объявляет — const VkImageAspectFlagBits OtherAspectMask = (VkImageAspectFlagBits)(Texture->GetFullAspectMask() ^ ImageBarrier.subresourceRange.aspectMask);
1122     Объявляет — VkImageMemoryBarrier* OtherAspectImageBarrier = nullptr;
1123     Цикл — for (int32 OtherBarrierIndex = 0; OtherBarrierIndex < RemainingCount; ++OtherBarrierIndex)
1125       Объявляет — VkImageMemoryBarrier& OtherImageBarrier = ImageBarriers[OtherBarrierIndex];
1126       Объявляет — FVulkanTexture* OtherTexture = RemainingExtras[OtherBarrierIndex].BaseTexture;
1127       Если ((OtherTexture->Image == ImageBarrier.image) && (OtherImageBarrier.subresourceRange.aspectMask == OtherAspectMask))
1129         Вызывает check(ImageBarrier.subresourceRange.baseArrayLayer == OtherImageBarrier.subresourceRange.baseArrayLayer)
1130         Вызывает check(ImageBarrier.subresourceRange.baseMipLevel == OtherImageBarrier.subresourceRange.baseMipLevel)
1132         Записывает в OtherAspectImageBarrier значение &OtherImageBarrier
1134         Выходит из ближайшего цикла или switch — break;
1138     Объявляет — VkImageLayout OtherAspectOldLayout, OtherAspectNewLayout;
1139     Если (OtherAspectImageBarrier)
1141       Записывает в OtherAspectOldLayout значение OtherAspectImageBarrier->oldLayout
1142       Записывает в OtherAspectNewLayout значение OtherAspectImageBarrier->newLayout
1145       Записывает в OtherAspectImageBarrier->subresourceRange.aspectMask значение 0
1147     Иначе
1149       Объявляет — ERHIAccess OtherPlaneAccess = Texture->AllPlanesTrackedAccess[ImageBarrier.subresourceRange.aspectMask == VK_IMAGE_ASPECT_DEPTH_BIT ? 0 : 1];
1151       Записывает в OtherAspectOldLayout значение OtherAspectNewLayout = FVulkanPipelineBarrier::GetDepthOrStencilLayout(OtherPlaneAccess)
1155     Если (OtherAspectMask == VK_IMAGE_ASPECT_STENCIL_BIT)
1157       Записывает в ImageBarrier.oldLayout значение VulkanRHI::GetMergedDepthStencilLayout(ImageBarrier.oldLayout, OtherAspectOldLayout)
1158       Записывает в ImageBarrier.newLayout значение VulkanRHI::GetMergedDepthStencilLayout(ImageBarrier.newLayout, OtherAspectNewLayout)
1160     Иначе
1162       Записывает в ImageBarrier.oldLayout значение VulkanRHI::GetMergedDepthStencilLayout(OtherAspectOldLayout, ImageBarrier.oldLayout)
1163       Записывает в ImageBarrier.newLayout значение VulkanRHI::GetMergedDepthStencilLayout(OtherAspectNewLayout, ImageBarrier.newLayout)
1166     Обновляет ImageBarrier.subresourceRange.aspectMask операцией |= с OtherAspectMask
1168   Иначе
1171     Записывает в ImageBarrier.oldLayout значение VulkanRHI::GetMergedDepthStencilLayout(ImageBarrier.oldLayout, ImageBarrier.oldLayout)
1172     Записывает в ImageBarrier.newLayout значение VulkanRHI::GetMergedDepthStencilLayout(ImageBarrier.newLayout, ImageBarrier.newLayout)
1177 Вызывает check((ImageBarrier.oldLayout != VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL) && (ImageBarrier.oldLayout != VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL))
1178 Вызывает check((ImageBarrier.newLayout != VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL) && (ImageBarrier.newLayout != VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL))
```

<a id="sym-1596748"></a>

## ProcessTransitionLegacy

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1182 · function

```
void ProcessTransitionLegacy(FVulkanCommandListContext & Context,TArrayView<const FRHITransition * > & Transitions)
```

AST · строки 1182–1245

```
1184 Перебор — for (const FRHITransition* Transition : Transitions)
1186   Объявляет — const FVulkanTransitionData* Data = Transition->GetPrivateData<FVulkanTransitionData>();
1188   Объявляет — const bool bIsSingleQueue = IsSingleRHIPipeline(Data->SrcPipelines) && (Data->SrcPipelines == Data->DstPipelines);
1189   Вызывает checkf(bIsSingleQueue, TEXT("Devices without support for Sync2 should not be using async compute."))
1191   Ветка препроцессора — #if DO_GUARD_SLOW
1192     Вызывает checkf(EnumHasAnyFlags(Data->SrcPipelines, Context.GetPipeline()) && EnumHasAnyFlags(Data->DstPipelines, Context.GetPipeline()), TEXT("The pipelines for this transition are [%s -> %s], but it's submitted on the [%s] queue."), *GetRHIPipelineName(Data->SrcPipelines), *GetRHIPipelineName(Data->DstPipelines), *GetRHIPipelineName(Context.GetPipeline()) )
1200   Объявляет — FLegacyBarrierArrays BarrierArrays;
1201   Вызывает ConvertTransitionToBarriers(Context, *Data, BarrierArrays)
1204   Цикл — for (int32 Index = 0; Index < BarrierArrays.ImageExtraData.Num(); ++Index)
1206     Объявляет — const FImageBarrierExtraData* RemainingExtras = &BarrierArrays.ImageExtraData[Index];
1207     Объявляет — VkImageMemoryBarrier* RemainingBarriers = &BarrierArrays.ImageBarriers[Index];
1209     Если (RemainingExtras->BaseTexture->IsDepthOrStencilAspect())
1211       Записывает в RemainingExtras->BaseTexture->AllPlanesTrackedAccess[RemainingExtras->PlaneSlice] значение RemainingExtras->PlaneAccess
1214     Если ((RemainingBarriers->image != VK_NULL_HANDLE) && (RemainingBarriers->subresourceRange.aspectMask != 0))
1216       Объявляет — const int32 RemainingCount = BarrierArrays.ImageExtraData.Num() - Index;
1217       Вызывает MergePlanes(RemainingBarriers, RemainingExtras, RemainingCount)
1222   Цикл — for (int32 DstIndex = 0; DstIndex < BarrierArrays.ImageBarriers.Num();)
1224     Если ((BarrierArrays.ImageBarriers[DstIndex].image == VK_NULL_HANDLE) || ((BarrierArrays.ImageBarriers[DstIndex].subresourceRange.aspectMask == 0)))
1226       Вызывает BarrierArrays.ImageBarriers.RemoveAtSwap(DstIndex)
1228     Иначе
1230       Операция — ++DstIndex
1235   Если (BarrierArrays.MemoryBarriers.Num() || BarrierArrays.BufferBarriers.Num() || BarrierArrays.ImageBarriers.Num())
1238     Вызывает VulkanRHI::vkCmdPipelineBarrier(Context.GetCommandBuffer().GetHandle(), BarrierArrays.SrcStageMask, BarrierArrays.DstStageMask, 0 /*VkDependencyFlags*/, BarrierArrays.MemoryBarriers.Num(), BarrierArrays.MemoryBarriers.GetData(), BarrierArrays.BufferBarriers.Num(), BarrierArrays.BufferBarriers.GetData(), BarrierArrays.ImageBarriers.Num(), BarrierArrays.ImageBarriers.GetData())
```

<a id="sym-1596749"></a>

## MaskSupportedAsyncFlags

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1258 · function

```
void MaskSupportedAsyncFlags(FVulkanDevice & Device,TArray<BarrierType> & InOutBarriers,bool bMaskSrc,bool bMaskDst,bool bRemoveEmpty)
```

AST · строки 1258–1281

```
1260 Объявляет — const VkPipelineStageFlags SupportedComputeStageMask = Device.GetComputeQueue()->GetSupportedStageBits();
1261 Объявляет — const VkAccessFlags SupportedComputeAccessMasks = Device.GetComputeQueue()->GetSupportedAccessFlags();
1263 Цикл — for (int32 Index = InOutBarriers.Num() - 1; Index >= 0; --Index)
1265   Объявляет — BarrierType& Barrier = InOutBarriers[Index];
1266   Если (bMaskSrc)
1268     Обновляет Barrier.srcStageMask операцией &= с SupportedComputeStageMask
1269     Обновляет Barrier.srcAccessMask операцией &= с SupportedComputeAccessMasks
1271   Если (bMaskDst)
1273     Обновляет Barrier.dstStageMask операцией &= с SupportedComputeStageMask
1274     Обновляет Barrier.dstAccessMask операцией &= с SupportedComputeAccessMasks
1276   Если (bRemoveEmpty && ((Barrier.srcStageMask == 0) || (Barrier.dstStageMask == 0)))
1278     Вызывает InOutBarriers.RemoveAtSwap(Index)
```

<a id="sym-1596750"></a>

## PatchCrossPipeTransitions

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1286 · function

```
void PatchCrossPipeTransitions(TArray<BarrierType> & Barriers,FVulkanCommandListContext & Context,ERHIPipeline SrcPipelines,ERHIPipeline DstPipelines,bool bIsBeginTransition)
```

AST · строки 1286–1367

```
1288 Объявляет — const ERHIPipeline ExecutingPipeline = Context.GetPipeline();
1289 Объявляет — const uint32 GraphicsFamilyIndex = Context.Device.GetGraphicsQueue()->GetFamilyIndex();
1290 Объявляет — const uint32 ComputeFamilyIndex = Context.Device.GetComputeQueue()->GetFamilyIndex();
1293 Если (IsSingleRHIPipeline(SrcPipelines) && IsSingleRHIPipeline(DstPipelines))
1295   Цикл — for (int32 Index = 0; Index < Barriers.Num(); ++Index)
1297     Объявляет — BarrierType& Barrier = Barriers[Index];
1299     Записывает в Barrier.srcQueueFamilyIndex значение (SrcPipelines == ERHIPipeline::Graphics) ? GraphicsFamilyIndex : ComputeFamilyIndex
1300     Записывает в Barrier.dstQueueFamilyIndex значение (DstPipelines == ERHIPipeline::Graphics) ? GraphicsFamilyIndex : ComputeFamilyIndex
1302     Если (bIsBeginTransition)
1305       Вызывает check(SrcPipelines == ExecutingPipeline)
1306       Записывает в Barrier.dstAccessMask значение 0
1308     Иначе
1311       Вызывает check(DstPipelines == ExecutingPipeline)
1312       Записывает в Barrier.srcAccessMask значение 0
1316 Иначе
1319   Объявляет — const bool bSrcIsGraphics = ((SrcPipelines == ERHIPipeline::Graphics) || (DstPipelines == ERHIPipeline::AsyncCompute));
1322   Вызывает MaskSupportedAsyncFlags(Context.Device, Barriers, !bSrcIsGraphics, bSrcIsGraphics, false)
1324   Цикл — for (int32 Index = 0; Index < Barriers.Num(); ++Index)
1326     Объявляет — BarrierType& Barrier = Barriers[Index];
1329     Если (bSrcIsGraphics)
1331       Записывает в Barrier.srcQueueFamilyIndex значение GraphicsFamilyIndex
1332       Записывает в Barrier.dstQueueFamilyIndex значение ComputeFamilyIndex
1334     Иначе
1336       Записывает в Barrier.srcQueueFamilyIndex значение ComputeFamilyIndex
1337       Записывает в Barrier.dstQueueFamilyIndex значение GraphicsFamilyIndex
1341     Если (std::is_same_v<BarrierType, VkImageMemoryBarrier2>)
1343       Если (IsSingleRHIPipeline(SrcPipelines))
1345         Записывает в Barrier.oldLayout значение Barrier.newLayout
1347       Иначе
1347         Если (IsSingleRHIPipeline(DstPipelines))
1349           Записывает в Barrier.newLayout значение Barrier.oldLayout
1353     Если (bIsBeginTransition)
1356       Вызывает check(EnumHasAllFlags(SrcPipelines, ExecutingPipeline))
1357       Записывает в Barrier.dstAccessMask значение 0
1359     Иначе
1362       Вызывает check(EnumHasAllFlags(DstPipelines, ExecutingPipeline))
1363       Записывает в Barrier.srcAccessMask значение 0
```

<a id="sym-1596751"></a>

## SendBatchedBarriers

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1373 · function

```
void SendBatchedBarriers(VkCommandBuffer CommandBuffer,VkDependencyInfo & BatchDependencyInfo,BarrierType * & BarrierPtr,uint32_t & BarrierCountRef,int32 TotalBarrierCount)
```

AST · строки 1373–1383

```
1375 Цикл — for (int32 BatchStartIndex = 0; BatchStartIndex < TotalBarrierCount; BatchStartIndex += GVulkanMaxBarriersPerBatch)
1377   Записывает в BarrierCountRef значение FMath::Min((TotalBarrierCount - BatchStartIndex), GVulkanMaxBarriersPerBatch)
1378   Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(CommandBuffer, &BatchDependencyInfo)
1379   Обновляет BarrierPtr операцией += с BarrierCountRef
1381 Записывает в BarrierPtr значение nullptr
1382 Записывает в BarrierCountRef значение 0
```

<a id="sym-1596752"></a>

## ProcessTransitionSync2

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1388 · function

```
void ProcessTransitionSync2(FVulkanCommandListContext & Context,TArrayView<const FRHITransition * > & Transitions,bool bIsBeginTransition)
```

AST · строки 1388–1562

```
1390 Объявляет — auto SubmitBarriers = [bIsBeginTransition, &Context](TArrayView<const VkMemoryBarrier2> MemoryBarriers, TArrayView<const VkBufferMemoryBarrier2> BufferBarriers, TArrayView<const VkImageMemoryBarrier2> ImageBarriers, VkEvent BarrierEvent = VK_NULL_HANDLE) { if (MemoryBarriers.Num() || BufferBarriers.Num() || ImageBarriers.Num()) { VkDependencyInfo DependencyInfo; DependencyInfo.sType = VK_STRUCTURE_TYPE_DEPENDENCY_INFO; DependencyInfo.pNext = nullptr; DependencyInfo.dependencyFlags = 0; DependencyInfo.memoryBarrierCount = MemoryBarriers.Num(); DependencyInfo.pMemoryBarriers = MemoryBarriers.GetData(); DependencyInfo.bufferMemoryBarrierCount = BufferBarriers.Num(); DependencyInfo.pBufferMemoryBarriers = BufferBarriers.GetData(); DependencyInfo.imageMemoryBarrierCount = ImageBarriers.Num(); DependencyInfo.pImageMemoryBarriers = ImageBarriers.GetData(); if (BarrierEvent) { if (bIsBeginTransition) { Context.GetCommandBuffer().BeginSplitBarrier(BarrierEvent, DependencyInfo); } else { Context.GetCommandBuffer().EndSplitBarrier(BarrierEvent, DependencyInfo); } } else if ((GVulkanMaxBarriersPerBatch <= 0) || ((MemoryBarriers.Num() + BufferBarriers.Num() + ImageBarriers.Num()) < GVulkanMaxBarriersPerBatch)) { VulkanRHI::vkCmdPipelineBarrier2KHR(Context.GetCommandBuffer().GetHandle(), &DependencyInfo); } else { VkDependencyInfo BatchDependencyInfo = DependencyInfo; BatchDependencyInfo.memoryBarrierCount = 0; BatchDependencyInfo.bufferMemoryBarrierCount = 0; BatchDependencyInfo.imageMemoryBarrierCount = 0; VkCommandBuffer CommandBuffer = Context.GetCommandBuffer().GetHandle(); SendBatchedBarriers(CommandBuffer, BatchDependencyInfo, BatchDependencyInfo.pMemoryBarriers, BatchDependencyInfo.memoryBarrierCount, DependencyInfo.memoryBarrierCount); SendBatchedBarriers(CommandBuffer, BatchDependencyInfo, BatchDependencyInfo.pBufferMemoryBarriers, BatchDependencyInfo.bufferMemoryBarrierCount, DependencyInfo.bufferMemoryBarrierCount); SendBatchedBarriers(CommandBuffer, BatchDependencyInfo, BatchDependencyInfo.pImageMemoryBarriers, BatchDependencyInfo.imageMemoryBarrierCount, DependencyInfo.imageMemoryBarrierCount); } } };
1436 Объявляет — TArray<VkImageMemoryBarrier2> TempImageBarriers;
1438 Объявляет — const bool bUseOwnershipTransfers = Context.Device.HasAsyncComputeQueue() && !GVulkanAllowConcurrentImage && Context.Device.NeedsQueueFamilyOwnershipTransfers();
1439 Перебор — for (const FRHITransition* Transition : Transitions)
1441   Объявляет — const FVulkanTransitionData* Data = Transition->GetPrivateData<FVulkanTransitionData>();
1443   Объявляет — const bool bIsSingleQueue = IsSingleRHIPipeline(Data->SrcPipelines) && (Data->SrcPipelines == Data->DstPipelines);
1444   Объявляет — const ERHIPipeline TargetPipeline = bIsBeginTransition ? Data->SrcPipelines : Data->DstPipelines;
1445   Объявляет — const ERHIPipeline OtherPipeline = bIsBeginTransition ? Data->DstPipelines : Data->SrcPipelines;
1446   Объявляет — const ERHIPipeline ExecutingPipeline = Context.GetPipeline();
1448   Вызывает checkf(EnumHasAnyFlags(TargetPipeline, Context.GetPipeline()), TEXT("The %s pipelines for this transition are [%s], but it's submitted on the [%s] queue."), bIsBeginTransition ? TEXT("SRC") : TEXT("DST"), *GetRHIPipelineName(TargetPipeline), *GetRHIPipelineName(Context.GetPipeline()) )
1456   Если (bIsSingleQueue && bIsBeginTransition && !Data->EventHandle)
1458     Переходит к следующей итерации — continue;
1461   Объявляет — FSync2BarrierArrays BarrierArrays;
1462   Вызывает ConvertTransitionToBarriers(Context, *Data, BarrierArrays)
1465   Если (Data->EventHandle)
1467     Вызывает checkf(bIsSingleQueue, TEXT("Split barriers must remain on same queue!"))
1469     Если (BarrierArrays.MemoryBarriers.Num() || BarrierArrays.BufferBarriers.Num() || BarrierArrays.ImageBarriers.Num())
1471       Вызывает SubmitBarriers(MakeArrayView(BarrierArrays.MemoryBarriers), MakeArrayView(BarrierArrays.BufferBarriers), MakeArrayView(BarrierArrays.ImageBarriers), Data->EventHandle)
1473     Иначе
1473       Если (!bIsBeginTransition)
1476         Вызывает Context.Device.ReleaseBarrierEvent(Data->EventHandle)
1479     Переходит к следующей итерации — continue;
1483   Если (IsSingleRHIPipeline(Data->SrcPipelines) && IsSingleRHIPipeline(Data->DstPipelines))
1486     Если (Data->SrcPipelines != Data->DstPipelines)
1488       Если (bUseOwnershipTransfers)
1491         Если (ExecutingPipeline == ERHIPipeline::AsyncCompute)
1493           Вызывает MaskSupportedAsyncFlags(Context.Device, BarrierArrays.BufferBarriers, true, true, true)
1496         Вызывает PatchCrossPipeTransitions(BarrierArrays.ImageBarriers, Context, Data->SrcPipelines, Data->DstPipelines, bIsBeginTransition)
1498       Иначе
1501         Вызывает check((TargetPipeline == ERHIPipeline::Graphics) || (OtherPipeline == ERHIPipeline::Graphics))
1502         Если (ExecutingPipeline != ERHIPipeline::Graphics)
1504           Переходит к следующей итерации — continue;
1509     Вызывает SubmitBarriers(MakeArrayView(BarrierArrays.MemoryBarriers), MakeArrayView(BarrierArrays.BufferBarriers), MakeArrayView(BarrierArrays.ImageBarriers), Data->EventHandle)
1510     Переходит к следующей итерации — continue;
1514   Объявляет — const bool bNeedsPreLayoutChange = (bIsBeginTransition && ((IsSingleRHIPipeline(Data->SrcPipelines) && !IsSingleRHIPipeline(Data->DstPipelines) && (Data->SrcPipelines == ExecutingPipeline))));
1515   Объявляет — const bool bNeedsRelease = (bIsBeginTransition && (bNeedsPreLayoutChange || (IsSingleRHIPipeline(Data->DstPipelines) && !IsSingleRHIPipeline(Data->SrcPipelines) && (Data->DstPipelines != ExecutingPipeline))));
1517   Объявляет — const bool bNeedsPostLayoutChange = (!bIsBeginTransition && (IsSingleRHIPipeline(Data->DstPipelines) && !IsSingleRHIPipeline(Data->SrcPipelines) && (Data->DstPipelines == ExecutingPipeline)));
1518   Объявляет — const bool bNeedsAcquire = (!bIsBeginTransition && (bNeedsPostLayoutChange || (IsSingleRHIPipeline(Data->SrcPipelines) && !IsSingleRHIPipeline(Data->DstPipelines) && (Data->SrcPipelines != ExecutingPipeline))));
1526   Если (bUseOwnershipTransfers && (bNeedsRelease || bNeedsAcquire) && !GVulkanAllowConcurrentImage)
1528     Записывает в TempImageBarriers значение BarrierArrays.ImageBarriers
1529     Вызывает PatchCrossPipeTransitions(TempImageBarriers, Context, Data->SrcPipelines, Data->DstPipelines, bIsBeginTransition)
1532   Если (bNeedsPreLayoutChange)
1535     Если (ExecutingPipeline == ERHIPipeline::AsyncCompute)
1537       Вызывает MaskSupportedAsyncFlags(Context.Device, BarrierArrays.BufferBarriers, false, true, true)
1538       Вызывает MaskSupportedAsyncFlags(Context.Device, BarrierArrays.ImageBarriers, false, true, false)
1541     Вызывает SubmitBarriers(MakeArrayView(BarrierArrays.MemoryBarriers), MakeArrayView(BarrierArrays.BufferBarriers), MakeArrayView(BarrierArrays.ImageBarriers))
1544   Если (TempImageBarriers.Num())
1546     Вызывает SubmitBarriers(MakeArrayView(BarrierArrays.MemoryBarriers), {/* no ownership transfers for buffers */}, MakeArrayView(TempImageBarriers))
1547     Вызывает TempImageBarriers.Reset()
1550   Если (bNeedsPostLayoutChange)
1553     Если (ExecutingPipeline == ERHIPipeline::AsyncCompute)
1555       Вызывает MaskSupportedAsyncFlags(Context.Device, BarrierArrays.BufferBarriers, true, false, true)
1556       Вызывает MaskSupportedAsyncFlags(Context.Device, BarrierArrays.ImageBarriers, true, false, false)
1559     Вызывает SubmitBarriers(MakeArrayView(BarrierArrays.MemoryBarriers), MakeArrayView(BarrierArrays.BufferBarriers), MakeArrayView(BarrierArrays.ImageBarriers))
```

<a id="sym-1596753"></a>

## ProcessTransitionSync2::__anonb7ce71a10102

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1391 · function

```
ProcessTransitionSync2::__anonb7ce71a10102(TArrayView<const VkMemoryBarrier2> MemoryBarriers, TArrayView<const VkBufferMemoryBarrier2> BufferBarriers, TArrayView<const VkImageMemoryBarrier2> ImageBarriers, VkEvent BarrierEvent = VK_NULL_HANDLE)
```

Лямбда AST · строки 1391–1433

```
1390 Захват лямбды — [bIsBeginTransition, &Context]
1392 Если (MemoryBarriers.Num() || BufferBarriers.Num() || ImageBarriers.Num())
1394   Объявляет — VkDependencyInfo DependencyInfo;
1395   Записывает в DependencyInfo.sType значение VK_STRUCTURE_TYPE_DEPENDENCY_INFO
1396   Записывает в DependencyInfo.pNext значение nullptr
1397   Записывает в DependencyInfo.dependencyFlags значение 0
1398   Записывает в DependencyInfo.memoryBarrierCount значение MemoryBarriers.Num()
1399   Записывает в DependencyInfo.pMemoryBarriers значение MemoryBarriers.GetData()
1400   Записывает в DependencyInfo.bufferMemoryBarrierCount значение BufferBarriers.Num()
1401   Записывает в DependencyInfo.pBufferMemoryBarriers значение BufferBarriers.GetData()
1402   Записывает в DependencyInfo.imageMemoryBarrierCount значение ImageBarriers.Num()
1403   Записывает в DependencyInfo.pImageMemoryBarriers значение ImageBarriers.GetData()
1405   Если (BarrierEvent)
1407     Если (bIsBeginTransition)
1409       Вызывает Context.GetCommandBuffer().BeginSplitBarrier(BarrierEvent, DependencyInfo)
1411     Иначе
1413       Вызывает Context.GetCommandBuffer().EndSplitBarrier(BarrierEvent, DependencyInfo)
1416   Иначе
1416     Если ((GVulkanMaxBarriersPerBatch <= 0) || ((MemoryBarriers.Num() + BufferBarriers.Num() + ImageBarriers.Num()) < GVulkanMaxBarriersPerBatch))
1418       Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(Context.GetCommandBuffer().GetHandle(), &DependencyInfo)
1420     Иначе
1422       Объявляет — VkDependencyInfo BatchDependencyInfo = DependencyInfo;
1423       Записывает в BatchDependencyInfo.memoryBarrierCount значение 0
1424       Записывает в BatchDependencyInfo.bufferMemoryBarrierCount значение 0
1425       Записывает в BatchDependencyInfo.imageMemoryBarrierCount значение 0
1427       Объявляет — VkCommandBuffer CommandBuffer = Context.GetCommandBuffer().GetHandle();
1428       Вызывает SendBatchedBarriers(CommandBuffer, BatchDependencyInfo, BatchDependencyInfo.pMemoryBarriers, BatchDependencyInfo.memoryBarrierCount, DependencyInfo.memoryBarrierCount)
1429       Вызывает SendBatchedBarriers(CommandBuffer, BatchDependencyInfo, BatchDependencyInfo.pBufferMemoryBarriers, BatchDependencyInfo.bufferMemoryBarrierCount, DependencyInfo.bufferMemoryBarrierCount)
1430       Вызывает SendBatchedBarriers(CommandBuffer, BatchDependencyInfo, BatchDependencyInfo.pImageMemoryBarriers, BatchDependencyInfo.imageMemoryBarrierCount, DependencyInfo.imageMemoryBarrierCount)
```

<a id="sym-1596754"></a>

## ProcessCrossQueueSemaphores

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1597 · function

```
void ProcessCrossQueueSemaphores(FVulkanCommandListContext & Context,TArrayView<const FRHITransition * > & Transitions,bool bIsBeginTransition)
```

AST · строки 1597–1623

```
1599 Перебор — for (const FRHITransition* Transition : Transitions)
1601   Объявляет — const FVulkanTransitionData* Data = Transition->GetPrivateData<FVulkanTransitionData>();
1602   Если (Data->Semaphore)
1604     Вызывает check(Data->SrcPipelines != Data->DstPipelines)
1605     Если (bIsBeginTransition)
1607       Если ((IsSingleRHIPipeline(Data->SrcPipelines) && (Data->SrcPipelines == Context.GetPipeline())) || (IsSingleRHIPipeline(Data->DstPipelines) && (Data->DstPipelines != Context.GetPipeline())))
1610         Вызывает Context.AddSignalSemaphore(Data->Semaphore)
1613     Иначе
1615       Если ((IsSingleRHIPipeline(Data->DstPipelines) && (Data->DstPipelines == Context.GetPipeline())) || (IsSingleRHIPipeline(Data->SrcPipelines) && (Data->SrcPipelines != Context.GetPipeline())))
1618         Вызывает Context.AddWaitSemaphore(VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, Data->Semaphore)
```

<a id="sym-1596755"></a>

## FVulkanCommandListContext::RHIBeginTransitions

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1632 · function

```
void FVulkanCommandListContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1632–1651

```
1634 Если (Device.SupportsParallelRendering())
1636   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1637     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanBarrierTime)
1640   Объявляет — constexpr bool bIsBeginTransition = true;
1642   Вызывает ProcessTransitionSync2(*this, Transitions, bIsBeginTransition)
1645   Вызывает ProcessCrossQueueSemaphores(*this, Transitions, bIsBeginTransition)
1647 Иначе
```

<a id="sym-1596756"></a>

## FVulkanCommandListContext::RHIEndTransitions

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1653 · function

```
void FVulkanCommandListContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1653–1675

```
1655 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1656   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanBarrierTime)
1659 Если (Device.SupportsParallelRendering())
1661   Объявляет — constexpr bool bIsBeginTransition = false;
1664   Вызывает ProcessCrossQueueSemaphores(*this, Transitions, bIsBeginTransition)
1667   Вызывает HandleReservedResourceCommits(Transitions)
1669   Вызывает ProcessTransitionSync2(*this, Transitions, bIsBeginTransition)
1671 Иначе
1673   Вызывает ProcessTransitionLegacy(*this, Transitions)
```

<a id="sym-1596757"></a>

## FVulkanPipelineBarrier::AddMemoryBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1689 · function

```
void FVulkanPipelineBarrier::AddMemoryBarrier(VkAccessFlags InSrcAccessFlags,VkAccessFlags InDstAccessFlags,VkPipelineStageFlags InSrcStageMask,VkPipelineStageFlags InDstStageMask)
```

AST · строки 1689–1703

```
1691 Если (MemoryBarriers.Num() == 0)
1693   Объявляет — VkMemoryBarrier2& NewBarrier = MemoryBarriers.AddDefaulted_GetRef();
1694   Вызывает ZeroVulkanStruct(NewBarrier, VK_STRUCTURE_TYPE_MEMORY_BARRIER_2)
1698 Объявляет — VkMemoryBarrier2& MemoryBarrier = MemoryBarriers[0];
1700 Вызывает MergeBarrierAccessMask(MemoryBarrier, InSrcAccessFlags, InDstAccessFlags)
1701 Обновляет MemoryBarrier.srcStageMask операцией |= с InSrcStageMask
1702 Обновляет MemoryBarrier.dstStageMask операцией |= с InDstStageMask
```

<a id="sym-1596758"></a>

## FVulkanPipelineBarrier::AddFullImageLayoutTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1710 · function

```
void FVulkanPipelineBarrier::AddFullImageLayoutTransition(const FVulkanTexture & Texture,VkImageLayout SrcLayout,VkImageLayout DstLayout)
```

AST · строки 1710–1727

```
1712 Объявляет — const VkPipelineStageFlags SrcStageMask = GetVkStageFlagsForLayout(SrcLayout);
1713 Объявляет — const VkPipelineStageFlags DstStageMask = GetVkStageFlagsForLayout(DstLayout);
1715 Объявляет — const VkAccessFlags SrcAccessFlags = GetVkAccessMaskForLayout(SrcLayout);
1716 Объявляет — const VkAccessFlags DstAccessFlags = GetVkAccessMaskForLayout(DstLayout);
1718 Объявляет — const VkImageSubresourceRange SubresourceRange = MakeSubresourceRange(Texture.GetFullAspectMask());
1719 Если (Texture.IsDepthOrStencilAspect())
1721   Записывает в SrcLayout значение VulkanRHI::GetMergedDepthStencilLayout(SrcLayout, SrcLayout)
1722   Записывает в DstLayout значение VulkanRHI::GetMergedDepthStencilLayout(DstLayout, DstLayout)
1725 Объявляет — VkImageMemoryBarrier2& ImgBarrier = ImageBarriers.AddDefaulted_GetRef();
1726 Вызывает SetupImageBarrier(ImgBarrier, Texture.Image, SrcStageMask, DstStageMask, SrcAccessFlags, DstAccessFlags, SrcLayout, DstLayout, SubresourceRange)
```

<a id="sym-1596759"></a>

## FVulkanPipelineBarrier::AddImageLayoutTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1729 · function

```
void FVulkanPipelineBarrier::AddImageLayoutTransition(VkImage Image,VkImageLayout SrcLayout,VkImageLayout DstLayout,const VkImageSubresourceRange & SubresourceRange)
```

AST · строки 1729–1739

```
1731 Объявляет — const VkPipelineStageFlags SrcStageMask = GetVkStageFlagsForLayout(SrcLayout);
1732 Объявляет — const VkPipelineStageFlags DstStageMask = GetVkStageFlagsForLayout(DstLayout);
1734 Объявляет — const VkAccessFlags SrcAccessFlags = GetVkAccessMaskForLayout(SrcLayout);
1735 Объявляет — const VkAccessFlags DstAccessFlags = GetVkAccessMaskForLayout(DstLayout);
1737 Объявляет — VkImageMemoryBarrier2& ImgBarrier = ImageBarriers.AddDefaulted_GetRef();
1738 Вызывает SetupImageBarrier(ImgBarrier, Image, SrcStageMask, DstStageMask, SrcAccessFlags, DstAccessFlags, SrcLayout, DstLayout, SubresourceRange)
```

<a id="sym-1596760"></a>

## FVulkanPipelineBarrier::AddImageAccessTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1741 · function

```
void FVulkanPipelineBarrier::AddImageAccessTransition(const FVulkanTexture & Surface,ERHIAccess SrcAccess,ERHIAccess DstAccess,const VkImageSubresourceRange & SubresourceRange,VkImageLayout & InOutLayout)
```

AST · строки 1741–1779

```
1744 Вызывает check(DstAccess != ERHIAccess::Unknown)
1745 Объявляет — const bool bIsDepthStencil = Surface.IsDepthOrStencilAspect();
1746 Объявляет — const bool bSupportsReadOnlyOptimal = Surface.SupportsSampling();
1748 Объявляет — VkPipelineStageFlags ImgSrcStage, ImgDstStage;
1749 Объявляет — VkAccessFlags SrcAccessFlags, DstAccessFlags;
1750 Объявляет — VkImageLayout SrcLayout, DstLayout;
1751 Вызывает GetVkStageAndAccessFlags(SrcAccess, FRHITransitionInfo::EType::Texture, 0, bIsDepthStencil, bSupportsReadOnlyOptimal, ImgSrcStage, SrcAccessFlags, SrcLayout, true)
1752 Вызывает GetVkStageAndAccessFlags(DstAccess, FRHITransitionInfo::EType::Texture, 0, bIsDepthStencil, bSupportsReadOnlyOptimal, ImgDstStage, DstAccessFlags, DstLayout, false)
1755 Если (!(ImgSrcStage & VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT))
1757   Обновляет ImgDstStage операцией &= с ~(VK_PIPELINE_STAGE_VERTEX_SHADER_BIT | VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT | VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT | VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT)
1760 Если (SrcLayout == VK_IMAGE_LAYOUT_UNDEFINED)
1762   Записывает в SrcLayout значение InOutLayout
1763   Записывает в SrcAccessFlags значение GetVkAccessMaskForLayout(SrcLayout)
1765 Иначе
1767   Вызывает ensure(SrcLayout == InOutLayout)
1770 Если (DstLayout == VK_IMAGE_LAYOUT_UNDEFINED)
1772   Записывает в DstLayout значение VK_IMAGE_LAYOUT_GENERAL
1775 Объявляет — VkImageMemoryBarrier2& ImgBarrier = ImageBarriers.AddDefaulted_GetRef();
1776 Вызывает SetupImageBarrier(ImgBarrier, Surface.Image, ImgSrcStage, ImgDstStage, SrcAccessFlags, DstAccessFlags, SrcLayout, DstLayout, SubresourceRange)
1778 Записывает в InOutLayout значение DstLayout
```

<a id="sym-1596761"></a>

## FVulkanPipelineBarrier::Execute

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1781 · function

```
void FVulkanPipelineBarrier::Execute(VkCommandBuffer CmdBuffer)
```

AST · строки 1781–1801

```
1783 Если (MemoryBarriers.Num() != 0 || BufferBarriers.Num() != 0 || ImageBarriers.Num() != 0)
1785   Объявляет — VkPipelineStageFlags SrcStageMask = 0;
1786   Объявляет — VkPipelineStageFlags DstStageMask = 0;
1788   Объявляет — TArray<VkMemoryBarrier, TInlineAllocator<1>> TempMemoryBarriers;
1789   Вызывает DowngradeBarrierArray(TempMemoryBarriers, MemoryBarriers, SrcStageMask, DstStageMask)
1791   Объявляет — TArray<VkBufferMemoryBarrier> TempBufferBarriers;
1792   Вызывает DowngradeBarrierArray(TempBufferBarriers, BufferBarriers, SrcStageMask, DstStageMask)
1794   Объявляет — TArray<VkImageMemoryBarrier, TInlineAllocator<2>> TempImageBarriers;
1795   Вызывает DowngradeBarrierArray(TempImageBarriers, ImageBarriers, SrcStageMask, DstStageMask)
1796   Вызывает MergeDepthStencilLayouts(TempImageBarriers)
1798   Вызывает VulkanRHI::vkCmdPipelineBarrier(CmdBuffer, SrcStageMask, DstStageMask, 0, TempMemoryBarriers.Num(), TempMemoryBarriers.GetData(), TempBufferBarriers.Num(), TempBufferBarriers.GetData(), TempImageBarriers.Num(), TempImageBarriers.GetData())
```

<a id="sym-1596762"></a>

## FVulkanPipelineBarrier::Execute

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1803 · function

```
void FVulkanPipelineBarrier::Execute(FVulkanCommandBuffer * CmdBuffer)
```

AST · строки 1803–1827

```
1805 Если (MemoryBarriers.Num() != 0 || BufferBarriers.Num() != 0 || ImageBarriers.Num() != 0)
1807   Если (CmdBuffer->Device.SupportsParallelRendering())
1809     Объявляет — VkDependencyInfo DependencyInfo;
1810     Записывает в DependencyInfo.sType значение VK_STRUCTURE_TYPE_DEPENDENCY_INFO
1811     Записывает в DependencyInfo.pNext значение nullptr
1812     Записывает в DependencyInfo.dependencyFlags значение 0
1813     Записывает в DependencyInfo.memoryBarrierCount значение MemoryBarriers.Num()
1814     Записывает в DependencyInfo.pMemoryBarriers значение MemoryBarriers.GetData()
1815     Записывает в DependencyInfo.bufferMemoryBarrierCount значение BufferBarriers.Num()
1816     Записывает в DependencyInfo.pBufferMemoryBarriers значение BufferBarriers.GetData()
1817     Записывает в DependencyInfo.imageMemoryBarrierCount значение ImageBarriers.Num()
1818     Записывает в DependencyInfo.pImageMemoryBarriers значение ImageBarriers.GetData()
1819     Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(CmdBuffer->GetHandle(), &DependencyInfo)
1821   Иначе
1824     Вызывает Execute(CmdBuffer->GetHandle())
```

<a id="sym-1596763"></a>

## FVulkanPipelineBarrier::MakeSubresourceRange

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1829 · function

```
VkImageSubresourceRange FVulkanPipelineBarrier::MakeSubresourceRange(VkImageAspectFlags AspectMask,uint32 FirstMip,uint32 NumMips,uint32 FirstLayer,uint32 NumLayers)
```

AST · строки 1829–1838

```
1831 Объявляет — VkImageSubresourceRange Range;
1832 Записывает в Range.aspectMask значение AspectMask
1833 Записывает в Range.baseMipLevel значение FirstMip
1834 Записывает в Range.levelCount значение NumMips
1835 Записывает в Range.baseArrayLayer значение FirstLayer
1836 Записывает в Range.layerCount значение NumLayers
1837 Возвращает Range
```

<a id="sym-1596764"></a>

## VulkanSetImageLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1843 · function

```
void VulkanSetImageLayout(FVulkanCommandBuffer * CmdBuffer,VkImage Image,VkImageLayout OldLayout,VkImageLayout NewLayout,const VkImageSubresourceRange & SubresourceRange)
```

AST · строки 1843–1848

```
1845 Объявляет — FVulkanPipelineBarrier Barrier;
1846 Вызывает Barrier.AddImageLayoutTransition(Image, OldLayout, NewLayout, SubresourceRange)
1847 Вызывает Barrier.Execute(CmdBuffer)
```

<a id="sym-1596765"></a>

## FVulkanPipelineBarrier::GetDefaultLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.cpp, строка 1850 · function

```
VkImageLayout FVulkanPipelineBarrier::GetDefaultLayout(const FVulkanTexture & VulkanTexture,ERHIAccess DesiredAccess)
```

AST · строки 1850–1903

```
1852 Выбор ветви — switch (DesiredAccess)
1854   Ветка ERHIAccess::SRVCompute
1855   Ветка ERHIAccess::SRVGraphics
1856   Ветка ERHIAccess::SRVGraphicsNonPixel
1857   Ветка ERHIAccess::SRVGraphicsPixel
1858   Ветка ERHIAccess::SRVMask
1860     Если (VulkanTexture.IsDepthOrStencilAspect())
1862       Если (VulkanTexture.Device->SupportsParallelRendering())
1864         Возвращает VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
1866       Иначе
1868         Возвращает VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
1871     Иначе
1873       Возвращает VulkanTexture.SupportsSampling() ? VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL : VK_IMAGE_LAYOUT_GENERAL
1877   Ветка ERHIAccess::UAVCompute
1878   Ветка ERHIAccess::UAVGraphics
1879   Ветка ERHIAccess::UAVMask
1879     Возвращает VK_IMAGE_LAYOUT_GENERAL
1881   Ветка ERHIAccess::CopySrc
1881     Возвращает VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
1882   Ветка ERHIAccess::CopyDest
1882     Возвращает VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
1884   Ветка ERHIAccess::DSVRead
1884     Возвращает VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
1885   Ветка ERHIAccess::DSVWrite
1885     Возвращает VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
1887   Ветка ERHIAccess::ShadingRateSource
1889     Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
1891       Возвращает VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
1893     Иначе
1893       Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
1895         Возвращает VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
1899   Ветка default
1900     Вызывает checkNoEntry()
1901     Возвращает VK_IMAGE_LAYOUT_UNDEFINED
```

<a id="sym-1596766"></a>

## FVulkanPipelineBarrier::FVulkanPipelineBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 15 · prototype

```
FVulkanPipelineBarrier::FVulkanPipelineBarrier()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1596767"></a>

## FVulkanPipelineBarrier::AddMemoryBarrier

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 25 · prototype

```
void FVulkanPipelineBarrier::AddMemoryBarrier(VkAccessFlags SrcAccessFlags,VkAccessFlags DstAccessFlags,VkPipelineStageFlags SrcStageMask,VkPipelineStageFlags DstStageMask)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596757)

<a id="sym-1596768"></a>

## FVulkanPipelineBarrier::AddFullImageLayoutTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 26 · prototype

```
void FVulkanPipelineBarrier::AddFullImageLayoutTransition(const FVulkanTexture & Texture,VkImageLayout SrcLayout,VkImageLayout DstLayout)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596758)

<a id="sym-1596769"></a>

## FVulkanPipelineBarrier::AddImageLayoutTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 27 · prototype

```
void FVulkanPipelineBarrier::AddImageLayoutTransition(VkImage Image,VkImageLayout SrcLayout,VkImageLayout DstLayout,const VkImageSubresourceRange & SubresourceRange)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596759)

<a id="sym-1596770"></a>

## FVulkanPipelineBarrier::AddImageAccessTransition

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 28 · prototype

```
void FVulkanPipelineBarrier::AddImageAccessTransition(const FVulkanTexture & Surface,ERHIAccess SrcAccess,ERHIAccess DstAccess,const VkImageSubresourceRange & SubresourceRange,VkImageLayout & InOutLayout)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596760)

<a id="sym-1596771"></a>

## FVulkanPipelineBarrier::Execute

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 29 · prototype

```
void FVulkanPipelineBarrier::Execute(VkCommandBuffer CmdBuffer)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596761)

<a id="sym-1596772"></a>

## FVulkanPipelineBarrier::Execute

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 30 · prototype

```
void FVulkanPipelineBarrier::Execute(FVulkanCommandBuffer * CmdBuffer)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596762)

<a id="sym-1596773"></a>

## FVulkanPipelineBarrier::MakeSubresourceRange

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 32 · prototype

```
VkImageSubresourceRange FVulkanPipelineBarrier::MakeSubresourceRange(VkImageAspectFlags AspectMask,uint32 FirstMip=0,uint32 NumMips=VK_REMAINING_MIP_LEVELS,uint32 FirstLayer=0,uint32 NumLayers=VK_REMAINING_ARRAY_LAYERS)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596763)

<a id="sym-1596774"></a>

## FVulkanPipelineBarrier::GetDefaultLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 35 · prototype

```
VkImageLayout FVulkanPipelineBarrier::GetDefaultLayout(const FVulkanTexture & VulkanTexture,ERHIAccess DesiredAccess)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596765)

Комментарий исходника

```
Predetermined layouts for given RHIAccess
```

<a id="sym-1596775"></a>

## FVulkanPipelineBarrier::GetDepthOrStencilLayout

Source/Runtime/VulkanRHI/Private/VulkanBarriers.h, строка 36 · prototype

```
VkImageLayout FVulkanPipelineBarrier::GetDepthOrStencilLayout(ERHIAccess Access)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596733)

<a id="sym-1596776"></a>

## GetStatForDescriptorType

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 49 · function

```
TStatId GetStatForDescriptorType(ERHIDescriptorType DescriptorType)
```

AST · строки 49–66

```
51 Выбор ветви — switch (DescriptorType)
53   Ветка ERHIDescriptorType::Sampler
53     Возвращает GET_STATID(STAT_VulkanBindlessSamplerDescriptorsAllocated)
54   Ветка ERHIDescriptorType::TextureSRV
54     Возвращает GET_STATID(STAT_VulkanBindlessSampledImageDescriptorsAllocated)
55   Ветка ERHIDescriptorType::TextureUAV
55     Возвращает GET_STATID(STAT_VulkanBindlessStorageImageDescriptorsAllocated)
56   Ветка ERHIDescriptorType::TypedBufferSRV
56     Возвращает GET_STATID(STAT_VulkanBindlessUniformTexelBufferDescriptorsAllocated)
57   Ветка ERHIDescriptorType::TypedBufferUAV
57     Возвращает GET_STATID(STAT_VulkanBindlessStorageTexelBufferDescriptorsAllocated)
58   Ветка ERHIDescriptorType::BufferUAV
58     Возвращает GET_STATID(STAT_VulkanBindlessStorageBufferDescriptorsAllocated)
59   Ветка ERHIDescriptorType::CBV
59     Возвращает GET_STATID(STAT_VulkanBindlessUniformBufferDescriptorsAllocated)
60   Ветка ERHIDescriptorType::BufferSRV
60     Возвращает GET_STATID(STAT_VulkanBindlessUniformBufferDescriptorsAllocated)
61   Ветка ERHIDescriptorType::AccelerationStructure
61     Возвращает GET_STATID(STAT_VulkanBindlessAccelerationStructureDescriptorsAllocated)
62   Ветка default
62     Вызывает checkNoEntry()
65 Возвращает {}
```

<a id="sym-1596777"></a>

## GetUEDescriptorTypeMaskFromVkDescriptorType

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 68 · function

```
ERHIDescriptorTypeMask GetUEDescriptorTypeMaskFromVkDescriptorType(VkDescriptorType DescriptorType)
```

AST · строки 68–84

```
70 Выбор ветви — switch (DescriptorType)
72   Ветка VK_DESCRIPTOR_TYPE_SAMPLER
72     Возвращает ERHIDescriptorTypeMask::Sampler
73   Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
73     Возвращает ERHIDescriptorTypeMask::TextureSRV
74   Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
74     Возвращает ERHIDescriptorTypeMask::TextureUAV
75   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
75     Возвращает ERHIDescriptorTypeMask::TypedBufferSRV
76   Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
76     Возвращает ERHIDescriptorTypeMask::TypedBufferUAV
77   Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
77     Возвращает ERHIDescriptorTypeMask::BufferUAV
78   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
78     Возвращает ERHIDescriptorTypeMask::BufferSRV | ERHIDescriptorTypeMask::CBV
79   Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
79     Возвращает ERHIDescriptorTypeMask::AccelerationStructure
80   Ветка default
80     Вызывает checkNoEntry()
83 Возвращает ERHIDescriptorTypeMask::None
```

<a id="sym-1596778"></a>

## GetVkDescriptorTypeFromUEDescriptorType

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 86 · function

```
VkDescriptorType GetVkDescriptorTypeFromUEDescriptorType(ERHIDescriptorType DescriptorType)
```

AST · строки 86–103

```
88 Выбор ветви — switch (DescriptorType)
90   Ветка ERHIDescriptorType::Sampler
90     Возвращает VK_DESCRIPTOR_TYPE_SAMPLER
91   Ветка ERHIDescriptorType::TextureSRV
91     Возвращает VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
92   Ветка ERHIDescriptorType::TextureUAV
92     Возвращает VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
93   Ветка ERHIDescriptorType::TypedBufferSRV
93     Возвращает VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
94   Ветка ERHIDescriptorType::TypedBufferUAV
94     Возвращает VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
95   Ветка ERHIDescriptorType::BufferUAV
95     Возвращает VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
96   Ветка ERHIDescriptorType::BufferSRV
96     Возвращает VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
97   Ветка ERHIDescriptorType::CBV
97     Возвращает VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
98   Ветка ERHIDescriptorType::AccelerationStructure
98     Возвращает VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
99   Ветка default
99     Вызывает checkNoEntry()
102 Возвращает VK_DESCRIPTOR_TYPE_MAX_ENUM
```

<a id="sym-1596779"></a>

## GetDescriptorTypeSize

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 106 · function

```
uint32 GetDescriptorTypeSize(FVulkanDevice & Device,VkDescriptorType DescriptorType)
```

AST · строки 106–151

```
108 Объявляет — const bool bRobustBufferAccess = (GCVarRobustBufferAccess.GetValueOnAnyThread() > 0);
109 Объявляет — const VkPhysicalDeviceDescriptorBufferPropertiesEXT& DescriptorBufferProperties = Device.GetOptionalExtensionProperties().DescriptorBufferProps;
111 Выбор ветви — switch (DescriptorType)
113   Ветка VK_DESCRIPTOR_TYPE_SAMPLER
114     Возвращает DescriptorBufferProperties.samplerDescriptorSize
115   Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
116     Возвращает DescriptorBufferProperties.sampledImageDescriptorSize
117   Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
118     Возвращает DescriptorBufferProperties.storageImageDescriptorSize
119   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
120     Возвращает bRobustBufferAccess ? DescriptorBufferProperties.robustUniformTexelBufferDescriptorSize : DescriptorBufferProperties.uniformTexelBufferDescriptorSize
122   Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
123     Возвращает bRobustBufferAccess ? DescriptorBufferProperties.robustStorageTexelBufferDescriptorSize : DescriptorBufferProperties.storageTexelBufferDescriptorSize
125   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
126     Возвращает bRobustBufferAccess ? DescriptorBufferProperties.robustUniformBufferDescriptorSize : DescriptorBufferProperties.uniformBufferDescriptorSize
128   Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
129     Возвращает bRobustBufferAccess ? DescriptorBufferProperties.robustStorageBufferDescriptorSize : DescriptorBufferProperties.storageBufferDescriptorSize
131   Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
132     Возвращает DescriptorBufferProperties.accelerationStructureDescriptorSize
133   Ветка VK_DESCRIPTOR_TYPE_MUTABLE_EXT
135     Объявляет — uint32 MutableDescriptorSize = FMath::Max3<uint32>(DescriptorBufferProperties.sampledImageDescriptorSize, DescriptorBufferProperties.storageImageDescriptorSize, DescriptorBufferProperties.accelerationStructureDescriptorSize);
136     Если (bRobustBufferAccess)
138       Записывает в MutableDescriptorSize значение FMath::Max3<uint32>(MutableDescriptorSize, DescriptorBufferProperties.robustUniformTexelBufferDescriptorSize, DescriptorBufferProperties.robustStorageTexelBufferDescriptorSize)
139       Записывает в MutableDescriptorSize значение FMath::Max3<uint32>(MutableDescriptorSize, DescriptorBufferProperties.robustUniformBufferDescriptorSize, DescriptorBufferProperties.robustStorageBufferDescriptorSize)
141     Иначе
143       Записывает в MutableDescriptorSize значение FMath::Max3<uint32>(MutableDescriptorSize, DescriptorBufferProperties.uniformTexelBufferDescriptorSize, DescriptorBufferProperties.storageTexelBufferDescriptorSize)
144       Записывает в MutableDescriptorSize значение FMath::Max3<uint32>(MutableDescriptorSize, DescriptorBufferProperties.uniformBufferDescriptorSize, DescriptorBufferProperties.storageBufferDescriptorSize)
146     Возвращает MutableDescriptorSize
148   Ветка default
148     Вызывает checkNoEntry()
150 Возвращает 0
```

<a id="sym-1596780"></a>

## GetDescriptorBufferMemoryType

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 167 · function

```
VkMemoryPropertyFlags GetDescriptorBufferMemoryType(FVulkanDevice & Device)
```

AST · строки 167–175

```
169 Если (Device.SupportsDeviceLocalHostVisible())
171   Возвращает VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT | VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
174 Возвращает VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
```

<a id="sym-1596781"></a>

## FVulkanBindlessDescriptorManager::GetBindlessState

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 177 · function

```
FVulkanBindlessDescriptorManager::BindlessSetState & FVulkanBindlessDescriptorManager::GetBindlessState(ERHIDescriptorType RHIDescriptorType)
```

Границы Ctags · строки 177–181

```
179 Вызывает check(RHIDescriptorType != ERHIDescriptorType::Invalid)
180 Возвращает (RHIDescriptorType == ERHIDescriptorType::Sampler) ? SamplerState : ResourceState
```

<a id="sym-1596782"></a>

## VerifyDescriptorHeapSupport

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 184 · function

```
FVulkanBindlessDescriptorManager::EBindlessType VerifyDescriptorHeapSupport(FVulkanDevice & Device)
```

AST · строки 184–226

```
186 Объявляет — const VkPhysicalDeviceProperties& GpuProps = Device.GetDeviceProperties();
187 Объявляет — const FOptionalVulkanDeviceExtensions& OptionalDeviceExtensions = Device.GetOptionalExtensions();
188 Объявляет — const VkPhysicalDeviceDescriptorHeapPropertiesEXT& DescriptorHeapProperties = Device.GetOptionalExtensionProperties().DescriptorHeapProps;
190 Объявляет — const bool bMeetsExtensionsRequirements = OptionalDeviceExtensions.HasEXTDescriptorIndexing && OptionalDeviceExtensions.HasBufferDeviceAddress && OptionalDeviceExtensions.HasEXTDescriptorHeap && OptionalDeviceExtensions.HasKHRMaintenance5;
196 Если (bMeetsExtensionsRequirements)
198   Объявляет — const uint32 ResourceDescriptorSize = FMath::Max(DescriptorHeapProperties.bufferDescriptorSize, DescriptorHeapProperties.imageDescriptorSize);
199   Объявляет — const bool bMeetsPropertiesRequirements = // Our DXC does not yet support SamplerHeapEXT/ResourceHeapEXT builtins, // so we bind the sampler and descriptor heaps as regular bindings in their own descriptor sets. // We still use an additional descriptor set for "single use" UBs, // push constants with indices into the resource heap will be used to maintain compat with the push descriptors used by descriptor_buffers // (this might change if/when support for descriptor_buffers is dropped) (GpuProps.limits.maxBoundDescriptorSets >= 3) && (DescriptorHeapProperties.maxResourceHeapSize >= GVulkanBindlessMaxResourceDescriptorCount * ResourceDescriptorSize + DescriptorHeapProperties.minResourceHeapReservedRange) && (DescriptorHeapProperties.maxSamplerHeapSize >= GVulkanBindlessMaxSamplerDescriptorCount * DescriptorHeapProperties.samplerDescriptorSize + DescriptorHeapProperties.minSamplerHeapReservedRange) && Device.GetDeviceMemoryManager().SupportsMemoryType(GetDescriptorBufferMemoryType(Device));
210   Если (bMeetsPropertiesRequirements)
212     Вызывает UE_LOGF(LogRHI, Display, "Bindless will use VK_EXT_descriptor_heap extension.")
213     Возвращает FVulkanBindlessDescriptorManager::EBindlessType::DescriptorHeap
215   Иначе
217     Вызывает UE_LOGF(LogRHI, Warning, "Bindless descriptor were requested but NOT enabled because of insufficient property support.")
220 Иначе
222   Вызывает UE_LOGF(LogRHI, Warning, "Bindless descriptor were requested but NOT enabled because of missing extension support.")
225 Возвращает FVulkanBindlessDescriptorManager::EBindlessType::Disabled
```

<a id="sym-1596783"></a>

## VerifyDescriptorBufferSupport

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 229 · function

```
FVulkanBindlessDescriptorManager::EBindlessType VerifyDescriptorBufferSupport(FVulkanDevice & Device)
```

AST · строки 229–272

```
231 Объявляет — const VkPhysicalDeviceProperties& GpuProps = Device.GetDeviceProperties();
232 Объявляет — const FOptionalVulkanDeviceExtensions& OptionalDeviceExtensions = Device.GetOptionalExtensions();
233 Объявляет — const VkPhysicalDeviceDescriptorBufferPropertiesEXT& DescriptorBufferProperties = Device.GetOptionalExtensionProperties().DescriptorBufferProps;
235 Объявляет — const bool bMeetsExtensionsRequirements = OptionalDeviceExtensions.HasEXTDescriptorIndexing && OptionalDeviceExtensions.HasBufferDeviceAddress && OptionalDeviceExtensions.HasEXTDescriptorBuffer && OptionalDeviceExtensions.HasEXTMutableDescriptorType && OptionalDeviceExtensions.HasKHRMaintenance5;
242 Если (bMeetsExtensionsRequirements)
249   Объявляет — const bool bMeetsPropertiesRequirements = (GpuProps.limits.maxBoundDescriptorSets >= 3) && (DescriptorBufferProperties.maxDescriptorBufferBindings >= 3) && (DescriptorBufferProperties.maxResourceDescriptorBufferBindings >= 1) && (DescriptorBufferProperties.maxSamplerDescriptorBufferBindings >= 1) && Device.GetDeviceMemoryManager().SupportsMemoryType(GetDescriptorBufferMemoryType(Device));
256   Если (bMeetsPropertiesRequirements)
258     Вызывает UE_LOGF(LogRHI, Display, "Bindless will use VK_EXT_descriptor_buffer extension.")
259     Возвращает FVulkanBindlessDescriptorManager::EBindlessType::DescriptorBuffer
261   Иначе
263     Вызывает UE_LOGF(LogRHI, Warning, "Bindless descriptor were requested but NOT enabled because of insufficient property support.")
266 Иначе
268   Вызывает UE_LOGF(LogRHI, Warning, "Bindless descriptor were requested but NOT enabled because of missing extension support.")
271 Возвращает FVulkanBindlessDescriptorManager::EBindlessType::Disabled
```

<a id="sym-1596784"></a>

## VerifySupport

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 275 · function

```
FVulkanBindlessDescriptorManager::EBindlessType VerifySupport(FVulkanDevice & Device,ERHIBindlessConfiguration BindlessConfig)
```

AST · строки 275–313

```
277 Объявляет — FVulkanBindlessDescriptorManager::EBindlessType BindlessType = FVulkanBindlessDescriptorManager::EBindlessType::Disabled;
279 Если (BindlessConfig != ERHIBindlessConfiguration::Disabled)
281   Если (BindlessConfig > ERHIBindlessConfiguration::RayTracing)
283     Записывает в BindlessType значение (GVulkanBindlessPreferredExtension == 0) ? VerifyDescriptorBufferSupport(Device) : VerifyDescriptorHeapSupport(Device)
285     Если (BindlessType == FVulkanBindlessDescriptorManager::EBindlessType::Disabled)
287       Записывает в BindlessType значение (GVulkanBindlessPreferredExtension == 0) ? VerifyDescriptorHeapSupport(Device) : VerifyDescriptorBufferSupport(Device)
290   Иначе
292     Вызывает UE_LOGF(LogRHI, Warning, "Bindless in Vulkan must currently be fully enabled (all samplers and resources) or fully disabled.")
296 Если (BindlessType != FVulkanBindlessDescriptorManager::EBindlessType::Disabled)
298   Объявляет — extern TAutoConsoleVariable<int32> GDynamicGlobalUBs;
299   Если (GDynamicGlobalUBs->GetInt() != 0)
301     Вызывает UE_LOGF(LogRHI, Warning, "Dynamic Uniform Buffers are enabled, but they will not be used with Vulkan bindless.")
304   Объявляет — extern int32 GVulkanEnableDefrag;
305   Если (GVulkanEnableDefrag != 0)
307     Вызывает UE_LOGF(LogRHI, Warning, "Memory defrag is enabled, but it will not be used with Vulkan bindless.")
308     Записывает в GVulkanEnableDefrag значение 0
312 Возвращает BindlessType
```

<a id="sym-1596785"></a>

## FVulkanBindlessDescriptorManager::FVulkanBindlessDescriptorManager

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 316 · function

```
FVulkanBindlessDescriptorManager::FVulkanBindlessDescriptorManager(FVulkanDevice & InDevice)
```

AST · строки 316–324

```
317 Инициализирует — : Device(InDevice)
319 Вызывает FMemory::Memzero(BufferBindingInfo)
320 Цикл — for (uint32 Index = 0; Index < VulkanBindless::MaxNumSets; Index++)
322   Записывает в BufferIndices[Index] значение Index
```

<a id="sym-1596786"></a>

## FVulkanBindlessDescriptorManager::~FVulkanBindlessDescriptorManager

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 326 · function

```
FVulkanBindlessDescriptorManager::~FVulkanBindlessDescriptorManager()
```

AST · строки 326–329

```
328 Вызывает checkf(BindlessPipelineLayout == VK_NULL_HANDLE, TEXT("DeInit() was not called on FVulkanBindlessDescriptorManager!"))
```

<a id="sym-1596787"></a>

## FVulkanBindlessDescriptorManager::SupportsBindlessAccelerationStructures

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 331 · function

```
bool FVulkanBindlessDescriptorManager::SupportsBindlessAccelerationStructures() const
```

AST · строки 331–391

```
333 Если (!IsSupported() || !Device.GetOptionalExtensions().HasRaytracingExtensions())
335   Возвращает false
339 Если (UseDescriptorHeaps())
341   Возвращает true
345 Объявляет — const VkDescriptorType DescriptorTypes[] = { VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER, VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER, VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR };
355 Объявляет — const VkMutableDescriptorTypeListEXT MutableDescriptorTypeList = { .descriptorTypeCount = UE_ARRAY_COUNT(DescriptorTypes), .pDescriptorTypes = DescriptorTypes };
360 Объявляет — const VkMutableDescriptorTypeCreateInfoEXT MutableDescriptorTypeCreateInfo = { .sType = VK_STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT, .pNext = nullptr, .mutableDescriptorTypeListCount = 1, .pMutableDescriptorTypeLists = &MutableDescriptorTypeList };
367 Объявляет — const VkDescriptorSetLayoutBinding DescriptorSetLayoutBinding = { .binding = 0, .descriptorType = VK_DESCRIPTOR_TYPE_MUTABLE_EXT, .descriptorCount = 1, .stageFlags = VK_SHADER_STAGE_ALL, .pImmutableSamplers = nullptr };
375 Объявляет — const VkDescriptorSetLayoutCreateInfo DescriptorSetLayoutCreateInfo = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO, .pNext = &MutableDescriptorTypeCreateInfo, .flags = 0, .bindingCount = 1, .pBindings = &DescriptorSetLayoutBinding };
383 Объявляет — VkDescriptorSetLayoutSupport LayoutSupport = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_SUPPORT, .pNext = nullptr, .supported = false };
388 Вызывает VulkanRHI::vkGetDescriptorSetLayoutSupport(Device.GetHandle(), &DescriptorSetLayoutCreateInfo, &LayoutSupport)
390 Возвращает (LayoutSupport.supported == VK_TRUE)
```

<a id="sym-1596788"></a>

## FVulkanBindlessDescriptorManager::Init

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 393 · function

```
void FVulkanBindlessDescriptorManager::Init()
```

AST · строки 393–411

```
395 Записывает в Configuration значение UE::RHICore::GetBindlessConfigurationOnStartup(GMaxRHIShaderPlatform)
397 Записывает в BindlessType значение VerifySupport(Device, Configuration)
399 Выбор ветви — switch (BindlessType)
401   Ветка FVulkanBindlessDescriptorManager::EBindlessType::DescriptorHeap
402     Вызывает InitDescriptorHeaps()
403     Выходит из ближайшего цикла или switch — break;
404   Ветка FVulkanBindlessDescriptorManager::EBindlessType::DescriptorBuffer
405     Вызывает InitDescriptorBuffers()
406     Выходит из ближайшего цикла или switch — break;
407   Ветка FVulkanBindlessDescriptorManager::EBindlessType::Disabled
408     Записывает в Configuration значение ERHIBindlessConfiguration::Disabled
409     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1596789"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorHeaps

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 413 · function

```
void FVulkanBindlessDescriptorManager::InitDescriptorHeaps()
```

AST · строки 413–652

```
415 Объявляет — const VkDevice DeviceHandle = Device.GetHandle();
416 Объявляет — const VkPhysicalDeviceDescriptorHeapPropertiesEXT& DescriptorHeapProperties = Device.GetOptionalExtensionProperties().DescriptorHeapProps;
417 Объявляет — const bool bHasRaytracingExtensions = Device.GetOptionalExtensions().HasRaytracingExtensions();
419 Объявляет — auto CreateDescriptorHeap = [&Device = Device](uint32 HeapSize, uint32 ReservedSize, BindlessSetState& InOutState) -> VkBindHeapInfoEXT { const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_DESCRIPTOR_HEAP_BIT_EXT | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT; // Create buffer for heap InOutState.BufferHandle = Device.CreateBuffer(HeapSize, BufferUsageFlags); // Allocate memory for the buffer and bind it { const VkDevice DeviceHandle = Device.GetHandle(); VkMemoryRequirements BufferMemoryReqs; FMemory::Memzero(BufferMemoryReqs); VulkanRHI::vkGetBufferMemoryRequirements(DeviceHandle, InOutState.BufferHandle, &BufferMemoryReqs); check(BufferMemoryReqs.size >= HeapSize); uint32 MemoryTypeIndex = 0; VERIFYVULKANRESULT(Device.GetDeviceMemoryManager().GetMemoryTypeFromProperties(BufferMemoryReqs.memoryTypeBits, GetDescriptorBufferMemoryType(Device), &MemoryTypeIndex)); const VkMemoryAllocateFlagsInfo FlagsInfo = { .sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO, .pNext = nullptr, .flags = VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT, .deviceMask = 0 }; const VkMemoryAllocateInfo AllocateInfo = { .sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, .pNext = &FlagsInfo, .allocationSize = BufferMemoryReqs.size, .memoryTypeIndex = MemoryTypeIndex }; VERIFYVULKANRESULT(VulkanRHI::vkAllocateMemory(DeviceHandle, &AllocateInfo, VULKAN_CPU_ALLOCATOR, &InOutState.MemoryHandle)); VERIFYVULKANRESULT(VulkanRHI::vkBindBufferMemory(DeviceHandle, InOutState.BufferHandle, InOutState.MemoryHandle, 0)); VERIFYVULKANRESULT(VulkanRHI::vkMapMemory(DeviceHandle, InOutState.MemoryHandle, 0, VK_WHOLE_SIZE, 0, (void**)&InOutState.MappedPointer)); FMemory::Memzero(InOutState.MappedPointer, AllocateInfo.allocationSize); } // Return the heap info with the buffer's address const VkBufferDeviceAddressInfo AddressInfo = { .sType = VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, .pNext = nullptr, .buffer = InOutState.BufferHandle }; const VkDeviceAddress BufferAddress = VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &AddressInfo); return { .sType = VK_STRUCTURE_TYPE_BIND_HEAP_INFO_EXT, .pNext = nullptr, .heapRange = { .address = BufferAddress, .size = HeapSize, }, .reservedRangeOffset = HeapSize - ReservedSize, .reservedRangeSize = ReservedSize, }; };
481 Записывает в SamplerState.DescriptorSize значение DescriptorHeapProperties.samplerDescriptorSize
483 Объявляет — const uint32 SamplerHeapSize = GVulkanBindlessMaxSamplerDescriptorCount * SamplerState.DescriptorSize + DescriptorHeapProperties.minSamplerHeapReservedRange;
484 Записывает в SamplerBindHeapInfo значение CreateDescriptorHeap(SamplerHeapSize, DescriptorHeapProperties.minSamplerHeapReservedRange, SamplerState)
486 Объявляет — TArray<TStatId, TInlineAllocator<1>> AllocatorStats;
487 Вызывает AllocatorStats.Emplace(GET_STATID(STAT_BindlessSamplerDescriptorsAllocated))
488 Записывает в SamplerState.Allocator значение new FRHIHeapDescriptorAllocator(ERHIDescriptorTypeMask::Sampler, GVulkanBindlessMaxSamplerDescriptorCount, TConstArrayView<TStatId>(AllocatorStats))
493 Записывает в ResourceState.DescriptorSize значение FMath::Max(DescriptorHeapProperties.bufferDescriptorSize, DescriptorHeapProperties.imageDescriptorSize)
495 Объявляет — const uint32 ResourceHeapSize = GVulkanBindlessMaxResourceDescriptorCount * ResourceState.DescriptorSize + DescriptorHeapProperties.minResourceHeapReservedRange;
496 Записывает в ResourceBindHeapInfo значение CreateDescriptorHeap(ResourceHeapSize, DescriptorHeapProperties.minResourceHeapReservedRange, ResourceState)
498 Объявляет — TArray<TStatId, TInlineAllocator<1>> AllocatorStats;
499 Вызывает AllocatorStats.Emplace(GET_STATID(STAT_BindlessResourceDescriptorsAllocated))
500 Объявляет — ERHIDescriptorTypeMask TypeMask{};
501 Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::TextureSRV)
502 Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::TextureUAV)
503 Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::TypedBufferSRV)
504 Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::TypedBufferUAV)
505 Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::BufferUAV)
506 Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::BufferSRV | ERHIDescriptorTypeMask::CBV)
507 Если (bHasRaytracingExtensions)
509   Вызывает EnumAddFlags(TypeMask, ERHIDescriptorTypeMask::AccelerationStructure)
512 Записывает в ResourceState.Allocator значение new FRHIHeapDescriptorAllocator(TypeMask, GVulkanBindlessMaxResourceDescriptorCount, TConstArrayView<TStatId>(AllocatorStats))
517 Вызывает HeapOnlyBindingMappings.SetNum(2)
518 Объявляет — VkDescriptorSetAndBindingMappingEXT& SamplerHeapMapping = HeapOnlyBindingMappings[VulkanBindless::BindlessSamplerSet];
519 Объявляет — VkDescriptorSetAndBindingMappingEXT& ResourceHeapMapping = HeapOnlyBindingMappings[VulkanBindless::BindlessResourceSet];
522 Записывает в SamplerHeapMapping значение { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT, .pNext = nullptr, .descriptorSet = VulkanBindless::BindlessSamplerSet, .firstBinding = 0, .bindingCount = 1, .resourceMask = VK_SPIRV_RESOURCE_TYPE_SAMPLER_BIT_EXT, .source = VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_CONSTANT_OFFSET_EXT, .sourceData = { .constantOffset = { .heapOffset = 0, .heapArrayStride = ResourceState.DescriptorSize, .pEmbeddedSampler = nullptr, .samplerHeapOffset = 0, .samplerHeapArrayStride = SamplerState.DescriptorSize } } }
541 Объявляет — const VkSpirvResourceTypeFlagsEXT SpirvResourceTypeFlags = VK_SPIRV_RESOURCE_TYPE_SAMPLED_IMAGE_BIT_EXT | VK_SPIRV_RESOURCE_TYPE_READ_ONLY_IMAGE_BIT_EXT | VK_SPIRV_RESOURCE_TYPE_READ_WRITE_IMAGE_BIT_EXT | VK_SPIRV_RESOURCE_TYPE_UNIFORM_BUFFER_BIT_EXT | VK_SPIRV_RESOURCE_TYPE_READ_ONLY_STORAGE_BUFFER_BIT_EXT | VK_SPIRV_RESOURCE_TYPE_READ_WRITE_STORAGE_BUFFER_BIT_EXT | (bHasRaytracingExtensions ? VK_SPIRV_RESOURCE_TYPE_ACCELERATION_STRUCTURE_BIT_EXT : 0);
545 Записывает в ResourceHeapMapping значение { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT, .pNext = nullptr, .descriptorSet = VulkanBindless::BindlessResourceSet, .firstBinding = 0, .bindingCount = 1, .resourceMask = SpirvResourceTypeFlags, .source = VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_CONSTANT_OFFSET_EXT, .sourceData = { .constantOffset = { .heapOffset = 0, .heapArrayStride = ResourceState.DescriptorSize, .pEmbeddedSampler = nullptr, .samplerHeapOffset = 0, .samplerHeapArrayStride = SamplerState.DescriptorSize } } }
565 Объявляет — const uint32 PushConstantOffset = (FRHIShaderBindingLayout::MaxUniformBufferEntries * sizeof(uint32));
567 Цикл — for (int32 StageIndex = 0; StageIndex < SF_NumGraphicsFrequencies; ++StageIndex)
569   Объявляет — const EShaderFrequency Frequency = (EShaderFrequency)StageIndex;
570   Вызывает check(IsValidGraphicsFrequency(Frequency))
573   Объявляет — const int32 PushDescriptorOffset = VulkanBindless::GetOffsetForFrequency(Frequency);
574   Объявляет — TArray<VkDescriptorSetAndBindingMappingEXT>& StageBindingMappings = GraphicsBindingMappings[StageIndex];
577   Вызывает StageBindingMappings.SetNum(VulkanBindless::MaxUniformBuffersPerStage + 2)
578   Записывает в StageBindingMappings[VulkanBindless::MaxUniformBuffersPerStage + 0] значение SamplerHeapMapping
579   Записывает в StageBindingMappings[VulkanBindless::MaxUniformBuffersPerStage + 1] значение ResourceHeapMapping
581   Цикл — for (uint32 UBIndex = 0; UBIndex < (uint32)VulkanBindless::MaxUniformBuffersPerStage; ++UBIndex)
583     Объявляет — const uint32 ShaderBindingIndex = (PushDescriptorOffset < 0) ? (VulkanBindless::MaxUniformBuffersTotal - UBIndex - 1) : (PushDescriptorOffset + UBIndex);
585     Записывает в StageBindingMappings[UBIndex] значение { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT, .pNext = nullptr, .descriptorSet = VulkanBindless::BindlessSingleUseUniformBufferSet, .firstBinding = ShaderBindingIndex, .bindingCount = 1, .resourceMask = VK_SPIRV_RESOURCE_TYPE_UNIFORM_BUFFER_BIT_EXT, .source = VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_PUSH_INDEX_EXT, .sourceData = { .pushIndex = { .heapOffset = 0, .pushOffset = GetBindingPushDataOffset(Frequency, UBIndex), .heapIndexStride = ResourceState.DescriptorSize, .heapArrayStride = ResourceState.DescriptorSize, .pEmbeddedSampler = nullptr, .useCombinedImageSamplerIndex = false, .samplerHeapOffset = 0, .samplerPushOffset = 0, .samplerHeapIndexStride = 0, .samplerHeapArrayStride = 0 } } }
611   Записывает в GraphicsBindingMappingsWithPushAddr[StageIndex] значение GraphicsBindingMappings[StageIndex]
612   Записывает в GraphicsBindingMappingsWithPushAddr[StageIndex][0].source значение VK_DESCRIPTOR_MAPPING_SOURCE_PUSH_ADDRESS_EXT
613   Записывает в GraphicsBindingMappingsWithPushAddr[StageIndex][0].sourceData.pushAddressOffset значение GetBindingPushDataOffset(Frequency, 0)
617 Вызывает ComputeBindingMappings.SetNum(VulkanBindless::MaxUniformBuffersPerStage + 2)
618 Записывает в ComputeBindingMappings[VulkanBindless::MaxUniformBuffersPerStage + 0] значение SamplerHeapMapping
619 Записывает в ComputeBindingMappings[VulkanBindless::MaxUniformBuffersPerStage + 1] значение ResourceHeapMapping
620 Цикл — for (uint32 UBIndex = 0; UBIndex < (uint32)VulkanBindless::MaxUniformBuffersPerStage; ++UBIndex)
622   Записывает в ComputeBindingMappings[UBIndex] значение { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT, .pNext = nullptr, .descriptorSet = VulkanBindless::BindlessSingleUseUniformBufferSet, .firstBinding = UBIndex, .bindingCount = 1, .resourceMask = VK_SPIRV_RESOURCE_TYPE_UNIFORM_BUFFER_BIT_EXT, .source = VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_PUSH_INDEX_EXT, .sourceData = { .pushIndex = { .heapOffset = 0, .pushOffset = GetBindingPushDataOffset(SF_Compute, UBIndex), .heapIndexStride = ResourceState.DescriptorSize, .heapArrayStride = ResourceState.DescriptorSize, .pEmbeddedSampler = nullptr, .useCombinedImageSamplerIndex = false, .samplerHeapOffset = 0, .samplerPushOffset = 0, .samplerHeapIndexStride = 0, .samplerHeapArrayStride = 0 } } }
648 Записывает в ComputeBindingMappingsWithPushAddr значение ComputeBindingMappings
649 Записывает в ComputeBindingMappingsWithPushAddr[0].source значение VK_DESCRIPTOR_MAPPING_SOURCE_PUSH_ADDRESS_EXT
650 Записывает в ComputeBindingMappingsWithPushAddr[0].sourceData.pushAddressOffset значение GetBindingPushDataOffset(SF_Compute, 0)
```

<a id="sym-1596790"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorHeaps::__anon227ad9b50102

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 419 · function

```
VkBindHeapInfoEXT FVulkanBindlessDescriptorManager::InitDescriptorHeaps::__anon227ad9b50102(uint32 HeapSize, uint32 ReservedSize, BindlessSetState& InOutState)
```

Лямбда AST · строки 419–477

```
419 Захват лямбды — [&Device = Device]
421 Объявляет — const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_DESCRIPTOR_HEAP_BIT_EXT | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT;
424 Записывает в InOutState.BufferHandle значение Device.CreateBuffer(HeapSize, BufferUsageFlags)
428 Объявляет — const VkDevice DeviceHandle = Device.GetHandle();
430 Объявляет — VkMemoryRequirements BufferMemoryReqs;
431 Вызывает FMemory::Memzero(BufferMemoryReqs)
432 Вызывает VulkanRHI::vkGetBufferMemoryRequirements(DeviceHandle, InOutState.BufferHandle, &BufferMemoryReqs)
433 Вызывает check(BufferMemoryReqs.size >= HeapSize)
435 Объявляет — uint32 MemoryTypeIndex = 0;
436 Вызывает VERIFYVULKANRESULT(Device.GetDeviceMemoryManager().GetMemoryTypeFromProperties(BufferMemoryReqs.memoryTypeBits, GetDescriptorBufferMemoryType(Device), &MemoryTypeIndex))
438 Объявляет — const VkMemoryAllocateFlagsInfo FlagsInfo = { .sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO, .pNext = nullptr, .flags = VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT, .deviceMask = 0 };
445 Объявляет — const VkMemoryAllocateInfo AllocateInfo = { .sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, .pNext = &FlagsInfo, .allocationSize = BufferMemoryReqs.size, .memoryTypeIndex = MemoryTypeIndex };
452 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkAllocateMemory(DeviceHandle, &AllocateInfo, VULKAN_CPU_ALLOCATOR, &InOutState.MemoryHandle))
453 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkBindBufferMemory(DeviceHandle, InOutState.BufferHandle, InOutState.MemoryHandle, 0))
454 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkMapMemory(DeviceHandle, InOutState.MemoryHandle, 0, VK_WHOLE_SIZE, 0, (void**)&InOutState.MappedPointer))
455 Вызывает FMemory::Memzero(InOutState.MappedPointer, AllocateInfo.allocationSize)
459 Объявляет — const VkBufferDeviceAddressInfo AddressInfo = { .sType = VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, .pNext = nullptr, .buffer = InOutState.BufferHandle };
464 Объявляет — const VkDeviceAddress BufferAddress = VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &AddressInfo);
466 Возвращает { .sType = VK_STRUCTURE_TYPE_BIND_HEAP_INFO_EXT, .pNext = nullptr, .heapRange = { .address = BufferAddress, .size = HeapSize, }, .reservedRangeOffset = HeapSize - ReservedSize, .reservedRangeSize = ReservedSize, }
```

<a id="sym-1596791"></a>

## FVulkanBindlessDescriptorManager::GetBindingPushDataOffset

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 654 · function

```
uint32 FVulkanBindlessDescriptorManager::GetBindingPushDataOffset(EShaderFrequency Frequency,uint32 BindingIndex)
```

AST · строки 654–689

```
659 Объявляет — constexpr uint32 PushConstantOffset = (FRHIShaderBindingLayout::MaxUniformBufferEntries * sizeof(uint32));
664 Объявляет — constexpr uint32 FullStageSize = sizeof(uint64) + ((VulkanBindless::MaxUniformBuffersPerStage - 1) * sizeof(uint32));
665 Объявляет — const uint32 BindingOffset = (BindingIndex == 0) ? 0u : 4u + (BindingIndex * sizeof(uint32));
667 Выбор ветви — switch (Frequency)
669   Ветка SF_Vertex
669     Возвращает PushConstantOffset + BindingOffset
670   Ветка SF_Mesh
670     Возвращает PushConstantOffset + BindingOffset
672   Ветка SF_Pixel
672     Возвращает PushConstantOffset + FullStageSize + BindingOffset
674   Ветка SF_Geometry
674     Возвращает PushConstantOffset + (2 * FullStageSize) + BindingOffset
675   Ветка SF_Amplification
675     Возвращает PushConstantOffset + (2 * FullStageSize) + BindingOffset
677   Ветка SF_Compute
677     Возвращает PushConstantOffset + BindingOffset
679   Ветка SF_RayGen
680   Ветка SF_RayMiss
681   Ветка SF_RayHitGroup
682   Ветка SF_RayCallable
682     Возвращает PushConstantOffset + BindingOffset
683   Ветка default
684     Вызывает checkf(false, TEXT("Invalid shader frequency %d"), (int32)Frequency)
685     Выходит из ближайшего цикла или switch — break;
688 Возвращает 0
```

<a id="sym-1596792"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 691 · function

```
void FVulkanBindlessDescriptorManager::InitDescriptorBuffers()
```

AST · строки 691–960

```
693 Объявляет — const VkDevice DeviceHandle = Device.GetHandle();
694 Объявляет — const VkPhysicalDeviceDescriptorBufferPropertiesEXT& DescriptorBufferProperties = Device.GetOptionalExtensionProperties().DescriptorBufferProps;
696 Объявляет — const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT | VK_BUFFER_USAGE_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT;
703 Вызывает SamplerState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_SAMPLER)
705 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE)
706 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_STORAGE_IMAGE)
707 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER)
708 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER)
709 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER)
710 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER)
711 Если (Device.GetOptionalExtensions().HasRaytracingExtensions() && SupportsBindlessAccelerationStructures())
713   Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR)
717 Вызывает ResourceState.DescriptorTypes.Add(VK_DESCRIPTOR_TYPE_MUTABLE_EXT)
722 Записывает в SamplerState.DescriptorSize значение GetDescriptorTypeSize(Device, VK_DESCRIPTOR_TYPE_SAMPLER)
723 Вызывает checkf((SamplerState.DescriptorSize > 0), TEXT("Descriptor Type [VK_DESCRIPTOR_TYPE_SAMPLER] returned an invalid descriptor size!"))
724 Записывает в SamplerState.DescriptorCapacity значение GVulkanBindlessMaxSamplerDescriptorCount
725 Вызывает checkf((SamplerState.DescriptorCapacity > 0), TEXT("Descriptor Type [VK_DESCRIPTOR_TYPE_SAMPLER] returned an invalid descriptor count!"))
727 Объявляет — const ERHIDescriptorTypeMask TypeMask = RHIDescriptorTypeMaskFromType(ERHIDescriptorType::Sampler);
728 Объявляет — TArray<TStatId, TInlineAllocator<1>> AllocatorStats;
729 Вызывает AllocatorStats.Emplace(GET_STATID(STAT_BindlessSamplerDescriptorsAllocated))
730 Записывает в SamplerState.Allocator значение new FRHIHeapDescriptorAllocator(TypeMask, SamplerState.DescriptorCapacity, TConstArrayView<TStatId>(AllocatorStats))
735 Записывает в ResourceState.DescriptorSize значение GetDescriptorTypeSize(Device, VK_DESCRIPTOR_TYPE_MUTABLE_EXT)
736 Вызывает checkf((ResourceState.DescriptorSize > 0), TEXT("Descriptor Type [VK_DESCRIPTOR_TYPE_MUTABLE_EXT] returned an invalid descriptor size!"))
737 Записывает в ResourceState.DescriptorCapacity значение GVulkanBindlessMaxResourceDescriptorCount
738 Вызывает checkf((ResourceState.DescriptorCapacity > 0), TEXT("Descriptor Type [VK_DESCRIPTOR_TYPE_MUTABLE_EXT] returned an invalid descriptor count!"))
740 Объявляет — ERHIDescriptorTypeMask TypeMask{};
741 Объявляет — TArray<TStatId, TInlineAllocator<1>> AllocatorStats;
742 Вызывает AllocatorStats.Emplace(GET_STATID(STAT_BindlessResourceDescriptorsAllocated))
743 Цикл — for (int32 TypeIndex = 0; TypeIndex < ResourceState.DescriptorTypes.Num() - 1; ++TypeIndex)
745   Объявляет — const VkDescriptorType DescriptorType = ResourceState.DescriptorTypes[TypeIndex];
746   Вызывает EnumAddFlags(TypeMask, GetUEDescriptorTypeMaskFromVkDescriptorType(DescriptorType))
748 Записывает в ResourceState.Allocator значение new FRHIHeapDescriptorAllocator(TypeMask, ResourceState.DescriptorCapacity, TConstArrayView<TStatId>(AllocatorStats))
753 Объявляет — auto CreateDescriptorSetLayout = [&, &DeviceRef=Device](const BindlessSetState& State) { const bool IsSamplerSet = (State.DescriptorTypes[0] == VK_DESCRIPTOR_TYPE_SAMPLER); const VkDescriptorSetLayoutBinding DescriptorSetLayoutBindings = { .binding = 0, .descriptorType = IsSamplerSet ? VK_DESCRIPTOR_TYPE_SAMPLER : VK_DESCRIPTOR_TYPE_MUTABLE_EXT, .descriptorCount = (uint32)(IsSamplerSet ? GVulkanBindlessMaxSamplerDescriptorCount : GVulkanBindlessMaxResourceDescriptorCount), .stageFlags = VK_SHADER_STAGE_ALL, .pImmutableSamplers = nullptr }; const VkDescriptorBindingFlags DescriptorBindingFlags = 0; //NOTE: Eventually change to VK_DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT const VkDescriptorSetLayoutBindingFlagsCreateInfo DescriptorSetLayoutBindingFlagsCreateInfo = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO, .pNext = nullptr, .bindingCount = 1, .pBindingFlags = &DescriptorBindingFlags }; const uint32 MutableTypeCount = ResourceState.DescriptorTypes.Num() - 1; const VkMutableDescriptorTypeListEXT MutableDescriptorTypeList = { .descriptorTypeCount = MutableTypeCount, .pDescriptorTypes = ResourceState.DescriptorTypes.GetData() }; const VkMutableDescriptorTypeCreateInfoEXT MutableDescriptorTypeCreateInfo = { .sType = VK_STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT, .pNext = &DescriptorSetLayoutBindingFlagsCreateInfo, .mutableDescriptorTypeListCount = 1, .pMutableDescriptorTypeLists = &MutableDescriptorTypeList }; // NOTE: Eventually add VkDescriptorSetLayoutBindingFlagsCreateInfo to pNext for VK_DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT const VkDescriptorSetLayoutCreateInfo DescriptorSetLayoutCreateInfo = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO, .pNext = IsSamplerSet ? (void*)&DescriptorSetLayoutBindingFlagsCreateInfo : (void*)&MutableDescriptorTypeCreateInfo, .flags = VK_DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT, .bindingCount = 1, .pBindings = &DescriptorSetLayoutBindings }; VkDescriptorSetLayout DescriptorSetLayout = VK_NULL_HANDLE; VERIFYVULKANRESULT(VulkanRHI::vkCreateDescriptorSetLayout(DeviceHandle, &DescriptorSetLayoutCreateInfo, VULKAN_CPU_ALLOCATOR, &DescriptorSetLayout)); VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT, DescriptorSetLayout, TEXT("BindlessDescriptorSet(%s)"), IsSamplerSet ? TEXT("Sampler") : TEXT("Resources")); // Safe check VkDeviceSize BindingOffset = 0; VulkanRHI::vkGetDescriptorSetLayoutBindingOffsetEXT(DeviceHandle, DescriptorSetLayout, 0u, &BindingOffset); check(BindingOffset == 0); return DescriptorSetLayout; };
814 Объявляет — auto CreateDescriptorBuffer = [&](BindlessSetState& InOutState, VkDescriptorBufferBindingInfoEXT& OutBufferBindingInfo) { const bool IsSamplerSet = (InOutState.DescriptorTypes[0] == VK_DESCRIPTOR_TYPE_SAMPLER); const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT | VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT | (IsSamplerSet ? VK_BUFFER_USAGE_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT : VK_BUFFER_USAGE_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT); const uint32 DescriptorBufferSize = InOutState.DescriptorSize * InOutState.DescriptorCapacity; InOutState.CPUDescriptorMemory = reinterpret_cast<uint8*>(FMemory::MallocZeroed(DescriptorBufferSize)); VkDeviceSize LayoutSizeInBytes = 0; VulkanRHI::vkGetDescriptorSetLayoutSizeEXT(DeviceHandle, InOutState.DescriptorSetLayout, &LayoutSizeInBytes); // Double check that the layout follows the rules for a single binding with an array of descriptors that are tightly packed if (LayoutSizeInBytes == 0) { // Reported this way by older drivers, log it as a warning. UE_LOGF(LogRHI, Warning, "vkGetDescriptorSetLayoutSizeEXT returned 0! Expected size: %u.", DescriptorBufferSize); } else { checkf((LayoutSizeInBytes == DescriptorBufferSize), TEXT("vkGetDescriptorSetLayoutSizeEXT returned %u instead of expected size of %u."), (uint32)LayoutSizeInBytes, DescriptorBufferSize); } if (IsSamplerSet) { checkf(DescriptorBufferSize < DescriptorBufferProperties.samplerDescriptorBufferAddressSpaceSize, TEXT("Sampler descriptor buffer size [%u] exceeded maximum [%llu]."), DescriptorBufferSize, DescriptorBufferProperties.samplerDescriptorBufferAddressSpaceSize); } else { checkf(DescriptorBufferSize < DescriptorBufferProperties.resourceDescriptorBufferAddressSpaceSize, TEXT("Combined resource descriptor buffer size of [%u] exceeded maximum [%llu]."), DescriptorBufferSize, DescriptorBufferProperties.resourceDescriptorBufferAddressSpaceSize); } // Create descriptor buffer { InOutState.BufferHandle = Device.CreateBuffer(DescriptorBufferSize, BufferUsageFlags); } // Allocate buffer memory, bind and map { VkMemoryRequirements BufferMemoryReqs; FMemory::Memzero(BufferMemoryReqs); VulkanRHI::vkGetBufferMemoryRequirements(DeviceHandle, InOutState.BufferHandle, &BufferMemoryReqs); check(BufferMemoryReqs.size >= DescriptorBufferSize); uint32 MemoryTypeIndex = 0; VERIFYVULKANRESULT(Device.GetDeviceMemoryManager().GetMemoryTypeFromProperties(BufferMemoryReqs.memoryTypeBits, GetDescriptorBufferMemoryType(Device), &MemoryTypeIndex)); VkMemoryAllocateFlagsInfo FlagsInfo; ZeroVulkanStruct(FlagsInfo, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO); FlagsInfo.flags = VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT; VkMemoryAllocateInfo AllocateInfo; ZeroVulkanStruct(AllocateInfo, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO); AllocateInfo.allocationSize = BufferMemoryReqs.size; AllocateInfo.memoryTypeIndex = MemoryTypeIndex; AllocateInfo.pNext = &FlagsInfo; VERIFYVULKANRESULT(VulkanRHI::vkAllocateMemory(DeviceHandle, &AllocateInfo, VULKAN_CPU_ALLOCATOR, &InOutState.MemoryHandle)); VERIFYVULKANRESULT(VulkanRHI::vkBindBufferMemory(DeviceHandle, InOutState.BufferHandle, InOutState.MemoryHandle, 0)); VERIFYVULKANRESULT(VulkanRHI::vkMapMemory(DeviceHandle, InOutState.MemoryHandle, 0, VK_WHOLE_SIZE, 0, (void**)&InOutState.MappedPointer)); FMemory::Memzero(InOutState.MappedPointer, AllocateInfo.allocationSize); } // Setup the binding info { VkBufferDeviceAddressInfo AddressInfo; ZeroVulkanStruct(AddressInfo, VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO); AddressInfo.buffer = InOutState.BufferHandle; ZeroVulkanStruct(OutBufferBindingInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT); OutBufferBindingInfo.address = VulkanRHI::vkGetBufferDeviceAddressKHR(DeviceHandle, &AddressInfo); OutBufferBindingInfo.usage = BufferUsageFlags; } // Add the types to the global groups GRHIGlobals.DescriptorTypeGroups.Emplace(InOutState.Allocator->GetTypeMask()); };
901 Записывает в SamplerState.DescriptorSetLayout значение CreateDescriptorSetLayout(SamplerState)
902 Вызывает CreateDescriptorBuffer(SamplerState, BufferBindingInfo[VulkanBindless::BindlessSamplerSet])
903 Записывает в ResourceState.DescriptorSetLayout значение CreateDescriptorSetLayout(ResourceState)
904 Вызывает CreateDescriptorBuffer(ResourceState, BufferBindingInfo[VulkanBindless::BindlessResourceSet])
910 Объявляет — constexpr uint32 NumTotalBindings = VulkanBindless::MaxUniformBuffersTotal;
912 Объявляет — TArray<VkDescriptorSetLayoutBinding> DescriptorSetLayoutBindings;
913 Вызывает DescriptorSetLayoutBindings.SetNumZeroed(NumTotalBindings)
914 Цикл — for (uint32 BindingIndex = 0; BindingIndex < NumTotalBindings; ++BindingIndex)
916   Записывает в DescriptorSetLayoutBindings[BindingIndex].binding значение BindingIndex
917   Записывает в DescriptorSetLayoutBindings[BindingIndex].descriptorType значение VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
918   Записывает в DescriptorSetLayoutBindings[BindingIndex].descriptorCount значение 1
919   Записывает в DescriptorSetLayoutBindings[BindingIndex].stageFlags значение VK_SHADER_STAGE_ALL
922 Объявляет — VkDescriptorSetLayoutCreateInfo DescriptorSetLayoutCreateInfo;
923 Вызывает ZeroVulkanStruct(DescriptorSetLayoutCreateInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO)
924 Записывает в DescriptorSetLayoutCreateInfo.pBindings значение DescriptorSetLayoutBindings.GetData()
925 Записывает в DescriptorSetLayoutCreateInfo.bindingCount значение NumTotalBindings
926 Записывает в DescriptorSetLayoutCreateInfo.flags значение VK_DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT | VK_DESCRIPTOR_SET_LAYOUT_CREATE_PUSH_DESCRIPTOR_BIT_KHR
927 Записывает в DescriptorSetLayoutCreateInfo.pNext значение nullptr
929 Вызывает checkSlow(SingleUseUBDescriptorSetLayout == VK_NULL_HANDLE)
930 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateDescriptorSetLayout(DeviceHandle, &DescriptorSetLayoutCreateInfo, VULKAN_CPU_ALLOCATOR, &SingleUseUBDescriptorSetLayout))
931 Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT, SingleUseUBDescriptorSetLayout, TEXT("UBPushDescriptors(%d)"), NumTotalBindings)
937 Записывает в BindlessDescriptorSetLayouts[VulkanBindless::BindlessSamplerSet] значение SamplerState.DescriptorSetLayout
938 Записывает в BindlessDescriptorSetLayouts[VulkanBindless::BindlessResourceSet] значение ResourceState.DescriptorSetLayout
939 Записывает в BindlessDescriptorSetLayouts[VulkanBindless::BindlessSingleUseUniformBufferSet] значение SingleUseUBDescriptorSetLayout
940 Вызывает check(VulkanBindless::BindlessSingleUseUniformBufferSet < BindlessDescriptorSetLayouts.Num())
942 Объявляет — const VkPipelineLayoutCreateInfo PipelineLayoutCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO, .pNext = nullptr, .flags = 0, .setLayoutCount = (uint32)BindlessDescriptorSetLayouts.Num(), .pSetLayouts = BindlessDescriptorSetLayouts.GetData(), .pushConstantRangeCount = UE_ARRAY_COUNT(PushConstantRanges), .pPushConstantRanges = PushConstantRanges };
953 Вызывает checkf((uint32)EPushConstantRangeType::Count == UE_ARRAY_COUNT(PushConstantRanges), TEXT("Mismatch between expected push constant range count (%d) and provided array size (%zu)"), (uint32)EPushConstantRangeType::Count, UE_ARRAY_COUNT(PushConstantRanges))
957 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineLayout(DeviceHandle, &PipelineLayoutCreateInfo, VULKAN_CPU_ALLOCATOR, &BindlessPipelineLayout))
958 Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_PIPELINE_LAYOUT, BindlessPipelineLayout, TEXT("BindlessPipelineLayout(SetCount=%d)"), VulkanBindless::MaxNumSets)
```

<a id="sym-1596793"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorBuffers::__anon227ad9b50202

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 754 · function

```
FVulkanBindlessDescriptorManager::InitDescriptorBuffers::__anon227ad9b50202(const BindlessSetState& State)
```

Лямбда AST · строки 754–810

```
753 Захват лямбды — [&, &DeviceRef=Device]
755 Объявляет — const bool IsSamplerSet = (State.DescriptorTypes[0] == VK_DESCRIPTOR_TYPE_SAMPLER);
757 Объявляет — const VkDescriptorSetLayoutBinding DescriptorSetLayoutBindings = { .binding = 0, .descriptorType = IsSamplerSet ? VK_DESCRIPTOR_TYPE_SAMPLER : VK_DESCRIPTOR_TYPE_MUTABLE_EXT, .descriptorCount = (uint32)(IsSamplerSet ? GVulkanBindlessMaxSamplerDescriptorCount : GVulkanBindlessMaxResourceDescriptorCount), .stageFlags = VK_SHADER_STAGE_ALL, .pImmutableSamplers = nullptr };
766 Объявляет — const VkDescriptorBindingFlags DescriptorBindingFlags = 0;
767 Объявляет — const VkDescriptorSetLayoutBindingFlagsCreateInfo DescriptorSetLayoutBindingFlagsCreateInfo = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO, .pNext = nullptr, .bindingCount = 1, .pBindingFlags = &DescriptorBindingFlags };
775 Объявляет — const uint32 MutableTypeCount = ResourceState.DescriptorTypes.Num() - 1;
776 Объявляет — const VkMutableDescriptorTypeListEXT MutableDescriptorTypeList = { .descriptorTypeCount = MutableTypeCount, .pDescriptorTypes = ResourceState.DescriptorTypes.GetData() };
782 Объявляет — const VkMutableDescriptorTypeCreateInfoEXT MutableDescriptorTypeCreateInfo = { .sType = VK_STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT, .pNext = &DescriptorSetLayoutBindingFlagsCreateInfo, .mutableDescriptorTypeListCount = 1, .pMutableDescriptorTypeLists = &MutableDescriptorTypeList };
791 Объявляет — const VkDescriptorSetLayoutCreateInfo DescriptorSetLayoutCreateInfo = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO, .pNext = IsSamplerSet ? (void*)&DescriptorSetLayoutBindingFlagsCreateInfo : (void*)&MutableDescriptorTypeCreateInfo, .flags = VK_DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT, .bindingCount = 1, .pBindings = &DescriptorSetLayoutBindings };
800 Объявляет — VkDescriptorSetLayout DescriptorSetLayout = VK_NULL_HANDLE;
801 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateDescriptorSetLayout(DeviceHandle, &DescriptorSetLayoutCreateInfo, VULKAN_CPU_ALLOCATOR, &DescriptorSetLayout))
802 Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT, DescriptorSetLayout, TEXT("BindlessDescriptorSet(%s)"), IsSamplerSet ? TEXT("Sampler") : TEXT("Resources"))
805 Объявляет — VkDeviceSize BindingOffset = 0;
806 Вызывает VulkanRHI::vkGetDescriptorSetLayoutBindingOffsetEXT(DeviceHandle, DescriptorSetLayout, 0u, &BindingOffset)
807 Вызывает check(BindingOffset == 0)
809 Возвращает DescriptorSetLayout
```

<a id="sym-1596794"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorBuffers::__anon227ad9b50302

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 815 · function

```
FVulkanBindlessDescriptorManager::InitDescriptorBuffers::__anon227ad9b50302(BindlessSetState& InOutState, VkDescriptorBufferBindingInfoEXT& OutBufferBindingInfo)
```

Лямбда AST · строки 815–898

```
814 Захват лямбды — [&]
816 Объявляет — const bool IsSamplerSet = (InOutState.DescriptorTypes[0] == VK_DESCRIPTOR_TYPE_SAMPLER);
817 Объявляет — const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT | VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT | (IsSamplerSet ? VK_BUFFER_USAGE_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT : VK_BUFFER_USAGE_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT);
823 Объявляет — const uint32 DescriptorBufferSize = InOutState.DescriptorSize * InOutState.DescriptorCapacity;
824 Записывает в InOutState.CPUDescriptorMemory значение reinterpret_cast<uint8*>(FMemory::MallocZeroed(DescriptorBufferSize))
826 Объявляет — VkDeviceSize LayoutSizeInBytes = 0;
827 Вызывает VulkanRHI::vkGetDescriptorSetLayoutSizeEXT(DeviceHandle, InOutState.DescriptorSetLayout, &LayoutSizeInBytes)
829 Если (LayoutSizeInBytes == 0)
832   Вызывает UE_LOGF(LogRHI, Warning, "vkGetDescriptorSetLayoutSizeEXT returned 0! Expected size: %u.", DescriptorBufferSize)
834 Иначе
836   Вызывает checkf((LayoutSizeInBytes == DescriptorBufferSize), TEXT("vkGetDescriptorSetLayoutSizeEXT returned %u instead of expected size of %u."), (uint32)LayoutSizeInBytes, DescriptorBufferSize)
841 Если (IsSamplerSet)
843   Вызывает checkf(DescriptorBufferSize < DescriptorBufferProperties.samplerDescriptorBufferAddressSpaceSize, TEXT("Sampler descriptor buffer size [%u] exceeded maximum [%llu]."), DescriptorBufferSize, DescriptorBufferProperties.samplerDescriptorBufferAddressSpaceSize)
847 Иначе
849   Вызывает checkf(DescriptorBufferSize < DescriptorBufferProperties.resourceDescriptorBufferAddressSpaceSize, TEXT("Combined resource descriptor buffer size of [%u] exceeded maximum [%llu]."), DescriptorBufferSize, DescriptorBufferProperties.resourceDescriptorBufferAddressSpaceSize)
856 Записывает в InOutState.BufferHandle значение Device.CreateBuffer(DescriptorBufferSize, BufferUsageFlags)
861 Объявляет — VkMemoryRequirements BufferMemoryReqs;
862 Вызывает FMemory::Memzero(BufferMemoryReqs)
863 Вызывает VulkanRHI::vkGetBufferMemoryRequirements(DeviceHandle, InOutState.BufferHandle, &BufferMemoryReqs)
864 Вызывает check(BufferMemoryReqs.size >= DescriptorBufferSize)
866 Объявляет — uint32 MemoryTypeIndex = 0;
867 Вызывает VERIFYVULKANRESULT(Device.GetDeviceMemoryManager().GetMemoryTypeFromProperties(BufferMemoryReqs.memoryTypeBits, GetDescriptorBufferMemoryType(Device), &MemoryTypeIndex))
869 Объявляет — VkMemoryAllocateFlagsInfo FlagsInfo;
870 Вызывает ZeroVulkanStruct(FlagsInfo, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO)
871 Записывает в FlagsInfo.flags значение VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT
873 Объявляет — VkMemoryAllocateInfo AllocateInfo;
874 Вызывает ZeroVulkanStruct(AllocateInfo, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO)
875 Записывает в AllocateInfo.allocationSize значение BufferMemoryReqs.size
876 Записывает в AllocateInfo.memoryTypeIndex значение MemoryTypeIndex
877 Записывает в AllocateInfo.pNext значение &FlagsInfo
879 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkAllocateMemory(DeviceHandle, &AllocateInfo, VULKAN_CPU_ALLOCATOR, &InOutState.MemoryHandle))
880 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkBindBufferMemory(DeviceHandle, InOutState.BufferHandle, InOutState.MemoryHandle, 0))
881 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkMapMemory(DeviceHandle, InOutState.MemoryHandle, 0, VK_WHOLE_SIZE, 0, (void**)&InOutState.MappedPointer))
882 Вызывает FMemory::Memzero(InOutState.MappedPointer, AllocateInfo.allocationSize)
887 Объявляет — VkBufferDeviceAddressInfo AddressInfo;
888 Вызывает ZeroVulkanStruct(AddressInfo, VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO)
889 Записывает в AddressInfo.buffer значение InOutState.BufferHandle
891 Вызывает ZeroVulkanStruct(OutBufferBindingInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT)
892 Записывает в OutBufferBindingInfo.address значение VulkanRHI::vkGetBufferDeviceAddressKHR(DeviceHandle, &AddressInfo)
893 Записывает в OutBufferBindingInfo.usage значение BufferUsageFlags
897 Вызывает GRHIGlobals.DescriptorTypeGroups.Emplace(InOutState.Allocator->GetTypeMask())
```

<a id="sym-1596795"></a>

## FVulkanBindlessDescriptorManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 962 · function

```
void FVulkanBindlessDescriptorManager::Deinit()
```

AST · строки 962–999

```
964 Объявляет — const VkDevice DeviceHandle = Device.GetHandle();
966 Если (IsSupported())
968   Вызывает VulkanRHI::vkDestroyPipelineLayout(DeviceHandle, BindlessPipelineLayout, VULKAN_CPU_ALLOCATOR)
969   Записывает в BindlessPipelineLayout значение VK_NULL_HANDLE
971   Объявляет — auto DestroyBindlessState = [DeviceHandle](BindlessSetState& State) { if (State.DescriptorSetLayout) { VulkanRHI::vkDestroyDescriptorSetLayout(DeviceHandle, State.DescriptorSetLayout, VULKAN_CPU_ALLOCATOR); State.DescriptorSetLayout = VK_NULL_HANDLE; } VulkanRHI::vkDestroyBuffer(DeviceHandle, State.BufferHandle, VULKAN_CPU_ALLOCATOR); State.BufferHandle = VK_NULL_HANDLE; VulkanRHI::vkUnmapMemory(DeviceHandle, State.MemoryHandle); VulkanRHI::vkFreeMemory(DeviceHandle, State.MemoryHandle, VULKAN_CPU_ALLOCATOR); State.MemoryHandle = VK_NULL_HANDLE; if (State.Allocator) { delete State.Allocator; State.Allocator = nullptr; } };
993   Вызывает DestroyBindlessState(SamplerState)
994   Вызывает DestroyBindlessState(ResourceState)
996   Вызывает VulkanRHI::vkDestroyDescriptorSetLayout(DeviceHandle, SingleUseUBDescriptorSetLayout, VULKAN_CPU_ALLOCATOR)
997   Записывает в SingleUseUBDescriptorSetLayout значение VK_NULL_HANDLE
```

<a id="sym-1596796"></a>

## FVulkanBindlessDescriptorManager::Deinit::__anon227ad9b50402

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 972 · function

```
FVulkanBindlessDescriptorManager::Deinit::__anon227ad9b50402(BindlessSetState& State)
```

Лямбда AST · строки 972–991

```
971 Захват лямбды — [DeviceHandle]
973 Если (State.DescriptorSetLayout)
975   Вызывает VulkanRHI::vkDestroyDescriptorSetLayout(DeviceHandle, State.DescriptorSetLayout, VULKAN_CPU_ALLOCATOR)
976   Записывает в State.DescriptorSetLayout значение VK_NULL_HANDLE
979 Вызывает VulkanRHI::vkDestroyBuffer(DeviceHandle, State.BufferHandle, VULKAN_CPU_ALLOCATOR)
980 Записывает в State.BufferHandle значение VK_NULL_HANDLE
982 Вызывает VulkanRHI::vkUnmapMemory(DeviceHandle, State.MemoryHandle)
983 Вызывает VulkanRHI::vkFreeMemory(DeviceHandle, State.MemoryHandle, VULKAN_CPU_ALLOCATOR)
984 Записывает в State.MemoryHandle значение VK_NULL_HANDLE
986 Если (State.Allocator)
988   Операция — delete State.Allocator
989   Записывает в State.Allocator значение nullptr
```

<a id="sym-1596797"></a>

## FVulkanBindlessDescriptorManager::BindDescriptorBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1001 · function

```
void FVulkanBindlessDescriptorManager::BindDescriptorBuffers(VkCommandBuffer CommandBuffer,VkPipelineStageFlags SupportedStages)
```

AST · строки 1001–1022

```
1003 Вызывает checkf(IsSupported(), TEXT("Trying to BindDescriptorBuffers but bindless is not supported!"))
1004 Вызывает check(UseDescriptorBuffers())
1006 Вызывает VulkanRHI::vkCmdBindDescriptorBuffersEXT(CommandBuffer, VulkanBindless::NumBindlessSets, BufferBindingInfo)
1008 Объявляет — VkDeviceSize BufferOffsets[VulkanBindless::NumBindlessSets];
1009 Вызывает FMemory::Memzero(BufferOffsets)
1010 Если (SupportedStages & VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT)
1012   Вызывает VulkanRHI::vkCmdSetDescriptorBufferOffsetsEXT(CommandBuffer, VK_PIPELINE_BIND_POINT_GRAPHICS, BindlessPipelineLayout, 0, VulkanBindless::NumBindlessSets, BufferIndices, BufferOffsets)
1014 Если (SupportedStages & VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT)
1016   Вызывает VulkanRHI::vkCmdSetDescriptorBufferOffsetsEXT(CommandBuffer, VK_PIPELINE_BIND_POINT_COMPUTE, BindlessPipelineLayout, 0, VulkanBindless::NumBindlessSets, BufferIndices, BufferOffsets)
1018 Если (SupportedStages & VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR)
1020   Вызывает VulkanRHI::vkCmdSetDescriptorBufferOffsetsEXT(CommandBuffer, VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR, BindlessPipelineLayout, 0, VulkanBindless::NumBindlessSets, BufferIndices, BufferOffsets)
```

<a id="sym-1596798"></a>

## FVulkanBindlessDescriptorManager::RegisterUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1024 · function

```
void FVulkanBindlessDescriptorManager::RegisterUniformBuffers(FVulkanCommandListContext & Context,VkShaderStageFlags StageFlags,TConstArrayView<VkWriteDescriptorSet> UBDescriptors)
```

AST · строки 1024–1042

```
1026 Вызывает checkf(IsSupported(), TEXT("Trying to RegisterUniformBuffers but bindless is not supported!"))
1027 Вызывает check(UBDescriptors.Num() < VulkanBindless::MaxUniformBuffersTotal)
1028 Вызывает check(UseDescriptorBuffers())
1030 Объявляет — const VkPushDescriptorSetInfo PushDescriptorSetInfo = { .sType = VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_INFO, .pNext = nullptr, .stageFlags = StageFlags, .layout = BindlessPipelineLayout, .set = VulkanBindless::BindlessSingleUseUniformBufferSet, .descriptorWriteCount = (uint32)UBDescriptors.Num(), .pDescriptorWrites = UBDescriptors.GetData() };
1041 Вызывает VulkanRHI::vkCmdPushDescriptorSet2KHR(Context.GetCommandBuffer().GetHandle(), &PushDescriptorSetInfo)
```

<a id="sym-1596799"></a>

## FVulkanBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1044 · function

```
FRHIDescriptorHandle FVulkanBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

AST · строки 1044–1053

```
1046 Если (IsSupported())
1048   Вызывает INC_DWORD_STAT_BY_FName(GetStatForDescriptorType(DescriptorType).GetName(), 1)
1049   Возвращает GetBindlessState(DescriptorType).Allocator->Allocate(DescriptorType)
1052 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1596800"></a>

## FVulkanBindlessDescriptorManager::AllocateDescriptors

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1055 · function

```
TOptional<FRHIDescriptorAllocation> FVulkanBindlessDescriptorManager::AllocateDescriptors(ERHIDescriptorType DescriptorType,uint32 DescriptorCount)
```

AST · строки 1055–1064

```
1057 Если (IsSupported())
1059   Вызывает INC_DWORD_STAT_BY_FName(GetStatForDescriptorType(DescriptorType).GetName(), DescriptorCount)
1060   Возвращает GetBindlessState(DescriptorType).Allocator->Allocate(DescriptorCount)
1063 Возвращает TOptional<FRHIDescriptorAllocation>()
```

<a id="sym-1596801"></a>

## FVulkanBindlessDescriptorManager::FreeDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1066 · function

```
void FVulkanBindlessDescriptorManager::FreeDescriptor(FRHIDescriptorHandle DescriptorHandle)
```

AST · строки 1066–1081

```
1068 Если (DescriptorHandle.IsValid())
1070   Вызывает DEC_DWORD_STAT_BY_FName(GetStatForDescriptorType(DescriptorHandle.GetType()).GetName(), 1)
1072   Объявляет — BindlessSetState& State = GetBindlessState(DescriptorHandle.GetType());
1073   Вызывает State.Allocator->Free(DescriptorHandle)
1075   Если (UseDescriptorBuffers())
1077     Объявляет — const uint32 ByteOffset = DescriptorHandle.GetIndex() * State.DescriptorSize;
1078     Вызывает FMemory::Memzero(&State.CPUDescriptorMemory[ByteOffset], State.DescriptorSize)
```

<a id="sym-1596802"></a>

## FVulkanBindlessDescriptorManager::FreeDescriptors

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1083 · function

```
void FVulkanBindlessDescriptorManager::FreeDescriptors(FRHIDescriptorAllocation Allocation,ERHIDescriptorType DescriptorType)
```

AST · строки 1083–1098

```
1085 Если (Allocation.Count > 0)
1087   Вызывает DEC_DWORD_STAT_BY_FName(GetStatForDescriptorType(DescriptorType).GetName(), Allocation.Count)
1089   Объявляет — BindlessSetState& State = GetBindlessState(DescriptorType);
1090   Вызывает State.Allocator->Free(Allocation)
1092   Если (UseDescriptorBuffers())
1094     Объявляет — const uint32 ByteOffset = Allocation.StartIndex * State.DescriptorSize;
1095     Вызывает FMemory::Memzero(&State.CPUDescriptorMemory[ByteOffset], State.DescriptorSize * Allocation.Count)
```

<a id="sym-1596803"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptorInternal

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1100 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptorInternal(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkDescriptorDataEXT DescriptorData,bool bImmediateUpdate)
```

AST · строки 1100–1168

```
1102 Вызывает check(UseDescriptorBuffers())
1103 Вызывает checkf(DescriptorHandle.IsValid(), TEXT("Attemping to update invalid descriptor handle!"))
1105 Объявляет — const VkDescriptorType DescriptorType = GetVkDescriptorTypeFromUEDescriptorType(DescriptorHandle.GetType());
1107 Объявляет — BindlessSetState& State = GetBindlessState(DescriptorHandle.GetType());
1108 Объявляет — const uint32 ByteOffset = DescriptorHandle.GetIndex() * State.DescriptorSize;
1109 Вызывает checkSlow(State.DescriptorTypes.Contains(DescriptorType))
1111 Объявляет — uint8* const CPUDescriptor = &State.CPUDescriptorMemory[ByteOffset];
1113 Объявляет — VkDescriptorGetInfoEXT Info;
1114 Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_DESCRIPTOR_GET_INFO_EXT)
1115 Записывает в Info.type значение DescriptorType
1116 Записывает в Info.data значение DescriptorData
1117 Вызывает VulkanRHI::vkGetDescriptorEXT(Device.GetHandle(), &Info, GetDescriptorTypeSize(Device, DescriptorType), CPUDescriptor)
1119 Если (bImmediateUpdate)
1121   Вызывает FMemory::Memcpy(&State.MappedPointer[ByteOffset], CPUDescriptor, State.DescriptorSize)
1123 Иначе
1125   Если (FVulkanCommandListContext * Context = Contexts[ERHIPipeline::Graphics])
1127     Объявляет — FVulkanCommandBuffer* CmdBuffer = Context->GetActiveCmdBuffer();
1130     Если (CmdBuffer->IsInsideRenderPass())
1132       Вызывает FMemory::Memcpy(&State.MappedPointer[ByteOffset], CPUDescriptor, State.DescriptorSize)
1134     Иначе
1136       Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device.GetStagingManager().AcquireBuffer(State.DescriptorSize);
1137       Вызывает FMemory::Memcpy(StagingBuffer->GetMappedPointer(), CPUDescriptor, State.DescriptorSize)
1139       Объявляет — VkMemoryBarrier2 MemoryBarrier;
1140       Вызывает ZeroVulkanStruct(MemoryBarrier, VK_STRUCTURE_TYPE_MEMORY_BARRIER_2)
1141       Записывает в MemoryBarrier.srcStageMask значение VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT
1142       Записывает в MemoryBarrier.srcAccessMask значение VK_ACCESS_2_DESCRIPTOR_BUFFER_READ_BIT_EXT | VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT
1143       Записывает в MemoryBarrier.dstStageMask значение VK_PIPELINE_STAGE_2_TRANSFER_BIT
1144       Записывает в MemoryBarrier.dstAccessMask значение VK_ACCESS_2_TRANSFER_READ_BIT | VK_ACCESS_2_TRANSFER_WRITE_BIT
1146       Объявляет — VkDependencyInfo DependencyInfo;
1147       Вызывает ZeroVulkanStruct(DependencyInfo, VK_STRUCTURE_TYPE_DEPENDENCY_INFO)
1148       Записывает в DependencyInfo.memoryBarrierCount значение 1
1149       Записывает в DependencyInfo.pMemoryBarriers значение &MemoryBarrier
1150       Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(CmdBuffer->GetHandle(), &DependencyInfo)
1152       Объявляет — VkBufferCopy Region = {};
1153       Записывает в Region.srcOffset значение 0
1154       Записывает в Region.dstOffset значение ByteOffset
1155       Записывает в Region.size значение State.DescriptorSize
1156       Вызывает VulkanRHI::vkCmdCopyBuffer(CmdBuffer->GetHandle(), StagingBuffer->GetHandle(), State.BufferHandle, 1, &Region)
1158       Записывает в MemoryBarrier.srcStageMask значение VK_PIPELINE_STAGE_2_TRANSFER_BIT
1159       Записывает в MemoryBarrier.srcAccessMask значение VK_ACCESS_2_TRANSFER_READ_BIT | VK_ACCESS_2_TRANSFER_WRITE_BIT
1160       Записывает в MemoryBarrier.dstStageMask значение VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT
1161       Записывает в MemoryBarrier.dstAccessMask значение VK_ACCESS_2_DESCRIPTOR_BUFFER_READ_BIT_EXT
1162       Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(CmdBuffer->GetHandle(), &DependencyInfo)
1164       Вызывает Device.GetStagingManager().ReleaseBuffer(Context, StagingBuffer)
```

<a id="sym-1596804"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1170 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(FRHIDescriptorHandle DescriptorHandle,VkSampler VulkanSampler)
```

AST · строки 1170–1179

```
1172 Если (IsSupported())
1174   Вызывает check(UseDescriptorBuffers())
1175   Объявляет — VkDescriptorDataEXT DescriptorData;
1176   Записывает в DescriptorData.pSampler значение &VulkanSampler
1177   Вызывает UpdateDescriptorInternal({}, DescriptorHandle, DescriptorData, true)
```

<a id="sym-1596805"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1181 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkImageView ImageView,bool bIsDepthStencil,bool bImmediateUpdate)
```

AST · строки 1181–1200

```
1183 Если (IsSupported())
1185   Вызывает check(UseDescriptorBuffers())
1186   Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::TextureSRV || DescriptorHandle.GetType() == ERHIDescriptorType::TextureUAV)
1188   Объявляет — VkDescriptorImageInfo DescriptorImageInfo;
1189   Записывает в DescriptorImageInfo.sampler значение VK_NULL_HANDLE
1190   Записывает в DescriptorImageInfo.imageView значение ImageView
1191   Записывает в DescriptorImageInfo.imageLayout значение DescriptorHandle.GetType() == ERHIDescriptorType::TextureUAV ? VK_IMAGE_LAYOUT_GENERAL : (bIsDepthStencil ? VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL : VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL)
1196   Объявляет — VkDescriptorDataEXT DescriptorData;
1197   Записывает в DescriptorData.pSampledImage значение &DescriptorImageInfo
1198   Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, DescriptorData, bImmediateUpdate)
```

<a id="sym-1596806"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1202 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkBuffer VulkanBuffer,VkDeviceSize BufferOffset,VkDeviceSize BufferSize,bool bImmediateUpdate)
```

AST · строки 1202–1232

```
1204 Если (IsSupported())
1206   Объявляет — const VkBufferDeviceAddressInfo BufferInfo = { .sType = VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, .pNext = nullptr, .buffer = VulkanBuffer };
1212   Объявляет — const VkDeviceAddress BufferAddress = VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &BufferInfo);
1214   Если (UseDescriptorBuffers())
1216     Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::CBV || DescriptorHandle.GetType() == ERHIDescriptorType::BufferSRV || DescriptorHandle.GetType() == ERHIDescriptorType::BufferUAV)
1217     Вызывает UpdateDescriptor(Contexts, DescriptorHandle, BufferAddress + BufferOffset, BufferSize, bImmediateUpdate)
1219   Иначе
1221     Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::CBV || DescriptorHandle.GetType() == ERHIDescriptorType::BufferSRV || DescriptorHandle.GetType() == ERHIDescriptorType::BufferUAV || DescriptorHandle.GetType() == ERHIDescriptorType::AccelerationStructure)
1222     Вызывает check(UseDescriptorHeaps())
1224     Объявляет — const VkDeviceAddressRangeEXT DeviceAddressRange = { .address = BufferAddress + BufferOffset, .size = BufferSize };
1229     Вызывает UpdateDescriptor(Contexts, DescriptorHandle, DeviceAddressRange, bImmediateUpdate)
```

<a id="sym-1596807"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1234 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkDeviceAddress BufferAddress,VkDeviceSize BufferSize,bool bImmediateUpdate)
```

AST · строки 1234–1263

```
1236 Если (IsSupported())
1238   Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::BufferSRV || DescriptorHandle.GetType() == ERHIDescriptorType::CBV || DescriptorHandle.GetType() == ERHIDescriptorType::BufferUAV)
1240   Если (UseDescriptorBuffers())
1242     Объявляет — VkDescriptorAddressInfoEXT AddressInfo;
1243     Вызывает ZeroVulkanStruct(AddressInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT)
1244     Записывает в AddressInfo.address значение BufferAddress
1245     Записывает в AddressInfo.range значение BufferSize
1247     Объявляет — VkDescriptorDataEXT DescriptorData;
1248     Записывает в DescriptorData.pStorageBuffer значение &AddressInfo
1249     Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, DescriptorData, bImmediateUpdate)
1251   Иначе
1253     Вызывает check(UseDescriptorHeaps())
1255     Объявляет — const VkDeviceAddressRangeEXT DeviceAddressRange = { .address = BufferAddress, .size = BufferSize };
1260     Вызывает UpdateDescriptor(Contexts, DescriptorHandle, DeviceAddressRange, bImmediateUpdate)
```

<a id="sym-1596808"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1265 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkBufferViewCreateInfo & ViewInfo,bool bImmediateUpdate)
```

AST · строки 1265–1308

```
1267 Если (IsSupported())
1269   Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::TypedBufferSRV || DescriptorHandle.GetType() == ERHIDescriptorType::TypedBufferUAV)
1272   Объявляет — const VkBufferDeviceAddressInfo BufferInfo = { .sType = VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, .pNext = nullptr, .buffer = ViewInfo.buffer };
1277   Объявляет — const VkDeviceAddress BufferAddress = VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &BufferInfo);
1279   Если (UseDescriptorBuffers())
1281     Объявляет — VkDescriptorAddressInfoEXT AddressInfo;
1282     Вызывает ZeroVulkanStruct(AddressInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT)
1283     Записывает в AddressInfo.address значение BufferAddress + ViewInfo.offset
1284     Записывает в AddressInfo.range значение ViewInfo.range
1285     Записывает в AddressInfo.format значение ViewInfo.format
1287     Объявляет — VkDescriptorDataEXT DescriptorData;
1288     Записывает в DescriptorData.pUniformTexelBuffer значение &AddressInfo
1289     Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, DescriptorData, bImmediateUpdate)
1291   Иначе
1293     Вызывает check(UseDescriptorHeaps())
1295     Объявляет — const VkTexelBufferDescriptorInfoEXT TexelBufferDescriptorInfo = { .sType = VK_STRUCTURE_TYPE_TEXEL_BUFFER_DESCRIPTOR_INFO_EXT, .pNext = nullptr, .format = ViewInfo.format, .addressRange = { .address = BufferAddress + ViewInfo.offset, .size = ViewInfo.range } };
1305     Вызывает UpdateDescriptor(Contexts, DescriptorHandle, TexelBufferDescriptorInfo, bImmediateUpdate)
```

<a id="sym-1596809"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1310 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkAccelerationStructureKHR AccelerationStructure,bool bImmediateUpdate)
```

AST · строки 1310–1326

```
1312 Если (IsSupported())
1314   Вызывает check(UseDescriptorBuffers())
1317   Объявляет — VkAccelerationStructureDeviceAddressInfoKHR AccelerationStructureDeviceAddressInfo;
1318   Вызывает ZeroVulkanStruct(AccelerationStructureDeviceAddressInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR)
1319   Записывает в AccelerationStructureDeviceAddressInfo.accelerationStructure значение AccelerationStructure
1320   Объявляет — const VkDeviceAddress BufferAddress = VulkanRHI::vkGetAccelerationStructureDeviceAddressKHR(Device.GetHandle(), &AccelerationStructureDeviceAddressInfo);
1322   Объявляет — VkDescriptorDataEXT DescriptorData;
1323   Записывает в DescriptorData.accelerationStructure значение BufferAddress
1324   Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, DescriptorData, bImmediateUpdate)
```

<a id="sym-1596810"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1329 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(FRHIDescriptorHandle DescriptorHandle,const VkSamplerCreateInfo & SamplerCreateInfo)
```

AST · строки 1329–1344

```
1331 Если (IsSupported())
1333   Вызывает check(UseDescriptorHeaps())
1335   Объявляет — const uint32 ByteOffset = DescriptorHandle.GetIndex() * SamplerState.DescriptorSize;
1337   Объявляет — const VkHostAddressRangeEXT HostAddressRangeEXT = { .address = &SamplerState.MappedPointer[ByteOffset], .size = SamplerState.DescriptorSize };
1342   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkWriteSamplerDescriptorsEXT(Device.GetHandle(), 1 /*samplerCount*/, &SamplerCreateInfo, &HostAddressRangeEXT))
```

<a id="sym-1596811"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptorInternal

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1346 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptorInternal(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkResourceDescriptorDataEXT & DescriptorData,bool bImmediateUpdate)
```

AST · строки 1346–1418

```
1348 Если (IsSupported())
1350   Вызывает check(UseDescriptorHeaps())
1352   Объявляет — const VkResourceDescriptorInfoEXT ResourceDescriptorInfo = { .sType = VK_STRUCTURE_TYPE_RESOURCE_DESCRIPTOR_INFO_EXT, .pNext = nullptr, .type = GetVkDescriptorTypeFromUEDescriptorType(DescriptorHandle.GetType()), .data = DescriptorData };
1359   Объявляет — const uint32 ByteOffset = DescriptorHandle.GetIndex() * ResourceState.DescriptorSize;
1362   Объявляет — FVulkanCommandListContext* Context = Contexts[ERHIPipeline::Graphics];
1363   Объявляет — const bool bIsInsideRenderPass = Context && Context->GetCommandBuffer().IsInsideRenderPass();
1365   Если (bImmediateUpdate || bIsInsideRenderPass)
1367     Объявляет — const VkHostAddressRangeEXT HostAddressRangeEXT = { .address = &ResourceState.MappedPointer[ByteOffset], .size = ResourceState.DescriptorSize };
1372     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkWriteResourceDescriptorsEXT(Device.GetHandle(), 1 /*resourceCount*/, &ResourceDescriptorInfo, &HostAddressRangeEXT))
1374   Иначе
1376     Вызывает checkf(Context, TEXT("Context was NULL, could not update descriptor"))
1378     Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device.GetStagingManager().AcquireBuffer(ResourceState.DescriptorSize);
1379     Объявляет — const VkHostAddressRangeEXT HostAddressRangeEXT = { .address = StagingBuffer->GetMappedPointer(), .size = ResourceState.DescriptorSize };
1383     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkWriteResourceDescriptorsEXT(Device.GetHandle(), 1 /*resourceCount*/, &ResourceDescriptorInfo, &HostAddressRangeEXT))
1385     Объявляет — VkMemoryBarrier2 MemoryBarrier = { .sType = VK_STRUCTURE_TYPE_MEMORY_BARRIER_2, .pNext = nullptr, .srcStageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, .srcAccessMask = VK_ACCESS_2_RESOURCE_HEAP_READ_BIT_EXT | VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT, .dstStageMask = VK_PIPELINE_STAGE_2_TRANSFER_BIT, .dstAccessMask = VK_ACCESS_2_TRANSFER_READ_BIT | VK_ACCESS_2_TRANSFER_WRITE_BIT };
1394     Объявляет — FVulkanCommandBuffer& CommandBuffer = Context->GetCommandBuffer();
1396     Объявляет — VkDependencyInfo DependencyInfo;
1397     Вызывает ZeroVulkanStruct(DependencyInfo, VK_STRUCTURE_TYPE_DEPENDENCY_INFO)
1398     Записывает в DependencyInfo.memoryBarrierCount значение 1
1399     Записывает в DependencyInfo.pMemoryBarriers значение &MemoryBarrier
1400     Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(CommandBuffer.GetHandle(), &DependencyInfo)
1402     Объявляет — const VkBufferCopy Region = { .srcOffset = 0, .dstOffset = ByteOffset, .size = ResourceState.DescriptorSize };
1407     Вызывает VulkanRHI::vkCmdCopyBuffer(CommandBuffer.GetHandle(), StagingBuffer->GetHandle(), ResourceState.BufferHandle, 1, &Region)
1409     Записывает в MemoryBarrier.srcStageMask значение VK_PIPELINE_STAGE_2_TRANSFER_BIT
1410     Записывает в MemoryBarrier.srcAccessMask значение VK_ACCESS_2_TRANSFER_READ_BIT | VK_ACCESS_2_TRANSFER_WRITE_BIT
1411     Записывает в MemoryBarrier.dstStageMask значение VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT
1412     Записывает в MemoryBarrier.dstAccessMask значение VK_ACCESS_2_RESOURCE_HEAP_READ_BIT_EXT
1413     Вызывает VulkanRHI::vkCmdPipelineBarrier2KHR(CommandBuffer.GetHandle(), &DependencyInfo)
1415     Вызывает Device.GetStagingManager().ReleaseBuffer(Context, StagingBuffer)
```

<a id="sym-1596812"></a>

## FVulkanBindlessDescriptorManager::GetBindingMappings

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.cpp, строка 1420 · function

```
TConstArrayView<VkDescriptorSetAndBindingMappingEXT> FVulkanBindlessDescriptorManager::GetBindingMappings(EShaderFrequency Frequency,bool bHasGlobals) const
```

AST · строки 1420–1439

```
1422 Если (UseDescriptorBuffers())
1424   Возвращает {}
1427 Если (IsValidGraphicsFrequency(Frequency))
1429   Возвращает bHasGlobals ? GraphicsBindingMappingsWithPushAddr[Frequency] : GraphicsBindingMappings[Frequency]
1431 Иначе
1431   Если ((Frequency == SF_Compute) || (Frequency == SF_RayGen))
1433     Возвращает bHasGlobals ? ComputeBindingMappingsWithPushAddr : ComputeBindingMappings
1435   Иначе
1437     Возвращает HeapOnlyBindingMappings
```

<a id="sym-1596813"></a>

## FVulkanBindlessDescriptorManager::GetBindingPushDataOffset

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 34 · prototype

```
uint32 FVulkanBindlessDescriptorManager::GetBindingPushDataOffset(EShaderFrequency Frequency,uint32 BindingIndex)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596791)

<a id="sym-1596814"></a>

## FVulkanBindlessDescriptorManager::FVulkanBindlessDescriptorManager

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 36 · prototype

```
FVulkanBindlessDescriptorManager::FVulkanBindlessDescriptorManager(FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596785)

<a id="sym-1596815"></a>

## FVulkanBindlessDescriptorManager::~FVulkanBindlessDescriptorManager

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 37 · prototype

```
FVulkanBindlessDescriptorManager::~FVulkanBindlessDescriptorManager()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596786)

<a id="sym-1596816"></a>

## FVulkanBindlessDescriptorManager::Init

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 39 · prototype

```
void FVulkanBindlessDescriptorManager::Init()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596788)

<a id="sym-1596817"></a>

## FVulkanBindlessDescriptorManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 40 · prototype

```
void FVulkanBindlessDescriptorManager::Deinit()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596795)

<a id="sym-1596818"></a>

## FVulkanBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 42 · prototype

```
FRHIDescriptorHandle FVulkanBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596799)

<a id="sym-1596819"></a>

## FVulkanBindlessDescriptorManager::AllocateDescriptors

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 43 · prototype

```
TOptional<FRHIDescriptorAllocation> FVulkanBindlessDescriptorManager::AllocateDescriptors(ERHIDescriptorType DescriptorType,uint32 DescriptorCount)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596800)

<a id="sym-1596820"></a>

## FVulkanBindlessDescriptorManager::FreeDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 44 · prototype

```
void FVulkanBindlessDescriptorManager::FreeDescriptor(FRHIDescriptorHandle DescriptorHandle)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596801)

<a id="sym-1596821"></a>

## FVulkanBindlessDescriptorManager::FreeDescriptors

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 45 · prototype

```
void FVulkanBindlessDescriptorManager::FreeDescriptors(FRHIDescriptorAllocation Allocation,ERHIDescriptorType DescriptorType)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596802)

<a id="sym-1596822"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 48 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(FRHIDescriptorHandle DescriptorHandle,const VkSamplerCreateInfo & SamplerCreateInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596810)

Комментарий исходника

```
Descriptor Heap update functions
```

<a id="sym-1596823"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 49 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkImageDescriptorInfoEXT & ImageDescriptorInfo,bool bImmediateUpdate=true)
```

AST · строки 49–53

```
51 Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::TextureSRV || DescriptorHandle.GetType() == ERHIDescriptorType::TextureUAV)
52 Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, VkResourceDescriptorDataEXT{ .pImage = &ImageDescriptorInfo }, bImmediateUpdate)
```

<a id="sym-1596824"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 54 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkTexelBufferDescriptorInfoEXT & TexelBufferDescriptorInfo,bool bImmediateUpdate=true)
```

AST · строки 54–58

```
56 Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::TypedBufferSRV || DescriptorHandle.GetType() == ERHIDescriptorType::TypedBufferUAV)
57 Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, VkResourceDescriptorDataEXT{ .pTexelBuffer = &TexelBufferDescriptorInfo }, bImmediateUpdate)
```

<a id="sym-1596825"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 59 · function

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkDeviceAddressRangeEXT & DeviceAddressRange,bool bImmediateUpdate=true)
```

AST · строки 59–63

```
61 Вызывает check(DescriptorHandle.GetType() == ERHIDescriptorType::CBV || DescriptorHandle.GetType() == ERHIDescriptorType::BufferSRV ||DescriptorHandle.GetType() == ERHIDescriptorType::BufferUAV || DescriptorHandle.GetType() == ERHIDescriptorType::AccelerationStructure)
62 Вызывает UpdateDescriptorInternal(Contexts, DescriptorHandle, VkResourceDescriptorDataEXT{ .pAddressRange = &DeviceAddressRange }, bImmediateUpdate)
```

<a id="sym-1596826"></a>

## FVulkanBindlessDescriptorManager::BindDescriptorBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 66 · prototype

```
void FVulkanBindlessDescriptorManager::BindDescriptorBuffers(VkCommandBuffer CommandBuffer,VkPipelineStageFlags SupportedStages)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596797)

Комментарий исходника

```
Descriptor Buffer functions
```

<a id="sym-1596827"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 67 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(FRHIDescriptorHandle DescriptorHandle,VkSampler VulkanSampler)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596804)

<a id="sym-1596828"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 68 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkImageView VulkanImage,bool bIsDepthStencil,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596805)

<a id="sym-1596829"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 69 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkBuffer VulkanBuffer,VkDeviceSize BufferOffset,VkDeviceSize BufferSize,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596806)

<a id="sym-1596830"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 70 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkDeviceAddress BufferAddress,VkDeviceSize BufferSize,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596807)

<a id="sym-1596831"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 71 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkBufferViewCreateInfo & ViewInfo,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596808)

<a id="sym-1596832"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 72 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptor(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkAccelerationStructureKHR AccelerationStructure,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596809)

<a id="sym-1596833"></a>

## FVulkanBindlessDescriptorManager::RegisterUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 73 · prototype

```
void FVulkanBindlessDescriptorManager::RegisterUniformBuffers(FVulkanCommandListContext & Context,VkShaderStageFlags StageFlags,TConstArrayView<VkWriteDescriptorSet> UBDescriptors)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596798)

<a id="sym-1596834"></a>

## FVulkanBindlessDescriptorManager::GetBindingMappings

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 75 · prototype

```
TConstArrayView<VkDescriptorSetAndBindingMappingEXT> FVulkanBindlessDescriptorManager::GetBindingMappings(EShaderFrequency Frequency,bool bHasGlobals) const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596812)

<a id="sym-1596835"></a>

## FVulkanBindlessDescriptorManager::GetConfiguration

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 77 · function

```
ERHIBindlessConfiguration FVulkanBindlessDescriptorManager::GetConfiguration() const
```

AST · строки 77–80

```
79 Возвращает Configuration
```

<a id="sym-1596836"></a>

## FVulkanBindlessDescriptorManager::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 82 · function

```
bool FVulkanBindlessDescriptorManager::IsSupported() const
```

AST · строки 82–85

```
84 Возвращает !IsBindlessDisabled(Configuration)
```

<a id="sym-1596837"></a>

## FVulkanBindlessDescriptorManager::GetPipelineCreateFlag

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 87 · function

```
VkPipelineCreateFlagBits2 FVulkanBindlessDescriptorManager::GetPipelineCreateFlag() const
```

AST · строки 87–91

```
89 Возвращает UseDescriptorBuffers() ? VK_PIPELINE_CREATE_2_DESCRIPTOR_BUFFER_BIT_EXT : UseDescriptorHeaps() ? VK_PIPELINE_CREATE_2_DESCRIPTOR_HEAP_BIT_EXT : 0ull
```

<a id="sym-1596838"></a>

## FVulkanBindlessDescriptorManager::GetPipelineLayout

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 93 · function

```
VkPipelineLayout FVulkanBindlessDescriptorManager::GetPipelineLayout() const
```

AST · строки 93–96

```
95 Возвращает UseDescriptorBuffers() ? BindlessPipelineLayout : nullptr
```

<a id="sym-1596839"></a>

## FVulkanBindlessDescriptorManager::GetDescriptorSetLayouts

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 99 · function

```
TConstArrayView<VkDescriptorSetLayout> FVulkanBindlessDescriptorManager::GetDescriptorSetLayouts() const
```

AST · строки 99–102

```
101 Возвращает UseDescriptorBuffers() ? BindlessDescriptorSetLayouts : TConstArrayView<VkDescriptorSetLayout>()
```

<a id="sym-1596840"></a>

## FVulkanBindlessDescriptorManager::GetPushConstantRanges

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 104 · function

```
TConstArrayView<VkPushConstantRange> FVulkanBindlessDescriptorManager::GetPushConstantRanges() const
```

AST · строки 104–107

```
106 Возвращает UseDescriptorBuffers() ? PushConstantRanges : TConstArrayView<VkPushConstantRange>()
```

<a id="sym-1596841"></a>

## FVulkanBindlessDescriptorManager::UseDescriptorHeaps

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 109 · function

```
bool FVulkanBindlessDescriptorManager::UseDescriptorHeaps() const
```

Результат определяет оператор == для левого операнда BindlessType и правого операнда EBindlessType::DescriptorHeap.

AST · строки 109–112

```
111 Возвращает BindlessType == EBindlessType::DescriptorHeap
```

<a id="sym-1596842"></a>

## FVulkanBindlessDescriptorManager::UseDescriptorBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 114 · function

```
bool FVulkanBindlessDescriptorManager::UseDescriptorBuffers() const
```

Результат определяет оператор == для левого операнда BindlessType и правого операнда EBindlessType::DescriptorBuffer.

AST · строки 114–117

```
116 Возвращает BindlessType == EBindlessType::DescriptorBuffer
```

<a id="sym-1596843"></a>

## FVulkanBindlessDescriptorManager::GetSamplerBindHeapInfo

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 119 · function

```
const VkBindHeapInfoEXT & FVulkanBindlessDescriptorManager::GetSamplerBindHeapInfo() const
```

Границы Ctags · строки 119–122

```
121 Возвращает SamplerBindHeapInfo
```

<a id="sym-1596844"></a>

## FVulkanBindlessDescriptorManager::GetResourceBindHeapInfo

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 124 · function

```
const VkBindHeapInfoEXT & FVulkanBindlessDescriptorManager::GetResourceBindHeapInfo() const
```

Границы Ctags · строки 124–127

```
126 Возвращает ResourceBindHeapInfo
```

<a id="sym-1596845"></a>

## FVulkanBindlessDescriptorManager::SupportsBindlessAccelerationStructures

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 129 · prototype

```
bool FVulkanBindlessDescriptorManager::SupportsBindlessAccelerationStructures() const
```

[Разбор связанной реализации](symbols-1597.md#sym-1596787)

<a id="sym-1596846"></a>

## FVulkanBindlessDescriptorManager::BindlessSetState::~BindlessSetState

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 141 · function

```
FVulkanBindlessDescriptorManager::BindlessSetState::~BindlessSetState()
```

AST · строки 141–154

```
143 Если (CPUDescriptorMemory)
145   Вызывает FMemory::Free(CPUDescriptorMemory)
146   Записывает в CPUDescriptorMemory значение nullptr
149 Если (Allocator)
151   Операция — delete Allocator
152   Записывает в Allocator значение nullptr
```

<a id="sym-1596847"></a>

## FVulkanBindlessDescriptorManager::GetBindlessState

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 173 · prototype

```
BindlessSetState & FVulkanBindlessDescriptorManager::GetBindlessState(ERHIDescriptorType RHIDescriptorType)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596781)

<a id="sym-1596848"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorHeaps

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 190 · prototype

```
void FVulkanBindlessDescriptorManager::InitDescriptorHeaps()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596789)

Комментарий исходника

```
Descriptor Heap functions
```

<a id="sym-1596849"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptorInternal

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 191 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptorInternal(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,const VkResourceDescriptorDataEXT & DescriptorData,bool bImmediateUpdate)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596811)

<a id="sym-1596850"></a>

## FVulkanBindlessDescriptorManager::InitDescriptorBuffers

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 202 · prototype

```
void FVulkanBindlessDescriptorManager::InitDescriptorBuffers()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596792)

Комментарий исходника

```
Descriptor Buffer functions
```

<a id="sym-1596851"></a>

## FVulkanBindlessDescriptorManager::UpdateDescriptorInternal

Source/Runtime/VulkanRHI/Private/VulkanBindlessDescriptorManager.h, строка 203 · prototype

```
void FVulkanBindlessDescriptorManager::UpdateDescriptorInternal(const FVulkanContextArray & Contexts,FRHIDescriptorHandle DescriptorHandle,VkDescriptorDataEXT DescriptorData,bool bImmediateUpdate)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596803)

<a id="sym-1596852"></a>

## GetPendingBufferLock

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 48 · function

```
FVulkanPendingBufferLock GetPendingBufferLock(FVulkanBuffer * Buffer)
```

AST · строки 48–58

```
50 Объявляет — FVulkanPendingBufferLock PendingLock;
53 Объявляет — FScopeLock ScopeLock(&GPendingLockMutex);
54 Объявляет — const bool bFound = GPendingLocks.RemoveAndCopyValue(Buffer, PendingLock);
56 Вызывает checkf(bFound, TEXT("Mismatched Buffer Lock/Unlock!"))
57 Возвращает PendingLock
```

<a id="sym-1596853"></a>

## AddPendingBufferLock

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 60 · function

```
void AddPendingBufferLock(FVulkanBuffer * Buffer,FVulkanPendingBufferLock & PendingLock)
```

AST · строки 60–65

```
62 Объявляет — FScopeLock ScopeLock(&GPendingLockMutex);
63 Вызывает check(!GPendingLocks.Contains(Buffer))
64 Вызывает GPendingLocks.Add(Buffer, PendingLock)
```

<a id="sym-1596854"></a>

## UpdateVulkanBufferStats

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 67 · function

```
void UpdateVulkanBufferStats(const FRHIBufferDesc & BufferDesc,int64 BufferSize,bool bAllocating)
```

Передаёт управление UE::RHICore::UpdateGlobalBufferStats с аргументами BufferDesc, BufferSize, bAllocating. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает UE::RHICore::UpdateGlobalBufferStats(BufferDesc, BufferSize, bAllocating)
```

<a id="sym-1596855"></a>

## GetBufferDeviceAddress

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 72 · function

```
VkDeviceAddress GetBufferDeviceAddress(FVulkanDevice & Device,VkBuffer Buffer)
```

AST · строки 72–82

```
74 Если (Device.GetOptionalExtensions().HasBufferDeviceAddress)
76   Объявляет — VkBufferDeviceAddressInfoKHR DeviceAddressInfo;
77   Вызывает ZeroVulkanStruct(DeviceAddressInfo, VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO)
78   Записывает в DeviceAddressInfo.buffer значение Buffer
79   Возвращает VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &DeviceAddressInfo)
81 Возвращает 0
```

<a id="sym-1596856"></a>

## FVulkanBuffer::UEToVKBufferUsageFlags

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 84 · function

```
VkBufferUsageFlags FVulkanBuffer::UEToVKBufferUsageFlags(FVulkanDevice & InDevice,EBufferUsageFlags InUEUsage,bool bZeroSize)
```

AST · строки 84–131

```
87 Объявляет — VkBufferUsageFlags OutVkUsage = VK_BUFFER_USAGE_TRANSFER_SRC_BIT;
89 Объявляет — auto TranslateFlag = [&OutVkUsage, &InUEUsage](EBufferUsageFlags SearchUEFlag, VkBufferUsageFlags AddedIfFound, VkBufferUsageFlags AddedIfNotFound = 0) { const bool HasFlag = EnumHasAnyFlags(InUEUsage, SearchUEFlag); OutVkUsage |= HasFlag ? AddedIfFound : AddedIfNotFound; };
95 Вызывает TranslateFlag(BUF_VertexBuffer, VK_BUFFER_USAGE_VERTEX_BUFFER_BIT)
96 Вызывает TranslateFlag(BUF_IndexBuffer, VK_BUFFER_USAGE_INDEX_BUFFER_BIT)
97 Вызывает TranslateFlag(BUF_ByteAddressBuffer|BUF_StructuredBuffer, VK_BUFFER_USAGE_STORAGE_BUFFER_BIT)
98 Вызывает TranslateFlag(BUF_UniformBuffer, VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT)
99 Вызывает TranslateFlag(BUF_AccelerationStructure, VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR)
101 Если (!bZeroSize)
103   Вызывает TranslateFlag(BUF_UnorderedAccess, VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT)
104   Вызывает TranslateFlag(BUF_DrawIndirect, VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT)
105   Вызывает TranslateFlag(BUF_KeepCPUAccessible, (VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT))
106   Вызывает TranslateFlag(BUF_ShaderResource, VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT)
108   Вызывает TranslateFlag(BUF_Volatile, 0, VK_BUFFER_USAGE_TRANSFER_DST_BIT)
110   Если (InDevice.GetOptionalExtensions().HasRaytracingExtensions())
112     Обновляет OutVkUsage операцией |= с VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT
114     Вызывает TranslateFlag(BUF_AccelerationStructure, 0, VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR)
117     Если (EnumHasAnyFlags(InUEUsage, BUF_VertexBuffer | BUF_IndexBuffer) && !EnumHasAnyFlags(InUEUsage, BUF_AccelerationStructure))
119       Обновляет OutVkUsage операцией |= с VK_BUFFER_USAGE_STORAGE_BUFFER_BIT
124   Если (InDevice.GetOptionalExtensions().HasBufferDeviceAddress)
126     Обновляет OutVkUsage операцией |= с VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT
130 Возвращает OutVkUsage
```

<a id="sym-1596857"></a>

## FVulkanBuffer::UEToVKBufferUsageFlags::__anon9dfdd5c10102

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 90 · function

```
FVulkanBuffer::UEToVKBufferUsageFlags::__anon9dfdd5c10102(EBufferUsageFlags SearchUEFlag, VkBufferUsageFlags AddedIfFound, VkBufferUsageFlags AddedIfNotFound = 0)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [&OutVkUsage, &InUEUsage]
91 Объявляет — const bool HasFlag = EnumHasAnyFlags(InUEUsage, SearchUEFlag);
92 Обновляет OutVkUsage операцией |= с HasFlag ? AddedIfFound : AddedIfNotFound
```

<a id="sym-1596858"></a>

## FVulkanBuffer::FVulkanBuffer

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 133 · function

```
FVulkanBuffer::FVulkanBuffer(FVulkanDevice & InDevice,const FRHIBufferCreateDesc & CreateDesc,const FRHITransientHeapAllocation * InTransientHeapAllocation)
```

AST · строки 133–200

```
134 Инициализирует — : FRHIBuffer(CreateDesc) , Device(InDevice)
137 Вызывает VULKAN_TRACK_OBJECT_CREATE(FVulkanBuffer, this)
139 Объявляет — const bool bZeroSize = (CreateDesc.Size == 0);
140 Записывает в BufferUsageFlags значение UEToVKBufferUsageFlags(InDevice, CreateDesc.Usage, bZeroSize)
142 Если (!bZeroSize)
144   Объявляет — const bool bUnifiedMem = InDevice.HasUnifiedMemory();
145   Объявляет — const uint32 BufferAlignment = VulkanRHI::FMemoryManager::CalculateBufferAlignment(InDevice, CreateDesc.Usage, bZeroSize);
146   Объявляет — const bool bIsSparseResource = EnumHasAnyFlags(CreateDesc.Usage, BUF_ReservedResource);
148   Если (InTransientHeapAllocation != nullptr)
150     Вызывает checkf(!bIsSparseResource, TEXT("Resources with the ReservedResource flag cannot be backed by a transient allocation."))
151     Записывает в CurrentBufferAlloc.Alloc значение FVulkanTransientHeap::GetVulkanAllocation(*InTransientHeapAllocation)
152     Записывает в CurrentBufferAlloc.HostPtr значение bUnifiedMem ? CurrentBufferAlloc.Alloc.GetMappedPointer(&Device) : nullptr
153     Записывает в CurrentBufferAlloc.DeviceAddress значение GetBufferDeviceAddress(InDevice, CurrentBufferAlloc.Alloc.GetBufferHandle()) + CurrentBufferAlloc.Alloc.Offset
154     Вызывает check(CurrentBufferAlloc.Alloc.Offset % BufferAlignment == 0)
155     Вызывает check(CurrentBufferAlloc.Alloc.Size >= CreateDesc.Size)
157   Иначе
157     Если (bIsSparseResource)
159       Вызывает checkf(!EnumHasAnyFlags(GetUsage(), BUF_Dynamic) && !EnumHasAnyFlags(GetUsage(), BUF_Volatile), TEXT("The ReservedResource flag is incompatible with dynamic and volatile buffers."))
161       Объявляет — const uint64 SparseBlockSize = (uint64)CVarVulkanSparseBufferAllocSizeMB.GetValueOnAnyThread() * 1024 * 1024;
162       Объявляет — const uint32 BufferSize = Align(GetSize(), GRHIGlobals.ReservedResources.TileSizeInBytes);
163       Объявляет — const VkBufferCreateFlags BufferCreateFlags = VK_BUFFER_CREATE_SPARSE_BINDING_BIT | VK_BUFFER_CREATE_SPARSE_RESIDENCY_BIT;
165       Записывает в CurrentBufferAlloc.Alloc.Size значение BufferSize
166       Объявляет — const VkBuffer BufferHandle = Device.CreateBuffer(BufferSize, BufferUsageFlags, BufferCreateFlags);
167       Записывает в CurrentBufferAlloc.Alloc.VulkanHandle значение (uint64)BufferHandle
168       Записывает в CurrentBufferAlloc.DeviceAddress значение GetBufferDeviceAddress(Device, BufferHandle)
170       Если (UseVulkanDescriptorCache())
172         Записывает в CurrentBufferAlloc.Alloc.HandleId значение ++GVulkanBufferViewHandleIdCounter
175       Записывает в ReservedResourceData значение MakeUnique<FVulkanReservedResourceData>()
176       Записывает в ReservedResourceData->LastBlockSize значение Align(GetSize() % SparseBlockSize, GRHIGlobals.ReservedResources.TileSizeInBytes)
177       Записывает в ReservedResourceData->BlockCount значение GetSize() / SparseBlockSize
178       Если (ReservedResourceData->LastBlockSize == 0)
180         Записывает в ReservedResourceData->LastBlockSize значение SparseBlockSize
182       Иначе
184         Операция — ReservedResourceData->BlockCount++
186       Вызывает VulkanRHI::vkGetBufferMemoryRequirements(Device.GetHandle(), BufferHandle, &ReservedResourceData->MemoryRequirements)
187       Вызывает checkf(SparseBlockSize % ReservedResourceData->MemoryRequirements.alignment == 0, TEXT("The value of r.Vulkan.SparseBufferAllocSizeMB (%dMB) is not compatible with this resource's tile size requirements (%lld)."), CVarVulkanSparseBufferAllocSizeMB.GetValueOnAnyThread(), ReservedResourceData->MemoryRequirements.alignment)
190       Вызывает checkf(ReservedResourceData->LastBlockSize % ReservedResourceData->MemoryRequirements.alignment == 0, TEXT("The value of GRHIGlobals.ReservedResources.TileSizeInBytes (%d) is not compatible with this resource's tile size requirements (%lld)."), GRHIGlobals.ReservedResources.TileSizeInBytes, ReservedResourceData->MemoryRequirements.alignment)
193       Вызывает UpdateVulkanBufferStats(GetDesc(), BufferSize, true)
195     Иначе
197       Вызывает AllocateMemory(CurrentBufferAlloc)
```

<a id="sym-1596859"></a>

## FVulkanBuffer::~FVulkanBuffer

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 202 · function

```
FVulkanBuffer::~FVulkanBuffer()
```

AST · строки 202–212

```
204 Если (ReservedResourceData)
206   Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Buffer, GetHandle())
207   Вызывает CommitReservedResource(0)
210 Вызывает VULKAN_TRACK_OBJECT_DELETE(FVulkanBuffer, this)
211 Вызывает ReleaseOwnership()
```

<a id="sym-1596860"></a>

## FVulkanBuffer::AllocateMemory

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 215 · function

```
void FVulkanBuffer::AllocateMemory(FBufferAlloc & OutAlloc)
```

AST · строки 215–244

```
217 Объявляет — VkMemoryPropertyFlags BufferMemFlags = 0;
218 Объявляет — const bool bUnifiedMem = Device.HasUnifiedMemory();
219 Объявляет — const bool bDynamic = EnumHasAnyFlags(GetUsage(), BUF_Dynamic) || EnumHasAnyFlags(GetUsage(), BUF_Volatile);
220 Если (bUnifiedMem)
222   Записывает в BufferMemFlags значение VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT | VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
224 Иначе
224   Если (bDynamic)
226     Записывает в BufferMemFlags значение VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
228   Иначе
230     Записывает в BufferMemFlags значение VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
232 Объявляет — const uint32 BufferSize = Align(GetSize(), 4);
233 Объявляет — const uint32 BufferAlignment = VulkanRHI::FMemoryManager::CalculateBufferAlignment(Device, GetUsage(), (BufferSize == 0));
235 Объявляет — FBufferAlloc& NewBufferAlloc = OutAlloc;
236 Если (!Device.GetMemoryManager().AllocateBufferPooled(NewBufferAlloc.Alloc, nullptr, BufferSize, BufferAlignment, BufferUsageFlags, BufferMemFlags, VulkanRHI::EVulkanAllocationMetaMultiBuffer, __FILE__, __LINE__))
238   Вызывает Device.GetMemoryManager().HandleOOM()
240 Записывает в NewBufferAlloc.HostPtr значение (bUnifiedMem || bDynamic) ? NewBufferAlloc.Alloc.GetMappedPointer(&Device) : nullptr
241 Записывает в NewBufferAlloc.DeviceAddress значение GetBufferDeviceAddress(Device, NewBufferAlloc.Alloc.GetBufferHandle()) + NewBufferAlloc.Alloc.Offset
243 Вызывает UpdateVulkanBufferStats(GetDesc(), NewBufferAlloc.Alloc.Size, true)
```

<a id="sym-1596861"></a>

## FVulkanBuffer::CommitReservedResource

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 246 · function

```
TArray<VkSparseMemoryBind> FVulkanBuffer::CommitReservedResource(uint64 RequiredCommitSizeInBytes)
```

AST · строки 246–325

```
248 Вызывает checkf(RequiredCommitSizeInBytes <= GetSize(), TEXT("Commit size too large for reserve resource's maximum size."))
249 Вызывает checkf(ReservedResourceData, TEXT("CommitReservedResource called on a resource without any ReservedResourceData.  Resource needs to be created with the ReservedResource flag."))
252 Объявляет — const uint64 SparseBlockSize = (uint64)CVarVulkanSparseBufferAllocSizeMB.GetValueOnAnyThread() * 1024 * 1024;
253 Объявляет — const uint64 RequiredBlockCount = Align(RequiredCommitSizeInBytes, SparseBlockSize) / SparseBlockSize;
254 Объявляет — const uint64 CurrentBlockCount = ReservedResourceData->Allocations.Num();
257 Объявляет — const uint64 TileSize = GRHIGlobals.ReservedResources.TileSizeInBytes;
258 Объявляет — const uint64 RequiredTileCount = Align(RequiredCommitSizeInBytes, TileSize) / TileSize;
259 Объявляет — const uint64 CurrentTileCount = ReservedResourceData->NumCommittedTiles;
261 Объявляет — TArray<VkSparseMemoryBind> Binds;
262 Если (RequiredTileCount > CurrentTileCount)
265   Вызывает ReservedResourceData->Allocations.Reserve(RequiredBlockCount)
266   Цикл — for (uint64 BlockCount = CurrentBlockCount; BlockCount < RequiredBlockCount; BlockCount++)
268     Объявляет — const uint32 BlockSize = (BlockCount == ReservedResourceData->BlockCount - 1) ? ReservedResourceData->LastBlockSize : SparseBlockSize;
269     Объявляет — FVulkanReservedResourceData::FSparseAllocation& NewBlockAlloc = ReservedResourceData->Allocations.AddDefaulted_GetRef();
270     Если (!Device.GetMemoryManager().AllocateBufferPooled( NewBlockAlloc.Allocation, nullptr, BlockSize, ReservedResourceData->MemoryRequirements.alignment, BufferUsageFlags, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT, VulkanRHI::EVulkanAllocationMetaMultiBuffer, __FILE__, __LINE__))
276       Вызывает Device.GetMemoryManager().HandleOOM()
278     Записывает в NewBlockAlloc.ResourceOffset значение BlockCount * SparseBlockSize
282   Вызывает Binds.Reserve(RequiredTileCount - CurrentTileCount)
283   Цикл — for (uint64 TileIndex = CurrentTileCount; TileIndex < RequiredTileCount; TileIndex++)
285     Объявляет — const uint32 TileOffset = (TileIndex * TileSize);
287     Объявляет — const uint32 AllocIndex = TileOffset / SparseBlockSize;
288     Объявляет — const FVulkanReservedResourceData::FSparseAllocation& SparseAlloc = ReservedResourceData->Allocations[AllocIndex];
290     Объявляет — VkSparseMemoryBind& NewBind = Binds.AddZeroed_GetRef();
291     Записывает в NewBind.size значение TileSize
292     Записывает в NewBind.memory значение SparseAlloc.Allocation.GetDeviceMemoryHandle(&Device)
293     Записывает в NewBind.memoryOffset значение SparseAlloc.Allocation.Offset + TileOffset - SparseAlloc.ResourceOffset
294     Записывает в NewBind.resourceOffset значение TileOffset
297   Объявляет — const int64 CommitDeltaInBytes = TileSize * Binds.Num();
298   Вызывает UE::RHICore::UpdateReservedResourceStatsOnCommit(CommitDeltaInBytes, true /* bBuffer */, true /* bCommitting */)
300 Иначе
300   Если (RequiredTileCount < CurrentTileCount)
302     Вызывает Binds.Reserve(CurrentTileCount - RequiredTileCount)
303     Цикл — for (int64 TileIndex = CurrentTileCount - 1; TileIndex >= (int64)RequiredTileCount; TileIndex--)
305       Объявляет — VkSparseMemoryBind& NewBind = Binds.AddZeroed_GetRef();
306       Записывает в NewBind.size значение TileSize
307       Записывает в NewBind.memory значение VK_NULL_HANDLE
308       Записывает в NewBind.memoryOffset значение 0
309       Записывает в NewBind.resourceOffset значение (TileIndex * TileSize)
313     Цикл с условием — while (ReservedResourceData->Allocations.Num() > RequiredBlockCount)
315       Вызывает ReservedResourceData->Allocations.Last().Allocation.Free(Device)
316       Вызывает ReservedResourceData->Allocations.Pop()
319     Объявляет — const int64 CommitDeltaInBytes = TileSize * Binds.Num();
320     Вызывает UE::RHICore::UpdateReservedResourceStatsOnCommit(CommitDeltaInBytes, true /* bBuffer */, false /* bCommitting */)
323 Записывает в ReservedResourceData->NumCommittedTiles значение RequiredTileCount
324 Возвращает Binds
```

<a id="sym-1596862"></a>

## FVulkanBuffer::Lock

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 327 · function

```
void * FVulkanBuffer::Lock(FRHICommandListBase & RHICmdList,EResourceLockMode LockMode,uint32 LockSize,uint32 Offset)
```

AST · строки 327–465

```
329 Объявляет — void* Data = nullptr;
330 Объявляет — uint32 DataOffset = 0;
332 Вызывает check(LockStatus == ELockStatus::Unlocked)
334 Записывает в LockStatus значение ELockStatus::Locked
335 Объявляет — const bool bIsFirstLock = (0 == LockCounter++);
342 Объявляет — const bool bUnifiedMem = Device.HasUnifiedMemory();
343 Объявляет — const bool bDynamic = EnumHasAnyFlags(GetUsage(), BUF_Dynamic) || EnumHasAnyFlags(GetUsage(), BUF_Volatile);
344 Объявляет — const bool bStatic = EnumHasAnyFlags(GetUsage(), BUF_Static) || !bDynamic;
345 Объявляет — const bool bUAV = EnumHasAnyFlags(GetUsage(), BUF_UnorderedAccess);
346 Объявляет — const bool bSR = EnumHasAnyFlags(GetUsage(), BUF_ShaderResource);
347 Объявляет — const bool bIsSparseResource = EnumHasAnyFlags(GetUsage(), BUF_ReservedResource);
349 Вызывает check(bStatic || bDynamic || bUAV || bSR)
351 Если (LockMode == RLM_ReadOnly)
353   Вызывает check(IsInRenderingThread())
355   Если (bUnifiedMem)
357     Записывает в Data значение CurrentBufferAlloc.HostPtr
358     Записывает в DataOffset значение Offset
359     Записывает в LockStatus значение ELockStatus::PersistentMapping
361   Иначе
364     Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device.GetStagingManager().AcquireBuffer(LockSize, VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_CACHED_BIT);
366     Объявляет — VkBufferCopy Regions;
367     Записывает в Regions.size значение LockSize
368     Записывает в Regions.srcOffset значение Offset + CurrentBufferAlloc.Alloc.Offset
369     Записывает в Regions.dstOffset значение 0
371     Объявляет — VkBuffer BufferHandle = CurrentBufferAlloc.Alloc.GetBufferHandle();
373     Объявляет — FRHICommandListImmediate& ImmCmdList = RHICmdList.GetAsImmediate();
374     Вызывает ImmCmdList.EnqueueLambda([StagingBuffer, Regions, BufferHandle](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer(); // Make sure any previous tasks have finished on the source buffer. VkMemoryBarrier BarrierBefore = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT }; VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, 0, 1, &BarrierBefore, 0, nullptr, 0, nullptr); // Fill the staging buffer with the data on the device. VulkanRHI::vkCmdCopyBuffer(CommandBuffer.GetHandle(), BufferHandle, StagingBuffer->GetHandle(), 1, &Regions); // Setup barrier. VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_HOST_READ_BIT }; VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr); })
393     Вызывает ImmCmdList.SubmitAndBlockUntilGPUIdle()
396     Вызывает StagingBuffer->FlushMappedMemory()
399     Записывает в Data значение StagingBuffer->GetMappedPointer()
402     Объявляет — FVulkanPendingBufferLock PendingLock;
403     Записывает в PendingLock.Offset значение 0
404     Записывает в PendingLock.Size значение LockSize
405     Записывает в PendingLock.LockMode значение LockMode
406     Записывает в PendingLock.StagingBuffer значение StagingBuffer
407     Вызывает AddPendingBufferLock(this, PendingLock)
410 Иначе
412   Вызывает check((LockMode == RLM_WriteOnly) || (LockMode == RLM_WriteOnly_NoOverwrite))
416   Объявляет — const bool bEntireBuffer = bUnifiedMem && (LockSize == GetSize()) && (Offset == 0);
419   Объявляет — const bool bIsHostVisible = (bUnifiedMem || bDynamic);
420   Если (bIsHostVisible && (bIsFirstLock || (LockMode == RLM_WriteOnly_NoOverwrite)))
422     Вызывает check(CurrentBufferAlloc.HostPtr)
423     Записывает в Data значение CurrentBufferAlloc.HostPtr
424     Записывает в DataOffset значение Offset
425     Записывает в LockStatus значение ELockStatus::PersistentMapping
427   Иначе
427     Если ((bStatic && !bEntireBuffer) || GVulkanForceStagingBufferOnLock || bIsSparseResource)
429       Объявляет — FVulkanPendingBufferLock PendingLock;
430       Записывает в PendingLock.Offset значение Offset
431       Записывает в PendingLock.Size значение LockSize
432       Записывает в PendingLock.LockMode значение LockMode
433       Записывает в PendingLock.FirstLock значение bIsFirstLock
435       Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device.GetStagingManager().AcquireBuffer(LockSize, VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
436       Записывает в PendingLock.StagingBuffer значение StagingBuffer
437       Записывает в Data значение StagingBuffer->GetMappedPointer()
439       Вызывает AddPendingBufferLock(this, PendingLock)
441     Иначе
443       Объявляет — FBufferAlloc NewAlloc;
444       Вызывает AllocateMemory(NewAlloc)
445       Вызывает NewAlloc.Alloc.Disown()
447       Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FVulkanBuffer::Lock"), [Buffer = this, NewAlloc](const FVulkanContextArray& Contexts) { UpdateVulkanBufferStats(Buffer->GetDesc(), Buffer->CurrentBufferAlloc.Alloc.Size, false); Buffer->CurrentBufferAlloc.Alloc.Free(Buffer->Device); Buffer->CurrentBufferAlloc = NewAlloc; Buffer->CurrentBufferAlloc.Alloc.Own(); Buffer->UpdateLinkedViews(Contexts); })
457       Записывает в Data значение NewAlloc.HostPtr
458       Записывает в DataOffset значение Offset
459       Записывает в LockStatus значение ELockStatus::PersistentMapping
463 Вызывает check(Data)
464 Возвращает (uint8*)Data + DataOffset
```

<a id="sym-1596863"></a>

## FVulkanBuffer::Lock::__anon9dfdd5c10202

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 375 · function

```
FVulkanBuffer::Lock::__anon9dfdd5c10202(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 375–390

```
374 Захват лямбды — [StagingBuffer, Regions, BufferHandle]
376 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
377 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
380 Объявляет — VkMemoryBarrier BarrierBefore = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT };
381 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, 0, 1, &BarrierBefore, 0, nullptr, 0, nullptr)
384 Вызывает VulkanRHI::vkCmdCopyBuffer(CommandBuffer.GetHandle(), BufferHandle, StagingBuffer->GetHandle(), 1, &Regions)
387 Объявляет — VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_HOST_READ_BIT };
388 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr)
```

<a id="sym-1596864"></a>

## FVulkanBuffer::Lock::__anon9dfdd5c10302

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 449 · function

```
FVulkanBuffer::Lock::__anon9dfdd5c10302(const FVulkanContextArray& Contexts)
```

Лямбда AST · строки 449–455

```
448 Захват лямбды — [Buffer = this, NewAlloc]
450 Вызывает UpdateVulkanBufferStats(Buffer->GetDesc(), Buffer->CurrentBufferAlloc.Alloc.Size, false)
451 Вызывает Buffer->CurrentBufferAlloc.Alloc.Free(Buffer->Device)
452 Записывает в Buffer->CurrentBufferAlloc значение NewAlloc
453 Вызывает Buffer->CurrentBufferAlloc.Alloc.Own()
454 Вызывает Buffer->UpdateLinkedViews(Contexts)
```

<a id="sym-1596865"></a>

## FVulkanBuffer::Unlock

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 468 · function

```
void FVulkanBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 468–539

```
470 Объявляет — const bool bUnifiedMem = Device.HasUnifiedMemory();
471 Объявляет — const bool bDynamic = EnumHasAnyFlags(GetUsage(), BUF_Dynamic) || EnumHasAnyFlags(GetUsage(), BUF_Volatile);
472 Объявляет — const bool bStatic = EnumHasAnyFlags(GetUsage(), BUF_Static) || !bDynamic;
473 Объявляет — const bool bSR = EnumHasAnyFlags(GetUsage(), BUF_ShaderResource);
475 Вызывает check(LockStatus != ELockStatus::Unlocked)
477 Если (LockStatus == ELockStatus::PersistentMapping)
481 Иначе
483   Вызывает check(bStatic || bDynamic || bSR)
485   Объявляет — FVulkanPendingBufferLock PendingLock = GetPendingBufferLock(this);
487   Объявляет — const bool bNeedsTransitions = RHICmdList.NeedsExtraTransitions();
488   Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanBuffer::Unlock"), [Buffer=this, PendingLock, bNeedsTransitions](FRHICommandListBase& ExecutingCmdList) { VulkanRHI::FStagingBuffer* StagingBuffer = PendingLock.StagingBuffer; check(StagingBuffer); StagingBuffer->FlushMappedMemory(); if (PendingLock.LockMode == RLM_ReadOnly) { // Just remove the staging buffer here. Buffer->Device.GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer); } else if (PendingLock.LockMode == RLM_WriteOnly) { // We need to do this on the active command buffer instead of using an upload command buffer. The high level code sometimes reuses the same // buffer in sequences of upload / dispatch, upload / dispatch, so we need to order the copy commands correctly with respect to the dispatches. // Unless this is the first time any data is pushed into this buffer, then ordering doesn't matter and UploadContext can be used FVulkanContextCommon* CommonContext = nullptr; if (PendingLock.FirstLock) { CommonContext = &FVulkanUploadContext::Get(ExecutingCmdList); } else { CommonContext = &FVulkanCommandListContext::Get(ExecutingCmdList); } FVulkanCommandBuffer& CommandBuffer = CommonContext->GetCommandBuffer(); check(CommandBuffer.IsOutsideRenderPass()); VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle(); VulkanRHI::DebugHeavyWeightBarrier(CommandBufferHandle, 16); VkBufferCopy Region; FMemory::Memzero(Region); Region.size = PendingLock.Size; //Region.srcOffset = 0; Region.dstOffset = PendingLock.Offset + Buffer->CurrentBufferAlloc.Alloc.Offset; VulkanRHI::vkCmdCopyBuffer(CommandBufferHandle, StagingBuffer->GetHandle(), Buffer->CurrentBufferAlloc.Alloc.GetBufferHandle(), 1, &Region); // High level code expects the data in Buffer to be ready to read, unless the transitions are batched in a pass with multiple copies if (bNeedsTransitions) { VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT }; VulkanRHI::vkCmdPipelineBarrier(CommandBufferHandle, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr); } Buffer->Device.GetStagingManager().ReleaseBuffer(CommonContext, StagingBuffer); } })
538 Записывает в LockStatus значение ELockStatus::Unlocked
```

<a id="sym-1596866"></a>

## FVulkanBuffer::Unlock::__anon9dfdd5c10402

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 489 · function

```
FVulkanBuffer::Unlock::__anon9dfdd5c10402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 489–535

```
488 Захват лямбды — [Buffer=this, PendingLock, bNeedsTransitions]
490 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = PendingLock.StagingBuffer;
491 Вызывает check(StagingBuffer)
492 Вызывает StagingBuffer->FlushMappedMemory()
494 Если (PendingLock.LockMode == RLM_ReadOnly)
497   Вызывает Buffer->Device.GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer)
499 Иначе
499   Если (PendingLock.LockMode == RLM_WriteOnly)
504     Объявляет — FVulkanContextCommon* CommonContext = nullptr;
505     Если (PendingLock.FirstLock)
507       Записывает в CommonContext значение &FVulkanUploadContext::Get(ExecutingCmdList)
509     Иначе
511       Записывает в CommonContext значение &FVulkanCommandListContext::Get(ExecutingCmdList)
513     Объявляет — FVulkanCommandBuffer& CommandBuffer = CommonContext->GetCommandBuffer();
514     Вызывает check(CommandBuffer.IsOutsideRenderPass())
515     Объявляет — VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle();
517     Вызывает VulkanRHI::DebugHeavyWeightBarrier(CommandBufferHandle, 16)
519     Объявляет — VkBufferCopy Region;
520     Вызывает FMemory::Memzero(Region)
521     Записывает в Region.size значение PendingLock.Size
523     Записывает в Region.dstOffset значение PendingLock.Offset + Buffer->CurrentBufferAlloc.Alloc.Offset
524     Вызывает VulkanRHI::vkCmdCopyBuffer(CommandBufferHandle, StagingBuffer->GetHandle(), Buffer->CurrentBufferAlloc.Alloc.GetBufferHandle(), 1, &Region)
527     Если (bNeedsTransitions)
529       Объявляет — VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT };
530       Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBufferHandle, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr)
533     Вызывает Buffer->Device.GetStagingManager().ReleaseBuffer(CommonContext, StagingBuffer)
```

<a id="sym-1596867"></a>

## FVulkanBuffer::TakeOwnership

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 541 · function

```
void FVulkanBuffer::TakeOwnership(FVulkanBuffer & Other)
```

AST · строки 541–556

```
543 Вызывает check(Other.LockStatus == ELockStatus::Unlocked)
546 Вызывает ReleaseOwnership()
549 Вызывает FRHIBuffer::TakeOwnership(Other)
551 Записывает в BufferUsageFlags значение Other.BufferUsageFlags
552 Записывает в CurrentBufferAlloc значение Other.CurrentBufferAlloc
554 Записывает в Other.BufferUsageFlags значение {}
555 Записывает в Other.CurrentBufferAlloc значение {}
```

<a id="sym-1596868"></a>

## FVulkanBuffer::ReleaseOwnership

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 558 · function

```
void FVulkanBuffer::ReleaseOwnership()
```

AST · строки 558–569

```
560 Вызывает check(LockStatus == ELockStatus::Unlocked)
562 Если (CurrentBufferAlloc.Alloc.HasAllocation())
564   Вызывает UpdateVulkanBufferStats(GetDesc(), CurrentBufferAlloc.Alloc.Size, false)
565   Вызывает Device.GetMemoryManager().FreeVulkanAllocation(CurrentBufferAlloc.Alloc)
568 Вызывает FRHIBuffer::ReleaseOwnership()
```

<a id="sym-1596869"></a>

## FVulkanDynamicRHI::RHICreateBufferInitializer

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 571 · function

```
FRHIBufferInitializer FVulkanDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 571–683

```
573 Ветка препроцессора — #if VULKAN_USE_LLM
574   Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanBuffers)
575   Ветка препроцессора — #else
576     Вызывает LLM_SCOPE(EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::IndexBuffer) ? ELLMTag::Meshes : ELLMTag::RHIMisc)
578 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
579 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
580 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
582 Объявляет — FVulkanBuffer* Buffer = new FVulkanBuffer(*Device, CreateDesc);
584 Если (CreateDesc.IsNull() || CreateDesc.InitAction == ERHIBufferInitAction::Default)
586   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
589 Если (CreateDesc.InitAction == ERHIBufferInitAction::Zeroed)
591   Если (void* HostPointer = Buffer->GetCurrentHostPointer())
593     Вызывает FMemory::Memzero(HostPointer, CreateDesc.Size)
595     Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
598   Возвращает UE::RHICore::FCustomBufferInitializer(RHICmdList, Buffer, nullptr, CreateDesc.Size, [Buffer = TRefCountPtr<FVulkanBuffer>(Buffer)](FRHICommandListBase& RHICmdList) mutable { FVulkanUploadContext& UploadContext = FVulkanUploadContext::Get(RHICmdList); FVulkanCommandBuffer& CommandBuffer = UploadContext.GetCommandBuffer(); const VulkanRHI::FVulkanAllocation& Allocation = Buffer->GetCurrentAllocation(); const auto Offset = Buffer->GetCurrentAllocation().Offset; VulkanRHI::vkCmdFillBuffer( CommandBuffer.GetHandle(), Allocation.GetBufferHandle(), Allocation.Offset, Allocation.Size, 0 ); // High level code expects the data in Buffer to be ready to read const VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT }; VulkanRHI::vkCmdPipelineBarrier( CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr ); return TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer)); })
638 Объявляет — void* WritableData = nullptr;
639 Объявляет — bool bUsingLock = false;
641 Если (void* HostPointer = Buffer->GetCurrentHostPointer())
643   Записывает в WritableData значение HostPointer
644   Вызывает Buffer->IncrementLockCounter()
646 Иначе
648   Записывает в WritableData значение Buffer->Lock(RHICmdList, RLM_WriteOnly, CreateDesc.Size, 0)
649   Записывает в bUsingLock значение true
652 Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray)
654   Вызывает check(CreateDesc.InitialData)
656   Вызывает FMemory::Memcpy(WritableData, CreateDesc.InitialData->GetResourceData(), CreateDesc.InitialData->GetResourceDataSize())
659   Вызывает CreateDesc.InitialData->Discard()
661   Если (bUsingLock)
663     Вызывает Buffer->Unlock(RHICmdList)
666   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
669 Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
671   Возвращает UE::RHICore::FCustomBufferInitializer(RHICmdList, Buffer, WritableData, CreateDesc.Size, [Buffer = TRefCountPtr<FVulkanBuffer>(Buffer), bUsingLock](FRHICommandListBase& RHICmdList) mutable { if (bUsingLock) { Buffer->Unlock(RHICmdList); } return TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer)); })
682 Возвращает UE::RHICore::HandleUnknownBufferInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1596870"></a>

## FVulkanDynamicRHI::RHICreateBufferInitializer::__anon9dfdd5c10502

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 600 · function

```
FVulkanDynamicRHI::RHICreateBufferInitializer::__anon9dfdd5c10502(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 600–635

```
599 Захват лямбды — [Buffer = TRefCountPtr<FVulkanBuffer>(Buffer)]
601 Объявляет — FVulkanUploadContext& UploadContext = FVulkanUploadContext::Get(RHICmdList);
603 Объявляет — FVulkanCommandBuffer& CommandBuffer = UploadContext.GetCommandBuffer();
604 Объявляет — const VulkanRHI::FVulkanAllocation& Allocation = Buffer->GetCurrentAllocation();
606 Объявляет — const auto Offset = Buffer->GetCurrentAllocation().Offset;
608 Вызывает VulkanRHI::vkCmdFillBuffer( CommandBuffer.GetHandle(), Allocation.GetBufferHandle(), Allocation.Offset, Allocation.Size, 0 )
617 Объявляет — const VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT };
621 Вызывает VulkanRHI::vkCmdPipelineBarrier( CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr )
634 Возвращает TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer))
```

<a id="sym-1596871"></a>

## FVulkanDynamicRHI::RHICreateBufferInitializer::__anon9dfdd5c10602

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 673 · function

```
FVulkanDynamicRHI::RHICreateBufferInitializer::__anon9dfdd5c10602(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 673–679

```
672 Захват лямбды — [Buffer = TRefCountPtr<FVulkanBuffer>(Buffer), bUsingLock]
674 Если (bUsingLock)
676   Вызывает Buffer->Unlock(RHICmdList)
678 Возвращает TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer))
```

<a id="sym-1596872"></a>

## FVulkanDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 685 · function

```
void * FVulkanDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 685–690

```
687 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanBuffers)
688 Объявляет — FVulkanBuffer* Buffer = ResourceCast(BufferRHI);
689 Возвращает Buffer->Lock(RHICmdList, LockMode, Size, Offset)
```

<a id="sym-1596873"></a>

## FVulkanDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 692 · function

```
void FVulkanDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 692–697

```
694 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanBuffers)
695 Объявляет — FVulkanBuffer* Buffer = ResourceCast(BufferRHI);
696 Вызывает Buffer->Unlock(RHICmdList)
```

<a id="sym-1596874"></a>

## FVulkanDynamicRHI::RHILockBuffer

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 699 · function

```
void * FVulkanDynamicRHI::RHILockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 699–705

```
701 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_LockBuffer_RenderThread)
702 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanBuffers)
703 Объявляет — FVulkanBuffer* Buffer = ResourceCast(BufferRHI);
704 Возвращает Buffer->Lock(RHICmdList, LockMode, Size, Offset)
```

<a id="sym-1596875"></a>

## FVulkanDynamicRHI::RHIUnlockBuffer

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 707 · function

```
void FVulkanDynamicRHI::RHIUnlockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 707–713

```
709 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UnlockBuffer_RenderThread)
710 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanBuffers)
711 Объявляет — FVulkanBuffer* Buffer = ResourceCast(BufferRHI);
712 Вызывает Buffer->Unlock(RHICmdList)
```

<a id="sym-1596876"></a>

## FVulkanDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/VulkanRHI/Private/VulkanBuffer.cpp, строка 716 · function

```
void FVulkanDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 716–721

```
718 Вызывает check(RHICmdList.IsBottomOfPipe())
```

<a id="sym-1596877"></a>

## FScopedTimeToLog::FScopedTimeToLog

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 54 · function

```
FScopedTimeToLog::FScopedTimeToLog(FString,class FOutputDevice * output=nullptr)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1596878"></a>

## UE::Vulkan::GetVulkanDevice

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 76 · function

```
FVulkanDevice * UE::Vulkan::GetVulkanDevice()
```

Возвращает результат GVulkanRHI->GetDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GVulkanRHI->GetDevice()
```

<a id="sym-1596879"></a>

## UE::Vulkan::GetVulkanDeviceHandle

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 81 · function

```
VkDevice UE::Vulkan::GetVulkanDeviceHandle()
```

AST · строки 81–84

```
83 Возвращает GetVulkanDevice()->GetHandle()
```

<a id="sym-1596880"></a>

## UE::Vulkan::CanMemoryMapChunkedPSOCache

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 138 · function

```
bool UE::Vulkan::CanMemoryMapChunkedPSOCache()
```

AST · строки 138–141

```
140 Возвращает FPlatformProperties::SupportsMemoryMappedFiles() && GMemoryMapChunkedPSOCache
```

<a id="sym-1596881"></a>

## UE::Vulkan::GetPSOBinaryCacheVersionedFolder

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 144 · function

```
FString UE::Vulkan::GetPSOBinaryCacheVersionedFolder()
```

AST · строки 144–174

```
146 Объявляет — static FString BinaryCacheVersionKey;
147 Если (BinaryCacheVersionKey.IsEmpty())
149   Объявляет — FScopeLock Lock(&CacheVersionedFolderCriticalSection);
150   Если (BinaryCacheVersionKey.IsEmpty())
152     Вызывает BinaryCacheVersionKey.Append(LegacyShaderPlatformToShaderFormat(GMaxRHIShaderPlatform).ToString())
153     Объявляет — const VkPhysicalDeviceProperties& DeviceProperties = GetVulkanDevice()->GetDeviceProperties();
155     Вызывает BinaryCacheVersionKey.Append(FString::Printf(TEXT(".%x.%x.%x"), FCrc::MemCrc32(DeviceProperties.pipelineCacheUUID, VK_UUID_SIZE), DeviceProperties.vendorID, DeviceProperties.deviceID))
156     Ветка препроцессора — #if PLATFORM_ANDROID
159       Объявляет — const FString BuildNumber = FAndroidMisc::GetDeviceBuildNumber();
160       Вызывает BinaryCacheVersionKey.Append(BuildNumber)
163       Объявляет — const FString* ConfigRulesVulkanProgramKey = FAndroidMisc::GetConfigRulesVariable(TEXT("VulkanProgramCacheKey"));
164       Если (ConfigRulesVulkanProgramKey && !ConfigRulesVulkanProgramKey->IsEmpty())
166         Вызывает BinaryCacheVersionKey.Append(*ConfigRulesVulkanProgramKey)
171 Вызывает check(!BinaryCacheVersionKey.IsEmpty())
173 Возвращает BinaryCacheVersionKey
```

<a id="sym-1596882"></a>

## UE::Vulkan::GetRHICacheRootFolder

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 176 · function

```
FString UE::Vulkan::GetRHICacheRootFolder()
```

AST · строки 176–184

```
178 Ветка препроцессора — #if PLATFORM_ANDROID && USE_ANDROID_FILE
179   Объявляет — static FString RHICacheTopFolderPath = GExternalFilePath / TEXT("RHICache") / GVulkanRHI->GetName();
180   Ветка препроцессора — #else
181     Объявляет — static FString RHICacheTopFolderPath = FPaths::ProjectSavedDir() / TEXT("RHICache") / GVulkanRHI->GetName();
183 Возвращает RHICacheTopFolderPath
```

<a id="sym-1596883"></a>

## FVulkanCombinedChunkCacheFile::UpdateMapping

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 210 · function

```
void FVulkanCombinedChunkCacheFile::UpdateMapping(uint32 Size)
```

AST · строки 210–214

```
212 Объявляет — FRWScopeLock Lock(MappingLock, SLT_Write);
213 Записывает в MappedRegion значение TUniquePtr<IMappedFileRegion>(MappedCacheFile->MapRegion(0, Size))
```

<a id="sym-1596884"></a>

## FVulkanCombinedChunkCacheFile::Get

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 218 · function

```
FVulkanCombinedChunkCacheFile & FVulkanCombinedChunkCacheFile::Get()
```

Границы Ctags · строки 218–222

```
220 Объявляет — static FVulkanCombinedChunkCacheFile Impl;
221 Возвращает Impl
```

<a id="sym-1596885"></a>

## FVulkanCombinedChunkCacheFile::GetFilename

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 224 · function

```
const TCHAR * FVulkanCombinedChunkCacheFile::GetFilename() const
```

AST · строки 224–224

```
224 Возвращает FileName
```

<a id="sym-1596886"></a>

## FVulkanCombinedChunkCacheFile::GetFullCachePath

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 226 · function

```
const FString & FVulkanCombinedChunkCacheFile::GetFullCachePath()
```

Границы Ctags · строки 226–237

```
228 Объявляет — static FString FullCachePath;
229 Если (FullCachePath.IsEmpty())
231   Объявляет — const FString RootCacheFolder = UE::Vulkan::GetRHICacheRootFolder();
232   Объявляет — const FString CacheSubDir = UE::Vulkan::GetPSOBinaryCacheVersionedFolder();
233   Объявляет — const FString CombinedCacheSubDir = FPaths::Combine(RootCacheFolder, CacheSubDir);
234   Записывает в FullCachePath значение FPaths::Combine(CombinedCacheSubDir, FileName)
236 Возвращает FullCachePath
```

<a id="sym-1596887"></a>

## FVulkanCombinedChunkCacheFile::GetCacheBuildingParamHash

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 241 · function

```
uint32 FVulkanCombinedChunkCacheFile::GetCacheBuildingParamHash()
```

AST · строки 241–246

```
243 Объявляет — uint32 ParamHash = 0;
244 Записывает в ParamHash значение FCrc::MemCrc32(&UE::Vulkan::GMaxPSOsPerChunk, sizeof(UE::Vulkan::GMaxPSOsPerChunk), ParamHash)
245 Возвращает ParamHash
```

<a id="sym-1596888"></a>

## FVulkanCombinedChunkCacheFile::WriteFileHeader

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 248 · function

```
void FVulkanCombinedChunkCacheFile::WriteFileHeader(FArchive & Archive,uint32 LastValidOffset)
```

AST · строки 248–257

```
250 Объявляет — uint32 Version = CacheFileVersion;
251 Объявляет — uint32 ParamHash = GetCacheBuildingParamHash();
252 Объявляет — uint32 PrecacheHashVersion = FVulkanDynamicRHI::GetPrecachePSOHashVersion();
253 Операция — Archive << Version
254 Операция — Archive << PrecacheHashVersion
255 Операция — Archive << ParamHash
256 Операция — Archive << LastValidOffset
```

<a id="sym-1596889"></a>

## FVulkanCombinedChunkCacheFile::FPSOArchiveReader::FPSOArchiveReader

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 265 · function

```
FVulkanCombinedChunkCacheFile::FPSOArchiveReader::FPSOArchiveReader(TUniquePtr<FArchive> && InArchive,const uint8 * MappedBytes,TUniquePtr<FRWScopeLock> && LockIn)
```

AST · строки 265–267

```
266 Инициализирует — : PSOBytes(MappedBytes), Archive(MoveTemp(InArchive)), MappingLock(MoveTemp(LockIn))
267 Пустое тело функции.
```

<a id="sym-1596890"></a>

## FVulkanCombinedChunkCacheFile::FPSOArchiveReader::FPSOArchiveReader

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 268 · function

```
FVulkanCombinedChunkCacheFile::FPSOArchiveReader::FPSOArchiveReader(TUniquePtr<FArchive> && InArchive)
```

AST · строки 268–270

```
269 Инициализирует — : PSOBytes(nullptr), Archive(MoveTemp(InArchive))
270 Пустое тело функции.
```

<a id="sym-1596891"></a>

## FVulkanCombinedChunkCacheFile::FPSOArchiveReader::IsValid

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 272 · function

```
bool FVulkanCombinedChunkCacheFile::FPSOArchiveReader::IsValid() const
```

Возвращает результат Archive.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает Archive.IsValid()
```

<a id="sym-1596892"></a>

## FVulkanCombinedChunkCacheFile::FPSOArchiveReader::GetData

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 273 · function

```
const uint8 * FVulkanCombinedChunkCacheFile::FPSOArchiveReader::GetData() const
```

AST · строки 273–273

```
273 Возвращает PSOBytes
```

<a id="sym-1596893"></a>

## FVulkanCombinedChunkCacheFile::FPSOArchiveReader::GetArchive

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 274 · function

```
FArchive * FVulkanCombinedChunkCacheFile::FPSOArchiveReader::GetArchive()
```

Возвращает результат Archive.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает Archive.Get()
```

<a id="sym-1596894"></a>

## FVulkanCombinedChunkCacheFile::ReadAllCacheChunks

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 277 · function

```
bool FVulkanCombinedChunkCacheFile::ReadAllCacheChunks(FPSOArchiveReader & ArchiveReader,TUniqueFunction<void (FPSOArchiveReader & ArchiveReader)> OnFoundCacheChunk)
```

AST · строки 277–322

```
279 Объявляет — const FString FullCachePath = GetFullCachePath();
281 Объявляет — FArchive& Archive = *ArchiveReader.GetArchive();
282 Объявляет — uint32 Version;
283 Операция — Archive << Version
284 Если (Version != CacheFileVersion)
286   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: incorrect Cache file version (%d, expected %d)", Version, CacheFileVersion)
287   Возвращает false
290 Объявляет — uint32 PrecacheHashVersion;
291 Операция — Archive << PrecacheHashVersion
292 Если (PrecacheHashVersion != FVulkanDynamicRHI::GetPrecachePSOHashVersion())
294   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: mismatched hash version (%d, expected %d)", PrecacheHashVersion, FVulkanDynamicRHI::GetPrecachePSOHashVersion())
295   Возвращает false
298 Объявляет — uint32 ParamHash;
299 Объявляет — uint32 LastValidOffset;
300 Операция — Archive << ParamHash
301 Операция — Archive << LastValidOffset
302 Если (LastValidOffset == 0 || ParamHash != GetCacheBuildingParamHash())
304   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: Cache file params have changed (%d, %x=%x)", LastValidOffset, ParamHash, GetCacheBuildingParamHash())
305   Возвращает false
308 Если (UE::Vulkan::CanMemoryMapChunkedPSOCache())
310   Объявляет — FOpenMappedResult Result = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(*FullCachePath);
311   Записывает в MappedCacheFile значение Result.HasError() ? nullptr : Result.StealValue()
312   Вызывает UpdateMapping(LastValidOffset)
315 Цикл — for (int ChunkIdx = 0; Archive.Tell() < LastValidOffset; ChunkIdx++)
317   Вызывает OnFoundCacheChunk(ArchiveReader)
320 Вызывает check(Archive.Tell() == LastValidOffset)
321 Возвращает true
```

<a id="sym-1596895"></a>

## FVulkanCombinedChunkCacheFile::LoadAllCacheChunks

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 325 · function

```
bool FVulkanCombinedChunkCacheFile::LoadAllCacheChunks(TUniqueFunction<void (FPSOArchiveReader & ArchiveReader)> OnFoundCacheChunk)
```

AST с фрагментами · строки 325–373

```
327 Объявляет — const FString FullCachePath = GetFullCachePath();
329 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
330 Объявляет — FFileStatData Stats = PlatformFile.GetStatData(*FullCachePath);
332 Объявляет — bool bReadSuccess = false;
334 Объявляет — TArray<int32> OffsetsToChunkData;
337 Если (Stats.FileSize < (UE::Vulkan::GMaxTotalCacheSizeMb * 1024 * 1024))
339   Объявляет — FPSOArchiveReader ArchiveReader(TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FullCachePath, FILEREAD_AllowWrite)), nullptr, nullptr);
341   Если (ArchiveReader.IsValid())
343     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: loading %ls", *FullCachePath)
344     Записывает в bReadSuccess значение ReadAllCacheChunks(ArchiveReader, MoveTemp(OnFoundCacheChunk))
346   Иначе
348     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: Cache file could not open %ls for reading", *FullCachePath)
351 Иначе
353   Вызывает UE_LOG(LogVulkanRHI, Log, TEXT("FVulkanChunkedPipelineCacheManager: deleted oversized cache (%" INT64_FMT ", %d)"), Stats.FileSize , (UE::Vulkan::GMaxTotalCacheSizeMb * 1024 * 1024))
357 Объявляет — bool bWriteSuccess = OpenWriteHandle(bReadSuccess);
358 Вызывает check(bWriteSuccess)
359 Если (!bReadSuccess && bWriteSuccess)
362   Вызывает WriteFileHeader(*PSOFileWriter, 0)
363   Вызывает PSOFileWriter->Flush()
366 Если (UE::Vulkan::CanMemoryMapChunkedPSOCache() && !MappedCacheFile.IsValid())
368   Объявляет — FOpenMappedResult Result = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(*FullCachePath);
369   Записывает в MappedCacheFile значение Result.HasError() ? nullptr : Result.StealValue()
372 Возвращает bWriteSuccess
```

<a id="sym-1596896"></a>

## FVulkanCombinedChunkCacheFile::GetReader

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 375 · function

```
FPSOArchiveReader FVulkanCombinedChunkCacheFile::GetReader(uint32 Offset)
```

AST · строки 375–393

```
377 Если (UE::Vulkan::CanMemoryMapChunkedPSOCache())
379   Вызывает check(MappedRegion)
380   Объявляет — TUniquePtr<FRWScopeLock> MappingScopeLock(new FRWScopeLock(FVulkanCombinedChunkCacheFile::Get().MappingLock, SLT_ReadOnly));
381   Объявляет — FMemoryView MemView(MappedRegion->GetMappedPtr() + Offset, MappedRegion->GetMappedSize() - Offset);
382   Возвращает FPSOArchiveReader(TUniquePtr<FArchive>(new FMemoryReaderView(MemView)), (const uint8*)MemView.GetData(), MoveTemp(MappingScopeLock))
384 Иначе
386   Объявляет — FPSOArchiveReader Reader(TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*GetFullCachePath(), FILEREAD_AllowWrite)));
387   Если (Reader.GetArchive())
389     Вызывает Reader.GetArchive()->Seek(Offset)
391   Возвращает Reader
```

<a id="sym-1596897"></a>

## FVulkanCombinedChunkCacheFile::OpenWriteHandle

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 395 · function

```
bool FVulkanCombinedChunkCacheFile::OpenWriteHandle(bool bAppend)
```

AST · строки 395–406

```
397 Вызывает check(PSOFileWriter == nullptr)
398 Объявляет — const FString& FullCachePath = GetFullCachePath();
399 Объявляет — uint32 WriteFlags = EFileWrite::FILEWRITE_AllowRead | (bAppend ? EFileWrite::FILEWRITE_Append : 0);
400 Записывает в PSOFileWriter значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FullCachePath, WriteFlags ))
401 Вызывает UE_CLOGF(PSOFileWriter, LogRHI, Log, "Opened binary cache for write (%ls)", *FullCachePath)
402 Вызывает UE_CLOGF(PSOFileWriter == nullptr, LogRHI, Warning, "Failed to open Vulkan binary cache output file. (%ls)", *FullCachePath)
403 Вызывает UE_CLOGF(PSOFileWriter && (PSOFileWriter->IsError() || PSOFileWriter->IsCriticalError()), LogRHI, Error, "Vulkan binary cache output archive error (%ls, %d,%d)", *FullCachePath, PSOFileWriter->IsError(), PSOFileWriter->IsCriticalError())
405 Возвращает PSOFileWriter != nullptr
```

<a id="sym-1596898"></a>

## FVulkanCombinedChunkCacheFile::GetWriter

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 408 · function

```
FArchive & FVulkanCombinedChunkCacheFile::GetWriter()
```

Границы Ctags · строки 408–412

```
410 Вызывает check(PSOFileWriter.IsValid())
411 Возвращает *PSOFileWriter.Get()
```

<a id="sym-1596899"></a>

## FVulkanCombinedChunkCacheFile::FlushWriteHandle

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 414 · function

```
void FVulkanCombinedChunkCacheFile::FlushWriteHandle()
```

AST · строки 414–427

```
416 Объявляет — FArchive& Archive = *PSOFileWriter;
417 Вызывает Archive.Flush()
419 Объявляет — uint32 CurrentOffsetPos = Archive.Tell();
420 Вызывает Archive.Seek(0)
421 Вызывает WriteFileHeader(Archive, CurrentOffsetPos)
422 Вызывает Archive.Seek(CurrentOffsetPos)
423 Вызывает Archive.Flush()
426 Вызывает UpdateMapping(CurrentOffsetPos)
```

<a id="sym-1596900"></a>

## FVulkanPipelineCacheChunk::FVulkanPipelineCacheChunk

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 442 · function

```
FVulkanPipelineCacheChunk::FVulkanPipelineCacheChunk(FVulkanPipelineCacheChunkLRUNode * LRUNodeIn=nullptr)
```

AST · строки 442–442

```
442 Инициализирует — : LRUNode(LRUNodeIn)
442 Пустое тело функции.
```

<a id="sym-1596901"></a>

## FVulkanPipelineCacheChunk::~FVulkanPipelineCacheChunk

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 444 · function

```
FVulkanPipelineCacheChunk::~FVulkanPipelineCacheChunk()
```

AST · строки 444–450

```
446 Если (PipelineCacheObj != VK_NULL_HANDLE)
448   Вызывает VulkanRHI::vkDestroyPipelineCache(UE::Vulkan::GetVulkanDeviceHandle(), PipelineCacheObj, VULKAN_CPU_ALLOCATOR)
```

<a id="sym-1596902"></a>

## FVulkanPipelineCacheChunk::SetLRUNode

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 452 · function

```
void FVulkanPipelineCacheChunk::SetLRUNode(FVulkanPipelineCacheChunkLRUNode * InLRUNode)
```

Выполняет присваивание LRUNode из InLRUNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–452

```
452 Записывает в LRUNode значение InLRUNode
```

<a id="sym-1596903"></a>

## FVulkanPipelineCacheChunk::GetLRUNode

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 453 · function

```
FVulkanPipelineCacheChunkLRUNode * FVulkanPipelineCacheChunk::GetLRUNode()
```

AST · строки 453–453

```
453 Возвращает LRUNode
```

<a id="sym-1596904"></a>

## FVulkanPipelineCacheChunk::SetCacheOffset

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 456 · function

```
void FVulkanPipelineCacheChunk::SetCacheOffset(uint32 OffsetWithinFileIn)
```

Выполняет присваивание OffsetWithinFile из OffsetWithinFileIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 456–456

```
456 Записывает в OffsetWithinFile значение OffsetWithinFileIn
```

<a id="sym-1596905"></a>

## FVulkanPipelineCacheChunk::GetCacheOffset

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 457 · function

```
uint32 FVulkanPipelineCacheChunk::GetCacheOffset()
```

AST · строки 457–457

```
457 Возвращает OffsetWithinFile
```

<a id="sym-1596906"></a>

## FVulkanPipelineCacheChunk::InitNewCache

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 459 · function

```
void FVulkanPipelineCacheChunk::InitNewCache()
```

AST · строки 459–474

```
461 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineChunk_init)
463 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_Write);
464 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_Write);
466 Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
467 Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
468 Вызывает check(PipelineCacheObj == VK_NULL_HANDLE)
469 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(UE::Vulkan::GetVulkanDeviceHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheObj))
470 Записывает в CacheState значение ECacheState::Building
471 Вызывает check(LastSaveSize == 0)
472 Вызывает check(BinaryCacheFileInfo.Filename.IsEmpty())
473 Записывает в BinaryCacheFileInfo.Filename значение GenerateNewFileName()
```

<a id="sym-1596907"></a>

## FVulkanPipelineCacheChunk::Touch

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 476 · function

```
void FVulkanPipelineCacheChunk::Touch()
```

AST · строки 476–497

```
478 Записывает в LastUsedFrame значение GFrameNumber
479 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_ReadOnly);
481 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_Chunk_Touch)
482 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
483 Если (CacheState != ECacheState::FinalizedEvicted)
485   Завершает вызов без значения
489 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_Chunk_TouchReinstate)
490 Вызывает PipelineLock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
491 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_Write);
492 Если (CacheState == ECacheState::FinalizedEvicted)
494   Вызывает ReinstateDriverBlobInternal()
```

<a id="sym-1596908"></a>

## FVulkanPipelineCacheChunk::PSORequiresCompile

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 507 · function

```
bool FVulkanPipelineCacheChunk::PSORequiresCompile(TPipelineState * Initializer,FVulkanChunkedPipelineCacheManager::FPSOCreateCallbackFunc<TPipelineState> & PSOCreateFunc)
```

AST · строки 507–520

```
509 Объявляет — const bool bCanTestForExistence = UE::Vulkan::GetVulkanDevice()->GetOptionalExtensions().HasEXTPipelineCreationCacheControl;
511 Если (!bCanTestForExistence)
513   Возвращает true
516 Объявляет — FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams<TPipelineState> Params(Initializer, PipelineCacheObj, EPSOOperation::CreateIfPresent, PipelineCacheObjLock);
517 Объявляет — VkResult Result = PSOCreateFunc(Params);
518 Вызывает check(Result == VK_SUCCESS || Result == VK_PIPELINE_COMPILE_REQUIRED_EXT)
519 Возвращает Result != VK_SUCCESS
```

<a id="sym-1596909"></a>

## FVulkanPipelineCacheChunk::CreatePSO

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 523 · function

```
VkResult FVulkanPipelineCacheChunk::CreatePSO(TPipelineState * Initializer,EPSOCacheFindResult PSOCacheFindResult,FVulkanChunkedPipelineCacheManager::FPSOCreateCallbackFunc<TPipelineState> PSOCreateFunc)
```

AST · строки 523–593

```
525 Объявляет — FScopedTimeToLog Timer(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: FVulkanPipelineCacheChunk.CreatePSO  tot %d "), FPlatformTLS::GetCurrentThreadId()));
526 Вызывает Touch()
528 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_CreatePSO)
530 Объявляет — VkResult retcode;
531 Объявляет — uint64 PSOHash;
533 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_CreatePSOFUNC)
534 Объявляет — FScopedTimeToLog Timer2(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: FVulkanPipelineCacheChunk.CreatePSO(lock  tot %d "), FPlatformTLS::GetCurrentThreadId()));
535 Записывает в PSOHash значение GetPrecacheKey(Initializer)
536 Если (PSOCacheFindResult == EPSOCacheFindResult::Found)
539   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_CacheManagerCreatePSO_WARM)
540   Объявляет — FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams<TPipelineState> Params (Initializer, PipelineCacheObj, EPSOOperation::CreateAndStorePSO, PipelineCacheObjLock);
541   Записывает в retcode значение PSOCreateFunc(Params)
543 Иначе
543   Если (PSOCacheFindResult == EPSOCacheFindResult::NotFound)
547     Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
548     Вызывает check(CacheState == ECacheState::Building || CacheState == ECacheState::Closing)
553     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_CacheManagerCreatePSO_COLD)
554     Объявляет — FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams<TPipelineState> Params(Initializer, PipelineCacheObj, EPSOOperation::CreateAndStorePSO, PipelineCacheObjLock);
555     Записывает в retcode значение PSOCreateFunc(Params)
558   Иначе
560     Записывает в retcode значение VK_SUCCESS
564 Если (PSOCacheFindResult != EPSOCacheFindResult::Found)
568   Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_Write);
569   Операция — static_assert(sizeof(void*) == sizeof(uint64));
570   Вызывает PSOsToBeFlushed2.Push((void*)PSOHash)
571   Операция — TotalNumPSOs++
573   Если (PSOCacheFindResult == EPSOCacheFindResult::NotFound)
575     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_Chunk_AddTo)
576     Объявляет — FScopedTimeToLog Timer3(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: FVulkanPipelineCacheChunk.CreatePSO AddTo tot %d "), FPlatformTLS::GetCurrentThreadId()));
578     Операция — TotalNumUniquePSOs++
580     Вызывает check(PendingAddToCompiles.load() != 0)
581     Операция — --PendingAddToCompiles
582     Если (CacheState == ECacheState::Closing && PendingAddToCompiles.load() == 0)
584       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_Chunk_Flush)
585       Ветка препроцессора — #if LOGCACHEINFO
586         Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: create pso - Chunk Capacity reached %ls, Finalizing as No pending jobs remain..", *BinaryCacheFileInfo.Filename)
588       Вызывает SavePSOCacheInternal()
592 Возвращает retcode
```

<a id="sym-1596910"></a>

## FVulkanPipelineCacheChunk::ReservePendingPSO

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 596 · function

```
void FVulkanPipelineCacheChunk::ReservePendingPSO()
```

AST · строки 596–617

```
598 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineChunk_Reserve)
599 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_ReadOnly);
600 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
602 Вызывает check(CacheState == ECacheState::Building)
603 Операция — ++PendingAddToCompiles
604 Если ((TotalNumUniquePSOs + PendingAddToCompiles) >= UE::Vulkan::GMaxPSOsPerChunk)
606   Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
607   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineChunk_ReserveWrite)
608   Если ((TotalNumUniquePSOs + PendingAddToCompiles) >= UE::Vulkan::GMaxPSOsPerChunk)
611     Ветка препроцессора — #if LOGCACHEINFO
612       Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: Chunk Capacity reached , cachestate %d, CacheSize %d, TotalNumPSOs %d, TotalNumUniquePSOs %d, PendingAddToCompiles %d, %ls, pending finalize..", CacheState, CacheSize, TotalNumPSOs.Load(EMemoryOrder::Relaxed), TotalNumUniquePSOs.Load(EMemoryOrder::Relaxed), PendingAddToCompiles.load(), *BinaryCacheFileInfo.Filename)
614     Записывает в CacheState значение ECacheState::Closing
```

<a id="sym-1596911"></a>

## FVulkanPipelineCacheChunk::LogStats

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 619 · function

```
void FVulkanPipelineCacheChunk::LogStats(FString && LogInfo)
```

AST · строки 619–624

```
621 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_ReadOnly);
622 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
623 Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: %ls Cache name %ls num PSOs %d (%d unique), cache size %d, last used %llu, resident %d, state %d", *LogInfo, *BinaryCacheFileInfo.Filename, TotalNumPSOs.Load(EMemoryOrder::Relaxed), TotalNumUniquePSOs.Load(EMemoryOrder::Relaxed), CacheSize, LastUsedFrame.load(), CacheState != ECacheState::FinalizedEvicted, (int)CacheState)
```

<a id="sym-1596912"></a>

## FVulkanPipelineCacheChunk::CanBeEvicted

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 626 · function

```
bool FVulkanPipelineCacheChunk::CanBeEvicted() const
```

AST · строки 626–631

```
628 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_ReadOnly);
629 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
630 Возвращает CacheState == ECacheState::Finalized
```

<a id="sym-1596913"></a>

## FVulkanPipelineCacheChunk::CheckCapacityReached

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 633 · function

```
bool FVulkanPipelineCacheChunk::CheckCapacityReached()
```

AST · строки 633–638

```
635 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_ReadOnly);
636 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
637 Возвращает CacheState != ECacheState::Building
```

<a id="sym-1596914"></a>

## FVulkanPipelineCacheChunk::GetResidentSize

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 640 · function

```
uint32 FVulkanPipelineCacheChunk::GetResidentSize() const
```

AST · строки 640–646

```
642 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_ReadOnly);
643 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_ReadOnly);
644 Объявляет — uint32 Size = CacheState == ECacheState::FinalizedEvicted ? 0 : CacheSize;
645 Возвращает Size
```

<a id="sym-1596915"></a>

## FVulkanPipelineCacheChunk::GetLastUsedFrame

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 648 · function

```
uint64 FVulkanPipelineCacheChunk::GetLastUsedFrame() const
```

Возвращает результат LastUsedFrame.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает LastUsedFrame.load()
```

<a id="sym-1596916"></a>

## FVulkanPipelineCacheChunk::Unload

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 653 · function

```
void FVulkanPipelineCacheChunk::Unload()
```

AST · строки 653–668

```
655 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineChunk_Unload)
656 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_Write);
657 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_Write);
658 Вызывает check(CacheState == ECacheState::Finalized)
659 Ветка препроцессора — #if LOGCACHEINFO
660   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: Evicting cache %ls, %d bytes", *GetCombinedFilePath(), CacheSize)
663 Вызывает VulkanRHI::vkDestroyPipelineCache(UE::Vulkan::GetVulkanDeviceHandle(), PipelineCacheObj, VULKAN_CPU_ALLOCATOR)
664 Записывает в PipelineCacheObj значение VK_NULL_HANDLE
666 Записывает в CacheState значение ECacheState::FinalizedEvicted
667 Обновляет UE::Vulkan::TotalResidentCacheSize операцией -= с CacheSize
```

<a id="sym-1596917"></a>

## FVulkanPipelineCacheChunk::Load

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 671 · function

```
void FVulkanPipelineCacheChunk::Load(FPSOArchiveReader & ArchiveReader,TArray<uint64> * PSOsFoundOUT,ECacheChunkLoadType LoadType)
```

AST · строки 671–684

```
673 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineChunk_Reserve)
674 Объявляет — FRWScopeLock PipelineLock(PipelineCacheObjLock, SLT_Write);
675 Объявляет — FRWScopeLock Lock(CacheStateLock, SLT_Write);
676 Объявляет — FArchive& Archive = *ArchiveReader.GetArchive();
677 Вызывает check(PSOsFoundOUT->IsEmpty())
678 Вызывает check(CacheState == ECacheState::Initialized)
679 Вызывает SetCacheOffset(Archive.Tell())
681 Вызывает LoadInternal(ArchiveReader, PSOsFoundOUT, LoadType)
683 Записывает в CacheState значение LoadType == ECacheChunkLoadType::LoadAsEvicted ? ECacheState::FinalizedEvicted : ECacheState::Building
```

<a id="sym-1596918"></a>

## FVulkanPipelineCacheChunk::GetCombinedFilePath

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 714 · function

```
FString FVulkanPipelineCacheChunk::GetCombinedFilePath() const
```

AST · строки 714–720

```
716 Объявляет — const FString RootCacheFolder = UE::Vulkan::GetRHICacheRootFolder();
717 Объявляет — const FString CacheSubDir = UE::Vulkan::GetPSOBinaryCacheVersionedFolder();
718 Объявляет — const FString CombinedCacheSubDir = FPaths::Combine(RootCacheFolder, CacheSubDir);
719 Возвращает FPaths::Combine(CombinedCacheSubDir, BinaryCacheFileInfo.Filename)
```

<a id="sym-1596919"></a>

## FVulkanPipelineCacheChunk::GenerateNewFileName

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 722 · function

```
FString FVulkanPipelineCacheChunk::GenerateNewFileName()
```

AST · строки 722–726

```
724 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
725 Возвращает FString("VulkanPSO_") + FGuid::NewGuid().ToString()
```

<a id="sym-1596920"></a>

## FVulkanPipelineCacheChunk::ReinstateDriverBlobInternal

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 728 · function

```
void FVulkanPipelineCacheChunk::ReinstateDriverBlobInternal()
```

AST · строки 728–741

```
730 Объявляет — FScopedTimeToLog Timer(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: ReinstateDriverBlobInternal tot %d "), FPlatformTLS::GetCurrentThreadId()));
732 Вызывает check(CacheState == ECacheState::FinalizedEvicted)
734 Объявляет — FPSOArchiveReader ArchiveReader = FVulkanCombinedChunkCacheFile::Get().GetReader(GetCacheOffset());
736 Если (ensure(ArchiveReader.IsValid()))
738   Вызывает LoadInternal(ArchiveReader, nullptr, ECacheChunkLoadType::LoadAllData)
739   Записывает в CacheState значение ECacheState::Finalized
```

<a id="sym-1596921"></a>

## FVulkanPipelineCacheChunk::CreateVKCacheInternal

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 743 · function

```
void FVulkanPipelineCacheChunk::CreateVKCacheInternal(TConstArrayView<uint8> CacheBytes)
```

AST · строки 743–754

```
745 Объявляет — FScopedTimeToLog Timer(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: CreateVKCacheInternal %s "), *BinaryCacheFileInfo.Filename));
746 Вызывает check(CacheState == ECacheState::FinalizedEvicted || CacheState == ECacheState::Initialized)
747 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_CacheManagerLoadCache)
748 Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
749 Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
750 Записывает в PipelineCacheInfo.pInitialData значение CacheBytes.GetData()
751 Записывает в PipelineCacheInfo.initialDataSize значение CacheBytes.Num()
752 Вызывает check(PipelineCacheObj == VK_NULL_HANDLE)
753 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(UE::Vulkan::GetVulkanDeviceHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheObj))
```

<a id="sym-1596922"></a>

## FVulkanPipelineCacheChunk::GetPrecacheKey

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 756 · function

```
uint64 FVulkanPipelineCacheChunk::GetPrecacheKey(const FVulkanGraphicsPipelineState * GraphicsPipelineState)
```

AST · строки 756–759

```
758 Возвращает GraphicsPipelineState->PrecacheKey
```

<a id="sym-1596923"></a>

## FVulkanPipelineCacheChunk::SavePSOCacheInternal

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 762 · function

```
void FVulkanPipelineCacheChunk::SavePSOCacheInternal()
```

AST · строки 762–771

```
764 Объявляет — static FCriticalSection ArchiveMutex;
765 Объявляет — FScopeLock Lock(&ArchiveMutex);
766 Записывает в CacheState значение ECacheState::PendingFlush
768 Объявляет — FArchive& Archive = FVulkanCombinedChunkCacheFile::Get().GetWriter();
769 Вызывает SavePSOCacheInternal(Archive)
770 Вызывает FVulkanCombinedChunkCacheFile::Get().FlushWriteHandle()
```

<a id="sym-1596924"></a>

## FVulkanPipelineCacheChunk::LoadInternal

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 784 · function

```
void FVulkanPipelineCacheChunk::LoadInternal(FPSOArchiveReader & ArchiveReader,TArray<uint64> * PSOsInFileOUT,ECacheChunkLoadType LoadType)
```

AST · строки 784–835

```
786 Объявляет — FScopedTimeToLog Timer1(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: LoadInternal TOT  ")));
787 Объявляет — FArchive& Archive = *ArchiveReader.GetArchive();
788 Объявляет — int32 TotalNumUniquePSOsRead;
789 Операция — Archive << TotalNumUniquePSOsRead
790 Записывает в TotalNumUniquePSOs значение TotalNumUniquePSOsRead
791 Операция — Archive << CacheSize
792 Записывает в LastSaveSize значение CacheSize
793 Записывает в BinaryCacheFileInfo.RawDataOffset значение Archive.Tell()
794 Если (LoadType == ECacheChunkLoadType::LoadAllData)
796   Если (ArchiveReader.GetData())
798     Объявляет — TConstArrayView<uint8> CacheBytes;
800     Объявляет — FScopedTimeToLog Timer3(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: LoadInternal MappedSerialize %d"), CacheSize));
802     Объявляет — const uint8* RawData = ArchiveReader.GetData() + Archive.Tell();
803     Записывает в CacheBytes значение MakeArrayView(RawData, CacheSize)
804     Вызывает Archive.Seek(Archive.Tell() + CacheSize)
807     Вызывает CreateVKCacheInternal(CacheBytes)
809   Иначе
811     Объявляет — TArray<uint8> CacheBytes;
813     Объявляет — FScopedTimeToLog Timer3(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: LoadInternal Serialize %d"), CacheSize));
814     Вызывает CacheBytes.SetNumUninitialized(CacheSize)
815     Вызывает Archive.Serialize(CacheBytes.GetData(), CacheSize)
815     Операция — ;
816     Вызывает check(!Archive.IsError())
818     Вызывает CreateVKCacheInternal(CacheBytes)
820   Обновляет UE::Vulkan::TotalResidentCacheSize операцией += с CacheSize
822 Иначе
824   Вызывает Archive.Seek(Archive.Tell() + CacheSize)
827 Если (PSOsInFileOUT)
829   Объявляет — uint32 NumHashes = 0;
830   Операция — Archive << NumHashes
831   Вызывает PSOsInFileOUT->SetNumUninitialized(NumHashes)
832   Вызывает Archive.Serialize(PSOsInFileOUT->GetData(), (int64)PSOsInFileOUT->Num() * PSOsInFileOUT->GetTypeSize())
833   Записывает в TotalNumPSOs значение PSOsInFileOUT->Num()
```

<a id="sym-1596925"></a>

## FVulkanPipelineCacheChunk::SavePSOCacheInternal

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 838 · function

```
void FVulkanPipelineCacheChunk::SavePSOCacheInternal(FArchive & Archive)
```

AST · строки 838–880

```
840 Объявляет — FScopedTimeToLog Timer(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: SavePSOCacheInternal TOT %s "), *BinaryCacheFileInfo.Filename));
842 Вызывает check(CacheState == ECacheState::PendingFlush)
844 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_CacheManagerWriteCache)
846 Объявляет — TArray<uint8> CacheBytes;
847 Объявляет — size_t TotalSize = 0;
849 Объявляет — FScopedTimeToLog Timer2(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: SavePSOCacheInternal get vk data %s "), *BinaryCacheFileInfo.Filename));
850 Вызывает VulkanRHI::vkGetPipelineCacheData(UE::Vulkan::GetVulkanDeviceHandle(), PipelineCacheObj, &TotalSize, nullptr)
851 Вызывает CacheBytes.SetNumUninitialized(TotalSize)
852 Вызывает VulkanRHI::vkGetPipelineCacheData(UE::Vulkan::GetVulkanDeviceHandle(), PipelineCacheObj, &TotalSize, CacheBytes.GetData())
854 Записывает в CacheSize значение (uint32)TotalSize
857 Объявляет — FScopedTimeToLog Timer4(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: SavePSOCacheInternal serialize %s %zu "), *BinaryCacheFileInfo.Filename, TotalSize));
859 Вызывает SetCacheOffset((uint32)Archive.Tell())
861 Объявляет — int32 TotalNumUniquePSOsWrite = TotalNumUniquePSOs.Load(EMemoryOrder::Relaxed);
862 Операция — Archive << TotalNumUniquePSOsWrite
863 Объявляет — uint32 RawDataSize = CacheBytes.Num();
864 Операция — Archive << RawDataSize
865 Записывает в BinaryCacheFileInfo.RawDataOffset значение Archive.Tell()
866 Вызывает Archive.Serialize(CacheBytes.GetData(), RawDataSize)
869 Объявляет — TArray<void*> FlushedPSOHashes;
870 Вызывает PSOsToBeFlushed2.PopAll(FlushedPSOHashes)
872 Операция — static_assert(sizeof(void*) == sizeof(uint64));
873 Объявляет — uint32 HashCount = FlushedPSOHashes.Num();
874 Операция — Archive << HashCount
875 Вызывает Archive.Serialize(FlushedPSOHashes.GetData(), (int64)FlushedPSOHashes.Num() * FlushedPSOHashes.GetTypeSize())
876 Вызывает check(!Archive.IsError())
877 Записывает в CacheState значение ECacheState::Finalized
878 Обновляет UE::Vulkan::TotalResidentCacheSize операцией += с CacheSize
```

<a id="sym-1596926"></a>

## FVulkanChunkedPipelineCacheManagerImpl::Get

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 909 · function

```
FVulkanChunkedPipelineCacheManagerImpl & FVulkanChunkedPipelineCacheManagerImpl::Get()
```

Границы Ctags · строки 909–913

```
911 Объявляет — static FVulkanChunkedPipelineCacheManagerImpl VulkanPipelineCacheManager;
912 Возвращает VulkanPipelineCacheManager
```

<a id="sym-1596927"></a>

## FVulkanChunkedPipelineCacheManagerImpl::FVulkanChunkedPipelineCacheManagerImpl

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 915 · function

```
FVulkanChunkedPipelineCacheManagerImpl::FVulkanChunkedPipelineCacheManagerImpl()
```

Передаёт управление LoadAllCaches без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает LoadAllCaches()
```

<a id="sym-1596928"></a>

## FVulkanChunkedPipelineCacheManagerImpl::CreatePSO

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 921 · function

```
VkResult FVulkanChunkedPipelineCacheManagerImpl::CreatePSO(TPipelineState * GraphicsPipelineState,bool bIsPrecompileJob,FVulkanChunkedPipelineCacheManager::FPSOCreateCallbackFunc<TPipelineState> PSOCreateFunc)
```

AST · строки 921–958

```
923 Объявляет — FScopedTimeToLog Timer(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: CreatePSO (precomp %d) tot %d "), bIsPrecompileJob, FPlatformTLS::GetCurrentThreadId()));
925 Объявляет — FCacheChunkKey ChunkKey;
926 Объявляет — FVulkanPipelineCacheChunk::EPSOCacheFindResult FindResult;
927 Объявляет — FVulkanPipelineCacheChunk* Chunk = GetOrAddCache(PSOCreateFunc, GraphicsPipelineState, FindResult, ChunkKey);
931 Если (!bIsPrecompileJob || FindResult != FVulkanPipelineCacheChunk::EPSOCacheFindResult::Found)
933   Объявляет — FScopedTimeToLog Timer4(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: CreatePSO actualcreate %d "), FPlatformTLS::GetCurrentThreadId()));
934   Объявляет — uint64 Before = Chunk->GetLastUsedFrame();
936   Объявляет — VkResult Result = Chunk->CreatePSO(GraphicsPipelineState, FindResult, MoveTemp(PSOCreateFunc));
937   Объявляет — uint64 After = Chunk->GetLastUsedFrame();
939   Если (Before != After)
941     Объявляет — FScopedTimeToLog Timer3(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: CreatePSO lru %d "), FPlatformTLS::GetCurrentThreadId()));
942     Объявляет — FScopeLock Lock(&LRUCS);
943     Объявляет — FVulkanPipelineCacheChunkLRUNode* LRUNode = Chunk->GetLRUNode();
944     Если (CacheChunkLRU.GetHead() != LRUNode)
946       Если (LRUNode->GetNextNode() || LRUNode->GetPrevNode() )
949         Вызывает CacheChunkLRU.RemoveNode(LRUNode, false)
951       Вызывает CacheChunkLRU.AddHead(LRUNode)
954   Возвращает Result
957 Возвращает VK_SUCCESS
```

<a id="sym-1596929"></a>

## FVulkanChunkedPipelineCacheManagerImpl::Tick

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 960 · function

```
void FVulkanChunkedPipelineCacheManagerImpl::Tick()
```

AST · строки 960–984

```
962 Ветка препроцессора — #if LOGCACHEINFO
964   Объявляет — FRWScopeLock Lock(ChunkedPipelineCacheLock, SLT_ReadOnly);
965   Объявляет — static int32 CachedChunkCount = 0;
966   Объявляет — bool bLogMe = CachedChunkCount != PrecachePSOToCacheChunkMap.Num();
967   Если (bLogMe)
969     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: Total precache PSOs stored %d, Num Chunks %d", PrecachePSOToCacheChunkMap.Num(), CacheChunksMap.Num())
970     Перебор — for (auto& ChunkPair : CacheChunksMap)
972       Вызывает ChunkPair.Value.Get()->LogStats(FString::Printf(TEXT("Chunk id %d"), ChunkPair.Key))
974     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: PSOs created from cache %d ", FoundPSOs.load())
976     Записывает в CachedChunkCount значение PrecachePSOToCacheChunkMap.Num()
980 Если (UE::Vulkan::GTargetResidentCacheSizeMb)
982   Вызывает TryUnloadCacheChunks()
```

<a id="sym-1596930"></a>

## FVulkanChunkedPipelineCacheManagerImpl::LoadAllCaches

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 988 · function

```
bool FVulkanChunkedPipelineCacheManagerImpl::LoadAllCaches()
```

AST · строки 988–1070

```
990 Объявляет — FRWScopeLock WriteLock(ChunkedPipelineCacheLock, SLT_Write);
992 Вызывает check(CacheChunksMap.IsEmpty() && PrecachePSOToCacheChunkMap.IsEmpty())
996 Объявляет — const FString RootCacheFolder = UE::Vulkan::GetRHICacheRootFolder();
997 Объявляет — const FString CacheSubDir = UE::Vulkan::GetPSOBinaryCacheVersionedFolder();
998 Объявляет — const FString CombinedCacheSubDir = FPaths::Combine(RootCacheFolder, CacheSubDir);
1000 Объявляет — const bool bDeleteAll = FParse::Param(FCommandLine::Get(), TEXT("ClearVulkanBinaryProgramCache")) || FParse::Param(FCommandLine::Get(), TEXT("clearPSODriverCache"));
1003 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1004 Объявляет — TArray<FString> FoundFiles;
1005 Вызывает IFileManager::Get().FindFiles(FoundFiles, *(RootCacheFolder / TEXT("*")), true, true)
1006 Перебор — for (FString& FoundFile : FoundFiles)
1008   Объявляет — const FString FullPath = (RootCacheFolder / FoundFile);
1009   Объявляет — const bool bIsDir = PlatformFile.DirectoryExists(*FullPath);
1010   Если (FoundFile != CacheSubDir || !bIsDir || bDeleteAll)
1012     Объявляет — bool bSuccess;
1013     Если (bIsDir)
1015       Записывает в bSuccess значение PlatformFile.DeleteDirectoryRecursively(*FullPath)
1017     Иначе
1019       Записывает в bSuccess значение PlatformFile.DeleteFile(*FullPath)
1021     Вызывает UE_LOGF(LogRHI, Verbose, "FVulkanChunkedPipelineCacheManagerImpl: Deleting %ls %ls", bIsDir ? TEXT("dir") : TEXT("file"), *FullPath)
1022     Вызывает UE_CLOGF(!bSuccess, LogRHI, Warning, "FVulkanChunkedPipelineCacheManagerImpl: Failed to delete %ls", *FullPath)
1026 Вызывает FoundFiles.Reset()
1027 Вызывает IFileManager::Get().FindFiles(FoundFiles, *(CombinedCacheSubDir / TEXT("*")), true, false)
1029 Перебор — for (FString& FoundFile : FoundFiles)
1031   Если (!FoundFile.Equals(FVulkanCombinedChunkCacheFile::Get().GetFilename()))
1033     Объявляет — FString FullPath = FPaths::Combine(CombinedCacheSubDir, FoundFile);
1034     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: deleting unexpected Cache %ls.", *FullPath)
1035     Вызывает PlatformFile.DeleteFile(*FullPath)
1039 Объявляет — bool bReadFailed = false;
1040 Объявляет — TUniqueFunction<void(FPSOArchiveReader& ArchiveReader)> OnFoundCacheChunk = [this, &bReadFailed](FPSOArchiveReader& ArchiveReader) { TUniquePtr<FVulkanPipelineCacheChunk> PendingChunk = MakeUnique<FVulkanPipelineCacheChunk>(); TArray<uint64> PSOsOut; PendingChunk->Load(ArchiveReader, &PSOsOut, FVulkanPipelineCacheChunk::ECacheChunkLoadType::LoadAsEvicted); FCacheChunkKey NewChunkKey = ++NumChunks; check(!CacheChunksMap.Contains(NewChunkKey)); FVulkanPipelineCacheChunkLRUNode* NewLRUNode = new FVulkanPipelineCacheChunkLRUNode(NewChunkKey); { FScopeLock Lock(&LRUCS); CacheChunkLRU.AddHead(NewLRUNode); PendingChunk->SetLRUNode(NewLRUNode); } CacheChunksMap.Emplace(NewChunkKey, MoveTemp(PendingChunk)); for (uint64 PSOHash : PSOsOut) { PrecachePSOToCacheChunkMap.Add(PSOHash, NewChunkKey); } };
1063 Объявляет — bool bSuccess = FVulkanCombinedChunkCacheFile::Get().LoadAllCacheChunks(MoveTemp(OnFoundCacheChunk));
1064 Если (!bSuccess)
1066   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: failed to open chunked PSO cache file, PSO caching is disabled.")
1067   Записывает в UE::Vulkan::GUseChunkedPSOCache значение 0
1069 Возвращает bSuccess
```

<a id="sym-1596931"></a>

## FVulkanChunkedPipelineCacheManagerImpl::LoadAllCaches::__anona1d93b530102

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1041 · function

```
FVulkanChunkedPipelineCacheManagerImpl::LoadAllCaches::__anona1d93b530102(FPSOArchiveReader& ArchiveReader)
```

Лямбда AST · строки 1041–1061

```
1040 Захват лямбды — [this, &bReadFailed]
1042 Объявляет — TUniquePtr<FVulkanPipelineCacheChunk> PendingChunk = MakeUnique<FVulkanPipelineCacheChunk>();
1043 Объявляет — TArray<uint64> PSOsOut;
1044 Вызывает PendingChunk->Load(ArchiveReader, &PSOsOut, FVulkanPipelineCacheChunk::ECacheChunkLoadType::LoadAsEvicted)
1046 Объявляет — FCacheChunkKey NewChunkKey = ++NumChunks;
1047 Вызывает check(!CacheChunksMap.Contains(NewChunkKey))
1049 Объявляет — FVulkanPipelineCacheChunkLRUNode* NewLRUNode = new FVulkanPipelineCacheChunkLRUNode(NewChunkKey);
1051 Объявляет — FScopeLock Lock(&LRUCS);
1052 Вызывает CacheChunkLRU.AddHead(NewLRUNode)
1053 Вызывает PendingChunk->SetLRUNode(NewLRUNode)
1056 Вызывает CacheChunksMap.Emplace(NewChunkKey, MoveTemp(PendingChunk))
1057 Перебор — for (uint64 PSOHash : PSOsOut)
1059   Вызывает PrecachePSOToCacheChunkMap.Add(PSOHash, NewChunkKey)
```

<a id="sym-1596932"></a>

## FVulkanChunkedPipelineCacheManagerImpl::GetPrecacheHash

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1072 · function

```
uint64 FVulkanChunkedPipelineCacheManagerImpl::GetPrecacheHash(const FVulkanGraphicsPipelineState * GFXState)
```

AST · строки 1072–1072

```
1072 Возвращает GFXState->PrecacheKey
```

<a id="sym-1596933"></a>

## FVulkanChunkedPipelineCacheManagerImpl::GetChunk

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1075 · function

```
FVulkanPipelineCacheChunk * FVulkanChunkedPipelineCacheManagerImpl::GetChunk(FVulkanChunkedPipelineCacheManager::FPSOCreateCallbackFunc<TPipelineState> & PSOCreateFunc,const TInitializer & Initializer,FVulkanPipelineCacheChunk::EPSOCacheFindResult & FindResult,FCacheChunkKey & ChunkKeyOUT,FRWScopeLock & Lock,const bool bTryAdd=false)
```

AST · строки 1075–1147

```
1077 Объявляет — FVulkanPipelineCacheChunk* ReturnChunk = nullptr;
1078 Объявляет — uint64 PSOPrecacheKey = GetPrecacheHash(Initializer);
1080 Объявляет — const FCacheChunkKey* FoundChunkKey = PrecachePSOToCacheChunkMap.Find(PSOPrecacheKey);
1081 Если (FoundChunkKey)
1084   Записывает в ReturnChunk значение CacheChunksMap.FindChecked(*FoundChunkKey).Get()
1085   Операция — FoundPSOs++
1086   Записывает в FindResult значение FVulkanPipelineCacheChunk::EPSOCacheFindResult::Found
1087   Записывает в ChunkKeyOUT значение *FoundChunkKey
1089 Иначе
1089   Если (!bTryAdd)
1091     Записывает в FindResult значение FVulkanPipelineCacheChunk::EPSOCacheFindResult::NotFound
1093     Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
1094     Возвращает GetChunk(PSOCreateFunc, Initializer, FindResult, ChunkKeyOUT, Lock, true)
1097 Если (!ReturnChunk)
1099   Вызывает check(bTryAdd)
1101   Объявляет — auto FindChunk = [this,&FindResult,&Initializer,&PSOCreateFunc] { FVulkanPipelineCacheChunk* ReturnChunk = nullptr; TUniquePtr<FVulkanPipelineCacheChunk>* Found = CacheChunksMap.Find(NumChunks); if (Found) { ReturnChunk = (*Found).Get(); } if ((!ReturnChunk) || (ReturnChunk && ReturnChunk->CheckCapacityReached())) { // create and return a new cache chunk. FCacheChunkKey NewChunk = ++NumChunks; check(!CacheChunksMap.Contains(NewChunk)); FVulkanPipelineCacheChunkLRUNode* NewLRUNode = new FVulkanPipelineCacheChunkLRUNode(NewChunk); { FScopeLock Lock(&LRUCS); CacheChunkLRU.AddHead(NewLRUNode); ReturnChunk = CacheChunksMap.Emplace(NewChunk, MakeUnique<FVulkanPipelineCacheChunk>(NewLRUNode)).Get(); } ReturnChunk->InitNewCache(); } if(ReturnChunk->PSORequiresCompile(Initializer, PSOCreateFunc)) { ReturnChunk->ReservePendingPSO(); } else { #if LOGCACHEINFO UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: redundant PSO .."); #endif FindResult = FVulkanPipelineCacheChunk::EPSOCacheFindResult::MatchedExisting; } return ReturnChunk; };
1139   Объявляет — uint32 CurrentChunk = NumChunks;
1140   Записывает в ReturnChunk значение FindChunk()
1141   Записывает в ChunkKeyOUT значение NumChunks
1142   Вызывает PrecachePSOToCacheChunkMap.Add(PSOPrecacheKey, NumChunks)
1145 Вызывает check(ReturnChunk)
1146 Возвращает ReturnChunk
```

<a id="sym-1596934"></a>

## FVulkanChunkedPipelineCacheManagerImpl::GetChunk::__anona1d93b530202

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1102 · function

```
FVulkanChunkedPipelineCacheManagerImpl::GetChunk::__anona1d93b530202
```

Лямбда AST · строки 1102–1137

```
1101 Захват лямбды — [this,&FindResult,&Initializer,&PSOCreateFunc]
1103 Объявляет — FVulkanPipelineCacheChunk* ReturnChunk = nullptr;
1105 Объявляет — TUniquePtr<FVulkanPipelineCacheChunk>* Found = CacheChunksMap.Find(NumChunks);
1106 Если (Found)
1108   Записывает в ReturnChunk значение (*Found).Get()
1110 Если ((!ReturnChunk) || (ReturnChunk && ReturnChunk->CheckCapacityReached()))
1113   Объявляет — FCacheChunkKey NewChunk = ++NumChunks;
1114   Вызывает check(!CacheChunksMap.Contains(NewChunk))
1115   Объявляет — FVulkanPipelineCacheChunkLRUNode* NewLRUNode = new FVulkanPipelineCacheChunkLRUNode(NewChunk);
1117   Объявляет — FScopeLock Lock(&LRUCS);
1118   Вызывает CacheChunkLRU.AddHead(NewLRUNode)
1119   Записывает в ReturnChunk значение CacheChunksMap.Emplace(NewChunk, MakeUnique<FVulkanPipelineCacheChunk>(NewLRUNode)).Get()
1121   Вызывает ReturnChunk->InitNewCache()
1124 Если (ReturnChunk->PSORequiresCompile(Initializer, PSOCreateFunc))
1126   Вызывает ReturnChunk->ReservePendingPSO()
1128 Иначе
1130   Ветка препроцессора — #if LOGCACHEINFO
1131     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanChunkedPipelineCacheManager: redundant PSO ..")
1133   Записывает в FindResult значение FVulkanPipelineCacheChunk::EPSOCacheFindResult::MatchedExisting
1136 Возвращает ReturnChunk
```

<a id="sym-1596935"></a>

## FVulkanChunkedPipelineCacheManagerImpl::GetOrAddCache

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1150 · function

```
FVulkanPipelineCacheChunk * FVulkanChunkedPipelineCacheManagerImpl::GetOrAddCache(FVulkanChunkedPipelineCacheManager::FPSOCreateCallbackFunc<TPipelineState> & PSOCreateFunc,const TInitializer & Initializer,FVulkanPipelineCacheChunk::EPSOCacheFindResult & FindResult,FCacheChunkKey & ChunkKeyOUT)
```

AST · строки 1150–1155

```
1152 Объявляет — FScopedTimeToLog Timer(FString::Printf(TEXT("FVulkanChunkedPipelineCacheManager: GetOrAddCache tot %d "), FPlatformTLS::GetCurrentThreadId()));
1153 Объявляет — FRWScopeLock Lock(ChunkedPipelineCacheLock, SLT_ReadOnly);
1154 Возвращает GetChunk(PSOCreateFunc, Initializer, FindResult, ChunkKeyOUT, Lock)
```

<a id="sym-1596936"></a>

## FVulkanChunkedPipelineCacheManagerImpl::TryUnloadCacheChunks

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1157 · function

```
void FVulkanChunkedPipelineCacheManagerImpl::TryUnloadCacheChunks()
```

AST · строки 1157–1195

```
1159 Объявляет — const uint32 FramePace = FPlatformRHIFramePacer::GetFramePace();
1160 Объявляет — const uint32 LastFrameRequired = GFrameNumber - FMath::Min(GFrameNumber, (uint32)(FramePace * UE::Vulkan::GUntouchedChunkEvictTimeSeconds));
1162 Объявляет — FRWScopeLock CacheLock(ChunkedPipelineCacheLock, SLT_ReadOnly);
1163 Объявляет — FScopeLock LRULock(&LRUCS);
1165 Объявляет — int32 CurrentResidentSize = UE::Vulkan::TotalResidentCacheSize;
1167 Объявляет — const int32 TargetResidentCacheSizeBytes = (UE::Vulkan::GTargetResidentCacheSizeMb * 1024 * 1024);
1168 Объявляет — const int32 MaxToUnloadPerTick = 3;
1171 Объявляет — FVulkanPipelineCacheChunkLRUNode* CurrentNode = CacheChunkLRU.GetTail();
1172 Цикл — for (int32 UnloadCount = 0; CurrentNode && UnloadCount < MaxToUnloadPerTick && CurrentResidentSize > TargetResidentCacheSizeBytes;)
1174   Объявляет — FVulkanPipelineCacheChunkLRUNode* NextNode = CurrentNode->GetPrevNode();
1176   Объявляет — UE::Vulkan::FPipelineCacheChunkKey ChunkKey = CurrentNode->GetValue();
1177   Объявляет — FVulkanPipelineCacheChunk* FoundCacheChunk = CacheChunksMap.FindChecked(ChunkKey).Get();
1179   Объявляет — int CacheSize = FoundCacheChunk->GetResidentSize();
1180   Если (FoundCacheChunk->CanBeEvicted())
1182     Если (LastFrameRequired < FoundCacheChunk->GetLastUsedFrame())
1185       Выходит из ближайшего цикла или switch — break;
1188     Вызывает FoundCacheChunk->Unload()
1189     Вызывает CacheChunkLRU.RemoveNode(CurrentNode, false)
1190     Обновляет CurrentResidentSize операцией -= с CacheSize
1191     Операция — UnloadCount++
1193   Записывает в CurrentNode значение NextNode
```

<a id="sym-1596937"></a>

## FVulkanChunkedPipelineCacheManager::IsEnabled

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1202 · function

```
bool FVulkanChunkedPipelineCacheManager::IsEnabled()
```

Результат определяет оператор != для левого операнда UE::Vulkan::GUseChunkedPSOCache и правого операнда 0.

AST · строки 1202–1205

```
1204 Возвращает UE::Vulkan::GUseChunkedPSOCache != 0
```

<a id="sym-1596938"></a>

## FVulkanChunkedPipelineCacheManager::Init

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1207 · function

```
void FVulkanChunkedPipelineCacheManager::Init()
```

AST · строки 1207–1216

```
1209 Если (UE::Vulkan::GUseChunkedPSOCache == 0)
1211   Завершает вызов без значения
1214 Вызывает check(!VulkanPipelineCacheManager.VulkanPipelineCacheManagerImpl.IsValid())
1215 Записывает в VulkanPipelineCacheManager.VulkanPipelineCacheManagerImpl значение MakeUnique<FVulkanChunkedPipelineCacheManagerImpl>()
```

<a id="sym-1596939"></a>

## FVulkanChunkedPipelineCacheManager::Shutdown

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1218 · function

```
void FVulkanChunkedPipelineCacheManager::Shutdown()
```

AST · строки 1218–1229

```
1220 Если (UE::Vulkan::GUseChunkedPSOCache == 0)
1222   Завершает вызов без значения
1225 Если (VulkanPipelineCacheManager.VulkanPipelineCacheManagerImpl.IsValid())
1227   Записывает в VulkanPipelineCacheManager.VulkanPipelineCacheManagerImpl значение nullptr
```

<a id="sym-1596940"></a>

## FVulkanChunkedPipelineCacheManager::Get

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1231 · function

```
FVulkanChunkedPipelineCacheManager & FVulkanChunkedPipelineCacheManager::Get()
```

Границы Ctags · строки 1231–1236

```
1233 Вызывает check(UE::Vulkan::GUseChunkedPSOCache)
1234 Вызывает check(VulkanPipelineCacheManager.VulkanPipelineCacheManagerImpl.IsValid())
1235 Возвращает VulkanPipelineCacheManager
```

<a id="sym-1596941"></a>

## FVulkanChunkedPipelineCacheManager::CreatePSO

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1240 · function

```
VkResult FVulkanChunkedPipelineCacheManager::CreatePSO(TPipelineState * GraphicsPipelineState,bool bIsPrecompileJob,FPSOCreateCallbackFunc<TPipelineState> PSOCreateFunc)
```

AST · строки 1240–1244

```
1242 Вызывает check(UE::Vulkan::GUseChunkedPSOCache)
1243 Возвращает VulkanPipelineCacheManagerImpl->CreatePSO(GraphicsPipelineState, bIsPrecompileJob, MoveTemp(PSOCreateFunc))
```

<a id="sym-1596942"></a>

## FVulkanChunkedPipelineCacheManager::Tick

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.cpp, строка 1246 · function

```
void FVulkanChunkedPipelineCacheManager::Tick()
```

AST · строки 1246–1254

```
1248 Если (UE::Vulkan::GUseChunkedPSOCache == 0)
1250   Завершает вызов без значения
1253 Вызывает VulkanPipelineCacheManagerImpl->Tick()
```

<a id="sym-1596943"></a>

## FVulkanChunkedPipelineCacheManager::Init

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 20 · prototype

```
void FVulkanChunkedPipelineCacheManager::Init()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596938)

<a id="sym-1596944"></a>

## FVulkanChunkedPipelineCacheManager::Shutdown

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 21 · prototype

```
void FVulkanChunkedPipelineCacheManager::Shutdown()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596939)

<a id="sym-1596945"></a>

## FVulkanChunkedPipelineCacheManager::IsEnabled

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 22 · prototype

```
bool FVulkanChunkedPipelineCacheManager::IsEnabled()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596937)

<a id="sym-1596946"></a>

## FVulkanChunkedPipelineCacheManager::Get

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 23 · prototype

```
FVulkanChunkedPipelineCacheManager & FVulkanChunkedPipelineCacheManager::Get()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596940)

<a id="sym-1596947"></a>

## FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams::FPSOCreateFuncParams

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 35 · function

```
FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams::FPSOCreateFuncParams(TPipelineState * PSOIn,VkPipelineCache DestPipelineCacheIn,FVulkanChunkedPipelineCacheManager::EPSOOperation PSOOperationIn,FRWLock & DestPipelineCacheLockIn)
```

AST · строки 35–37

```
36 Инициализирует — : PSO(PSOIn), DestPipelineCache(DestPipelineCacheIn), PSOOperation(PSOOperationIn), DestPipelineCacheLock(DestPipelineCacheLockIn)
37 Пустое тело функции.
```

<a id="sym-1596948"></a>

## FVulkanChunkedPipelineCacheManager::CreatePSO

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 49 · prototype

```
VkResult FVulkanChunkedPipelineCacheManager::CreatePSO(TPipelineState * GraphicsPipelineState,bool bIsPrecompileJob,FPSOCreateCallbackFunc<TPipelineState> PSOCreateFunc)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596941)

<a id="sym-1596949"></a>

## FVulkanChunkedPipelineCacheManager::Tick

Source/Runtime/VulkanRHI/Private/VulkanChunkedPipelineCache.h, строка 51 · prototype

```
void FVulkanChunkedPipelineCacheManager::Tick()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596942)

<a id="sym-1596950"></a>

## FVulkanCommandBuffer::FVulkanCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 23 · function

```
FVulkanCommandBuffer::FVulkanCommandBuffer(FVulkanDevice & InDevice,FVulkanCommandBufferPool & InCommandBufferPool)
```

AST · строки 23–36

```
24 Инициализирует — : Device(InDevice) , CommandBufferPool(InCommandBufferPool) , EventStream(InCommandBufferPool.GetQueue().GetProfilerQueue())
28 Объявляет — FScopeLock ScopeLock(CommandBufferPool.GetCS());
29 Вызывает AllocMemory()
31 Если (InDevice.GetOptionalExtensions().HasAnyExtendedDynamicState() || InDevice.SupportsShaderObjects())
33   Записывает в LastDynamicStateUpdate значение new FGfxPipelineDesc()
34   Вызывает FMemory::Memzero(*LastDynamicStateUpdate)
```

<a id="sym-1596951"></a>

## FVulkanCommandBuffer::AllocMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 38 · function

```
void FVulkanCommandBuffer::AllocMemory()
```

AST · строки 38–67

```
41 Вызывает check(State == EState::NotAllocated)
43 Объявляет — VkCommandBufferAllocateInfo CreateCmdBufInfo;
44 Вызывает ZeroVulkanStruct(CreateCmdBufInfo, VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO)
45 Записывает в CreateCmdBufInfo.level значение (GetCommandBufferType() == EVulkanCommandBufferType::Secondary) ? VK_COMMAND_BUFFER_LEVEL_SECONDARY : VK_COMMAND_BUFFER_LEVEL_PRIMARY
46 Записывает в CreateCmdBufInfo.commandBufferCount значение 1
47 Записывает в CreateCmdBufInfo.commandPool значение CommandBufferPool.GetHandle()
49 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkAllocateCommandBuffers(Device.GetHandle(), &CreateCmdBufInfo, &CommandBufferHandle))
51 Записывает в bNeedsFullDynamicStateUpdate значение 1
52 Записывает в bHasPipeline значение 0
53 Записывает в bHasViewport значение 0
54 Записывает в bHasScissor значение 0
55 Записывает в bHasStencilRef значение 0
56 Записывает в bHasBoundDescriptorHeap значение 0
57 Записывает в State значение EState::ReadyForBegin
59 Вызывает ResetCurrentState()
61 Вызывает INC_DWORD_STAT(STAT_VulkanNumCmdBuffers)
63 Ветка препроцессора — #if VULKAN_USE_DEBUG_NAMES
64   Объявляет — int32 ID = GNextCommandBufferID++;
65   Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_COMMAND_BUFFER, CommandBufferHandle, TEXT("FVulkanCommandBuffer %d"), ID)
```

<a id="sym-1596952"></a>

## FVulkanCommandBuffer::~FVulkanCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 69 · function

```
FVulkanCommandBuffer::~FVulkanCommandBuffer()
```

AST · строки 69–81

```
71 Если (State != EState::NotAllocated)
73   Вызывает FreeMemory()
76 Если (LastDynamicStateUpdate)
78   Операция — delete LastDynamicStateUpdate
79   Записывает в LastDynamicStateUpdate значение nullptr
```

<a id="sym-1596953"></a>

## FVulkanCommandBuffer::FreeMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 83 · function

```
void FVulkanCommandBuffer::FreeMemory()
```

AST · строки 83–93

```
86 Вызывает check(State != EState::NotAllocated)
87 Вызывает check(CommandBufferHandle != VK_NULL_HANDLE)
88 Вызывает VulkanRHI::vkFreeCommandBuffers(Device.GetHandle(), CommandBufferPool.GetHandle(), 1, &CommandBufferHandle)
89 Записывает в CommandBufferHandle значение VK_NULL_HANDLE
91 Вызывает DEC_DWORD_STAT(STAT_VulkanNumCmdBuffers)
92 Записывает в State значение EState::NotAllocated
```

<a id="sym-1596954"></a>

## FVulkanCommandBuffer::EndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 95 · function

```
void FVulkanCommandBuffer::EndRenderPass()
```

AST · строки 95–131

```
97 Вызывает checkf(IsInsideRenderPass(), TEXT("Can't EndRP as we're NOT inside one! CmdBuffer 0x%p State=%d"), CommandBufferHandle, (int32)State)
99 Если (Device.GetOptionalExtensions().HasKHRRenderPass2)
101   Объявляет — VkSubpassEndInfo SubpassEndInfo;
102   Вызывает ZeroVulkanStruct(SubpassEndInfo, VK_STRUCTURE_TYPE_SUBPASS_END_INFO)
104   Объявляет — VkRenderPassFragmentDensityMapOffsetEndInfoEXT FDMOffsetInfo;
105   Объявляет — VkOffset2D Offsets[2];
106   Если (Device.GetOptionalExtensions().HasEXTFragmentDensityMapOffset && GRHISupportsVariableRateShadingImageOffsets)
108     Записывает в Offsets[0].x значение GRHIVariableRateShadingImageOffsets[0].X
109     Записывает в Offsets[0].y значение GRHIVariableRateShadingImageOffsets[0].Y
110     Записывает в Offsets[1].x значение GRHIVariableRateShadingImageOffsets[1].X
111     Записывает в Offsets[1].y значение GRHIVariableRateShadingImageOffsets[1].Y
113     Вызывает ZeroVulkanStruct(FDMOffsetInfo, VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_OFFSET_END_INFO_EXT)
114     Записывает в FDMOffsetInfo.pFragmentDensityOffsets значение Offsets
115     Записывает в FDMOffsetInfo.fragmentDensityOffsetCount значение 2
116     Записывает в FDMOffsetInfo.pFragmentDensityOffsets значение Offsets
117     Записывает в FDMOffsetInfo.pNext значение nullptr
119     Записывает в SubpassEndInfo.pNext значение &FDMOffsetInfo
122   Вызывает VulkanRHI::vkCmdEndRenderPass2KHR(CommandBufferHandle, &SubpassEndInfo)
124 Иначе
126   Вызывает VulkanRHI::vkCmdEndRenderPass(CommandBufferHandle)
129 Записывает в State значение EState::IsInsideBegin
130 Записывает в CurrentMultiViewCount значение 0
```

<a id="sym-1596955"></a>

## FVulkanCommandBuffer::BeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 133 · function

```
void FVulkanCommandBuffer::BeginRenderPass(const FVulkanBeginRenderPassInfo & BeginRenderPassInfo,const VkClearValue * AttachmentClearValues)
```

AST · строки 133–164

```
135 Вызывает checkf(IsOutsideRenderPass(), TEXT("Can't BeginRP as already inside one! CmdBuffer 0x%p State=%d"), CommandBufferHandle, (int32)State)
137 Объявляет — const FVulkanRenderTargetLayout& Layout = BeginRenderPassInfo.RenderPass.GetLayout();
139 Объявляет — VkRenderPassBeginInfo Info;
140 Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO)
141 Записывает в Info.renderPass значение BeginRenderPassInfo.RenderPass.GetHandle()
142 Записывает в Info.framebuffer значение BeginRenderPassInfo.Framebuffer.GetHandle()
143 Записывает в Info.renderArea значение BeginRenderPassInfo.Framebuffer.GetRenderArea()
144 Записывает в Info.clearValueCount значение Layout.GetNumUsedClearValues()
145 Записывает в Info.pClearValues значение AttachmentClearValues
147 Объявляет — const VkSubpassContents SubpassContents = BeginRenderPassInfo.bIsParallelRenderPass ? VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS : VK_SUBPASS_CONTENTS_INLINE;
150 Если (Device.GetOptionalExtensions().HasKHRRenderPass2)
152   Объявляет — VkSubpassBeginInfo SubpassInfo;
153   Вызывает ZeroVulkanStruct(SubpassInfo, VK_STRUCTURE_TYPE_SUBPASS_BEGIN_INFO)
154   Записывает в SubpassInfo.contents значение SubpassContents
155   Вызывает VulkanRHI::vkCmdBeginRenderPass2KHR(CommandBufferHandle, &Info, &SubpassInfo)
157 Иначе
159   Вызывает VulkanRHI::vkCmdBeginRenderPass(CommandBufferHandle, &Info, SubpassContents)
162 Записывает в CurrentMultiViewCount значение BeginRenderPassInfo.RenderPass.GetLayout().GetMultiViewCount()
163 Записывает в State значение EState::IsInsideRenderPass
```

<a id="sym-1596956"></a>

## FVulkanCommandBuffer::BeginDynamicRendering

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 166 · function

```
void FVulkanCommandBuffer::BeginDynamicRendering(const VkRenderingInfo & RenderingInfo,FVulkanQueryPool * OptionalQueryPool)
```

AST · строки 166–185

```
168 Вызывает check(GetCommandBufferType() != EVulkanCommandBufferType::Secondary)
170 Вызывает VulkanRHI::vkCmdBeginRenderingKHR(CommandBufferHandle, &RenderingInfo)
172 Если (OptionalQueryPool)
174   Вызывает check(GetCommandBufferType() == EVulkanCommandBufferType::Parallel)
175   Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0, UINT64_MAX);
176   Объявляет — const uint32 IndexInPool = OptionalQueryPool->ReserveQuery(&Event.GPUTimestampTOP);
177   Вызывает VulkanRHI::vkCmdWriteTimestamp(GetHandle(), VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, OptionalQueryPool->GetHandle(), IndexInPool)
180 Объявляет — VkRenderingInputAttachmentIndexInfo InputAttachmentIndexInfo = GetDefaultRenderingInputAttachmentIndexInfo(RenderingInfo.colorAttachmentCount);
181 Вызывает VulkanRHI::vkCmdSetRenderingInputAttachmentIndicesKHR(CommandBufferHandle, &InputAttachmentIndexInfo)
183 Записывает в LastDynamicRenderingFlags значение RenderingInfo.flags
184 Записывает в State значение EState::IsInsideRenderPass
```

<a id="sym-1596957"></a>

## FVulkanCommandBuffer::EndDynamicRendering

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 187 · function

```
void FVulkanCommandBuffer::EndDynamicRendering(FVulkanQueryPool * OptionalQueryPool)
```

AST · строки 187–228

```
189 Вызывает check(GetCommandBufferType() != EVulkanCommandBufferType::Secondary)
191 Если (OptionalQueryPool)
193   Вызывает check(GetCommandBufferType() == EVulkanCommandBufferType::Parallel)
194   Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>(0);
195   Объявляет — const uint32 IndexInPool = OptionalQueryPool->ReserveQuery(&Event.GPUTimestampBOP);
196   Вызывает VulkanRHI::vkCmdWriteTimestamp(GetHandle(), VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, OptionalQueryPool->GetHandle(), IndexInPool)
200 Если (Device.GetOptionalExtensions().HasEXTFragmentDensityMapOffset && GRHISupportsVariableRateShadingImageOffsets)
202   Объявляет — VkRenderingEndInfoKHR SubpassEndInfo;
203   Вызывает ZeroVulkanStruct(SubpassEndInfo, VK_STRUCTURE_TYPE_RENDERING_END_INFO_KHR)
205   Объявляет — VkRenderPassFragmentDensityMapOffsetEndInfoEXT FDMOffsetInfo;
206   Объявляет — VkOffset2D Offsets[2];
208   Записывает в Offsets[0].x значение GRHIVariableRateShadingImageOffsets[0].X
209   Записывает в Offsets[0].y значение GRHIVariableRateShadingImageOffsets[0].Y
210   Записывает в Offsets[1].x значение GRHIVariableRateShadingImageOffsets[1].X
211   Записывает в Offsets[1].y значение GRHIVariableRateShadingImageOffsets[1].Y
213   Вызывает ZeroVulkanStruct(FDMOffsetInfo, VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_OFFSET_END_INFO_EXT)
214   Записывает в FDMOffsetInfo.pFragmentDensityOffsets значение Offsets
215   Записывает в FDMOffsetInfo.fragmentDensityOffsetCount значение 2
216   Записывает в FDMOffsetInfo.pFragmentDensityOffsets значение Offsets
217   Записывает в FDMOffsetInfo.pNext значение nullptr
219   Записывает в SubpassEndInfo.pNext значение &FDMOffsetInfo
220   Вызывает VulkanRHI::vkCmdEndRendering2KHR(CommandBufferHandle, &SubpassEndInfo)
222 Иначе
224   Вызывает VulkanRHI::vkCmdEndRenderingKHR(CommandBufferHandle)
227 Записывает в State значение EState::IsInsideBegin
```

<a id="sym-1596958"></a>

## FVulkanCommandBuffer::End

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 230 · function

```
void FVulkanCommandBuffer::End(FVulkanQueryPool * OptionalQueryPool)
```

AST · строки 230–250

```
232 Вызывает checkf(IsOutsideRenderPass() || (GetCommandBufferType() == EVulkanCommandBufferType::Secondary), TEXT("Can't End as we're inside a render pass! CmdBuffer 0x%p State=%d"), CommandBufferHandle, (int32)State)
236 Перебор — for (VkEvent BarrierEvent : EndedBarrierEvents)
238   Вызывает VulkanRHI::vkCmdResetEvent(GetHandle(), BarrierEvent, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT)
241 Если (OptionalQueryPool)
243   Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>(0);
244   Объявляет — const uint32 IndexInPool = OptionalQueryPool->ReserveQuery(&Event.GPUTimestampBOP);
245   Вызывает VulkanRHI::vkCmdWriteTimestamp(GetHandle(), VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, OptionalQueryPool->GetHandle(), IndexInPool)
248 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkEndCommandBuffer(GetHandle()))
249 Записывает в State значение EState::HasEnded
```

<a id="sym-1596959"></a>

## FVulkanCommandBuffer::Begin

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 252 · function

```
void FVulkanCommandBuffer::Begin(FVulkanQueryPool * OptionalQueryPool,VkRenderPass RenderPassHandle)
```

AST · строки 252–327

```
254 Объявляет — const bool bIsSecondaryCommandBuffer = GetCommandBufferType() == EVulkanCommandBufferType::Secondary;
255 Вызывает checkf(!bIsSecondaryCommandBuffer || (RenderPassHandle != VK_NULL_HANDLE), TEXT("Secondary command buffers require the render pass handle!"))
259 Объявляет — FScopeLock ScopeLock(CommandBufferPool.GetCS());
260 Если (State == EState::NeedReset)
262   Вызывает VulkanRHI::vkResetCommandBuffer(CommandBufferHandle, VK_COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT)
264 Иначе
266   Вызывает checkf(State == EState::ReadyForBegin, TEXT("Can't Begin as we're NOT ready! CmdBuffer 0x%p State=%d"), CommandBufferHandle, (int32)State)
268 Записывает в State значение (RenderPassHandle != VK_NULL_HANDLE) ? EState::IsInsideRenderPass : EState::IsInsideBegin
271 Объявляет — VkCommandBufferBeginInfo BeginInfo;
272 Вызывает ZeroVulkanStruct(BeginInfo, VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO)
273 Записывает в BeginInfo.flags значение VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT
275 Объявляет — FVulkanBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
276 Объявляет — VkCommandBufferInheritanceInfo InheritanceInfo;
277 Объявляет — VkCommandBufferInheritanceDescriptorHeapInfoEXT DescriptorHeapInfo;
278 Если (bIsSecondaryCommandBuffer)
280   Обновляет BeginInfo.flags операцией |= с VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT
281   Записывает в BeginInfo.pInheritanceInfo значение &InheritanceInfo
283   Вызывает ZeroVulkanStruct(InheritanceInfo, VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO)
284   Записывает в InheritanceInfo.renderPass значение RenderPassHandle
286   Если (BindlessDescriptorManager->UseDescriptorHeaps())
288     Записывает в DescriptorHeapInfo значение { .sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_DESCRIPTOR_HEAP_INFO_EXT, .pNext = nullptr, .pSamplerHeapBindInfo = &BindlessDescriptorManager->GetSamplerBindHeapInfo(), .pResourceHeapBindInfo = &BindlessDescriptorManager->GetResourceBindHeapInfo() }
295     Вызывает AddToPNext(InheritanceInfo, DescriptorHeapInfo)
299 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkBeginCommandBuffer(CommandBufferHandle, &BeginInfo))
301 Если (Device.SupportsBindless())
303   Если (BindlessDescriptorManager->UseDescriptorBuffers())
305     Объявляет — const VkPipelineStageFlags SupportedStages = CommandBufferPool.GetQueue().GetSupportedStageBits();
306     Вызывает BindlessDescriptorManager->BindDescriptorBuffers(CommandBufferHandle, SupportedStages)
307     Записывает в bHasBoundDescriptorHeap значение true
309   Иначе
309     Если (BindlessDescriptorManager->UseDescriptorHeaps() && !bIsSecondaryCommandBuffer)
311       Вызывает VulkanRHI::vkCmdBindSamplerHeapEXT(CommandBufferHandle, &BindlessDescriptorManager->GetSamplerBindHeapInfo())
312       Вызывает VulkanRHI::vkCmdBindResourceHeapEXT(CommandBufferHandle, &BindlessDescriptorManager->GetResourceBindHeapInfo())
313       Записывает в bHasBoundDescriptorHeap значение true
317 Если (OptionalQueryPool)
319   Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0, UINT64_MAX);
320   Объявляет — const uint32 IndexInPool = OptionalQueryPool->ReserveQuery(&Event.GPUTimestampTOP);
321   Вызывает VulkanRHI::vkCmdWriteTimestamp(GetHandle(), VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, OptionalQueryPool->GetHandle(), IndexInPool)
324 Вызывает ResetBoundShaderObject()
326 Записывает в bNeedsFullDynamicStateUpdate значение true
```

<a id="sym-1596960"></a>

## FVulkanCommandBuffer::SetUnusedGraphicsDynamicStates

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 329 · function

```
void FVulkanCommandBuffer::SetUnusedGraphicsDynamicStates()
```

AST · строки 329–350

```
333 Если (Device.SupportsShaderObjects())
335   Вызывает VulkanRHI::vkCmdSetRasterizerDiscardEnableEXT(CommandBufferHandle, false)
336   Вызывает VulkanRHI::vkCmdSetDepthClampEnableEXT(CommandBufferHandle, false)
337   Вызывает VulkanRHI::vkCmdSetAlphaToOneEnableEXT(CommandBufferHandle, false)
338   Вызывает VulkanRHI::vkCmdSetLogicOpEnableEXT(CommandBufferHandle, false)
340   Вызывает VulkanRHI::vkCmdSetPrimitiveRestartEnableEXT(CommandBufferHandle, false)
341   Вызывает VulkanRHI::vkCmdSetFrontFaceEXT(CommandBufferHandle, VK_FRONT_FACE_CLOCKWISE)
342   Вызывает VulkanRHI::vkCmdSetLineWidth(CommandBufferHandle, 1.0f)
344   Объявляет — const float blendConstants[4] = {1.0f, 1.0f, 1.0f, 1.0f};
345   Вызывает VulkanRHI::vkCmdSetBlendConstants(CommandBufferHandle, blendConstants)
347   Объявляет — const VkSampleMask SampleMask[] = { MAX_uint32, MAX_uint32 };
348   Вызывает VulkanRHI::vkCmdSetSampleMaskEXT(CommandBufferHandle, VK_SAMPLE_COUNT_64_BIT, SampleMask)
```

<a id="sym-1596961"></a>

## FVulkanCommandBuffer::ResetBoundShaderObject

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 352 · function

```
void FVulkanCommandBuffer::ResetBoundShaderObject()
```

AST · строки 352–389

```
354 Если (Device.SupportsShaderObjects())
356   Записывает в CurrentComputeShaderObject значение VK_NULL_HANDLE
359   Если (CommandBufferPool.GetQueue().GetQueueType() == EVulkanQueueType::Graphics)
361     Вызывает FMemory::Memzero(CurrentGraphicsShaderObjects)
363     Объявляет — uint32 StageCount = 0;
364     Объявляет — TStaticArray<VkShaderStageFlagBits, ShaderStage::NumGraphicsStages + 2> ShaderStages;
366     Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT
367     Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT
369     Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_VERTEX_BIT
370     Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_FRAGMENT_BIT
372     Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
373       Если (Device.GetPhysicalDeviceFeatures().Core_1_0.geometryShader)
375         Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_GEOMETRY_BIT
379     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
380       Если (Device.GetOptionalExtensions().HasEXTMeshShader)
382         Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_MESH_BIT_EXT
383         Записывает в ShaderStages[StageCount++] значение VK_SHADER_STAGE_TASK_BIT_EXT
386     Вызывает VulkanRHI::vkCmdBindShadersEXT(CommandBufferHandle, StageCount, ShaderStages.GetData(), nullptr)
```

<a id="sym-1596962"></a>

## FVulkanCommandBuffer::ResetCurrentState

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 391 · function

```
void FVulkanCommandBuffer::ResetCurrentState()
```

AST · строки 391–401

```
393 Вызывает CurrentViewports.Empty()
394 Вызывает CurrentScissors.Empty()
395 Записывает в CurrentStencilRef значение 0
397 Записывает в CurrentPipelineHandle значение VK_NULL_HANDLE
399 Вызывает CurrentPushConstants.SetNumUninitialized(FVulkanBindlessDescriptorManager::RequiredPushDataSize / sizeof(uint32))
400 Вызывает FMemory::Memset(CurrentPushConstants.GetData(), 0xFF, CurrentPushConstants.NumBytes())
```

<a id="sym-1596963"></a>

## FVulkanCommandBuffer::Reset

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 404 · function

```
void FVulkanCommandBuffer::Reset()
```

AST · строки 404–435

```
407 Перебор — for (FVulkanCommandBuffer* SecondaryCommand : ExecutedSecondaryCommandBuffers)
409   Вызывает SecondaryCommand->Reset()
411 Вызывает ExecutedSecondaryCommandBuffers.Empty()
414 Объявляет — FScopeLock ScopeLock(CommandBufferPool.GetCS());
415 Если (State == EState::Submitted)
417   Записывает в bNeedsFullDynamicStateUpdate значение true
418   Записывает в bHasPipeline значение false
419   Записывает в bHasViewport значение false
420   Записывает в bHasScissor значение false
421   Записывает в bHasStencilRef значение false
422   Записывает в bHasBoundDescriptorHeap значение false
424   Вызывает ResetCurrentState()
426   Перебор — for (VkEvent BarrierEvent : EndedBarrierEvents)
428     Вызывает Device.ReleaseBarrierEvent(BarrierEvent)
430   Вызывает EndedBarrierEvents.Reset()
433   Записывает в State значение EState::NeedReset
```

<a id="sym-1596964"></a>

## FVulkanCommandBuffer::BindPipeline

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 437 · function

```
void FVulkanCommandBuffer::BindPipeline(VkPipelineBindPoint BindPoint,VkPipeline PipelineHandle,bool bBindless)
```

AST · строки 437–470

```
439 Если (PipelineHandle != CurrentPipelineHandle)
441   Вызывает VulkanRHI::vkCmdBindPipeline(CommandBufferHandle, BindPoint, PipelineHandle)
442   Записывает в CurrentPipelineHandle значение PipelineHandle
445 Если (bBindless && Device.SupportsBindless())
447   Если (!bHasBoundDescriptorHeap)
449     Объявляет — FVulkanBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
450     Объявляет — const bool bIsSecondaryCommandBuffer = GetCommandBufferType() == EVulkanCommandBufferType::Secondary;
451     Если (BindlessDescriptorManager->UseDescriptorBuffers())
453       Объявляет — const VkPipelineStageFlags SupportedStages = CommandBufferPool.GetQueue().GetSupportedStageBits();
454       Вызывает BindlessDescriptorManager->BindDescriptorBuffers(CommandBufferHandle, SupportedStages)
455       Записывает в bHasBoundDescriptorHeap значение true
457     Иначе
457       Если (BindlessDescriptorManager->UseDescriptorHeaps() && !bIsSecondaryCommandBuffer)
459         Вызывает VulkanRHI::vkCmdBindSamplerHeapEXT(CommandBufferHandle, &BindlessDescriptorManager->GetSamplerBindHeapInfo())
460         Вызывает VulkanRHI::vkCmdBindResourceHeapEXT(CommandBufferHandle, &BindlessDescriptorManager->GetResourceBindHeapInfo())
461         Записывает в bHasBoundDescriptorHeap значение true
465 Иначе
468   Записывает в bHasBoundDescriptorHeap значение false
```

<a id="sym-1596965"></a>

## FVulkanCommandBuffer::BindGraphicsShaderObjects

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 472 · function

```
void FVulkanCommandBuffer::BindGraphicsShaderObjects(TArrayView<FVulkanShader * > VulkanShaders)
```

AST · строки 472–523

```
474 Вызывает check(VulkanShaders.Num() == ShaderStage::NumGraphicsStages)
475 Объявляет — VkShaderStageFlagBits ShaderStages[ShaderStage::NumGraphicsStages];
476 Объявляет — VkShaderEXT ShaderObjectHandles[ShaderStage::NumGraphicsStages] = { VK_NULL_HANDLE };
478 Объявляет — uint32 ChangeCount = 0;
479 Объявляет — auto AddStage = [this, &ChangeCount, &ShaderStages, &ShaderObjectHandles, &VulkanShaders](ShaderStage::EStage Stage, VkShaderStageFlagBits StageFlag) { FVulkanShader* VulkanShader = VulkanShaders[Stage]; if (VulkanShader) { VulkanShader->WaitForAsyncCompile(); ShaderObjectHandles[ChangeCount] = VulkanShader->GetShaderObject(); } else { ShaderObjectHandles[ChangeCount] = VK_NULL_HANDLE; } if (CurrentGraphicsShaderObjects[Stage] != ShaderObjectHandles[ChangeCount]) { ShaderStages[ChangeCount] = StageFlag; CurrentGraphicsShaderObjects[Stage] = ShaderObjectHandles[ChangeCount]; ChangeCount++; } };
501 Вызывает AddStage(ShaderStage::Vertex, VK_SHADER_STAGE_VERTEX_BIT)
502 Вызывает AddStage(ShaderStage::Pixel, VK_SHADER_STAGE_FRAGMENT_BIT)
504 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
505   Если (Device.GetPhysicalDeviceFeatures().Core_1_0.geometryShader)
507     Вызывает AddStage(ShaderStage::Geometry, VK_SHADER_STAGE_GEOMETRY_BIT)
511 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
512   Если (Device.GetOptionalExtensions().HasEXTMeshShader)
514     Вызывает AddStage(ShaderStage::Mesh, VK_SHADER_STAGE_MESH_BIT_EXT)
515     Вызывает AddStage(ShaderStage::Task, VK_SHADER_STAGE_TASK_BIT_EXT)
519 Если (ChangeCount > 0)
521   Вызывает VulkanRHI::vkCmdBindShadersEXT(CommandBufferHandle, ChangeCount, ShaderStages, ShaderObjectHandles)
```

<a id="sym-1596966"></a>

## FVulkanCommandBuffer::BindGraphicsShaderObjects::__anone8a927800102

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 480 · function

```
FVulkanCommandBuffer::BindGraphicsShaderObjects::__anone8a927800102(ShaderStage::EStage Stage, VkShaderStageFlagBits StageFlag)
```

Лямбда AST · строки 480–499

```
479 Захват лямбды — [this, &ChangeCount, &ShaderStages, &ShaderObjectHandles, &VulkanShaders]
482 Объявляет — FVulkanShader* VulkanShader = VulkanShaders[Stage];
483 Если (VulkanShader)
485   Вызывает VulkanShader->WaitForAsyncCompile()
486   Записывает в ShaderObjectHandles[ChangeCount] значение VulkanShader->GetShaderObject()
488 Иначе
490   Записывает в ShaderObjectHandles[ChangeCount] значение VK_NULL_HANDLE
493 Если (CurrentGraphicsShaderObjects[Stage] != ShaderObjectHandles[ChangeCount])
495   Записывает в ShaderStages[ChangeCount] значение StageFlag
496   Записывает в CurrentGraphicsShaderObjects[Stage] значение ShaderObjectHandles[ChangeCount]
497   Операция — ChangeCount++
```

<a id="sym-1596967"></a>

## FVulkanCommandBuffer::BindComputeShaderObject

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 525 · function

```
void FVulkanCommandBuffer::BindComputeShaderObject(FVulkanShader * VulkanShader)
```

AST · строки 525–539

```
527 Вызывает check(VulkanShader)
528 Вызывает VulkanShader->WaitForAsyncCompile()
530 Объявляет — static const VkShaderStageFlagBits ShaderStage = VK_SHADER_STAGE_COMPUTE_BIT;
531 Объявляет — const VkShaderEXT ShaderObjectHandle = VulkanShader->GetShaderObject();
532 Вызывает check(ShaderObjectHandle)
534 Если (CurrentComputeShaderObject != ShaderObjectHandle)
536   Вызывает VulkanRHI::vkCmdBindShadersEXT(CommandBufferHandle, 1, &ShaderStage, &ShaderObjectHandle)
537   Записывает в CurrentComputeShaderObject значение ShaderObjectHandle
```

<a id="sym-1596968"></a>

## FVulkanCommandBuffer::SetSubmitted

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 541 · function

```
void FVulkanCommandBuffer::SetSubmitted()
```

AST · строки 541–551

```
543 Перебор — for (FVulkanCommandBuffer* SecondaryCommand : ExecutedSecondaryCommandBuffers)
545   Вызывает SecondaryCommand->SetSubmitted()
548 Объявляет — FScopeLock Lock(CommandBufferPool.GetCS());
549 Записывает в State значение FVulkanCommandBuffer::EState::Submitted
550 Записывает в SubmittedTime значение FPlatformTime::Seconds()
```

<a id="sym-1596969"></a>

## FVulkanCommandBuffer::BeginSplitBarrier

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 553 · function

```
void FVulkanCommandBuffer::BeginSplitBarrier(VkEvent BarrierEvent,const VkDependencyInfo & DependencyInfo)
```

AST · строки 553–556

```
555 Вызывает VulkanRHI::vkCmdSetEvent2KHR(GetHandle(), BarrierEvent, &DependencyInfo)
```

<a id="sym-1596970"></a>

## FVulkanCommandBuffer::EndSplitBarrier

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 558 · function

```
void FVulkanCommandBuffer::EndSplitBarrier(VkEvent BarrierEvent,const VkDependencyInfo & DependencyInfo)
```

AST · строки 558–562

```
560 Вызывает VulkanRHI::vkCmdWaitEvents2KHR(GetHandle(), 1, &BarrierEvent, &DependencyInfo)
561 Вызывает EndedBarrierEvents.Add(BarrierEvent)
```

<a id="sym-1596971"></a>

## FVulkanCommandBuffer::SetStaticUniformBufferPushConstants

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 564 · function

```
void FVulkanCommandBuffer::SetStaticUniformBufferPushConstants(TConstArrayView<uint32> StaticUniformBuffers)
```

AST · строки 564–620

```
566 Вызывает check(StaticUniformBuffers.Num() <= FRHIShaderBindingLayout::MaxUniformBufferEntries)
567 Если (StaticUniformBuffers.IsEmpty())
569   Завершает вызов без значения
573 Объявляет — int32 StartIndex = 0;
574 Цикл — for (; StartIndex < StaticUniformBuffers.Num(); ++StartIndex)
576   Если (CurrentPushConstants[StartIndex] != StaticUniformBuffers[StartIndex])
578     Выходит из ближайшего цикла или switch — break;
581 Объявляет — int32 EndIndex = StaticUniformBuffers.Num() - 1;
582 Цикл — for (; EndIndex >= 0; --EndIndex)
584   Если (CurrentPushConstants[EndIndex] != StaticUniformBuffers[EndIndex])
586     Выходит из ближайшего цикла или switch — break;
590 Если (StartIndex <= EndIndex)
592   Вызывает FMemory::Memcpy(CurrentPushConstants.GetData(), StaticUniformBuffers.GetData(), StaticUniformBuffers.NumBytes())
594   Объявляет — const uint32 NumBytes = (EndIndex - StartIndex + 1) * sizeof(uint32);
595   Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
597     Объявляет — const VkPushDataInfoEXT PushDataInfo = { .sType = VK_STRUCTURE_TYPE_PUSH_DATA_INFO_EXT, .pNext = nullptr, .offset = StartIndex * sizeof(uint32), .data = { .address = &CurrentPushConstants[StartIndex], .size = NumBytes } };
606     Вызывает VulkanRHI::vkCmdPushDataEXT(CommandBufferHandle, &PushDataInfo)
608   Иначе
610     Вызывает VulkanRHI::vkCmdPushConstants( CommandBufferHandle, Device.GetBindlessDescriptorManager()->GetPipelineLayout(), VK_SHADER_STAGE_ALL, StartIndex * sizeof(uint32), NumBytes, &CurrentPushConstants[StartIndex] )
```

<a id="sym-1596972"></a>

## FVulkanCommandBuffer::SetBindingPushConstants

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 622 · function

```
void FVulkanCommandBuffer::SetBindingPushConstants(EShaderFrequency Frequency,uint64 GlobalsAddressOrFirstBinding,TConstArrayView<uint32> Bindings)
```

AST · строки 622–660

```
624 Вызывает checkf(Device.GetBindlessDescriptorManager()->UseDescriptorHeaps(), TEXT("Push constant bindings are only used by descriptor buffers"))
625 Вызывает check(Bindings.Num() <= VulkanBindless::MaxUniformBuffersPerStage-1)
627 Объявляет — const uint32 ByteOffset = FVulkanBindlessDescriptorManager::GetBindingPushDataOffset(Frequency, 0);
628 Объявляет — const uint32 StartIndex = ByteOffset / sizeof(uint32);
629 Если (GlobalsAddressOrFirstBinding != MAX_uint64)
631   Вызывает FMemory::Memcpy(&CurrentPushConstants[StartIndex], &GlobalsAddressOrFirstBinding, sizeof(GlobalsAddressOrFirstBinding))
634 Объявляет — uint32 NumExtraValues = Bindings.Num();
635 Если (Bindings.Num())
638   Объявляет — const uint32 FirstExtraIndex = StartIndex + 2u;
639   Цикл — for (; NumExtraValues > 0u; --NumExtraValues)
641     Если (CurrentPushConstants[FirstExtraIndex + NumExtraValues - 1u] != Bindings[NumExtraValues - 1u])
643       Выходит из ближайшего цикла или switch — break;
647   Вызывает FMemory::Memcpy(&CurrentPushConstants[FirstExtraIndex], Bindings.GetData(), Bindings.NumBytes())
650 Объявляет — const VkPushDataInfoEXT PushDataInfo = { .sType = VK_STRUCTURE_TYPE_PUSH_DATA_INFO_EXT, .pNext = nullptr, .offset = ByteOffset, .data = { .address = &CurrentPushConstants[StartIndex], .size = (2u + NumExtraValues) * sizeof(uint32) } };
659 Вызывает VulkanRHI::vkCmdPushDataEXT(CommandBufferHandle, &PushDataInfo)
```

<a id="sym-1596973"></a>

## FVulkanCommandBufferPool::FVulkanCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 665 · function

```
FVulkanCommandBufferPool::FVulkanCommandBufferPool(FVulkanDevice & InDevice,FVulkanQueue & InQueue,EVulkanCommandBufferType InCommandBufferType)
```

AST · строки 665–675

```
666 Инициализирует — : Device(InDevice) , Queue(InQueue) , CommandBufferType(InCommandBufferType)
670 Объявляет — VkCommandPoolCreateInfo CmdPoolInfo;
671 Вызывает ZeroVulkanStruct(CmdPoolInfo, VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO)
672 Записывает в CmdPoolInfo.queueFamilyIndex значение InQueue.GetFamilyIndex()
673 Записывает в CmdPoolInfo.flags значение VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT
674 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateCommandPool(Device.GetHandle(), &CmdPoolInfo, VULKAN_CPU_ALLOCATOR, &Handle))
```

<a id="sym-1596974"></a>

## FVulkanCommandBufferPool::~FVulkanCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 677 · function

```
FVulkanCommandBufferPool::~FVulkanCommandBufferPool()
```

AST · строки 677–693

```
679 Цикл — for (int32 Index = 0; Index < CmdBuffers.Num(); ++Index)
681   Объявляет — FVulkanCommandBuffer* CmdBuffer = CmdBuffers[Index];
682   Операция — delete CmdBuffer
685 Цикл — for (int32 Index = 0; Index < FreeCmdBuffers.Num(); ++Index)
687   Объявляет — FVulkanCommandBuffer* CmdBuffer = FreeCmdBuffers[Index];
688   Операция — delete CmdBuffer
691 Вызывает VulkanRHI::vkDestroyCommandPool(Device.GetHandle(), Handle, VULKAN_CPU_ALLOCATOR)
692 Записывает в Handle значение VK_NULL_HANDLE
```

<a id="sym-1596975"></a>

## FVulkanCommandBufferPool::FreeUnusedCmdBuffers

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 695 · function

```
void FVulkanCommandBufferPool::FreeUnusedCmdBuffers(FVulkanQueue * InQueue,bool bTrimMemory)
```

AST · строки 695–720

```
697 Ветка препроцессора — #if VULKAN_DELETE_STALE_CMDBUFFERS
698   Объявляет — FScopeLock ScopeLock(&CS);
700   Если (bTrimMemory)
702     Вызывает VulkanRHI::vkTrimCommandPool(Device.GetHandle(), Handle, 0)
703     Завершает вызов без значения
706   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
708   Цикл — for (int32 Index = CmdBuffers.Num() - 1; Index >= 0; --Index)
710     Объявляет — FVulkanCommandBuffer* CmdBuffer = CmdBuffers[Index];
711     Если ((CmdBuffer->State == FVulkanCommandBuffer::EState::ReadyForBegin || CmdBuffer->State == FVulkanCommandBuffer::EState::NeedReset) && ((CurrentTime - CmdBuffer->SubmittedTime) > CMD_BUFFER_TIME_TO_WAIT_BEFORE_DELETING))
714       Вызывает CmdBuffer->FreeMemory()
715       Вызывает CmdBuffers.RemoveAtSwap(Index, EAllowShrinking::No)
716       Вызывает FreeCmdBuffers.Add(CmdBuffer)
```

<a id="sym-1596976"></a>

## FVulkanCommandBufferPool::Create

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.cpp, строка 722 · function

```
FVulkanCommandBuffer * FVulkanCommandBufferPool::Create()
```

AST · строки 722–738

```
725 Если (FreeCmdBuffers.Num())
727   Объявляет — FVulkanCommandBuffer* CmdBuffer = FreeCmdBuffers[0];
728   Вызывает FreeCmdBuffers.RemoveAtSwap(0)
729   Вызывает CmdBuffer->AllocMemory()
730   Вызывает CmdBuffers.Add(CmdBuffer)
731   Возвращает CmdBuffer
734 Объявляет — FVulkanCommandBuffer* CmdBuffer = new FVulkanCommandBuffer(Device, *this);
735 Вызывает CmdBuffers.Add(CmdBuffer)
736 Вызывает check(CmdBuffer)
737 Возвращает CmdBuffer
```

<a id="sym-1596977"></a>

## FVulkanCommandBuffer::FVulkanCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 49 · prototype

```
FVulkanCommandBuffer::FVulkanCommandBuffer(FVulkanDevice & InDevice,FVulkanCommandBufferPool & InCommandBufferPool)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596950)

<a id="sym-1596978"></a>

## FVulkanCommandBuffer::~FVulkanCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 50 · prototype

```
FVulkanCommandBuffer::~FVulkanCommandBuffer()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596952)

<a id="sym-1596979"></a>

## FVulkanCommandBuffer::IsInsideRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 53 · function

```
bool FVulkanCommandBuffer::IsInsideRenderPass() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::IsInsideRenderPass.

AST · строки 53–56

```
55 Возвращает State == EState::IsInsideRenderPass
```

<a id="sym-1596980"></a>

## FVulkanCommandBuffer::IsOutsideRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 58 · function

```
bool FVulkanCommandBuffer::IsOutsideRenderPass() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::IsInsideBegin.

AST · строки 58–61

```
60 Возвращает State == EState::IsInsideBegin
```

<a id="sym-1596981"></a>

## FVulkanCommandBuffer::HasBegun

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 63 · function

```
bool FVulkanCommandBuffer::HasBegun() const
```

AST · строки 63–66

```
65 Возвращает State == EState::IsInsideBegin || State == EState::IsInsideRenderPass
```

<a id="sym-1596982"></a>

## FVulkanCommandBuffer::HasEnded

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 68 · function

```
bool FVulkanCommandBuffer::HasEnded() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::HasEnded.

AST · строки 68–71

```
70 Возвращает State == EState::HasEnded
```

<a id="sym-1596983"></a>

## FVulkanCommandBuffer::IsSubmitted

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 73 · function

```
bool FVulkanCommandBuffer::IsSubmitted() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Submitted.

AST · строки 73–76

```
75 Возвращает State == EState::Submitted
```

<a id="sym-1596984"></a>

## FVulkanCommandBuffer::IsAllocated

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 78 · function

```
bool FVulkanCommandBuffer::IsAllocated() const
```

Результат определяет оператор != для левого операнда State и правого операнда EState::NotAllocated.

AST · строки 78–81

```
80 Возвращает State != EState::NotAllocated
```

<a id="sym-1596985"></a>

## FVulkanCommandBuffer::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 83 · function

```
VkCommandBuffer FVulkanCommandBuffer::GetHandle() const
```

AST · строки 83–86

```
85 Возвращает CommandBufferHandle
```

<a id="sym-1596986"></a>

## FVulkanCommandBuffer::GetCommandBufferType

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 88 · prototype

```
EVulkanCommandBufferType FVulkanCommandBuffer::GetCommandBufferType() const
```

[Разбор связанной реализации](symbols-1598.md#sym-1597017)

<a id="sym-1596987"></a>

## FVulkanCommandBuffer::SetSubmitted

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 90 · prototype

```
void FVulkanCommandBuffer::SetSubmitted()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596968)

<a id="sym-1596988"></a>

## FVulkanCommandBuffer::Begin

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 92 · prototype

```
void FVulkanCommandBuffer::Begin(FVulkanQueryPool * OptionalQueryPool,VkRenderPass RenderPassHandle)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596959)

<a id="sym-1596989"></a>

## FVulkanCommandBuffer::End

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 93 · prototype

```
void FVulkanCommandBuffer::End(FVulkanQueryPool * OptionalQueryPool)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596958)

<a id="sym-1596990"></a>

## FVulkanCommandBuffer::BeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 126 · prototype

```
void FVulkanCommandBuffer::BeginRenderPass(const FVulkanBeginRenderPassInfo & BeginRenderPassInfo,const VkClearValue * AttachmentClearValues)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596955)

Комментарий исходника

```
You never want to call Begin/EndRenderPass directly as it will mess up the layout manager.
```

<a id="sym-1596991"></a>

## FVulkanCommandBuffer::EndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 127 · prototype

```
void FVulkanCommandBuffer::EndRenderPass()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596954)

<a id="sym-1596992"></a>

## FVulkanCommandBuffer::BeginDynamicRendering

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 130 · prototype

```
void FVulkanCommandBuffer::BeginDynamicRendering(const VkRenderingInfo & RenderingInfo,FVulkanQueryPool * OptionalQueryPool)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596956)

Комментарий исходника

```
Begin/End calls for when using VK_KHR_dynamic_rendering
```

<a id="sym-1596993"></a>

## FVulkanCommandBuffer::EndDynamicRendering

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 131 · prototype

```
void FVulkanCommandBuffer::EndDynamicRendering(FVulkanQueryPool * OptionalQueryPool)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596957)

<a id="sym-1596994"></a>

## FVulkanCommandBuffer::BeginSplitBarrier

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 137 · prototype

```
void FVulkanCommandBuffer::BeginSplitBarrier(VkEvent BarrierEvent,const VkDependencyInfo & DependencyInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596969)

Комментарий исходника

```
Split barriers
```

<a id="sym-1596995"></a>

## FVulkanCommandBuffer::EndSplitBarrier

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 138 · prototype

```
void FVulkanCommandBuffer::EndSplitBarrier(VkEvent BarrierEvent,const VkDependencyInfo & DependencyInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596970)

<a id="sym-1596996"></a>

## FVulkanCommandBuffer::EmplaceProfilerEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 141 · function

```
TEventType & FVulkanCommandBuffer::EmplaceProfilerEvent(TArgs &&...Args)
```

Границы Ctags · строки 141–152

```
143 Объявляет — TEventType& Data = EventStream.Emplace<TEventType>(Forward<TArgs>(Args)...);
145 Если (std::is_same_v<UE::RHI::GPUProfiler::FEvent::FBeginWork, TEventType>)
148   Вызывает BeginEvents.Add(&Data)
151 Возвращает Data
```

<a id="sym-1596997"></a>

## FVulkanCommandBuffer::FlushProfilerEvents

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 154 · function

```
void FVulkanCommandBuffer::FlushProfilerEvents(UE::RHI::GPUProfiler::FEventStream & Destination,uint64 CPUTimestamp)
```

AST · строки 154–164

```
156 Перебор — for (UE::RHI::GPUProfiler::FEvent::FBeginWork* BeginEvent : BeginEvents)
158   Вызывает checkSlow((BeginEvent->CPUTimestamp == 0) && (BeginEvent->GPUTimestampTOP == UINT64_MAX))
159   Записывает в BeginEvent->CPUTimestamp значение CPUTimestamp
161 Вызывает BeginEvents.Reset()
163 Вызывает Destination.Append(MoveTemp(EventStream))
```

<a id="sym-1596998"></a>

## FVulkanCommandBuffer::SetUnusedGraphicsDynamicStates

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 169 · prototype

```
void FVulkanCommandBuffer::SetUnusedGraphicsDynamicStates()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596960)

<a id="sym-1596999"></a>

## FVulkanCommandBuffer::BindPipeline

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 171 · prototype

```
void FVulkanCommandBuffer::BindPipeline(VkPipelineBindPoint BindPoint,VkPipeline PipelineHandle,bool bBindless)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596964)

<a id="sym-1597000"></a>

## FVulkanCommandBuffer::BindGraphicsShaderObjects

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 172 · prototype

```
void FVulkanCommandBuffer::BindGraphicsShaderObjects(TArrayView<FVulkanShader * > VulkanShaders)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596965)

