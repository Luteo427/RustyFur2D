# Записи 691001–692000

[По модулям](README.md) · [Предыдущий том](symbols-0691.md) · [Следующий том](symbols-0693.md)

<a id="sym-691001"></a>

## Metasound::TVariableNode::TVariableNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 506 · function

```
Metasound::TVariableNode::TVariableNode(const FVertexName & InNodeName,const FGuid & InInstanceID,FLiteral && InLiteral)
```

AST · строки 506–509

```
507 Инициализирует — : TVariableNode(MoveTemp(InLiteral), FNodeData{InNodeName, InInstanceID, DeclareVertexInterface()}, MakeShared<const FNodeClassMetadata>(CreateNodeClassMetadata()))
508 Пустое тело функции.
```

<a id="sym-691002"></a>

## Metasound::TVariableNode::TVariableNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 511 · function

```
Metasound::TVariableNode::TVariableNode(FLiteral InLiteral,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 511–515

```
512 Инициализирует — : FBasicNode(MoveTemp(InNodeData), MoveTemp(InClassMetadata)) , Factory(MakeShared<FFactory>(MoveTemp(InLiteral)))
514 Пустое тело функции.
```

<a id="sym-691003"></a>

## Metasound::TVariableNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 517 · function

```
FNodeClassMetadata Metasound::TVariableNode::CreateNodeClassMetadata()
```

AST · строки 517–535

```
519 Объявляет — FNodeClassMetadata Info;
521 Записывает в Info.ClassName значение VariableNames::GetVariableNodeClassName<DataType>()
522 Записывает в Info.MajorVersion значение 1
523 Записывает в Info.MinorVersion значение 0
525 Ветка препроцессора — #if WITH_EDITOR
526   Записывает в Info.DisplayStyle.bShowName значение false
527   Записывает в Info.Description значение LOCTEXT("Metasound_InitVariableNodeDescription", "Initialize a variable of a MetaSound graph.")
528   Записывает в Info.CategoryHierarchy значение { LOCTEXT("Metasound_VariableCategory", "Variable") }
530 Записывает в Info.Author значение PluginAuthor
531 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
532 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
534 Возвращает Info
```

<a id="sym-691004"></a>

## Metasound::TVariableNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 538 · function

```
TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::TVariableNode::GetDefaultOperatorFactory() const
```

AST · строки 538–541

```
540 Возвращает Factory
```

<a id="sym-691005"></a>

## Metasound::VertexPrivate::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 82 · function

```
bool Metasound::VertexPrivate::operator ==(const FVertexKey & InLHS,const FVertexKey & InRHS)
```

AST · строки 82–85

```
84 Возвращает (InLHS.Name == InRHS.Name) && (InLHS.Direction == InRHS.Direction)
```

<a id="sym-691006"></a>

## Metasound::VertexPrivate::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 87 · function

```
bool Metasound::VertexPrivate::operator <(const FVertexKey & InLHS,const FVertexKey & InRHS)
```

AST · строки 87–94

```
89 Если (InLHS.Name == InRHS.Name)
91   Возвращает InLHS.Direction < InRHS.Direction
93 Возвращает InLHS.Name.FastLess(InRHS.Name)
```

<a id="sym-691007"></a>

## Metasound::VertexPrivate::TEqualVertexName::TEqualVertexName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 103 · function

```
Metasound::VertexPrivate::TEqualVertexName::TEqualVertexName(const FVertexName & InName)
```

AST · строки 103–106

```
104 Инициализирует — : NameRef(InName)
105 Пустое тело функции.
```

<a id="sym-691008"></a>

## Metasound::VertexPrivate::TEqualVertexName::operator ()

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 108 · function

```
bool Metasound::VertexPrivate::TEqualVertexName::operator ()(const VertexType & InOther) const
```

Результат определяет оператор == для левого операнда InOther.VertexName и правого операнда NameRef.

AST · строки 108–111

```
110 Возвращает InOther.VertexName == NameRef
```

<a id="sym-691009"></a>

## Metasound::VertexPrivate::TNumOfTypeInPack::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 119 · function

```
uint32 Metasound::VertexPrivate::TNumOfTypeInPack::Get()
```

AST · строки 119–123

```
121 Объявляет — constexpr uint32 Num = ((std::is_base_of_v<T, Ts> ? 1 : 0) + ...);
122 Возвращает Num
```

<a id="sym-691010"></a>

## Metasound::FDataVertex::FDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 172 · prototype

```
Metasound::FDataVertex::FDataVertex()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691011"></a>

## Metasound::FDataVertex::FDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 181 · function

```
Metasound::FDataVertex::FDataVertex(const FVertexName & InVertexName,const FName & InDataTypeName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

AST · строки 181–189

```
182 Инициализирует — : VertexName(InVertexName) , DataTypeName(InDataTypeName) #if WITH_EDITORONLY_DATA , Metadata(InMetadata) #endif // WITH_EDITORONLY_DATA , AccessType(InAccessType)
188 Пустое тело функции.
```

<a id="sym-691012"></a>

## Metasound::FDataVertex::~FDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 192 · prototype

```
Metasound::FDataVertex::~FDataVertex()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691013"></a>

## Metasound::FInputDataVertex::FInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 214 · prototype

```
Metasound::FInputDataVertex::FInputDataVertex()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691014"></a>

## Metasound::FInputDataVertex::FInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 217 · function

```
Metasound::FInputDataVertex::FInputDataVertex(const FVertexName & InVertexName,const FName & InDataTypeName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType=EVertexAccessType::Reference)
```

AST · строки 217–221

```
218 Инициализирует — : FDataVertex(InVertexName, InDataTypeName, InMetadata, InAccessType) , Literal(FLiteral::FNone{})
220 Пустое тело функции.
```

<a id="sym-691015"></a>

## Metasound::FInputDataVertex::FInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 225 · function

```
Metasound::FInputDataVertex::FInputDataVertex(const FVertexName & InVertexName,const FName & InDataTypeName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType,const LiteralValueType & InLiteralValue)
```

AST · строки 225–229

```
226 Инициализирует — : FDataVertex(InVertexName, InDataTypeName, InMetadata, InAccessType) , Literal(InLiteralValue)
228 Пустое тело функции.
```

<a id="sym-691016"></a>

## Metasound::FInputDataVertex::FInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 231 · function

```
Metasound::FInputDataVertex::FInputDataVertex(const FVertexName & InVertexName,const FName & InDataTypeName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType,const FLiteral & InLiteral)
```

AST · строки 231–235

```
232 Инициализирует — : FDataVertex(InVertexName, InDataTypeName, InMetadata, InAccessType) , Literal(InLiteral)
234 Пустое тело функции.
```

<a id="sym-691017"></a>

## Metasound::FInputDataVertex::GetDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 238 · function

```
FLiteral Metasound::FInputDataVertex::GetDefaultLiteral() const
```

AST · строки 238–241

```
240 Возвращает Literal
```

<a id="sym-691018"></a>

## Metasound::FInputDataVertex::SetDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 244 · function

```
void Metasound::FInputDataVertex::SetDefaultLiteral(const FLiteral & InLiteral)
```

Выполняет присваивание Literal из InLiteral. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в Literal значение InLiteral
```

<a id="sym-691019"></a>

## Metasound::TInputDataVertex::TInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 263 · prototype

```
Metasound::TInputDataVertex::TInputDataVertex()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691020"></a>

## Metasound::TInputDataVertex::TInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 266 · function

```
FORCENOINLINE Metasound::TInputDataVertex::TInputDataVertex(const FVertexName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 266–269

```
268 Пустое тело функции.
```

<a id="sym-691021"></a>

## Metasound::TInputDataVertex::TInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 272 · function

```
FORCENOINLINE Metasound::TInputDataVertex::TInputDataVertex(const FLazyName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 272–275

```
274 Пустое тело функции.
```

<a id="sym-691022"></a>

## Metasound::TInputDataVertex::TInputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 278 · function

```
FORCENOINLINE Metasound::TInputDataVertex::TInputDataVertex(const char * InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 278–281

```
280 Пустое тело функции.
```

<a id="sym-691023"></a>

## Metasound::TInputConstructorVertex::TInputConstructorVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 290 · prototype

```
Metasound::TInputConstructorVertex::TInputConstructorVertex()
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691024"></a>

## Metasound::TInputConstructorVertex::TInputConstructorVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 293 · function

```
Metasound::TInputConstructorVertex::TInputConstructorVertex(const FVertexName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

AST · строки 293–296

```
294 Инициализирует — : FInputDataVertex(InVertexName, GetMetasoundDataTypeName<DataType>(), InMetadata, EVertexAccessType::Value, Forward<ArgTypes>(Args)...)
295 Пустое тело функции.
```

<a id="sym-691025"></a>

## Metasound::TOutputDataVertex::TOutputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 319 · prototype

```
Metasound::TOutputDataVertex::TOutputDataVertex()
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691026"></a>

## Metasound::TOutputDataVertex::TOutputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 322 · function

```
FORCENOINLINE Metasound::TOutputDataVertex::TOutputDataVertex(const FVertexName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 322–325

```
324 Пустое тело функции.
```

<a id="sym-691027"></a>

## Metasound::TOutputDataVertex::TOutputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 328 · function

```
FORCENOINLINE Metasound::TOutputDataVertex::TOutputDataVertex(const FLazyName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 328–331

```
330 Пустое тело функции.
```

<a id="sym-691028"></a>

## Metasound::TOutputDataVertex::TOutputDataVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 334 · function

```
FORCENOINLINE Metasound::TOutputDataVertex::TOutputDataVertex(const char * InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 334–337

```
336 Пустое тело функции.
```

<a id="sym-691029"></a>

## Metasound::TOutputConstructorVertex::TOutputConstructorVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 348 · prototype

```
Metasound::TOutputConstructorVertex::TOutputConstructorVertex()
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691030"></a>

## Metasound::TOutputConstructorVertex::TOutputConstructorVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 351 · function

```
Metasound::TOutputConstructorVertex::TOutputConstructorVertex(const FVertexName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

AST · строки 351–354

```
352 Инициализирует — : FOutputDataVertex(InVertexName, GetMetasoundDataTypeName<DataType>(), InMetadata, EVertexAccessType::Value, Forward<ArgTypes>(Args)...)
353 Пустое тело функции.
```

<a id="sym-691031"></a>

## Metasound::FEnvironmentVertex::FEnvironmentVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 370 · function

```
Metasound::FEnvironmentVertex::FEnvironmentVertex(const FVertexName & InVertexName,const FText & InDescription)
```

AST · строки 370–376

```
371 Инициализирует — : VertexName(InVertexName) #if WITH_EDITORONLY_DATA , Description(InDescription)
375 Пустое тело функции.
```

<a id="sym-691032"></a>

## Metasound::FEnvironmentVertex::~FEnvironmentVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 378 · prototype

```
Metasound::FEnvironmentVertex::~FEnvironmentVertex()
```

Явное объявление · строки 378–378

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691033"></a>

## Metasound::TVertexInterfaceImpl::AddOrUpdateVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 401 · function

```
void Metasound::TVertexInterfaceImpl::AddOrUpdateVertex(VertexType && InVertex)
```

AST · строки 401–411

```
403 Если (VertexType* Vertex = Find(InVertex.VertexName))
405   Записывает в *Vertex значение MoveTemp(InVertex)
407 Иначе
409   Вызывает Vertices.Add(MoveTemp(InVertex))
```

<a id="sym-691034"></a>

## Metasound::TVertexInterfaceImpl::TVertexInterfaceImpl

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 416 · prototype

```
Metasound::TVertexInterfaceImpl::TVertexInterfaceImpl()
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691035"></a>

## Metasound::TVertexInterfaceImpl::TVertexInterfaceImpl

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 419 · function

```
Metasound::TVertexInterfaceImpl::TVertexInterfaceImpl(TArray<VertexType> InVertices)
```

AST · строки 419–422

```
420 Инициализирует — : Vertices(MoveTemp(InVertices))
421 Пустое тело функции.
```

<a id="sym-691036"></a>

## Metasound::TVertexInterfaceImpl::TVertexInterfaceImpl

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 429 · function

```
Metasound::TVertexInterfaceImpl::TVertexInterfaceImpl(VertexTypes &&...InVertices)
```

AST · строки 429–441

```
431 Операция — static_assert( (std::is_constructible_v<VertexType, VertexTypes&&> && ...), "Vertex types must be move constructible from the base type");
437 Вызывает Vertices.Reserve(sizeof...(VertexTypes))
440 Операция — (AddOrUpdateVertex(Forward<VertexTypes>(InVertices)), ...)
```

<a id="sym-691037"></a>

## Metasound::TVertexInterfaceImpl::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 444 · function

```
void Metasound::TVertexInterfaceImpl::Add(const VertexType & InVertex)
```

AST · строки 444–447

```
446 Вызывает AddOrUpdateVertex(VertexType(InVertex))
```

<a id="sym-691038"></a>

## Metasound::TVertexInterfaceImpl::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 449 · function

```
void Metasound::TVertexInterfaceImpl::Add(VertexType && InVertex)
```

AST · строки 449–452

```
451 Вызывает AddOrUpdateVertex(MoveTemp(InVertex))
```

<a id="sym-691039"></a>

## Metasound::TVertexInterfaceImpl::Append

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 454 · function

```
void Metasound::TVertexInterfaceImpl::Append(TArrayView<const VertexType> InVertices)
```

AST · строки 454–460

```
456 Перебор — for (const VertexType& Vertex : InVertices)
458   Вызывает Add(Vertex)
```

<a id="sym-691040"></a>

## Metasound::TVertexInterfaceImpl::Remove

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 463 · function

```
bool Metasound::TVertexInterfaceImpl::Remove(const FVertexName & InKey)
```

AST · строки 463–467

```
465 Объявляет — int32 NumRemoved = Vertices.RemoveAll(FEqualVertexName(InKey));
466 Возвращает (NumRemoved > 0)
```

<a id="sym-691041"></a>

## Metasound::TVertexInterfaceImpl::Contains

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 470 · function

```
bool Metasound::TVertexInterfaceImpl::Contains(const FVertexName & InKey) const
```

AST · строки 470–473

```
472 Возвращает Vertices.ContainsByPredicate(FEqualVertexName(InKey))
```

<a id="sym-691042"></a>

## Metasound::TVertexInterfaceImpl::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 476 · function

```
VertexType * Metasound::TVertexInterfaceImpl::Find(const FVertexName & InKey)
```

AST · строки 476–479

```
478 Возвращает Vertices.FindByPredicate(FEqualVertexName(InKey))
```

<a id="sym-691043"></a>

## Metasound::TVertexInterfaceImpl::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 482 · function

```
const VertexType * Metasound::TVertexInterfaceImpl::Find(const FVertexName & InKey) const
```

AST · строки 482–485

```
484 Возвращает Vertices.FindByPredicate(FEqualVertexName(InKey))
```

<a id="sym-691044"></a>

## Metasound::TVertexInterfaceImpl::GetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 493 · function

```
int32 Metasound::TVertexInterfaceImpl::GetSortOrderIndex(const FVertexName & InKey) const
```

AST · строки 493–496

```
495 Возвращает Vertices.IndexOfByPredicate(FEqualVertexName(InKey))
```

<a id="sym-691045"></a>

## Metasound::TVertexInterfaceImpl::operator []

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 499 · function

```
const VertexType & Metasound::TVertexInterfaceImpl::operator [](const FVertexName & InName) const
```

Границы Ctags · строки 499–504

```
501 Объявляет — const VertexType* Vertex = Find(InName);
502 Вызывает checkf(nullptr != Vertex, TEXT("Vertex with name '%s' does not exist"), *InName.ToString())
503 Возвращает *Vertex
```

<a id="sym-691046"></a>

## Metasound::TVertexInterfaceImpl::begin

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 507 · function

```
RangedForConstIteratorType Metasound::TVertexInterfaceImpl::begin() const
```

Возвращает результат Vertices.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает Vertices.begin()
```

<a id="sym-691047"></a>

## Metasound::TVertexInterfaceImpl::end

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 513 · function

```
RangedForConstIteratorType Metasound::TVertexInterfaceImpl::end() const
```

Возвращает результат Vertices.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает Vertices.end()
```

<a id="sym-691048"></a>

## Metasound::TVertexInterfaceImpl::Num

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 519 · function

```
int32 Metasound::TVertexInterfaceImpl::Num() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает Vertices.Num()
```

<a id="sym-691049"></a>

## Metasound::TVertexInterfaceImpl::At

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 525 · function

```
const VertexType & Metasound::TVertexInterfaceImpl::At(int32 InIndex) const
```

Возвращает результат индексирования Vertices значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 525–528

```
527 Возвращает Vertices[InIndex]
```

<a id="sym-691050"></a>

## Metasound::TVertexInterfaceImpl::At

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 531 · function

```
VertexType & Metasound::TVertexInterfaceImpl::At(int32 InIndex)
```

Возвращает результат индексирования Vertices значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 531–534

```
533 Возвращает Vertices[InIndex]
```

<a id="sym-691051"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 537 · function

```
bool Metasound::operator ==(const TVertexInterfaceImpl<VertexType> & InLHS,const TVertexInterfaceImpl<VertexType> & InRHS)
```

Результат определяет оператор == для левого операнда InLHS.Vertices и правого операнда InRHS.Vertices.

AST · строки 537–540

```
539 Возвращает InLHS.Vertices == InRHS.Vertices
```

<a id="sym-691052"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 543 · function

```
bool Metasound::operator !=(const TVertexInterfaceImpl<VertexType> & InLHS,const TVertexInterfaceImpl<VertexType> & InRHS)
```

AST · строки 543–546

```
545 Возвращает !(InLHS == InRHS)
```

<a id="sym-691053"></a>

## Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::FInputVertexInterfaceDeclarationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 588 · prototype

```
UE_API Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::FInputVertexInterfaceDeclarationBuilder(TArray<FInputDataVertex> & OutVertices)
```

[Разбор связанной реализации](symbols-0691.md#sym-690085)

<a id="sym-691054"></a>

## Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::Build

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 591 · function

```
void Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::Build(ArgTypes &&...InArgs)
```

AST · строки 591–604

```
594 Объявляет — constexpr uint32 NumVertices = TNumOfTypeInPack<FInputDataVertex>::Get<ArgTypes...>();
595 Если (NumVertices > 0)
597   Вызывает Vertices.Reserve(NumVertices)
603 Операция — (Add(Forward<ArgTypes>(InArgs)), ...)
```

<a id="sym-691055"></a>

## Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 608 · prototype

```
UE_API void Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::Add(FInputDataVertex && InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690086)

<a id="sym-691056"></a>

## Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::FOutputVertexInterfaceDeclarationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 617 · prototype

```
UE_API Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::FOutputVertexInterfaceDeclarationBuilder(TArray<FOutputDataVertex> & OutVertices)
```

[Разбор связанной реализации](symbols-0691.md#sym-690087)

<a id="sym-691057"></a>

## Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::Build

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 620 · function

```
void Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::Build(ArgTypes &&...InArgs)
```

AST · строки 620–633

```
623 Объявляет — constexpr uint32 NumVertices = TNumOfTypeInPack<FOutputDataVertex>::Get<ArgTypes...>();
624 Если (NumVertices > 0)
626   Вызывает Vertices.Reserve(NumVertices)
632 Операция — (Add(Forward<ArgTypes>(InArgs)), ...)
```

<a id="sym-691058"></a>

## Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 637 · prototype

```
UE_API void Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::Add(FOutputDataVertex && InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690088)

<a id="sym-691059"></a>

## Metasound::VertexPrivate::FEnvironmentDeclarationBuilder::FEnvironmentDeclarationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 646 · prototype

```
UE_API Metasound::VertexPrivate::FEnvironmentDeclarationBuilder::FEnvironmentDeclarationBuilder(TArray<FEnvironmentVertex> & OutVertices)
```

[Разбор связанной реализации](symbols-0691.md#sym-690089)

<a id="sym-691060"></a>

## Metasound::VertexPrivate::FEnvironmentDeclarationBuilder::Build

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 649 · function

```
void Metasound::VertexPrivate::FEnvironmentDeclarationBuilder::Build(ArgTypes &&...InArgs)
```

AST · строки 649–660

```
652 Объявляет — constexpr uint32 NumVertices = TNumOfTypeInPack<FEnvironmentVertex>::Get<ArgTypes...>();
653 Если (NumVertices > 0)
655   Вызывает Vertices.Reserve(NumVertices)
659 Операция — (Vertices.Emplace(MoveTemp(InArgs)), ...)
```

<a id="sym-691061"></a>

## Metasound::FInputVertexInterface::FInputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 671 · prototype

```
UE_API Metasound::FInputVertexInterface::FInputVertexInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690129)

<a id="sym-691062"></a>

## Metasound::FInputVertexInterface::FInputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 686 · function

```
Metasound::FInputVertexInterface::FInputVertexInterface(ArgTypes &&...InArgs)
```

AST · строки 686–690

```
688 Объявляет — VertexPrivate::FInputVertexInterfaceDeclarationBuilder InterfaceBuilder(Vertices);
689 Вызывает InterfaceBuilder.Build(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-691063"></a>

## Metasound::FInputVertexInterface::FInputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 692 · prototype

```
UE_API Metasound::FInputVertexInterface::FInputVertexInterface(TArray<FInputDataVertex> InVertices,TArray<VertexPrivate::FSubInterfaceLayout> InSubInterfaces={})
```

[Разбор связанной реализации](symbols-0691.md#sym-690130)

<a id="sym-691064"></a>

## Metasound::FInputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 695 · prototype

```
UE_API void Metasound::FInputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TConstArrayView<FInputDataVertex>)> Callable) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690131)

Комментарий исходника

```
Iterate through all repetitions of a sub interface.
```

<a id="sym-691065"></a>

## Metasound::FInputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 697 · prototype

```
UE_API void Metasound::FInputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TArrayView<FInputDataVertex>)> Callable)
```

[Разбор связанной реализации](symbols-0691.md#sym-690132)

Комментарий исходника

```
Iterate through all repetitions of a sub interface.
```

<a id="sym-691066"></a>

## Metasound::FInputVertexInterface::GetSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 698 · prototype

```
UE_API TConstArrayView<VertexPrivate::FSubInterfaceLayout> Metasound::FInputVertexInterface::GetSubInterfaces(const VertexPrivate::FPrivateAccessTag & InTag) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690133)

<a id="sym-691067"></a>

## Metasound::FInputVertexInterface::FindSubInterfaceLayout

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 702 · prototype

```
UE_API const VertexPrivate::FSubInterfaceLayout * Metasound::FInputVertexInterface::FindSubInterfaceLayout(const FName & InName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690134)

<a id="sym-691068"></a>

## Metasound::FOutputVertexInterface::FOutputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 711 · prototype

```
UE_API Metasound::FOutputVertexInterface::FOutputVertexInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690135)

<a id="sym-691069"></a>

## Metasound::FOutputVertexInterface::FOutputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 726 · function

```
Metasound::FOutputVertexInterface::FOutputVertexInterface(ArgTypes &&...InArgs)
```

AST · строки 726–731

```
727 Инициализирует — : FOutputVertexInterface()
729 Объявляет — VertexPrivate::FOutputVertexInterfaceDeclarationBuilder InterfaceBuilder(Vertices);
730 Вызывает InterfaceBuilder.Build(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-691070"></a>

## Metasound::FOutputVertexInterface::FOutputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 733 · prototype

```
UE_API Metasound::FOutputVertexInterface::FOutputVertexInterface(TArray<FOutputDataVertex> InVertices,TArray<VertexPrivate::FSubInterfaceLayout> InSubInterfaces={})
```

[Разбор связанной реализации](symbols-0691.md#sym-690136)

<a id="sym-691071"></a>

## Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 736 · prototype

```
UE_API void Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TConstArrayView<FOutputDataVertex>)> Callable) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690137)

Комментарий исходника

```
Iterate through all repetitions of a sub interface.
```

<a id="sym-691072"></a>

## Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 738 · prototype

```
UE_API void Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TArrayView<FOutputDataVertex>)> Callable)
```

[Разбор связанной реализации](symbols-0691.md#sym-690138)

Комментарий исходника

```
Iterate through all repetitions of a sub interface.
```

<a id="sym-691073"></a>

## Metasound::FOutputVertexInterface::GetSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 740 · prototype

```
UE_API TConstArrayView<VertexPrivate::FSubInterfaceLayout> Metasound::FOutputVertexInterface::GetSubInterfaces(const VertexPrivate::FPrivateAccessTag & InTag) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690139)

<a id="sym-691074"></a>

## Metasound::FOutputVertexInterface::FindSubInterfaceLayout

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 746 · prototype

```
UE_API const VertexPrivate::FSubInterfaceLayout * Metasound::FOutputVertexInterface::FindSubInterfaceLayout(const FName & InName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690140)

<a id="sym-691075"></a>

## Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 755 · prototype

```
Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface()
```

Явное объявление · строки 755–755

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691076"></a>

## Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 758 · function

```
Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface(ArgTypes &&...InArgs)
```

AST · строки 758–762

```
760 Объявляет — VertexPrivate::FEnvironmentDeclarationBuilder InterfaceBuilder(Vertices);
761 Вызывает InterfaceBuilder.Build(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-691077"></a>

## Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 764 · prototype

```
UE_API Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface(TArray<FEnvironmentVertex> InVertices)
```

[Разбор связанной реализации](symbols-0691.md#sym-690141)

<a id="sym-691078"></a>

## Metasound::FVertexInterface::FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 775 · prototype

```
UE_API Metasound::FVertexInterface::FVertexInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690142)

Комментарий исходника

```
Default constructor.
```

<a id="sym-691079"></a>

## Metasound::FVertexInterface::FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 778 · prototype

```
UE_API Metasound::FVertexInterface::FVertexInterface(const FInputVertexInterface & InInputs,const FOutputVertexInterface & InOutputs)
```

[Разбор связанной реализации](symbols-0691.md#sym-690143)

Комментарий исходника

```
Construct with an input and output interface.
```

<a id="sym-691080"></a>

## Metasound::FVertexInterface::FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 781 · prototype

```
UE_API Metasound::FVertexInterface::FVertexInterface(FInputVertexInterface InInputs,FOutputVertexInterface InOutputs,FEnvironmentVertexInterface InEnvironmentVariables)
```

[Разбор связанной реализации](symbols-0691.md#sym-690144)

Комментарий исходника

```
Construct with input, output and environment interface.
```

<a id="sym-691081"></a>

## Metasound::FVertexInterface::~FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 784 · prototype

```
UE_API Metasound::FVertexInterface::~FVertexInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690145)

Комментарий исходника

```
Destructor.
```

<a id="sym-691082"></a>

## Metasound::FVertexInterface::GetInputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 787 · prototype

```
UE_API const FInputVertexInterface & Metasound::FVertexInterface::GetInputInterface() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690146)

Комментарий исходника

```
Return the input interface.
```

<a id="sym-691083"></a>

## Metasound::FVertexInterface::GetInputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 790 · prototype

```
UE_API FInputVertexInterface & Metasound::FVertexInterface::GetInputInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690147)

Комментарий исходника

```
Return the input interface.
```

<a id="sym-691084"></a>

## Metasound::FVertexInterface::GetInputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 793 · prototype

```
UE_API const FInputDataVertex & Metasound::FVertexInterface::GetInputVertex(const FVertexName & InKey) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690148)

Комментарий исходника

```
Return an input vertex.
```

<a id="sym-691085"></a>

## Metasound::FVertexInterface::ContainsInputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 796 · prototype

```
UE_API bool Metasound::FVertexInterface::ContainsInputVertex(const FVertexName & InKey) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690149)

Комментарий исходника

```
Returns true if an input vertex with the given key exists.
```

<a id="sym-691086"></a>

## Metasound::FVertexInterface::GetOutputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 799 · prototype

```
UE_API const FOutputVertexInterface & Metasound::FVertexInterface::GetOutputInterface() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690150)

Комментарий исходника

```
Return the output interface.
```

<a id="sym-691087"></a>

## Metasound::FVertexInterface::GetOutputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 802 · prototype

```
UE_API FOutputVertexInterface & Metasound::FVertexInterface::GetOutputInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690151)

Комментарий исходника

```
Return the output interface.
```

<a id="sym-691088"></a>

## Metasound::FVertexInterface::GetOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 805 · prototype

```
UE_API const FOutputDataVertex & Metasound::FVertexInterface::GetOutputVertex(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690152)

Комментарий исходника

```
Return an output vertex.
```

<a id="sym-691089"></a>

## Metasound::FVertexInterface::ContainsOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 808 · prototype

```
UE_API bool Metasound::FVertexInterface::ContainsOutputVertex(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690153)

Комментарий исходника

```
Returns true if an output vertex with the given name exists.
```

<a id="sym-691090"></a>

## Metasound::FVertexInterface::GetEnvironmentInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 811 · prototype

```
UE_API const FEnvironmentVertexInterface & Metasound::FVertexInterface::GetEnvironmentInterface() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690154)

Комментарий исходника

```
Return the output interface.
```

<a id="sym-691091"></a>

## Metasound::FVertexInterface::GetEnvironmentInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 814 · prototype

```
UE_API FEnvironmentVertexInterface & Metasound::FVertexInterface::GetEnvironmentInterface()
```

[Разбор связанной реализации](symbols-0691.md#sym-690155)

Комментарий исходника

```
Return the output interface.
```

<a id="sym-691092"></a>

## Metasound::FVertexInterface::GetEnvironmentVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 817 · prototype

```
UE_API const FEnvironmentVertex & Metasound::FVertexInterface::GetEnvironmentVertex(const FVertexName & InKey) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690156)

Комментарий исходника

```
Return an output vertex.
```

<a id="sym-691093"></a>

## Metasound::FVertexInterface::ContainsEnvironmentVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 820 · prototype

```
UE_API bool Metasound::FVertexInterface::ContainsEnvironmentVertex(const FVertexName & InKey) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690157)

Комментарий исходника

```
Returns true if an output vertex with the given key exists.
```

<a id="sym-691094"></a>

## Metasound::FVariantVertex::FVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 858 · prototype

```
UE_API Metasound::FVariantVertex::FVariantVertex(const FVertexName & InVertexName,const FVertexName & InVariantName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0691.md#sym-690123)

Комментарий исходника

```
Derived classes using this constructor must remember to initialize the DataTypeNames array
```

<a id="sym-691095"></a>

## Metasound::FVariantVertex::FVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 862 · prototype

```
UE_API Metasound::FVariantVertex::FVariantVertex(const FVertexName & InVertexName,const FName & InVariantName,const TArray<FName> & InDataTypeNames,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0691.md#sym-690124)

<a id="sym-691096"></a>

## Metasound::FInputVariantVertex::FInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 890 · prototype

```
UE_API Metasound::FInputVariantVertex::FInputVariantVertex(const FVertexName & InVertexName,const FName & InVariantName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0691.md#sym-690125)

Комментарий исходника

```
Derived classes using this constructor must remember to initialize the DataTypeNames array and Literals array.
```

<a id="sym-691097"></a>

## Metasound::FInputVariantVertex::FInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 893 · prototype

```
UE_API Metasound::FInputVariantVertex::FInputVariantVertex(const FVertexName & InVertexName,const FName & InVariantName,const TArray<FName> & InDataTypeNames,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType,const TArray<FLiteral> & InLiterals)
```

[Разбор связанной реализации](symbols-0691.md#sym-690126)

<a id="sym-691098"></a>

## Metasound::VertexPrivate::BuildArrayOfTypeNames

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 918 · function

```
void Metasound::VertexPrivate::BuildArrayOfTypeNames(TArray<FName> & InOutArray)
```

AST · строки 918–924

```
920 Вызывает checkf(InOutArray.Num() == 0, TEXT("Initial array must be empty"))
922 Вызывает InOutArray.Reserve(sizeof...(DataTypes))
923 Операция — ( InOutArray.Add(GetMetasoundDataTypeName<DataTypes>()), ... )
```

<a id="sym-691099"></a>

## Metasound::VertexPrivate::BuildArrayOfLiterals

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 927 · function

```
void Metasound::VertexPrivate::BuildArrayOfLiterals(int32 InNumDataTypes,TArray<FLiteral> & InOutArray,ArgTypes &&...Args)
```

AST · строки 927–944

```
929 Объявляет — constexpr int32 NumArgs = sizeof...(ArgTypes);
931 Вызывает checkf(InOutArray.Num() == 0, TEXT("Initial array must be empty"))
932 Вызывает checkf(InNumDataTypes >= NumArgs, TEXT("The number of default arguments (%d) must be less than or equal to the number of data types (%d)"), NumArgs, InNumDataTypes)
935 Вызывает InOutArray.Reserve(InNumDataTypes)
936 Операция — ( InOutArray.Add(FLiteral{Args}), ... )
939 Объявляет — int32 NumRemaining = InNumDataTypes - NumArgs;
940 Если (NumRemaining > 0)
942   Вызывает InOutArray.AddDefaulted(NumRemaining)
```

<a id="sym-691100"></a>

## Metasound::TInputVariantVertex::TInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 959 · prototype

```
Metasound::TInputVariantVertex::TInputVariantVertex()
```

Явное объявление · строки 959–959

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691101"></a>

## Metasound::TInputVariantVertex::TInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 962 · function

```
FORCENOINLINE Metasound::TInputVariantVertex::TInputVariantVertex(const FVertexName & InVertexName,const FVertexName & InVariantName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 962–970

```
965 Объявляет — using namespace VertexPrivate;
967 Объявляет — constexpr int32 NumDataTypes = sizeof...(DataTypes);
968 Вызывает BuildArrayOfTypeNames<DataTypes...>(DataTypeNames)
969 Вызывает BuildArrayOfLiterals(NumDataTypes, Literals, Forward<ArgTypes>(Args)...)
```

<a id="sym-691102"></a>

## Metasound::TInputVariantVertex::TInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 974 · function

```
FORCENOINLINE Metasound::TInputVariantVertex::TInputVariantVertex(const FVertexName & InVertexName,const FDataVertexMetadata & InMetadata,ArgTypes &&...Args)
```

Границы Ctags · строки 974–977

```
976 Пустое тело функции.
```

<a id="sym-691103"></a>

## Metasound::TOutputVariantVertex::TOutputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 992 · prototype

```
Metasound::TOutputVariantVertex::TOutputVariantVertex()
```

Явное объявление · строки 992–992

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691104"></a>

## Metasound::TOutputVariantVertex::TOutputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 994 · function

```
FORCENOINLINE Metasound::TOutputVariantVertex::TOutputVariantVertex(const FVertexName & InVertexName,const FVertexName & InVariantName,const FDataVertexMetadata & InMetadata)
```

Границы Ctags · строки 994–1001

```
997 Объявляет — using namespace VertexPrivate;
999 Объявляет — constexpr int32 NumDataTypes = sizeof...(DataTypes);
1000 Вызывает BuildArrayOfTypeNames<DataTypes...>(DataTypeNames)
```

<a id="sym-691105"></a>

## Metasound::TOutputVariantVertex::TOutputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1004 · function

```
FORCENOINLINE Metasound::TOutputVariantVertex::TOutputVariantVertex(const FVertexName & InVertexName,const FDataVertexMetadata & InMetadata)
```

AST · строки 1004–1007

```
1006 Пустое тело функции.
```

<a id="sym-691106"></a>

## Metasound::VertexPrivate::FVariantSchema::FromClassInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1043 · prototype

```
UE_API FVariantSchema Metasound::VertexPrivate::FVariantSchema::FromClassInterfaceData(const VertexPrivate::FClassInterfaceData & InClassInterfaceData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690127)

<a id="sym-691107"></a>

## Metasound::VertexPrivate::FSubInterfaceSchema::FromClassInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1053 · prototype

```
UE_API FSubInterfaceSchema Metasound::VertexPrivate::FSubInterfaceSchema::FromClassInterfaceData(const VertexPrivate::FClassInterfaceData & InClassInterfaceData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690128)

<a id="sym-691108"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Build

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1077 · function

```
FClassInterfaceDataBuilder & Metasound::VertexPrivate::FClassInterfaceDataBuilder::Build(Args &&...InArgs)
```

Границы Ctags · строки 1077–1081

```
1079 Операция — (this->Add(&InArgs), ...)
1080 Возвращает *this
```

<a id="sym-691109"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::GetClassInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1083 · prototype

```
UE_API const FClassInterfaceData & Metasound::VertexPrivate::FClassInterfaceDataBuilder::GetClassInterfaceData() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690173)

<a id="sym-691110"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1086 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FInputDataVertex * InInputVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690174)

<a id="sym-691111"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1087 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FOutputDataVertex * InOutputVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690175)

<a id="sym-691112"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1088 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FEnvironmentVertex * InEnvironmentVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690176)

<a id="sym-691113"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1090 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FSubInterfaceDescription * InSubInterfaceDescription)
```

[Разбор связанной реализации](symbols-0691.md#sym-690178)

<a id="sym-691114"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1091 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FSubInterface * InSubInterface)
```

[Разбор связанной реализации](symbols-0691.md#sym-690177)

<a id="sym-691115"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1092 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FInputVariantVertex * InInputVariantVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690179)

<a id="sym-691116"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1093 · prototype

```
UE_API void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FOutputVariantVertex * InOutputVariantVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690180)

<a id="sym-691117"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::ContainsAnySubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1095 · prototype

```
bool Metasound::VertexPrivate::FClassInterfaceDataBuilder::ContainsAnySubInterfaces() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690184)

<a id="sym-691118"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::AddSubInterfaceVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1096 · prototype

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::AddSubInterfaceVertices(const FName & InSubInterfaceName,const FClassInterfaceData & InSubInterfaceData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690181)

<a id="sym-691119"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::MergeSubInterfaceVariantData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1097 · prototype

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::MergeSubInterfaceVariantData(const FClassInterfaceData & InSubInterfaceData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690182)

<a id="sym-691120"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::FindOrAddVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1099 · prototype

```
uint8 Metasound::VertexPrivate::FClassInterfaceDataBuilder::FindOrAddVariant(const FVariantVertex & InVariantVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690183)

<a id="sym-691121"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::IndexOfVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1100 · prototype

```
int32 Metasound::VertexPrivate::FClassInterfaceDataBuilder::IndexOfVariant(const FName & InName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690185)

<a id="sym-691122"></a>

## Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1109 · prototype

```
Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface()
```

Явное объявление · строки 1109–1109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691123"></a>

## Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1110 · prototype

```
Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface(const FBuildableInterface &)
```

Явное объявление · строки 1110–1110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691124"></a>

## Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1111 · prototype

```
Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface(FBuildableInterface &&)
```

Явное объявление · строки 1111–1111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691125"></a>

## Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1114 · function

```
Metasound::VertexPrivate::FBuildableInterface::FBuildableInterface(FirstArgType && InFirstArg,AdditionalArgTypes &&...InAdditionalArgs)
```

AST · строки 1114–1117

```
1116 Вызывает Builder.Build(Forward<FirstArgType>(InFirstArg), Forward<AdditionalArgTypes>(InAdditionalArgs)...)
```

<a id="sym-691126"></a>

## Metasound::VertexPrivate::FBuildableInterface::GetClassInterfaceDataBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1120 · prototype

```
UE_INTERNAL UE_API const FClassInterfaceDataBuilder & Metasound::VertexPrivate::FBuildableInterface::GetClassInterfaceDataBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-691127"></a>

## Metasound::FSubInterface::FSubInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1132 · function

```
Metasound::FSubInterface::FSubInterface(FLazyName InName,ArgTypes &&...InArgs)
```

AST · строки 1132–1136

```
1133 Инициализирует — : FBuildableInterface(Forward<ArgTypes>(InArgs)...) , SubInterfaceName(InName)
1135 Пустое тело функции.
```

<a id="sym-691128"></a>

## Metasound::FSubInterface::GetName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1138 · prototype

```
UE_API const FName Metasound::FSubInterface::GetName() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690122)

<a id="sym-691129"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1153 · prototype

```
Metasound::FClassInterface::FClassInterface()
```

Явное объявление · строки 1153–1153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691130"></a>

## Metasound::FClassInterface::~FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1154 · prototype

```
Metasound::FClassInterface::~FClassInterface()
```

Явное объявление · строки 1154–1154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691131"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1157 · prototype

```
UE_API Metasound::FClassInterface::FClassInterface(const FClassInterface & Other)
```

[Разбор связанной реализации](symbols-0691.md#sym-690161)

Комментарий исходника

```
Copy constructor (deep-copies schema data).
```

<a id="sym-691132"></a>

## Metasound::FClassInterface::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1160 · prototype

```
UE_API FClassInterface & Metasound::FClassInterface::operator =(const FClassInterface & Other)
```

[Разбор связанной реализации](symbols-0691.md#sym-690162)

Комментарий исходника

```
Copy assignment (deep-copies schema data).
```

<a id="sym-691133"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1163 · prototype

```
Metasound::FClassInterface::FClassInterface(FClassInterface &&)
```

Явное объявление · строки 1163–1163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691134"></a>

## Metasound::FClassInterface::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1166 · prototype

```
FClassInterface & Metasound::FClassInterface::operator =(FClassInterface &&)
```

Явное объявление · строки 1166–1166

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-691135"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1170 · prototype

```
UE_API Metasound::FClassInterface::FClassInterface(const FVertexInterface & InVertexInterface)
```

[Разбор связанной реализации](symbols-0691.md#sym-690160)

Комментарий исходника

```
Construct from a FVertexInterface. The resulting FClassInterface has
no sub-interfaces or variants — it simply wraps the flat vertex lists.
```

<a id="sym-691136"></a>

## Metasound::FClassInterface::operator FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1174 · prototype

```
UE_API Metasound::FClassInterface::operator FVertexInterface() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690163)

Комментарий исходника

```
Conversion to FVertexInterface. Returns the default-configured
interface (no sub-interface or variant configurations).
```

<a id="sym-691137"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1177 · prototype

```
UE_INTERNAL UE_API Metasound::FClassInterface::FClassInterface(const VertexPrivate::FClassInterfaceData & InClassInterfaceData)
```

Реализация для этой записи пока не установлена.

<a id="sym-691138"></a>

## Metasound::FClassInterface::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1180 · prototype

```
UE_API FVertexInterface Metasound::FClassInterface::CreateVertexInterface() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690164)

Комментарий исходника

```
Create a FVertexInterface with default configuration (no sub-interface or variant overrides).
```

<a id="sym-691139"></a>

## Metasound::FClassInterface::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1183 · prototype

```
UE_API FVertexInterface Metasound::FClassInterface::CreateVertexInterface(const TMap<FName,uint32> & InSubInterfaceCounts,const TMap<FName,FName> & InVariantSelections) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690166)

Комментарий исходника

```
Create a FVertexInterface with the given configuration.
```

<a id="sym-691140"></a>

## Metasound::FClassInterface::GetSubInterfaceDescriptions

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1186 · prototype

```
UE_API TConstArrayView<FSubInterfaceDescription> Metasound::FClassInterface::GetSubInterfaceDescriptions() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690167)

Комментарий исходника

```
Return any sub interfaces on this class interface.
```

<a id="sym-691141"></a>

## Metasound::FClassInterface::GetVariantDescriptions

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1189 · prototype

```
UE_API TConstArrayView<FVariantDescription> Metasound::FClassInterface::GetVariantDescriptions() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690168)

Комментарий исходника

```
Return any variants on this class interface.
```

<a id="sym-691142"></a>

## Metasound::FClassInterface::FindVariantDescriptionForInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1193 · prototype

```
UE_API const FVariantDescription * Metasound::FClassInterface::FindVariantDescriptionForInput(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690169)

Комментарий исходника

```
Return a variant description for a given input vertex if the vertex
is associated with a variant.
```

<a id="sym-691143"></a>

## Metasound::FClassInterface::FindVariantDescriptionForOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1197 · prototype

```
UE_API const FVariantDescription * Metasound::FClassInterface::FindVariantDescriptionForOutput(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690170)

Комментарий исходника

```
Return a variant description for a given output vertex if the vertex
is associated with a variant.
```

<a id="sym-691144"></a>

## Metasound::FClassInterface::ContainsSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1200 · function

```
bool Metasound::FClassInterface::ContainsSubInterfaces() const
```

AST · строки 1200–1200

```
1200 Возвращает SubInterfaceSchema && !SubInterfaceSchema->SubInterfaces.IsEmpty()
```

<a id="sym-691145"></a>

## Metasound::FClassInterface::ContainsVariants

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1203 · function

```
bool Metasound::FClassInterface::ContainsVariants() const
```

AST · строки 1203–1203

```
1203 Возвращает VariantSchema && !VariantSchema->Variants.IsEmpty()
```

<a id="sym-691146"></a>

## Metasound::CreateClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1231 · function

```
FClassInterface Metasound::CreateClassInterface(ArgTypes &&...InArgs)
```

AST · строки 1231–1234

```
1233 Возвращает FClassInterface{VertexPrivate::FClassInterfaceDataBuilder().Build(Forward<ArgTypes>(InArgs)...).GetClassInterfaceData()}
```

<a id="sym-691147"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertex.h, строка 1248 · prototype

```
FString LexToString(Metasound::EVertexAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0691.md#sym-690187)

Комментарий исходника

```
Convert EVertexAccessType to string
```

<a id="sym-691148"></a>

## Metasound::VertexDataPrivate::CheckAccessTypeCompatibility

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 32 · prototype

```
void Metasound::VertexDataPrivate::CheckAccessTypeCompatibility(const FDataVertex & InDataVertex,const FAnyDataReference & InDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690188)

<a id="sym-691149"></a>

## Metasound::VertexDataPrivate::DataReferenceAccessTypeToVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 37 · prototype

```
EVertexAccessType Metasound::VertexDataPrivate::DataReferenceAccessTypeToVertexAccessType(EDataReferenceAccessType InReferenceAccessType)
```

[Разбор связанной реализации](symbols-0691.md#sym-690189)

<a id="sym-691150"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 100 · function

```
Type Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral(const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 100–103

```
102 Возвращает TDataTypeLiteralFactory<Type>::CreateExplicitArgs(InSettings, InLiteral)
```

<a id="sym-691151"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 106 · function

```
Type Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs(ArgTypes &&...Args)
```

AST · строки 106–109

```
108 Возвращает Type(Forward<ArgTypes>(Args)...)
```

<a id="sym-691152"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 115 · function

```
TDataReadReference<DataType> Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral(const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 115–118

```
117 Возвращает TDataReadReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, InLiteral)
```

<a id="sym-691153"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 121 · function

```
TDataReadReference<DataType> Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs(ArgTypes &&...Args)
```

AST · строки 121–124

```
123 Возвращает TDataReadReference<DataType>::CreateNew(Forward<ArgTypes>(Args)...)
```

<a id="sym-691154"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 130 · function

```
TDataWriteReference<DataType> Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral(const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 130–133

```
132 Возвращает TDataWriteReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, InLiteral)
```

<a id="sym-691155"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 136 · function

```
TDataWriteReference<DataType> Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs(ArgTypes &&...Args)
```

AST · строки 136–139

```
138 Возвращает TDataWriteReference<DataType>::CreateNew(Forward<ArgTypes>(Args)...)
```

<a id="sym-691156"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 145 · function

```
TDataValueReference<DataType> Metasound::VertexDataPrivate::TFactoryFacade::CreateWithLiteral(const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 145–148

```
147 Возвращает TDataValueReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, InLiteral)
```

<a id="sym-691157"></a>

## Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 151 · function

```
TDataValueReference<DataType> Metasound::VertexDataPrivate::TFactoryFacade::CreateWithArgs(ArgTypes &&...Args)
```

AST · строки 151–154

```
153 Возвращает TDataValueReference<DataType>::CreateNew(Forward<ArgTypes>(Args)...)
```

<a id="sym-691158"></a>

## Metasound::VertexDataPrivate::TTriggerDeprecatedBindAPIWarning::Trigger

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 166 · function

```
void Metasound::VertexDataPrivate::TTriggerDeprecatedBindAPIWarning::Trigger()
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-691159"></a>

## Metasound::VertexDataPrivate::FInputBinding::FInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 176 · prototype

```
UE_API Metasound::VertexDataPrivate::FInputBinding::FInputBinding(FInputDataVertex && InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690190)

<a id="sym-691160"></a>

## Metasound::VertexDataPrivate::FInputBinding::FInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 177 · prototype

```
UE_API Metasound::VertexDataPrivate::FInputBinding::FInputBinding(const FInputDataVertex & InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690191)

<a id="sym-691161"></a>

## Metasound::VertexDataPrivate::FInputBinding::FInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 178 · prototype

```
UE_API Metasound::VertexDataPrivate::FInputBinding::FInputBinding(const FVertexName & InVertexName,FAnyDataReference && InReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690192)

<a id="sym-691162"></a>

## Metasound::VertexDataPrivate::FInputBinding::BindRead

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 181 · function

```
void Metasound::VertexDataPrivate::FInputBinding::BindRead(DataReferenceType & InOutDataReference)
```

AST · строки 181–191

```
183 Если (Data.IsSet())
185   Записывает в InOutDataReference значение Data->GetAs<DataReferenceType>()
187 Иначе
189   Вызывает Set(TDataReadReference<TGetReferenceDataType<DataReferenceType>>(InOutDataReference))
```

<a id="sym-691163"></a>

## Metasound::VertexDataPrivate::FInputBinding::BindWrite

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 194 · function

```
void Metasound::VertexDataPrivate::FInputBinding::BindWrite(TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 194–204

```
196 Если (Data.IsSet())
198   Записывает в InOutDataReference значение Data->GetDataWriteReference<DataType>()
200 Иначе
202   Вызывает Set(InOutDataReference)
```

<a id="sym-691164"></a>

## Metasound::VertexDataPrivate::FInputBinding::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 207 · function

```
void Metasound::VertexDataPrivate::FInputBinding::Bind(DataReferenceType & InOutDataReference)
```

AST · строки 207–234

```
209 Если (std::is_const_v<DataReferenceType>)
220   Вызывает TTriggerDeprecatedBindAPIWarning<DataReferenceType>::Trigger()
221   Вызывает Bind(const_cast<std::remove_const_t<DataReferenceType>&>(InOutDataReference))
223 Иначе
225   Если (Data.IsSet())
227     Записывает в InOutDataReference значение Data->GetAs<DataReferenceType>()
229   Иначе
231     Вызывает Set(InOutDataReference)
```

<a id="sym-691165"></a>

## Metasound::VertexDataPrivate::FInputBinding::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 236 · prototype

```
UE_API void Metasound::VertexDataPrivate::FInputBinding::Bind(FInputBinding & InBinding)
```

[Разбор связанной реализации](symbols-0691.md#sym-690200)

<a id="sym-691166"></a>

## Metasound::VertexDataPrivate::FInputBinding::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 240 · function

```
void Metasound::VertexDataPrivate::FInputBinding::Set(const DataReferenceType & InDataReference)
```

AST с фрагментами · строки 240–248

```
242 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS check(Metasound::IsCastable(InDataReference.GetDataTypeName(), Vertex.DataTypeName));
244 Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS Data.Emplace(InDataReference);
247 Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-691167"></a>

## Metasound::VertexDataPrivate::FInputBinding::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 251 · prototype

```
UE_API void Metasound::VertexDataPrivate::FInputBinding::Set(FAnyDataReference && InAnyDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690193)

Комментарий исходника

```
Set the data reference, overwriting any existing bound data references
```

<a id="sym-691168"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 253 · prototype

```
UE_API const FInputDataVertex & Metasound::VertexDataPrivate::FInputBinding::GetVertex() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690194)

<a id="sym-691169"></a>

## Metasound::VertexDataPrivate::FInputBinding::SetDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 255 · prototype

```
UE_API void Metasound::VertexDataPrivate::FInputBinding::SetDefaultLiteral(const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0691.md#sym-690195)

<a id="sym-691170"></a>

## Metasound::VertexDataPrivate::FInputBinding::IsBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 257 · prototype

```
UE_API bool Metasound::VertexDataPrivate::FInputBinding::IsBound() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690196)

<a id="sym-691171"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 259 · prototype

```
UE_API EDataReferenceAccessType Metasound::VertexDataPrivate::FInputBinding::GetAccessType() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690197)

<a id="sym-691172"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 261 · prototype

```
UE_API const FAnyDataReference * Metasound::VertexDataPrivate::FInputBinding::GetDataReference() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690198)

<a id="sym-691173"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetDataReferenceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 263 · prototype

```
UE_API FDataReferenceID Metasound::VertexDataPrivate::FInputBinding::GetDataReferenceID() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690199)

<a id="sym-691174"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetDataReferenceAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 268 · function

```
AsType Metasound::VertexDataPrivate::FInputBinding::GetDataReferenceAs() const
```

AST · строки 268–272

```
270 Вызывает check(Data.IsSet())
271 Возвращает Data->GetAs<AsType>()
```

<a id="sym-691175"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetOrCreateDefaultAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 278 · function

```
AsType Metasound::VertexDataPrivate::FInputBinding::GetOrCreateDefaultAs(const FOperatorSettings & InSettings) const
```

AST · строки 278–288

```
280 Если (Data.IsSet())
282   Возвращает GetDataReferenceAs<AsType>()
284 Иначе
286   Возвращает TFactoryFacade<AsType>::CreateWithLiteral(InSettings, Vertex.GetDefaultLiteral())
```

<a id="sym-691176"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetOrConstructAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 294 · function

```
AsType Metasound::VertexDataPrivate::FInputBinding::GetOrConstructAs(ArgTypes &&...Args) const
```

AST · строки 294–304

```
296 Если (Data.IsSet())
298   Возвращает GetDataReferenceAs<AsType>()
300 Иначе
302   Возвращает TFactoryFacade<AsType>::CreateWithArgs(Forward<ArgTypes>(Args)...)
```

<a id="sym-691177"></a>

## Metasound::VertexDataPrivate::FInputBinding::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 309 · function

```
void Metasound::VertexDataPrivate::FInputBinding::SetValue(const DataType & InValue)
```

AST · строки 309–314

```
311 Вызывает check(Vertex.DataTypeName == GetMetasoundDataTypeName<DataType>())
312 Вызывает Data.Emplace(TDataValueReference<DataType>::CreateNew(InValue))
313 Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-691178"></a>

## Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 327 · prototype

```
UE_API Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding(FOutputDataVertex && InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690201)

<a id="sym-691179"></a>

## Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 328 · prototype

```
UE_API Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding(const FOutputDataVertex & InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690202)

<a id="sym-691180"></a>

## Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 329 · prototype

```
UE_API Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding(const FVertexName & InVertexName,FAnyDataReference && InReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690203)

<a id="sym-691181"></a>

## Metasound::VertexDataPrivate::FOutputBinding::BindValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 332 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::BindValue(const TDataValueReference<DataType> & InOutDataReference)
```

Передаёт управление Set с аргументами InOutDataReference. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Set(InOutDataReference)
```

<a id="sym-691182"></a>

## Metasound::VertexDataPrivate::FOutputBinding::BindRead

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 338 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::BindRead(DataReferenceType & InOutDataReference)
```

AST · строки 338–341

```
340 Вызывает Set(TDataReadReference<TGetReferenceDataType<DataReferenceType>>(InOutDataReference))
```

<a id="sym-691183"></a>

## Metasound::VertexDataPrivate::FOutputBinding::BindReadFromAny

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 344 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::BindReadFromAny(FAnyDataReference & InOutDataReference)
```

AST · строки 344–347

```
346 Вызывает Set(InOutDataReference.GetAs<TDataReadReference<DataType>>())
```

<a id="sym-691184"></a>

## Metasound::VertexDataPrivate::FOutputBinding::BindWrite

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 350 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::BindWrite(TDataWriteReference<DataType> & InOutDataReference)
```

Передаёт управление Set с аргументами InOutDataReference. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает Set(InOutDataReference)
```

<a id="sym-691185"></a>

## Metasound::VertexDataPrivate::FOutputBinding::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 356 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::Bind(DataReferenceType & InOutDataReference)
```

AST · строки 356–376

```
358 Если (std::is_const_v<DataReferenceType>)
369   Вызывает TTriggerDeprecatedBindAPIWarning<DataReferenceType>::Trigger()
370   Вызывает Bind(const_cast<std::remove_const_t<DataReferenceType>&>(InOutDataReference))
372 Иначе
374   Вызывает Set(InOutDataReference)
```

<a id="sym-691186"></a>

## Metasound::VertexDataPrivate::FOutputBinding::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 378 · prototype

```
UE_API void Metasound::VertexDataPrivate::FOutputBinding::Bind(FOutputBinding & InBinding)
```

[Разбор связанной реализации](symbols-0691.md#sym-690210)

<a id="sym-691187"></a>

## Metasound::VertexDataPrivate::FOutputBinding::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 382 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::Set(const DataReferenceType & InDataReference)
```

AST с фрагментами · строки 382–390

```
384 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS checkf(Metasound::IsCastable(InDataReference.GetDataTypeName(), Vertex.DataTypeName), TEXT("Ref=%s, Vertex=%s"), *InDataReference.GetDataTypeName().ToString(), *Vertex.DataTypeName.ToString());
387 Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS Data.Emplace(InDataReference);
389 Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-691188"></a>

## Metasound::VertexDataPrivate::FOutputBinding::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 393 · prototype

```
UE_API void Metasound::VertexDataPrivate::FOutputBinding::Set(FAnyDataReference && InAnyDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690204)

Комментарий исходника

```
Set the data reference, overwriting any existing bound data references
```

<a id="sym-691189"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 395 · prototype

```
UE_API const FOutputDataVertex & Metasound::VertexDataPrivate::FOutputBinding::GetVertex() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690205)

<a id="sym-691190"></a>

## Metasound::VertexDataPrivate::FOutputBinding::IsBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 397 · prototype

```
UE_API bool Metasound::VertexDataPrivate::FOutputBinding::IsBound() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690206)

<a id="sym-691191"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 399 · prototype

```
UE_API EDataReferenceAccessType Metasound::VertexDataPrivate::FOutputBinding::GetAccessType() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690207)

<a id="sym-691192"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 402 · prototype

```
UE_API const FAnyDataReference * Metasound::VertexDataPrivate::FOutputBinding::GetDataReference() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690208)

Комментарий исходника

```
Get data reference
```

<a id="sym-691193"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetDataReferenceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 404 · prototype

```
UE_API FDataReferenceID Metasound::VertexDataPrivate::FOutputBinding::GetDataReferenceID() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690209)

<a id="sym-691194"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetDataReferenceAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 409 · function

```
AsType Metasound::VertexDataPrivate::FOutputBinding::GetDataReferenceAs() const
```

AST · строки 409–413

```
411 Вызывает check(Data.IsSet())
412 Возвращает Data->GetAs<AsType>()
```

<a id="sym-691195"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetOrConstructAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 419 · function

```
AsType Metasound::VertexDataPrivate::FOutputBinding::GetOrConstructAs(ArgTypes &&...Args) const
```

AST · строки 419–429

```
421 Если (Data.IsSet())
423   Возвращает GetDataReferenceAs<AsType>()
425 Иначе
427   Возвращает TFactoryFacade<AsType>::CreateWithArgs(Forward<ArgTypes>(Args)...)
```

<a id="sym-691196"></a>

## Metasound::VertexDataPrivate::FOutputBinding::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 433 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::SetValue(const DataType & InValue)
```

AST · строки 433–437

```
435 Вызывает Data.Emplace(TDataValueReference<DataType>::CreateNew(InValue))
436 Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-691197"></a>

## Metasound::VertexDataPrivate::TCreateInputBinding::TCreateInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 453 · function

```
Metasound::VertexDataPrivate::TCreateInputBinding::TCreateInputBinding(const FVertexName & InVertexName,DataReferenceType & InRef)
```

AST · строки 453–456

```
454 Инициализирует — : VertexName(InVertexName) , Ref(InRef)
456 Пустое тело функции.
```

<a id="sym-691198"></a>

## Metasound::VertexDataPrivate::TCreateInputBinding::operator ()

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 458 · function

```
FInputBinding Metasound::VertexDataPrivate::TCreateInputBinding::operator ()() const
```

AST · строки 458–462

```
460 Объявляет — FInputDataVertex Vertex(VertexName, Ref.GetDataTypeName(), FDataVertexMetadata{}, TGetVertexAccess<std::decay_t<DataReferenceType>>::VertexAccess);
461 Возвращает FInputBinding(Vertex)
```

<a id="sym-691199"></a>

## Metasound::VertexDataPrivate::TCreateOutputBinding::TCreateOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 472 · function

```
Metasound::VertexDataPrivate::TCreateOutputBinding::TCreateOutputBinding(const FVertexName & InVertexName,DataReferenceType & InRef)
```

AST · строки 472–475

```
473 Инициализирует — : VertexName(InVertexName) , Ref(InRef)
475 Пустое тело функции.
```

<a id="sym-691200"></a>

## Metasound::VertexDataPrivate::TCreateOutputBinding::operator ()

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 477 · function

```
FOutputBinding Metasound::VertexDataPrivate::TCreateOutputBinding::operator ()() const
```

AST · строки 477–481

```
479 Объявляет — FOutputDataVertex Vertex(VertexName, Ref.GetDataTypeName(), FDataVertexMetadata{}, TGetVertexAccess<std::decay_t<DataReferenceType>>::VertexAccess);
480 Возвращает FOutputBinding(Vertex)
```

<a id="sym-691201"></a>

## Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 549 · prototype

```
UE_API Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData()
```

[Разбор связанной реализации](symbols-0691.md#sym-690230)

Комментарий исходника

```
Construct with an FInputVertexInterface. This will default to a unfrozen vertex interface.
```

<a id="sym-691202"></a>

## Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 552 · prototype

```
UE_API Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData(const FInputVertexInterface & InVertexInterface)
```

[Разбор связанной реализации](symbols-0691.md#sym-690231)

Комментарий исходника

```
Construct with an FInputVertexInterface. This will default to a frozen vertex interface.
```

<a id="sym-691203"></a>

## Metasound::FInputVertexInterfaceData::IsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 555 · prototype

```
UE_API bool Metasound::FInputVertexInterfaceData::IsVertexInterfaceFrozen() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690232)

Комментарий исходника

```
Returns true if the vertex interface is frozen.
```

<a id="sym-691204"></a>

## Metasound::FInputVertexInterfaceData::SetIsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 564 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::SetIsVertexInterfaceFrozen(bool bInIsVertexInterfaceFrozen)
```

[Разбор связанной реализации](symbols-0691.md#sym-690233)

Комментарий исходника

```
Set whether the vertex interface is frozen or not. 

If frozen, attempts to access vertices which do not already exist will result in an error. 

If not frozen, attempts to bind to a missing vertex will automatically
add the missing vertex.
```

<a id="sym-691205"></a>

## Metasound::FInputVertexInterfaceData::Contains

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 568 · prototype

```
UE_API bool Metasound::FInputVertexInterfaceData::Contains(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690234)

Комментарий исходника

```
Returns true if a vertex exists with the provided name. This does not
reflect whether the vertex is bound or not.
```

<a id="sym-691206"></a>

## Metasound::FInputVertexInterfaceData::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 572 · function

```
void Metasound::FInputVertexInterfaceData::SetValue(const FVertexName & InVertexName,const DataType & InValue)
```

AST · строки 572–583

```
574 Объявляет — auto CreateBinding = [&]() { FInputDataVertex Vertex(InVertexName, GetMetasoundDataTypeName<DataType>(), FDataVertexMetadata{}, EVertexAccessType::Value); return FInputBinding(Vertex); };
580 Объявляет — auto BindData = [&](FInputBinding& Binding) { Binding.SetValue<DataType>(InValue); };
582 Вызывает Apply(InVertexName, CreateBinding, BindData)
```

<a id="sym-691207"></a>

## Metasound::FInputVertexInterfaceData::SetValue::__anonf53234ae0102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 575 · function

```
Metasound::FInputVertexInterfaceData::SetValue::__anonf53234ae0102()
```

Лямбда AST · строки 575–578

```
574 Захват лямбды — [&]
576 Объявляет — FInputDataVertex Vertex(InVertexName, GetMetasoundDataTypeName<DataType>(), FDataVertexMetadata{}, EVertexAccessType::Value);
577 Возвращает FInputBinding(Vertex)
```

<a id="sym-691208"></a>

## Metasound::FInputVertexInterfaceData::SetValue::__anonf53234ae0202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 580 · function

```
Metasound::FInputVertexInterfaceData::SetValue::__anonf53234ae0202(FInputBinding& Binding)
```

Лямбда AST · строки 580–580

```
580 Захват лямбды — [&]
580 Вызывает Binding.SetValue<DataType>(InValue)
```

<a id="sym-691209"></a>

## Metasound::FInputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 588 · function

```
void Metasound::FInputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,const TDataReadReference<DataType> & InOutDataReference)
```

AST · строки 588–591

```
590 Вызывает BindReadVertex(InVertexName, const_cast<TDataReadReference<DataType>&>(InOutDataReference))
```

<a id="sym-691210"></a>

## Metasound::FInputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 595 · function

```
void Metasound::FInputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,TDataReadReference<DataType> & InOutDataReference)
```

AST · строки 595–601

```
597 Объявляет — using namespace VertexDataPrivate;
598 Объявляет — auto BindData = [&](FInputBinding& Binding) { Binding.BindRead(InOutDataReference); };
600 Вызывает Apply(InVertexName, TCreateInputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691211"></a>

## Metasound::FInputVertexInterfaceData::BindReadVertex::__anonf53234ae0302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 598 · function

```
Metasound::FInputVertexInterfaceData::BindReadVertex::__anonf53234ae0302(FInputBinding& Binding)
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — [&]
598 Вызывает Binding.BindRead(InOutDataReference)
```

<a id="sym-691212"></a>

## Metasound::FInputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 605 · function

```
void Metasound::FInputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 605–611

```
607 Объявляет — using namespace VertexDataPrivate;
609 Объявляет — auto BindData = [&](FInputBinding& Binding) { Binding.BindRead(InOutDataReference); };
610 Вызывает Apply(InVertexName, TCreateInputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691213"></a>

## Metasound::FInputVertexInterfaceData::BindReadVertex::__anonf53234ae0402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 609 · function

```
Metasound::FInputVertexInterfaceData::BindReadVertex::__anonf53234ae0402(FInputBinding& Binding)
```

Лямбда AST · строки 609–609

```
609 Захват лямбды — [&]
609 Вызывает Binding.BindRead(InOutDataReference)
```

<a id="sym-691214"></a>

## Metasound::FInputVertexInterfaceData::BindWriteVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 616 · function

```
void Metasound::FInputVertexInterfaceData::BindWriteVertex(const FVertexName & InVertexName,const TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 616–619

```
618 Вызывает BindWriteVertex(InVertexName, const_cast<TDataWriteReference<DataType>&>(InOutDataReference))
```

<a id="sym-691215"></a>

## Metasound::FInputVertexInterfaceData::BindWriteVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 623 · function

```
void Metasound::FInputVertexInterfaceData::BindWriteVertex(const FVertexName & InVertexName,TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 623–628

```
625 Объявляет — using namespace VertexDataPrivate;
626 Объявляет — auto BindData = [&](FInputBinding& Binding) { Binding.BindWrite(InOutDataReference); };
627 Вызывает Apply(InVertexName, TCreateInputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691216"></a>

## Metasound::FInputVertexInterfaceData::BindWriteVertex::__anonf53234ae0502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 626 · function

```
Metasound::FInputVertexInterfaceData::BindWriteVertex::__anonf53234ae0502(FInputBinding& Binding)
```

Лямбда AST · строки 626–626

```
626 Захват лямбды — [&]
626 Вызывает Binding.BindWrite(InOutDataReference)
```

<a id="sym-691217"></a>

## Metasound::FInputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 632 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,const FAnyDataReference & InOutDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690235)

Комментарий исходника

```
Bind a vertex with a any data reference.
```

<a id="sym-691218"></a>

## Metasound::FInputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 636 · function

```
void Metasound::FInputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,DataReferenceType & InOutDataReference)
```

AST · строки 636–641

```
638 Объявляет — using namespace VertexDataPrivate;
639 Объявляет — auto BindData = [&](FInputBinding& Binding) { Binding.Bind(InOutDataReference); };
640 Вызывает Apply(InVertexName, TCreateInputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691219"></a>

## Metasound::FInputVertexInterfaceData::BindVertex::__anonf53234ae0602

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 639 · function

```
Metasound::FInputVertexInterfaceData::BindVertex::__anonf53234ae0602(FInputBinding& Binding)
```

Лямбда AST · строки 639–639

```
639 Захват лямбды — [&]
639 Вызывает Binding.Bind(InOutDataReference)
```

<a id="sym-691220"></a>

## Metasound::FInputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 644 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,FAnyDataReference & InOutDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690236)

Комментарий исходника

```
Bind a vertex with a any data reference.
```

<a id="sym-691221"></a>

## Metasound::FInputVertexInterfaceData::GetNumSubInterfaceInstances

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 648 · prototype

```
Metasound::FInputVertexInterfaceData::GetNumSubInterfaceInstances(const FName & InSubInterfaceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-691222"></a>

## Metasound::FInputVertexInterfaceData::BindSubInterfaceVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 657 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FInputVertexInterfaceData::BindSubInterfaceVertices(const FName & InSubInterfaceName,const FName & InVertexName,RangeType & InOutDataReferences)
```

AST · строки 657–664

```
659 Объявляет — auto BindData = [&InOutDataReferences](uint32 Index, FInputBinding& Binding) { Binding.Bind(InOutDataReferences[Index]); };
663 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InOutDataReferences.Num(), BindData)
```

<a id="sym-691223"></a>

## Metasound::FInputVertexInterfaceData::BindSubInterfaceVertices::__anonf53234ae0702

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 660 · function

```
Metasound::FInputVertexInterfaceData::BindSubInterfaceVertices::__anonf53234ae0702(uint32 Index, FInputBinding& Binding)
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [&InOutDataReferences]
661 Вызывает Binding.Bind(InOutDataReferences[Index])
```

<a id="sym-691224"></a>

## Metasound::FInputVertexInterfaceData::BindSubInterfaceWriteVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 673 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FInputVertexInterfaceData::BindSubInterfaceWriteVertices(const FName & InSubInterfaceName,const FName & InVertexName,RangeType & InOutDataReferences)
```

AST · строки 673–680

```
675 Объявляет — auto BindData = [&InOutDataReferences](uint32 Index, FInputBinding& Binding) { Binding.BindWrite(InOutDataReferences[Index]); };
679 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InOutDataReferences.Num(), BindData)
```

<a id="sym-691225"></a>

## Metasound::FInputVertexInterfaceData::BindSubInterfaceWriteVertices::__anonf53234ae0802

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 676 · function

```
Metasound::FInputVertexInterfaceData::BindSubInterfaceWriteVertices::__anonf53234ae0802(uint32 Index, FInputBinding& Binding)
```

Лямбда AST · строки 676–678

```
675 Захват лямбды — [&InOutDataReferences]
677 Вызывает Binding.BindWrite(InOutDataReferences[Index])
```

<a id="sym-691226"></a>

## Metasound::FInputVertexInterfaceData::BindSubInterfaceReadVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 689 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FInputVertexInterfaceData::BindSubInterfaceReadVertices(const FName & InSubInterfaceName,const FName & InVertexName,RangeType & InOutDataReferences)
```

AST · строки 689–696

```
691 Объявляет — auto BindData = [&InOutDataReferences](uint32 Index, FInputBinding& Binding) { Binding.BindRead(InOutDataReferences[Index]); };
695 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InOutDataReferences.Num(), BindData)
```

<a id="sym-691227"></a>

## Metasound::FInputVertexInterfaceData::BindSubInterfaceReadVertices::__anonf53234ae0902

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 692 · function

```
Metasound::FInputVertexInterfaceData::BindSubInterfaceReadVertices::__anonf53234ae0902(uint32 Index, FInputBinding& Binding)
```

Лямбда AST · строки 692–694

```
691 Захват лямбды — [&InOutDataReferences]
693 Вызывает Binding.BindRead(InOutDataReferences[Index])
```

<a id="sym-691228"></a>

## Metasound::FInputVertexInterfaceData::SetSubInterfaceValues

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 705 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FInputVertexInterfaceData::SetSubInterfaceValues(const FName & InSubInterfaceName,const FName & InVertexName,const RangeType & InValues)
```

AST · строки 705–712

```
707 Объявляет — auto BindData = [&InValues](uint32 Index, FInputBinding& Binding) { Binding.SetValue<TElementType_T<RangeType>>(InValues[Index]); };
711 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InValues.Num(), BindData)
```

<a id="sym-691229"></a>

## Metasound::FInputVertexInterfaceData::SetSubInterfaceValues::__anonf53234ae0a02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 708 · function

```
Metasound::FInputVertexInterfaceData::SetSubInterfaceValues::__anonf53234ae0a02(uint32 Index, FInputBinding& Binding)
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [&InValues]
709 Вызывает Binding.SetValue<TElementType_T<RangeType>>(InValues[Index])
```

<a id="sym-691230"></a>

## Metasound::FInputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 716 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::Bind(const FInputVertexInterfaceData & InOutInputVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690240)

Комментарий исходника

```
Bind vertex data using other vertex data.
```

<a id="sym-691231"></a>

## Metasound::FInputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 719 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::Bind(FInputVertexInterfaceData & InOutInputVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690241)

Комментарий исходника

```
Bind vertex data using other vertex data.
```

<a id="sym-691232"></a>

## Metasound::FInputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 722 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690243)

Комментарий исходника

```
Sets a vertex to use a data reference, ignoring any existing data bound to the vertex.
```

<a id="sym-691233"></a>

## Metasound::FInputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 724 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,FAnyDataReference && InDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690242)

Комментарий исходника

```
Sets a vertex to use a data reference, ignoring any existing data bound to the vertex.
```

<a id="sym-691234"></a>

## Metasound::FInputVertexInterfaceData::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 728 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::Set(const FDataReferenceCollection & InCollection)
```

[Разбор связанной реализации](symbols-0691.md#sym-690244)

Комментарий исходника

```
Set a data references to vertices with matching vertex names. Ignores any existing data bound to the vertex.
```

<a id="sym-691235"></a>

## Metasound::FInputVertexInterfaceData::ToDataReferenceCollection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 732 · prototype

```
UE_API FDataReferenceCollection Metasound::FInputVertexInterfaceData::ToDataReferenceCollection() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690245)

Комментарий исходника

```
Convert vertex data to a data reference collection.
```

<a id="sym-691236"></a>

## Metasound::FInputVertexInterfaceData::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 735 · prototype

```
UE_API const FInputDataVertex & Metasound::FInputVertexInterfaceData::GetVertex(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690247)

Комментарий исходника

```
Return the vertex associated with the vertex name.
```

<a id="sym-691237"></a>

## Metasound::FInputVertexInterfaceData::SetDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 738 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::SetDefaultLiteral(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0691.md#sym-690251)

Комментарий исходника

```
Set the default literal used to create default values.
```

<a id="sym-691238"></a>

## Metasound::FInputVertexInterfaceData::AddVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 741 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::AddVertex(const FInputDataVertex & InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690248)

Комментарий исходника

```
Add a vertex. VertexInterfaceData must be unfrozen.
```

<a id="sym-691239"></a>

## Metasound::FInputVertexInterfaceData::RemoveVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 744 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::RemoveVertex(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690249)

Комментарий исходника

```
Remove a vertex. VertexInterfaceData must be unfrozen.
```

<a id="sym-691240"></a>

## Metasound::FInputVertexInterfaceData::IsVertexBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 748 · prototype

```
UE_API bool Metasound::FInputVertexInterfaceData::IsVertexBound(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690246)

Комментарий исходника

```
Returns true if a vertex with the given vertex name exists and is bound
to a data reference.
```

<a id="sym-691241"></a>

## Metasound::FInputVertexInterfaceData::GetVertexDataAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 753 · prototype

```
UE_API EDataReferenceAccessType Metasound::FInputVertexInterfaceData::GetVertexDataAccessType(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690252)

Комментарий исходника

```
Returns the access type of a bound vertex. If the vertex does not exist
or if it is unbound, this will return EDataReferenceAccessType::None
```

<a id="sym-691242"></a>

## Metasound::FInputVertexInterfaceData::AreAllVerticesBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 757 · prototype

```
UE_API bool Metasound::FInputVertexInterfaceData::AreAllVerticesBound() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690253)

Комментарий исходника

```
Returns true if all vertices in the FInputVertexInterface are bound to 
data references.
```

<a id="sym-691243"></a>

## Metasound::FInputVertexInterfaceData::begin

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 759 · function

```
FRangedForIteratorType Metasound::FInputVertexInterfaceData::begin()
```

Возвращает результат Bindings.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает Bindings.begin()
```

<a id="sym-691244"></a>

## Metasound::FInputVertexInterfaceData::end

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 764 · function

```
FRangedForIteratorType Metasound::FInputVertexInterfaceData::end()
```

Возвращает результат Bindings.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает Bindings.end()
```

<a id="sym-691245"></a>

## Metasound::FInputVertexInterfaceData::begin

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 769 · function

```
FRangedForConstIteratorType Metasound::FInputVertexInterfaceData::begin() const
```

Возвращает результат Bindings.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает Bindings.begin()
```

<a id="sym-691246"></a>

## Metasound::FInputVertexInterfaceData::end

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 774 · function

```
FRangedForConstIteratorType Metasound::FInputVertexInterfaceData::end() const
```

Возвращает результат Bindings.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает Bindings.end()
```

<a id="sym-691247"></a>

## Metasound::FInputVertexInterfaceData::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 780 · prototype

```
UE_API const FAnyDataReference * Metasound::FInputVertexInterfaceData::FindDataReference(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690254)

Комментарий исходника

```
Find data reference bound to vertex. Returns a nullptr if no data reference is bound.
```

<a id="sym-691248"></a>

## Metasound::FInputVertexInterfaceData::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 784 · function

```
const DataType * Metasound::FInputVertexInterfaceData::GetValue(const FVertexName & InVertexName) const
```

AST · строки 784–792

```
786 Объявляет — const FInputBinding* Binding = FindChecked(InVertexName);
787 Если (Binding->IsBound())
789   Возвращает Binding->GetDataReferenceAs<const DataType*>()
791 Возвращает nullptr
```

<a id="sym-691249"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 798 · function

```
DataType Metasound::FInputVertexInterfaceData::GetOrCreateDefaultValue(const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 798–802

```
800 Объявляет — const FInputBinding* Binding = FindChecked(InVertexName);
801 Возвращает Binding->GetOrCreateDefaultAs<DataType>(InSettings)
```

<a id="sym-691250"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 808 · function

```
TDataValueReference<DataType> Metasound::FInputVertexInterfaceData::GetOrCreateDefaultDataValueReference(const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 808–812

```
810 Объявляет — const FInputBinding* Binding = FindChecked(InVertexName);
811 Возвращает Binding->GetOrCreateDefaultAs<TDataValueReference<DataType>>(InSettings)
```

<a id="sym-691251"></a>

## Metasound::FInputVertexInterfaceData::GetDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 816 · function

```
TDataReadReference<DataType> Metasound::FInputVertexInterfaceData::GetDataReadReference(const FVertexName & InVertexName) const
```

AST · строки 816–820

```
818 Объявляет — const FInputBinding* Binding = FindChecked(InVertexName);
819 Возвращает Binding->GetDataReferenceAs<TDataReadReference<DataType>>()
```

<a id="sym-691252"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 827 · function

```
TDataReadReference<DataType> Metasound::FInputVertexInterfaceData::GetOrCreateDefaultDataReadReference(const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 827–839

```
829 Если (const FInputBinding* Binding = Find(InVertexName))
831   Возвращает Binding->GetOrCreateDefaultAs<TDataReadReference<DataType>>(InSettings)
833 Иначе
835   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Cannot check for existing bound data.", *InVertexName.ToString())
838 Возвращает TDataReadReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, FLiteral::CreateInvalid())
```

<a id="sym-691253"></a>

## Metasound::FInputVertexInterfaceData::GetOrConstructDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 847 · function

```
TDataReadReference<DataType> Metasound::FInputVertexInterfaceData::GetOrConstructDataReadReference(const FVertexName & InVertexName,ConstructorArgTypes &&...ConstructorArgs) const
```

AST · строки 847–859

```
849 Если (const FInputBinding* Binding = Find(InVertexName))
851   Возвращает Binding->GetOrConstructAs<TDataReadReference<DataType>>(Forward<ConstructorArgTypes>(ConstructorArgs)...)
853 Иначе
855   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Cannot check for existing bound data.", *InVertexName.ToString())
858 Возвращает TDataReadReference<DataType>::CreateNew(Forward<ConstructorArgTypes>(ConstructorArgs)...)
```

<a id="sym-691254"></a>

## Metasound::FInputVertexInterfaceData::GetDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 864 · function

```
TDataWriteReference<DataType> Metasound::FInputVertexInterfaceData::GetDataWriteReference(const FVertexName & InVertexName) const
```

AST · строки 864–868

```
866 Объявляет — const FInputBinding* Binding = FindChecked(InVertexName);
867 Возвращает Binding->GetDataReferenceAs<TDataWriteReference<DataType>>()
```

<a id="sym-691255"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 875 · function

```
TDataWriteReference<DataType> Metasound::FInputVertexInterfaceData::GetOrCreateDefaultDataWriteReference(const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 875–887

```
877 Если (const FInputBinding* Binding = Find(InVertexName))
879   Возвращает Binding->GetOrCreateDefaultAs<TDataWriteReference<DataType>>(InSettings)
881 Иначе
883   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Cannot check for existing bound data.", *InVertexName.ToString())
886 Возвращает TDataWriteReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, FLiteral::CreateInvalid())
```

<a id="sym-691256"></a>

## Metasound::FInputVertexInterfaceData::GetOrConstructDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 895 · function

```
TDataWriteReference<DataType> Metasound::FInputVertexInterfaceData::GetOrConstructDataWriteReference(const FVertexName & InVertexName,ConstructorArgTypes &&...ConstructorArgs) const
```

AST · строки 895–907

```
897 Если (const FInputBinding* Binding = Find(InVertexName))
899   Возвращает Binding->GetOrConstructAs<TDataWriteReference<DataType>>(Forward<ConstructorArgTypes>(ConstructorArgs)...)
901 Иначе
903   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Cannot check for existing bound data.", *InVertexName.ToString())
906 Возвращает TDataWriteReference<DataType>::CreateNew(Forward<ConstructorArgTypes>(ConstructorArgs)...)
```

<a id="sym-691257"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 916 · function

```
Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceAs(const FName & InSubInterfaceName,const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 916–927

```
918 Объявляет — TArray<DataReferenceType> References;
919 Объявляет — auto GetOrCreateDefault = [&References, &InSettings](uint32 InIndex, const FInputBinding& InBinding) { check(References.Num() == InIndex); // This check will be false if the references array // is not being built in the correct order. References.Add(InBinding.GetOrCreateDefaultAs<DataReferenceType>(InSettings)); };
925 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, INDEX_NONE, GetOrCreateDefault)
926 Возвращает References
```

<a id="sym-691258"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceAs::__anonf53234ae0b02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 920 · function

```
Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceAs::__anonf53234ae0b02(uint32 InIndex, const FInputBinding& InBinding)
```

Лямбда AST · строки 920–924

```
919 Захват лямбды — [&References, &InSettings]
921 Вызывает check(References.Num() == InIndex)
923 Вызывает References.Add(InBinding.GetOrCreateDefaultAs<DataReferenceType>(InSettings))
```

<a id="sym-691259"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceDataReadReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 936 · function

```
Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceDataReadReferences(const FName & InSubInterfaceName,const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 936–939

```
938 Возвращает GetOrCreateDefaultSubInterfaceAs<TDataReadReference<DataType>>(InSubInterfaceName, InVertexName, InSettings)
```

<a id="sym-691260"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceDataWriteReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 948 · function

```
Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceDataWriteReferences(const FName & InSubInterfaceName,const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 948–951

```
950 Возвращает GetOrCreateDefaultSubInterfaceAs<TDataWriteReference<DataType>>(InSubInterfaceName, InVertexName, InSettings)
```

<a id="sym-691261"></a>

## Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceValues

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 960 · function

```
Metasound::FInputVertexInterfaceData::GetOrCreateDefaultSubInterfaceValues(const FName & InSubInterfaceName,const FVertexName & InVertexName,const FOperatorSettings & InSettings) const
```

AST · строки 960–963

```
962 Возвращает GetOrCreateDefaultSubInterfaceAs<DataType>(InSubInterfaceName, InVertexName, InSettings)
```

<a id="sym-691262"></a>

## Metasound::FInputVertexInterfaceData::FindSubInterfaceReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 973 · prototype

```
Metasound::FInputVertexInterfaceData::FindSubInterfaceReferences(const FName & InSubInterfaceName,const FVertexName & InVertexName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-691263"></a>

## Metasound::FInputVertexInterfaceData::Apply

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 979 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::Apply(const FVertexName & InVertexName,TFunctionRef<FInputBinding ()> InCreateFunc,TFunctionRef<void (FInputBinding &)> InApplyFunc)
```

[Разбор связанной реализации](symbols-0691.md#sym-690257)

<a id="sym-691264"></a>

## Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 980 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,FInputBinding &)> InApplyFunc)
```

[Разбор связанной реализации](symbols-0691.md#sym-690258)

<a id="sym-691265"></a>

## Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 981 · prototype

```
UE_API void Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,const FInputBinding &)> InApplyFunc) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690259)

<a id="sym-691266"></a>

## Metasound::FInputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 983 · prototype

```
UE_API FInputBinding * Metasound::FInputVertexInterfaceData::Find(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690260)

<a id="sym-691267"></a>

## Metasound::FInputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 984 · prototype

```
UE_API const FInputBinding * Metasound::FInputVertexInterfaceData::Find(const FVertexName & InVertexName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-691268"></a>

## Metasound::FInputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 986 · prototype

```
UE_API FInputBinding * Metasound::FInputVertexInterfaceData::FindChecked(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690262)

<a id="sym-691269"></a>

## Metasound::FInputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 987 · prototype

```
UE_API const FInputBinding * Metasound::FInputVertexInterfaceData::FindChecked(const FVertexName & InVertexName) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 559](symbols-0691.md#sym-690247)

<a id="sym-691270"></a>

## Metasound::FInputVertexInterfaceData::FindSubInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 989 · prototype

```
UE_API const VertexPrivate::FSubInterfaceLayout * Metasound::FInputVertexInterfaceData::FindSubInterface(const FName & InSubInterfaceName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690264)

<a id="sym-691271"></a>

## Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1008 · prototype

```
UE_API Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData()
```

[Разбор связанной реализации](symbols-0691.md#sym-690266)

Комментарий исходника

```
Construct with an FOutputVertexInterface. This will default to a unfrozen vertex interface.
```

<a id="sym-691272"></a>

## Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1011 · prototype

```
UE_API Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData(const FOutputVertexInterface & InVertexInterface)
```

[Разбор связанной реализации](symbols-0691.md#sym-690267)

Комментарий исходника

```
Construct with an FOutputVertexInterface. This will default to a frozen vertex interface.
```

<a id="sym-691273"></a>

## Metasound::FOutputVertexInterfaceData::IsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1014 · prototype

```
UE_API bool Metasound::FOutputVertexInterfaceData::IsVertexInterfaceFrozen() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690268)

Комментарий исходника

```
Returns true if the vertex interface is frozen.
```

<a id="sym-691274"></a>

## Metasound::FOutputVertexInterfaceData::SetIsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1023 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::SetIsVertexInterfaceFrozen(bool bInIsVertexInterfaceFrozen)
```

[Разбор связанной реализации](symbols-0691.md#sym-690269)

Комментарий исходника

```
Set whether the vertex interface is frozen or not. 

If frozen, attempts to access vertices which do not already exist will result in an error. 

If not frozen, attempts to bind to a missing vertex will automatically
add the missing vertex.
```

<a id="sym-691275"></a>

## Metasound::FOutputVertexInterfaceData::Contains

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1027 · prototype

```
UE_API bool Metasound::FOutputVertexInterfaceData::Contains(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690270)

Комментарий исходника

```
Returns true if a vertex exists with the provided name. This does not
reflect whether the vertex is bound or not.
```

<a id="sym-691276"></a>

## Metasound::FOutputVertexInterfaceData::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1031 · function

```
void Metasound::FOutputVertexInterfaceData::SetValue(const FVertexName & InVertexName,const DataType & InValue)
```

AST · строки 1031–1041

```
1033 Объявляет — auto CreateBinding = [&]() { FOutputDataVertex Vertex(InVertexName, GetMetasoundDataTypeName<DataType>(), FDataVertexMetadata{}, EVertexAccessType::Value); return FOutputBinding(Vertex); };
1039 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.SetValue<DataType>(InValue); };
1040 Вызывает Apply(InVertexName, CreateBinding, BindData)
```

<a id="sym-691277"></a>

## Metasound::FOutputVertexInterfaceData::SetValue::__anonf53234ae0c02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1034 · function

```
Metasound::FOutputVertexInterfaceData::SetValue::__anonf53234ae0c02()
```

Лямбда AST · строки 1034–1037

```
1033 Захват лямбды — [&]
1035 Объявляет — FOutputDataVertex Vertex(InVertexName, GetMetasoundDataTypeName<DataType>(), FDataVertexMetadata{}, EVertexAccessType::Value);
1036 Возвращает FOutputBinding(Vertex)
```

<a id="sym-691278"></a>

## Metasound::FOutputVertexInterfaceData::SetValue::__anonf53234ae0d02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1039 · function

```
Metasound::FOutputVertexInterfaceData::SetValue::__anonf53234ae0d02(FOutputBinding& Binding)
```

Лямбда AST · строки 1039–1039

```
1039 Захват лямбды — [&]
1039 Вызывает Binding.SetValue<DataType>(InValue)
```

<a id="sym-691279"></a>

## Metasound::FOutputVertexInterfaceData::BindValueVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1046 · function

```
void Metasound::FOutputVertexInterfaceData::BindValueVertex(const FVertexName & InVertexName,const TDataValueReference<DataType> & InOutDataReference)
```

AST · строки 1046–1051

```
1048 Объявляет — using namespace VertexDataPrivate;
1049 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.BindValue(InOutDataReference); };
1050 Вызывает Apply(InVertexName, TCreateOutputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691280"></a>

## Metasound::FOutputVertexInterfaceData::BindValueVertex::__anonf53234ae0e02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1049 · function

```
Metasound::FOutputVertexInterfaceData::BindValueVertex::__anonf53234ae0e02(FOutputBinding& Binding)
```

Лямбда AST · строки 1049–1049

```
1049 Захват лямбды — [&]
1049 Вызывает Binding.BindValue(InOutDataReference)
```

<a id="sym-691281"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1056 · function

```
void Metasound::FOutputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,const TDataValueReference<DataType> & InOutDataReference)
```

AST · строки 1056–1059

```
1058 Вызывает BindReadVertex(InVertexName, static_cast<TDataReadReference<DataType>>(InOutDataReference))
```

<a id="sym-691282"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1064 · function

```
void Metasound::FOutputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,const TDataReadReference<DataType> & InOutDataReference)
```

AST · строки 1064–1067

```
1066 Вызывает BindReadVertex(InVertexName, const_cast<TDataReadReference<DataType>&>(InOutDataReference))
```

<a id="sym-691283"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1071 · function

```
void Metasound::FOutputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,TDataReadReference<DataType> & InOutDataReference)
```

AST · строки 1071–1076

```
1073 Объявляет — using namespace VertexDataPrivate;
1074 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.BindRead(InOutDataReference); };
1075 Вызывает Apply(InVertexName, TCreateOutputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691284"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae0f02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1074 · function

```
Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae0f02(FOutputBinding& Binding)
```

Лямбда AST · строки 1074–1074

```
1074 Захват лямбды — [&]
1074 Вызывает Binding.BindRead(InOutDataReference)
```

<a id="sym-691285"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1081 · function

```
void Metasound::FOutputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,const TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 1081–1084

```
1083 Вызывает BindReadVertex(InVertexName, const_cast<TDataWriteReference<DataType>&>(InOutDataReference))
```

<a id="sym-691286"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1088 · function

```
void Metasound::FOutputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 1088–1094

```
1090 Объявляет — using namespace VertexDataPrivate;
1091 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.BindRead(InOutDataReference); };
1093 Вызывает Apply(InVertexName, TCreateOutputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691287"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae1002

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1091 · function

```
Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae1002(FOutputBinding& Binding)
```

Лямбда AST · строки 1091–1091

```
1091 Захват лямбды — [&]
1091 Вызывает Binding.BindRead(InOutDataReference)
```

<a id="sym-691288"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1098 · function

```
void Metasound::FOutputVertexInterfaceData::BindReadVertex(const FVertexName & InVertexName,FAnyDataReference & InOutDataReference)
```

AST · строки 1098–1111

```
1100 Объявляет — using namespace VertexDataPrivate;
1101 Вызывает check(InOutDataReference.GetDataTypeName() == GetMetasoundDataTypeName<DataType>())
1103 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.BindReadFromAny<DataType>(InOutDataReference); };
1104 Объявляет — auto CreateBinding = [&]() { FOutputDataVertex Vertex(InVertexName, GetMetasoundDataTypeName<DataType>(), FDataVertexMetadata{}, EVertexAccessType::Reference); return FOutputBinding(Vertex); };
1110 Вызывает Apply(InVertexName, CreateBinding, BindData)
```

<a id="sym-691289"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae1102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1103 · function

```
Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae1102(FOutputBinding& Binding)
```

Лямбда AST · строки 1103–1103

```
1103 Захват лямбды — [&]
1103 Вызывает Binding.BindReadFromAny<DataType>(InOutDataReference)
```

<a id="sym-691290"></a>

## Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae1202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1105 · function

```
Metasound::FOutputVertexInterfaceData::BindReadVertex::__anonf53234ae1202()
```

Лямбда AST · строки 1105–1108

```
1104 Захват лямбды — [&]
1106 Объявляет — FOutputDataVertex Vertex(InVertexName, GetMetasoundDataTypeName<DataType>(), FDataVertexMetadata{}, EVertexAccessType::Reference);
1107 Возвращает FOutputBinding(Vertex)
```

<a id="sym-691291"></a>

## Metasound::FOutputVertexInterfaceData::BindWriteVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1116 · function

```
void Metasound::FOutputVertexInterfaceData::BindWriteVertex(const FVertexName & InVertexName,const TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 1116–1119

```
1118 Вызывает BindWriteVertex(InVertexName, const_cast<TDataWriteReference<DataType>&>(InOutDataReference))
```

<a id="sym-691292"></a>

## Metasound::FOutputVertexInterfaceData::BindWriteVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1123 · function

```
void Metasound::FOutputVertexInterfaceData::BindWriteVertex(const FVertexName & InVertexName,TDataWriteReference<DataType> & InOutDataReference)
```

AST · строки 1123–1128

```
1125 Объявляет — using namespace VertexDataPrivate;
1126 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.BindWrite(InOutDataReference); };
1127 Вызывает Apply(InVertexName, TCreateOutputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691293"></a>

## Metasound::FOutputVertexInterfaceData::BindWriteVertex::__anonf53234ae1302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1126 · function

```
Metasound::FOutputVertexInterfaceData::BindWriteVertex::__anonf53234ae1302(FOutputBinding& Binding)
```

Лямбда AST · строки 1126–1126

```
1126 Захват лямбды — [&]
1126 Вызывает Binding.BindWrite(InOutDataReference)
```

<a id="sym-691294"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1132 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,const FAnyDataReference & InOutDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690271)

Комментарий исходника

```
Bind a vertex with a any data reference.
```

<a id="sym-691295"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1136 · function

```
void Metasound::FOutputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,DataReferenceType & InOutDataReference)
```

AST · строки 1136–1141

```
1138 Объявляет — using namespace VertexDataPrivate;
1139 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.Bind(InOutDataReference); };
1140 Вызывает Apply(InVertexName, TCreateOutputBinding(InVertexName, InOutDataReference), BindData)
```

<a id="sym-691296"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex::__anonf53234ae1402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1139 · function

```
Metasound::FOutputVertexInterfaceData::BindVertex::__anonf53234ae1402(FOutputBinding& Binding)
```

Лямбда AST · строки 1139–1139

```
1139 Захват лямбды — [&]
1139 Вызывает Binding.Bind(InOutDataReference)
```

<a id="sym-691297"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1144 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,FAnyDataReference & InOutDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690272)

Комментарий исходника

```
Bind a vertex with any data reference.
```

<a id="sym-691298"></a>

## Metasound::FOutputVertexInterfaceData::GetNumSubInterfaceInstances

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1148 · prototype

```
Metasound::FOutputVertexInterfaceData::GetNumSubInterfaceInstances(const FName & InSubInterfaceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-691299"></a>

## Metasound::FOutputVertexInterfaceData::BindSubInterfaceVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1157 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FOutputVertexInterfaceData::BindSubInterfaceVertices(const FName & InSubInterfaceName,const FName & InVertexName,RangeType & InOutDataReferences)
```

AST · строки 1157–1166

```
1159 Объявляет — using namespace VertexDataPrivate;
1161 Объявляет — auto BindData = [&InOutDataReferences](uint32 Index, FOutputBinding& Binding) { Binding.Bind(InOutDataReferences[Index]); };
1165 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InOutDataReferences.Num(), BindData)
```

<a id="sym-691300"></a>

## Metasound::FOutputVertexInterfaceData::BindSubInterfaceVertices::__anonf53234ae1502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1162 · function

```
Metasound::FOutputVertexInterfaceData::BindSubInterfaceVertices::__anonf53234ae1502(uint32 Index, FOutputBinding& Binding)
```

Лямбда AST · строки 1162–1164

```
1161 Захват лямбды — [&InOutDataReferences]
1163 Вызывает Binding.Bind(InOutDataReferences[Index])
```

<a id="sym-691301"></a>

## Metasound::FOutputVertexInterfaceData::BindSubInterfaceWriteVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1175 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FOutputVertexInterfaceData::BindSubInterfaceWriteVertices(const FName & InSubInterfaceName,const FName & InVertexName,RangeType & InOutDataReferences)
```

AST · строки 1175–1184

```
1177 Объявляет — using namespace VertexDataPrivate;
1179 Объявляет — auto BindData = [&InOutDataReferences](uint32 Index, FOutputBinding& Binding) { Binding.BindWrite(InOutDataReferences[Index]); };
1183 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InOutDataReferences.Num(), BindData)
```

<a id="sym-691302"></a>

## Metasound::FOutputVertexInterfaceData::BindSubInterfaceWriteVertices::__anonf53234ae1602

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1180 · function

```
Metasound::FOutputVertexInterfaceData::BindSubInterfaceWriteVertices::__anonf53234ae1602(uint32 Index, FOutputBinding& Binding)
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — [&InOutDataReferences]
1181 Вызывает Binding.BindWrite(InOutDataReferences[Index])
```

<a id="sym-691303"></a>

## Metasound::FOutputVertexInterfaceData::BindSubInterfaceReadVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1193 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FOutputVertexInterfaceData::BindSubInterfaceReadVertices(const FName & InSubInterfaceName,const FName & InVertexName,RangeType & InOutDataReferences)
```

AST · строки 1193–1202

```
1195 Объявляет — using namespace VertexDataPrivate;
1197 Объявляет — auto BindData = [&InOutDataReferences](uint32 Index, FOutputBinding& Binding) { Binding.BindRead(InOutDataReferences[Index]); };
1201 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InOutDataReferences.Num(), BindData)
```

<a id="sym-691304"></a>

## Metasound::FOutputVertexInterfaceData::BindSubInterfaceReadVertices::__anonf53234ae1702

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1198 · function

```
Metasound::FOutputVertexInterfaceData::BindSubInterfaceReadVertices::__anonf53234ae1702(uint32 Index, FOutputBinding& Binding)
```

Лямбда AST · строки 1198–1200

```
1197 Захват лямбды — [&InOutDataReferences]
1199 Вызывает Binding.BindRead(InOutDataReferences[Index])
```

<a id="sym-691305"></a>

## Metasound::FOutputVertexInterfaceData::SetSubInterfaceValues

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1211 · function

```
UE_EXPERIMENTAL (5.6,"Sub interfaces are still under development")void Metasound::FOutputVertexInterfaceData::SetSubInterfaceValues(const FName & InSubInterfaceName,const FName & InVertexName,const RangeType & InValues)
```

AST · строки 1211–1220

```
1213 Объявляет — using namespace VertexDataPrivate;
1215 Объявляет — auto BindData = [&InValues](uint32 Index, FOutputBinding& Binding) { Binding.SetValue<TElementType_T<RangeType>>(InValues[Index]); };
1219 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, InValues.Num(), BindData)
```

<a id="sym-691306"></a>

## Metasound::FOutputVertexInterfaceData::SetSubInterfaceValues::__anonf53234ae1802

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1216 · function

```
Metasound::FOutputVertexInterfaceData::SetSubInterfaceValues::__anonf53234ae1802(uint32 Index, FOutputBinding& Binding)
```

Лямбда AST · строки 1216–1218

```
1215 Захват лямбды — [&InValues]
1217 Вызывает Binding.SetValue<TElementType_T<RangeType>>(InValues[Index])
```

<a id="sym-691307"></a>

## Metasound::FOutputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1224 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::Bind(const FOutputVertexInterfaceData & InOutOutputVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690276)

Комментарий исходника

```
Bind vertex data using other vertex data.
```

<a id="sym-691308"></a>

## Metasound::FOutputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1226 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::Bind(FOutputVertexInterfaceData & InOutOutputVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690277)

Комментарий исходника

```
Bind vertex data using other vertex data.
```

<a id="sym-691309"></a>

## Metasound::FOutputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1229 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690279)

Комментарий исходника

```
Set a data reference to a vertex, ignoring any existing data bound to the vertex
```

<a id="sym-691310"></a>

## Metasound::FOutputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1231 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,FAnyDataReference && InDataReference)
```

[Разбор связанной реализации](symbols-0691.md#sym-690278)

Комментарий исходника

```
Set a data reference to a vertex, ignoring any existing data bound to the vertex
```

<a id="sym-691311"></a>

## Metasound::FOutputVertexInterfaceData::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1235 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::Set(const FDataReferenceCollection & InCollection)
```

[Разбор связанной реализации](symbols-0691.md#sym-690280)

Комментарий исходника

```
Set a data references to vertices with matching vertex names.
```

<a id="sym-691312"></a>

## Metasound::FOutputVertexInterfaceData::ToDataReferenceCollection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1239 · prototype

```
UE_API FDataReferenceCollection Metasound::FOutputVertexInterfaceData::ToDataReferenceCollection() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690281)

Комментарий исходника

```
Converts the vertex data to a data reference collection.
```

<a id="sym-691313"></a>

## Metasound::FOutputVertexInterfaceData::IsVertexBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1243 · prototype

```
UE_API bool Metasound::FOutputVertexInterfaceData::IsVertexBound(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690282)

Комментарий исходника

```
Returns true if a vertex with the given vertex name exists and is bound
to a data reference.
```

<a id="sym-691314"></a>

## Metasound::FOutputVertexInterfaceData::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1246 · prototype

```
UE_API const FOutputDataVertex & Metasound::FOutputVertexInterfaceData::GetVertex(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690283)

Комментарий исходника

```
Return the vertex associated with the vertex name.
```

<a id="sym-691315"></a>

## Metasound::FOutputVertexInterfaceData::AddVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1249 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::AddVertex(const FOutputDataVertex & InVertex)
```

[Разбор связанной реализации](symbols-0691.md#sym-690284)

Комментарий исходника

```
Add a vertex. VertexInterfaceData must be unfrozen.
```

<a id="sym-691316"></a>

## Metasound::FOutputVertexInterfaceData::RemoveVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1252 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::RemoveVertex(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690285)

Комментарий исходника

```
Remove a vertex. VertexInterfaceData must be unfrozen.
```

<a id="sym-691317"></a>

## Metasound::FOutputVertexInterfaceData::GetVertexDataAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1257 · prototype

```
UE_API EDataReferenceAccessType Metasound::FOutputVertexInterfaceData::GetVertexDataAccessType(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690287)

Комментарий исходника

```
Returns the access type of a bound vertex. If the vertex does not exist
or if it is unbound, this will return EDataReferenceAccessType::None
```

<a id="sym-691318"></a>

## Metasound::FOutputVertexInterfaceData::AreAllVerticesBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1261 · prototype

```
UE_API bool Metasound::FOutputVertexInterfaceData::AreAllVerticesBound() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690288)

Комментарий исходника

```
Returns true if all vertices in the FInputVertexInterface are bound to 
data references.
```

<a id="sym-691319"></a>

## Metasound::FOutputVertexInterfaceData::begin

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1263 · function

```
FRangedForIteratorType Metasound::FOutputVertexInterfaceData::begin()
```

Возвращает результат Bindings.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1263–1266

```
1265 Возвращает Bindings.begin()
```

<a id="sym-691320"></a>

## Metasound::FOutputVertexInterfaceData::end

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1268 · function

```
FRangedForIteratorType Metasound::FOutputVertexInterfaceData::end()
```

Возвращает результат Bindings.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает Bindings.end()
```

<a id="sym-691321"></a>

## Metasound::FOutputVertexInterfaceData::begin

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1273 · function

```
FRangedForConstIteratorType Metasound::FOutputVertexInterfaceData::begin() const
```

Возвращает результат Bindings.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1276

```
1275 Возвращает Bindings.begin()
```

<a id="sym-691322"></a>

## Metasound::FOutputVertexInterfaceData::end

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1278 · function

```
FRangedForConstIteratorType Metasound::FOutputVertexInterfaceData::end() const
```

Возвращает результат Bindings.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1281

```
1280 Возвращает Bindings.end()
```

<a id="sym-691323"></a>

## Metasound::FOutputVertexInterfaceData::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1284 · prototype

```
UE_API const FAnyDataReference * Metasound::FOutputVertexInterfaceData::FindDataReference(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690289)

Комментарий исходника

```
Find data reference bound to vertex. Returns a nullptr if no data reference is bound.
```

<a id="sym-691324"></a>

## Metasound::FOutputVertexInterfaceData::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1288 · function

```
const DataType * Metasound::FOutputVertexInterfaceData::GetValue(const FVertexName & InVertexName) const
```

AST · строки 1288–1299

```
1290 Объявляет — const FOutputBinding* Binding = FindChecked(InVertexName);
1291 Если (Binding->IsBound())
1293   Возвращает Binding->GetDataReferenceAs<const DataType*>()
1295 Иначе
1297   Возвращает nullptr
```

<a id="sym-691325"></a>

## Metasound::FOutputVertexInterfaceData::GetDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1304 · function

```
TDataReadReference<DataType> Metasound::FOutputVertexInterfaceData::GetDataReadReference(const FVertexName & InVertexName) const
```

AST · строки 1304–1308

```
1306 Объявляет — const FOutputBinding* Binding = FindChecked(InVertexName);
1307 Возвращает Binding->GetDataReferenceAs<TDataReadReference<DataType>>()
```

<a id="sym-691326"></a>

## Metasound::FOutputVertexInterfaceData::GetOrConstructDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1315 · function

```
TDataReadReference<DataType> Metasound::FOutputVertexInterfaceData::GetOrConstructDataReadReference(const FVertexName & InVertexName,ConstructorArgTypes &&...ConstructorArgs) const
```

AST · строки 1315–1327

```
1317 Если (const FOutputBinding* Binding = Find(InVertexName))
1319   Возвращает Binding->GetOrConstructAs<TDataReadReference<DataType>>(Forward<ConstructorArgTypes>(ConstructorArgs)...)
1321 Иначе
1323   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Cannot check for existing bound data.", *InVertexName.ToString())
1326 Возвращает TDataReadReference<DataType>::CreateNew(Forward<ConstructorArgTypes>(ConstructorArgs)...)
```

<a id="sym-691327"></a>

## Metasound::FOutputVertexInterfaceData::GetDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1332 · function

```
TDataWriteReference<DataType> Metasound::FOutputVertexInterfaceData::GetDataWriteReference(const FVertexName & InVertexName) const
```

AST · строки 1332–1336

```
1334 Объявляет — const FOutputBinding* Binding = FindChecked(InVertexName);
1335 Возвращает Binding->GetDataReferenceAs<TDataWriteReference<DataType>>()
```

<a id="sym-691328"></a>

## Metasound::FOutputVertexInterfaceData::GetOrConstructDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1343 · function

```
TDataWriteReference<DataType> Metasound::FOutputVertexInterfaceData::GetOrConstructDataWriteReference(const FVertexName & InVertexName,ConstructorArgTypes &&...ConstructorArgs) const
```

AST · строки 1343–1355

```
1345 Если (const FOutputBinding* Binding = Find(InVertexName))
1347   Возвращает Binding->GetOrConstructAs<TDataWriteReference<DataType>>(Forward<ConstructorArgTypes>(ConstructorArgs)...)
1349 Иначе
1351   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Cannot check for existing bound data.", *InVertexName.ToString())
1354 Возвращает TDataWriteReference<DataType>::CreateNew(Forward<ConstructorArgTypes>(ConstructorArgs)...)
```

<a id="sym-691329"></a>

## Metasound::FOutputVertexInterfaceData::FindSubInterfaceReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1366 · prototype

```
Metasound::FOutputVertexInterfaceData::FindSubInterfaceReferences(const FName & InSubInterfaceName,const FVertexName & InVertexName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-691330"></a>

## Metasound::FOutputVertexInterfaceData::Apply

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1372 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::Apply(const FVertexName & InVertexName,TFunctionRef<FOutputBinding ()> InCreateFunc,TFunctionRef<void (FOutputBinding &)> InBindFunc)
```

[Разбор связанной реализации](symbols-0691.md#sym-690292)

<a id="sym-691331"></a>

## Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1373 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,FOutputBinding &)> InApplyFunc)
```

[Разбор связанной реализации](symbols-0691.md#sym-690293)

<a id="sym-691332"></a>

## Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1374 · prototype

```
UE_API void Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,const FOutputBinding &)> InApplyFunc) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690294)

<a id="sym-691333"></a>

## Metasound::FOutputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1376 · prototype

```
UE_API FOutputBinding * Metasound::FOutputVertexInterfaceData::Find(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690295)

<a id="sym-691334"></a>

## Metasound::FOutputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1377 · prototype

```
UE_API const FOutputBinding * Metasound::FOutputVertexInterfaceData::Find(const FVertexName & InVertexName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-691335"></a>

## Metasound::FOutputVertexInterfaceData::FindSubInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1378 · prototype

```
UE_API const VertexPrivate::FSubInterfaceLayout * Metasound::FOutputVertexInterfaceData::FindSubInterface(const FName & InSubInterfaceName) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690299)

<a id="sym-691336"></a>

## Metasound::FOutputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1380 · prototype

```
UE_API FOutputBinding * Metasound::FOutputVertexInterfaceData::FindChecked(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690297)

<a id="sym-691337"></a>

## Metasound::FOutputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1381 · prototype

```
UE_API const FOutputBinding * Metasound::FOutputVertexInterfaceData::FindChecked(const FVertexName & InVertexName) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-0691.md#sym-690283)

<a id="sym-691338"></a>

## Metasound::FVertexInterfaceData::FVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1393 · prototype

```
Metasound::FVertexInterfaceData::FVertexInterfaceData()
```

Явное объявление · строки 1393–1393

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691339"></a>

## Metasound::FVertexInterfaceData::FVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1396 · prototype

```
UE_API Metasound::FVertexInterfaceData::FVertexInterfaceData(const FVertexInterface & InVertexInterface)
```

[Разбор связанной реализации](symbols-0691.md#sym-690301)

Комментарий исходника

```
Construct using an FVertexInterface.
```

<a id="sym-691340"></a>

## Metasound::FVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1400 · prototype

```
UE_API void Metasound::FVertexInterfaceData::Bind(const FVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690302)

Комментарий исходника

```
Set vertex data using other vertex data.
```

<a id="sym-691341"></a>

## Metasound::FVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1403 · prototype

```
UE_API void Metasound::FVertexInterfaceData::Bind(FVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690303)

Комментарий исходника

```
Set vertex data using other vertex data.
```

<a id="sym-691342"></a>

## Metasound::FVertexInterfaceData::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1406 · function

```
FInputVertexInterfaceData & Metasound::FVertexInterfaceData::GetInputs()
```

Границы Ctags · строки 1406–1409

```
1408 Возвращает InputVertexInterfaceData
```

<a id="sym-691343"></a>

## Metasound::FVertexInterfaceData::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1412 · function

```
const FInputVertexInterfaceData & Metasound::FVertexInterfaceData::GetInputs() const
```

Границы Ctags · строки 1412–1415

```
1414 Возвращает InputVertexInterfaceData
```

<a id="sym-691344"></a>

## Metasound::FVertexInterfaceData::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1418 · function

```
FOutputVertexInterfaceData & Metasound::FVertexInterfaceData::GetOutputs()
```

Границы Ctags · строки 1418–1421

```
1420 Возвращает OutputVertexInterfaceData
```

<a id="sym-691345"></a>

## Metasound::FVertexInterfaceData::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1424 · function

```
const FOutputVertexInterfaceData & Metasound::FVertexInterfaceData::GetOutputs() const
```

Границы Ctags · строки 1424–1427

```
1426 Возвращает OutputVertexInterfaceData
```

<a id="sym-691346"></a>

## Metasound::GetVertexInterfaceDataState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1448 · prototype

```
void Metasound::GetVertexInterfaceDataState(const FInputVertexInterfaceData & InVertexInterface,TArray<FVertexDataState> & OutState)
```

[Разбор связанной реализации](symbols-0691.md#sym-690306)

Комментарий исходника

```
Caches a representation of the current data references bound to the vertex interface
```

<a id="sym-691347"></a>

## Metasound::GetVertexInterfaceDataState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1450 · prototype

```
void Metasound::GetVertexInterfaceDataState(const FOutputVertexInterfaceData & InVertexInterface,TArray<FVertexDataState> & OutState)
```

[Разбор связанной реализации](symbols-0691.md#sym-690307)

Комментарий исходника

```
Caches a representation of the current data references bound to the vertex interface
```

<a id="sym-691348"></a>

## Metasound::CompareVertexInterfaceDataToPriorState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1453 · prototype

```
void Metasound::CompareVertexInterfaceDataToPriorState(const FInputVertexInterfaceData & InCurrentInterface,const TArray<FVertexDataState> & InPriorState,TSortedVertexNameMap<FAnyDataReference> & OutUpdates)
```

[Разбор связанной реализации](symbols-0691.md#sym-690308)

Комментарий исходника

```
Compares the current data bound to the vertex interface with a prior cached state.
```

<a id="sym-691349"></a>

## Metasound::CompareVertexInterfaceDataToPriorState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVertexData.h, строка 1455 · prototype

```
void Metasound::CompareVertexInterfaceDataToPriorState(const FOutputVertexInterfaceData & InCurrentInterface,const TArray<FVertexDataState> & InPriorState,TSortedVertexNameMap<FAnyDataReference> & OutUpdates)
```

[Разбор связанной реализации](symbols-0691.md#sym-690309)

Комментарий исходника

```
Compares the current data bound to the vertex interface with a prior cached state.
```

<a id="sym-691350"></a>

## Metasound::ADEnvelopeNodePrivate::FEnvState::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 64 · function

```
void Metasound::ADEnvelopeNodePrivate::FEnvState::Reset()
```

AST · строки 64–79

```
66 Записывает в CurrentSampleIndex значение INDEX_NONE
67 Записывает в AttackSampleCount значение 1
68 Записывает в DecaySampleCount значение 1
70 Записывает в AttackCurveFactor значение 0.0f
71 Записывает в DecayCurveFactor значение 0.0f
73 Записывает в StartingEnvelopeValue значение 0.0f
74 Записывает в CurrentEnvelopeValue значение 0.0f
76 Записывает в bLooping значение false
77 Записывает в bHardReset значение false
78 Вызывает EnvEase.Init(0.f, 0.01f)
```

<a id="sym-691351"></a>

## Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetNextEnvelopeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 90 · function

```
void Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetNextEnvelopeOutput(FEnvState & InState,int32 StartFrame,int32 EndFrame,TArray<int32> & OutFinishedFrames,float & OutEnvelopeValue)
```

AST · строки 90–139

```
93 Если (StartFrame > 0 || InState.CurrentSampleIndex == INDEX_NONE)
95   Записывает в OutEnvelopeValue значение 0.0f
96   Завершает вызов без значения
100 Если (InState.CurrentSampleIndex < InState.AttackSampleCount)
102   Если (InState.AttackSampleCount > 1)
104     Объявляет — float AttackFraction = (float)InState.CurrentSampleIndex++ / InState.AttackSampleCount;
105     Записывает в OutEnvelopeValue значение InState.StartingEnvelopeValue + (1.0f - InState.StartingEnvelopeValue) * FMath::Pow(AttackFraction, InState.AttackCurveFactor)
107   Иначе
110     Операция — InState.CurrentSampleIndex++
111     Записывает в OutEnvelopeValue значение 1.f
114 Иначе
116   Объявляет — int32 TotalEnvSampleCount = (InState.AttackSampleCount + InState.DecaySampleCount);
119   Если (InState.CurrentSampleIndex < TotalEnvSampleCount)
121     Объявляет — int32 SampleCountInDecayState = InState.CurrentSampleIndex++ - InState.AttackSampleCount;
122     Объявляет — float DecayFraction = (float)SampleCountInDecayState / InState.DecaySampleCount;
123     Записывает в OutEnvelopeValue значение 1.0f - FMath::Pow(DecayFraction, InState.DecayCurveFactor)
126   Иначе
126     Если (InState.bLooping)
128       Записывает в InState.CurrentSampleIndex значение 0
129       Вызывает OutFinishedFrames.Add(EndFrame)
131     Иначе
134       Записывает в InState.CurrentSampleIndex значение INDEX_NONE
135       Записывает в OutEnvelopeValue значение 0.0f
136       Вызывает OutFinishedFrames.Add(EndFrame)
```

<a id="sym-691352"></a>

## Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetInitialOutputEnvelope

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 141 · function

```
void Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetInitialOutputEnvelope(float & OutputEnvelope)
```

AST · строки 141–144

```
143 Записывает в OutputEnvelope значение 0.f
```

<a id="sym-691353"></a>

## Metasound::ADEnvelopeNodePrivate::TADEnvelope::IsAudio

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 146 · function

```
bool Metasound::ADEnvelopeNodePrivate::TADEnvelope::IsAudio()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-691354"></a>

## Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetNextEnvelopeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 152 · function

```
void Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetNextEnvelopeOutput(FEnvState & InState,int32 StartFrame,int32 EndFrame,TArray<int32> & OutFinishedFrames,FAudioBuffer & OutEnvelopeValue)
```

AST · строки 152–217

```
155 Если (InState.CurrentSampleIndex == INDEX_NONE)
157   Вызывает OutEnvelopeValue.Zero()
158   Завершает вызов без значения
161 Объявляет — float* OutEnvPtr = OutEnvelopeValue.GetData();
162 Цикл — for (int32 i = StartFrame; i < EndFrame; ++i)
165   Если (InState.CurrentSampleIndex < InState.AttackSampleCount)
167     Объявляет — float AttackFraction = (float)InState.CurrentSampleIndex++ / InState.AttackSampleCount;
168     Объявляет — float EnvValue = FMath::Pow(AttackFraction, InState.AttackCurveFactor);
169     Объявляет — float TargetEnvelopeValue = InState.StartingEnvelopeValue + (1.0f - InState.StartingEnvelopeValue) * EnvValue;
170     Вызывает InState.EnvEase.SetValue(TargetEnvelopeValue)
171     Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
172     Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
174   Иначе
176     Объявляет — int32 TotalEnvSampleCount = (InState.AttackSampleCount + InState.DecaySampleCount);
179     Если (InState.CurrentSampleIndex < TotalEnvSampleCount)
181       Объявляет — int32 SampleCountInDecayState = InState.CurrentSampleIndex++ - InState.AttackSampleCount;
182       Объявляет — float DecayFracton = (float)SampleCountInDecayState / InState.DecaySampleCount;
183       Объявляет — float TargetEnvelopeValue = 1.0f - FMath::Pow(DecayFracton, InState.DecayCurveFactor);
184       Вызывает InState.EnvEase.SetValue(TargetEnvelopeValue)
185       Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
186       Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
189     Иначе
189       Если (InState.bLooping)
191         Записывает в InState.StartingEnvelopeValue значение 0.0f
192         Записывает в InState.CurrentEnvelopeValue значение InState.AttackSampleCount? 0.f : 1.f
193         Записывает в InState.CurrentSampleIndex значение 0
194         Вызывает OutFinishedFrames.Add(i)
196       Иначе
198         Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
199         Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
202         Если (InState.EnvEase.IsDone())
205           Объявляет — int32 NumSamplesLeft = EndFrame - i - 1;
206           Если (NumSamplesLeft > 0)
208             Вызывает FMemory::Memzero(&OutEnvPtr[i + 1], sizeof(float) * NumSamplesLeft)
210           Записывает в InState.CurrentSampleIndex значение INDEX_NONE
211           Вызывает OutFinishedFrames.Add(i)
212           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-691355"></a>

## Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetInitialOutputEnvelope

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 219 · function

```
void Metasound::ADEnvelopeNodePrivate::TADEnvelope::GetInitialOutputEnvelope(FAudioBuffer & OutputEnvelope)
```

Передаёт управление OutputEnvelope.Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает OutputEnvelope.Zero()
```

<a id="sym-691356"></a>

## Metasound::ADEnvelopeNodePrivate::TADEnvelope::IsAudio

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 224 · function

```
bool Metasound::ADEnvelopeNodePrivate::TADEnvelope::IsAudio()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–224

```
224 Возвращает true
```

<a id="sym-691357"></a>

## Metasound::TADEnvelopeNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 232 · function

```
const FVertexInterface & Metasound::TADEnvelopeNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 232–254

```
234 Объявляет — using namespace ADEnvelopeVertexNames;
236 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackTime), 0.01f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDecayTime), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackCurve), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDecayCurve), 1.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLooping), false), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputHardReset), false) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnDone)), TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputEnvelopeValue)) ) );
253 Возвращает DefaultInterface
```

<a id="sym-691358"></a>

## Metasound::TADEnvelopeNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 256 · function

```
const FNodeClassMetadata & Metasound::TADEnvelopeNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 256–286

```
258 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = "AD Envelope"; const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ADEnvelopeDisplayNamePattern", "AD Envelope ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("ADEnevelopeDesc", "Generates an attack-decay envelope value output when triggered."); const FVertexInterface NodeInterface = GetDefaultInterface(); const FNodeClassMetadata Metadata { FNodeClassName { "AD Envelope", OperatorName, DataTypeName }, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Envelopes }, { }, FNodeDisplayStyle() }; return Metadata; };
284 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
285 Возвращает Metadata
```

<a id="sym-691359"></a>

## Metasound::TADEnvelopeNodeOperator::GetNodeInfo::__anonb75692050102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 259 · function

```
FNodeClassMetadata Metasound::TADEnvelopeNodeOperator::GetNodeInfo::__anonb75692050102()
```

Лямбда AST · строки 259–282

```
258 Захват лямбды — []
260 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
261 Объявляет — const FName OperatorName = "AD Envelope";
262 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ADEnvelopeDisplayNamePattern", "AD Envelope ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
263 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ADEnevelopeDesc", "Generates an attack-decay envelope value output when triggered.");
264 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
266 Объявляет — const FNodeClassMetadata Metadata { FNodeClassName { "AD Envelope", OperatorName, DataTypeName }, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Envelopes }, { }, FNodeDisplayStyle() };
281 Возвращает Metadata
```

<a id="sym-691360"></a>

## Metasound::TADEnvelopeNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 288 · function

```
TUniquePtr<IOperator> Metasound::TADEnvelopeNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 288–303

```
290 Объявляет — using namespace ADEnvelopeVertexNames;
292 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
294 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
295 Объявляет — FTimeReadRef AttackTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputAttackTime), InParams.OperatorSettings);
296 Объявляет — FTimeReadRef DecayTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputDecayTime), InParams.OperatorSettings);
297 Объявляет — FFloatReadRef AttackCurveFactor = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputAttackCurve), InParams.OperatorSettings);
298 Объявляет — FFloatReadRef DecayCurveFactor = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDecayCurve), InParams.OperatorSettings);
299 Объявляет — FBoolReadRef bLooping = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputLooping), InParams.OperatorSettings);
300 Объявляет — FBoolReadRef bHardReset = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputHardReset), InParams.OperatorSettings);
302 Возвращает MakeUnique<TADEnvelopeNodeOperator<ValueType>>(InParams, TriggerIn, AttackTime, DecayTime, AttackCurveFactor, DecayCurveFactor, bLooping, bHardReset)
```

<a id="sym-691361"></a>

## Metasound::TADEnvelopeNodeOperator::TADEnvelopeNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 305 · function

```
Metasound::TADEnvelopeNodeOperator::TADEnvelopeNodeOperator(const FBuildOperatorParams & InParams,const FTriggerReadRef & InTriggerIn,const FTimeReadRef & InAttackTime,const FTimeReadRef & InDecayTime,const FFloatReadRef & InAttackCurveFactor,const FFloatReadRef & InDecayeCurveFactor,const FBoolReadRef & bInLooping,const FBoolReadRef & bInHardReset)
```

AST · строки 305–325

```
313 Инициализирует — : TriggerAttackIn(InTriggerIn) , AttackTime(InAttackTime) , DecayTime(InDecayTime) , AttackCurveFactor(InAttackCurveFactor) , DecayCurveFactor(InDecayeCurveFactor) , bLooping(bInLooping) , bHardReset(bInHardReset) , OnAttackTrigger(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InParams.OperatorSettings)) , OnDone(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InParams.OperatorSettings)) , OutputEnvelope(TDataWriteReferenceFactory<ValueType>::CreateExplicitArgs(InParams.OperatorSettings))
324 Вызывает Reset(InParams)
```

<a id="sym-691362"></a>

## Metasound::TADEnvelopeNodeOperator::~TADEnvelopeNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 327 · prototype

```
Metasound::TADEnvelopeNodeOperator::~TADEnvelopeNodeOperator()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691363"></a>

## Metasound::TADEnvelopeNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 330 · function

```
void Metasound::TADEnvelopeNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 330–341

```
332 Объявляет — using namespace ADEnvelopeVertexNames;
334 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), TriggerAttackIn)
335 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackTime), AttackTime)
336 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDecayTime), DecayTime)
337 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackCurve), AttackCurveFactor)
338 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDecayCurve), DecayCurveFactor)
339 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLooping), bLooping)
340 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputHardReset), bHardReset)
```

<a id="sym-691364"></a>

## Metasound::TADEnvelopeNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 343 · function

```
void Metasound::TADEnvelopeNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 343–350

```
345 Объявляет — using namespace ADEnvelopeVertexNames;
347 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnTrigger), OnAttackTrigger)
348 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnDone), OnDone)
349 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputEnvelopeValue), OutputEnvelope)
```

<a id="sym-691365"></a>

## Metasound::TADEnvelopeNodeOperator::UpdateParams

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 352 · function

```
void Metasound::TADEnvelopeNodeOperator::UpdateParams()
```

AST · строки 352–365

```
354 Объявляет — float AttackTimeSeconds = AttackTime->GetSeconds();
355 Объявляет — float DecayTimeSeconds = DecayTime->GetSeconds();
356 Записывает в EnvState.AttackSampleCount значение FMath::Max(0, SampleRate * AttackTimeSeconds)
359 Объявляет — const int32 DecaySampleCountMin = (EnvState.AttackSampleCount? 0 : 1);
360 Записывает в EnvState.DecaySampleCount значение FMath::Max(DecaySampleCountMin, SampleRate * DecayTimeSeconds)
361 Записывает в EnvState.AttackCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, *AttackCurveFactor)
362 Записывает в EnvState.DecayCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, *DecayCurveFactor)
363 Записывает в EnvState.bLooping значение *bLooping
364 Записывает в EnvState.bHardReset значение *bHardReset
```

<a id="sym-691366"></a>

## Metasound::TADEnvelopeNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 367 · function

```
void Metasound::TADEnvelopeNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 367–385

```
369 Записывает в NumFramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
372 Если (ADEnvelopeNodePrivate::TADEnvelope<ValueType>::IsAudio())
374   Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
376 Иначе
378   Записывает в SampleRate значение InParams.OperatorSettings.GetActualBlockRate()
381 Вызывает OnAttackTrigger->Reset()
382 Вызывает OnDone->Reset()
383 Вызывает ADEnvelopeNodePrivate::TADEnvelope<ValueType>::GetInitialOutputEnvelope(*OutputEnvelope)
384 Вызывает EnvState.Reset()
```

<a id="sym-691367"></a>

## Metasound::TADEnvelopeNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 387 · function

```
void Metasound::TADEnvelopeNodeOperator::Execute()
```

AST · строки 387–432

```
389 Объявляет — using namespace ADEnvelopeNodePrivate;
391 Вызывает OnAttackTrigger->AdvanceBlock()
392 Вызывает OnDone->AdvanceBlock()
395 Вызывает UpdateParams()
397 Вызывает TriggerAttackIn->ExecuteBlock( // OnPreTrigger [&](int32 StartFrame, int32 EndFrame) { TArray<int32> FinishedFrames; TADEnvelope<ValueType>::GetNextEnvelopeOutput(EnvState, StartFrame, EndFrame, FinishedFrames, *OutputEnvelope); for (int32 FrameFinished : FinishedFrames) { OnDone->TriggerFrame(FrameFinished); } }, // OnTrigger [&](int32 StartFrame, int32 EndFrame) { // Get latest params UpdateParams(); // Set the sample index to the top of the envelope EnvState.CurrentSampleIndex = 0; EnvState.StartingEnvelopeValue = EnvState.bHardReset ? 0 : EnvState.CurrentEnvelopeValue; EnvState.EnvEase.SetValue(EnvState.StartingEnvelopeValue, true /* bInit */); // Generate the output (this will no-op if we're block rate) TArray<int32> FinishedFrames; TADEnvelope<ValueType>::GetNextEnvelopeOutput(EnvState, StartFrame, EndFrame, FinishedFrames, *OutputEnvelope); for (int32 FrameFinished : FinishedFrames) { OnDone->TriggerFrame(FrameFinished); } // Forward the trigger OnAttackTrigger->TriggerFrame(StartFrame); } )
```

<a id="sym-691368"></a>

## Metasound::TADEnvelopeNodeOperator::Execute::__anonb75692050202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 400 · function

```
Metasound::TADEnvelopeNodeOperator::Execute::__anonb75692050202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 400–408

```
399 Захват лямбды — [&]
401 Объявляет — TArray<int32> FinishedFrames;
402 Вызывает TADEnvelope<ValueType>::GetNextEnvelopeOutput(EnvState, StartFrame, EndFrame, FinishedFrames, *OutputEnvelope)
404 Перебор — for (int32 FrameFinished : FinishedFrames)
406   Вызывает OnDone->TriggerFrame(FrameFinished)
```

<a id="sym-691369"></a>

## Metasound::TADEnvelopeNodeOperator::Execute::__anonb75692050302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADEnvelopeNode.cpp, строка 411 · function

```
Metasound::TADEnvelopeNodeOperator::Execute::__anonb75692050302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 411–430

```
410 Захват лямбды — [&]
413 Вызывает UpdateParams()
416 Записывает в EnvState.CurrentSampleIndex значение 0
417 Записывает в EnvState.StartingEnvelopeValue значение EnvState.bHardReset ? 0 : EnvState.CurrentEnvelopeValue
418 Вызывает EnvState.EnvEase.SetValue(EnvState.StartingEnvelopeValue, true /* bInit */)
421 Объявляет — TArray<int32> FinishedFrames;
422 Вызывает TADEnvelope<ValueType>::GetNextEnvelopeOutput(EnvState, StartFrame, EndFrame, FinishedFrames, *OutputEnvelope)
423 Перебор — for (int32 FrameFinished : FinishedFrames)
425   Вызывает OnDone->TriggerFrame(FrameFinished)
429 Вызывает OnAttackTrigger->TriggerFrame(StartFrame)
```

<a id="sym-691370"></a>

## Metasound::ADSREnvelopeNodePrivate::FEnvState::IsTriggered

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 82 · function

```
bool Metasound::ADSREnvelopeNodePrivate::FEnvState::IsTriggered() const
```

Результат определяет оператор != для левого операнда CurrentSampleIndex и правого операнда INDEX_NONE.

AST · строки 82–85

```
84 Возвращает CurrentSampleIndex != INDEX_NONE
```

<a id="sym-691371"></a>

## Metasound::ADSREnvelopeNodePrivate::FEnvState::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 87 · function

```
void Metasound::ADSREnvelopeNodePrivate::FEnvState::Reset()
```

AST · строки 87–109

```
89 Записывает в CurrentSampleIndex значение INDEX_NONE
91 Записывает в AttackSampleCount значение 0
92 Записывает в DecaySampleCount значение 0
93 Записывает в ReleaseSampleCount значение 0
95 Записывает в SustainLevel значение 0.0f
97 Записывает в AttackCurveFactor значение 0.0f
98 Записывает в DecayCurveFactor значение 0.0f
99 Записывает в ReleaseCurveFactor значение 0.0f
101 Записывает в StartingEnvelopeValue значение 0.0f
102 Записывает в CurrentEnvelopeValue значение 0.0f
103 Записывает в EnvelopeValueAtReleaseStart значение 0.0f
105 Записывает в bHardReset значение false
106 Записывает в bIsInRelease значение false
108 Вызывает EnvEase.Init(0.f, 0.1f)
```

<a id="sym-691372"></a>

## Metasound::ADSREnvelopeNodePrivate::FFloatADSREnvelope::GetInitialOutputEnvelope

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 115 · function

```
void Metasound::ADSREnvelopeNodePrivate::FFloatADSREnvelope::GetInitialOutputEnvelope(float & OutputEnvelope)
```

AST · строки 115–118

```
117 Записывает в OutputEnvelope значение 0.f
```

<a id="sym-691373"></a>

## Metasound::ADSREnvelopeNodePrivate::FFloatADSREnvelope::GetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 120 · function

```
float Metasound::ADSREnvelopeNodePrivate::FFloatADSREnvelope::GetSampleRate(const FOperatorSettings & InOperatorSettings)
```

Возвращает результат InOperatorSettings.GetActualBlockRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает InOperatorSettings.GetActualBlockRate()
```

<a id="sym-691374"></a>

## Metasound::ADSREnvelopeNodePrivate::FFloatADSREnvelope::GetNextEnvelopeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 125 · function

```
void Metasound::ADSREnvelopeNodePrivate::FFloatADSREnvelope::GetNextEnvelopeOutput(FEnvState & InState,int32 StartFrame,int32 EndFrame,TArray<int32> & OutOnDecayFrames,TArray<int32> & OutOnSustainFrames,TArray<int32> & OutOnDoneFrames,float & OutEnvelopeValue)
```

AST · строки 125–221

```
128 Если (StartFrame > 0)
130   Завершает вызов без значения
133 Если (InState.CurrentSampleIndex == INDEX_NONE)
135   Записывает в OutEnvelopeValue значение 0.0f
136   Завершает вызов без значения
140 Если (InState.bIsInRelease)
142   Объявляет — int32 SampleStartOfRelease = InState.AttackSampleCount + InState.DecaySampleCount;
143   Если (InState.CurrentSampleIndex < SampleStartOfRelease)
145     Записывает в InState.EnvelopeValueAtReleaseStart значение InState.CurrentEnvelopeValue
146     Записывает в InState.CurrentSampleIndex значение InState.AttackSampleCount + InState.DecaySampleCount
151 Если (InState.CurrentSampleIndex < InState.AttackSampleCount)
153   Объявляет — float AttackFraction = (float)++(InState.CurrentSampleIndex) / InState.AttackSampleCount;
154   Объявляет — float EnvValue = FMath::Pow(AttackFraction, InState.AttackCurveFactor);
155   Объявляет — float TargeEnvelopeValue = InState.StartingEnvelopeValue + (1.0f - InState.StartingEnvelopeValue) * EnvValue;
156   Вызывает InState.EnvEase.SetValue(TargeEnvelopeValue, true /* bInit */)
157   Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
158   Записывает в OutEnvelopeValue значение InState.CurrentEnvelopeValue
160   Если (InState.CurrentSampleIndex == InState.AttackSampleCount)
162     Вызывает OutOnDecayFrames.Add(0)
165     Если (InState.DecaySampleCount == 0)
167       Вызывает OutOnSustainFrames.Add(0)
172 Иначе
175   Объявляет — int32 DecayEnvSampleCount = (InState.AttackSampleCount + InState.DecaySampleCount);
176   Если (InState.CurrentSampleIndex < DecayEnvSampleCount)
178     Объявляет — int32 SampleCountInDecayState = InState.CurrentSampleIndex++ - InState.AttackSampleCount;
179     Объявляет — float DecayFracton = (float)SampleCountInDecayState / InState.DecaySampleCount;
180     Объявляет — float TargetEnvelopeValue = 1.0f - (1.0f - InState.SustainLevel) * FMath::Pow(DecayFracton, InState.DecayCurveFactor);
181     Вызывает InState.EnvEase.SetValue(TargetEnvelopeValue)
182     Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
183     Записывает в OutEnvelopeValue значение InState.CurrentEnvelopeValue
185     Если (InState.CurrentSampleIndex == DecayEnvSampleCount)
187       Вызывает OutOnSustainFrames.Add(0)
191   Иначе
191     Если (!InState.bIsInRelease)
193       Вызывает InState.EnvEase.SetValue(InState.SustainLevel)
194       Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
195       Записывает в OutEnvelopeValue значение InState.CurrentEnvelopeValue
196       Записывает в InState.EnvelopeValueAtReleaseStart значение OutEnvelopeValue
199     Иначе
201       Объявляет — int32 ReleaseEnvSampleCount = (InState.AttackSampleCount + InState.DecaySampleCount + InState.ReleaseSampleCount);
203       Если (InState.CurrentSampleIndex < ReleaseEnvSampleCount)
205         Объявляет — int32 SampleCountInReleaseState = InState.CurrentSampleIndex++ - InState.DecaySampleCount - InState.AttackSampleCount;
206         Объявляет — float ReleaseFraction = (float)SampleCountInReleaseState / InState.ReleaseSampleCount;
207         Объявляет — float TargetEnvelopeValue = InState.EnvelopeValueAtReleaseStart * (1.0f - FMath::Pow(ReleaseFraction, InState.ReleaseCurveFactor));
208         Вызывает InState.EnvEase.SetValue(TargetEnvelopeValue)
209         Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
210         Записывает в OutEnvelopeValue значение InState.CurrentEnvelopeValue
213       Иначе
215         Записывает в InState.CurrentSampleIndex значение INDEX_NONE
216         Записывает в OutEnvelopeValue значение 0.0f
217         Вызывает OutOnDoneFrames.Add(EndFrame)
```

<a id="sym-691375"></a>

## Metasound::ADSREnvelopeNodePrivate::FAudioADSREnvelope::GetInitialOutputEnvelope

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 226 · function

```
void Metasound::ADSREnvelopeNodePrivate::FAudioADSREnvelope::GetInitialOutputEnvelope(FAudioBuffer & OutputEnvelope)
```

Передаёт управление OutputEnvelope.Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает OutputEnvelope.Zero()
```

<a id="sym-691376"></a>

## Metasound::ADSREnvelopeNodePrivate::FAudioADSREnvelope::GetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 231 · function

```
float Metasound::ADSREnvelopeNodePrivate::FAudioADSREnvelope::GetSampleRate(const FOperatorSettings & InOperatorSettings)
```

Возвращает результат InOperatorSettings.GetSampleRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает InOperatorSettings.GetSampleRate()
```

<a id="sym-691377"></a>

## Metasound::ADSREnvelopeNodePrivate::FAudioADSREnvelope::GetNextEnvelopeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 236 · function

```
void Metasound::ADSREnvelopeNodePrivate::FAudioADSREnvelope::GetNextEnvelopeOutput(FEnvState & InState,int32 StartFrame,int32 EndFrame,TArray<int32> & OutOnDecayFrames,TArray<int32> & OutOnSustainFrames,TArray<int32> & OutOnDoneFrames,FAudioBuffer & OutEnvelopeValue)
```

AST · строки 236–379

```
239 Если (InState.CurrentSampleIndex == INDEX_NONE)
241   Вызывает OutEnvelopeValue.Zero()
242   Завершает вызов без значения
246 Если (InState.bIsInRelease)
248   Объявляет — int32 SampleStartOfRelease = InState.AttackSampleCount + InState.DecaySampleCount;
249   Если (InState.CurrentSampleIndex <= SampleStartOfRelease)
251     Записывает в InState.EnvelopeValueAtReleaseStart значение InState.CurrentEnvelopeValue
252     Записывает в InState.CurrentSampleIndex значение SampleStartOfRelease
259 Объявляет — int32 EndAttackFrame = StartFrame;
260 Объявляет — int32 EndDecayFrame = StartFrame;
262 Объявляет — float* OutEnvPtr = OutEnvelopeValue.GetData();
263 Объявляет — int32 AttackSamplesLeft = InState.AttackSampleCount - InState.CurrentSampleIndex;
266 Если (AttackSamplesLeft > 0)
268   Записывает в EndAttackFrame значение FMath::Max(1, FMath::Min(StartFrame + AttackSamplesLeft, EndFrame))
269   Цикл — for (int32 i = StartFrame; i < EndAttackFrame; ++i)
271     Объявляет — float AttackFraction = (float)++(InState.CurrentSampleIndex) / InState.AttackSampleCount;
272     Объявляет — float EnvValue = FMath::Pow(AttackFraction, InState.AttackCurveFactor);
273     Записывает в OutEnvPtr[i] значение InState.StartingEnvelopeValue + (1.0f - InState.StartingEnvelopeValue) * EnvValue
276   Записывает в InState.CurrentEnvelopeValue значение OutEnvPtr[EndAttackFrame - 1]
277   Вызывает InState.EnvEase.SetValue(InState.CurrentEnvelopeValue, true /* bInit */)
280   Если (InState.CurrentSampleIndex == InState.AttackSampleCount)
282     Вызывает OutOnDecayFrames.Add(EndAttackFrame)
285     Если (InState.DecaySampleCount == 0)
287       Вызывает OutOnSustainFrames.Add(EndAttackFrame)
293 Если (EndAttackFrame < EndFrame)
295   Объявляет — int32 DecaySampelsFromStart = InState.AttackSampleCount + InState.DecaySampleCount;
296   Объявляет — int32 DecaySamplesLeft = DecaySampelsFromStart - InState.CurrentSampleIndex;
298   Если (DecaySamplesLeft > 0)
300     Записывает в EndDecayFrame значение FMath::Min(StartFrame + EndAttackFrame + DecaySamplesLeft, EndFrame)
302     Цикл — for (int32 i = EndAttackFrame; i < EndDecayFrame; ++i)
304       Объявляет — int32 SampleCountInDecayState = InState.CurrentSampleIndex++ - InState.AttackSampleCount;
305       Объявляет — float DecayFracton = (float)SampleCountInDecayState / InState.DecaySampleCount;
306       Объявляет — float TargetEnvelopeValue = 1.0f - (1.0f - InState.SustainLevel) * FMath::Pow(DecayFracton, InState.DecayCurveFactor);
307       Вызывает InState.EnvEase.SetValue(TargetEnvelopeValue)
308       Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
309       Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
313     Если (InState.CurrentSampleIndex == DecaySampelsFromStart)
315       Вызывает OutOnSustainFrames.Add(EndDecayFrame)
321   Если (EndDecayFrame < EndFrame)
324     Если (!InState.bIsInRelease)
327       Цикл — for (int32 i = EndDecayFrame; i < EndFrame; ++i)
329         Вызывает InState.EnvEase.SetValue(InState.SustainLevel)
330         Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
331         Записывает в InState.EnvelopeValueAtReleaseStart значение InState.CurrentEnvelopeValue
332         Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
336     Иначе
338       Объявляет — int32 ReleaseSamplesLeft = (InState.AttackSampleCount + InState.DecaySampleCount + InState.ReleaseSampleCount) - InState.CurrentSampleIndex;
340       Объявляет — int32 EndReleaseFrame = FMath::Min(StartFrame + ReleaseSamplesLeft, EndFrame);
341       Цикл — for (int32 i = EndDecayFrame; i < EndReleaseFrame; ++i)
343         Объявляет — int32 SampleCountInReleaseState = InState.CurrentSampleIndex++ - InState.DecaySampleCount - InState.AttackSampleCount;
344         Объявляет — float ReleaseFraction = (float)SampleCountInReleaseState / InState.ReleaseSampleCount;
345         Объявляет — float TargetEnvelopeValue = InState.EnvelopeValueAtReleaseStart * (1.0 - FMath::Pow(ReleaseFraction, InState.ReleaseCurveFactor));
346         Вызывает InState.EnvEase.SetValue(TargetEnvelopeValue)
347         Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
348         Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
352       Если (EndReleaseFrame < EndFrame)
354         Вызывает InState.EnvEase.SetValue(0.f)
355         Цикл — for (int32 i = EndReleaseFrame; i < EndFrame; ++i)
357           Записывает в InState.CurrentEnvelopeValue значение InState.EnvEase.GetNextValue()
358           Записывает в OutEnvPtr[i] значение InState.CurrentEnvelopeValue
361           Если (InState.EnvEase.IsDone())
364             Объявляет — int32 NumSamplesLeft = EndFrame - i - 1;
365             Если (NumSamplesLeft > 0)
367               Вызывает FMemory::Memzero(&OutEnvPtr[i + 1], sizeof(float) * NumSamplesLeft)
370             Записывает в InState.CurrentSampleIndex значение INDEX_NONE
371             Вызывает OutOnDoneFrames.Add(i)
372             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-691378"></a>

## Metasound::TADSREnvelopeNodeOperator::FTriggerIterator::FTriggerIterator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 402 · function

```
Metasound::TADSREnvelopeNodeOperator::FTriggerIterator::FTriggerIterator(const FTrigger & InAttackTrigger,const FTrigger & InReleaseTrigger,int32 InNumFramesPerBlock)
```

AST · строки 402–426

```
403 Инициализирует — : AttackTrigger(InAttackTrigger) , ReleaseTrigger(InReleaseTrigger) , NumFramesPerBlock(InNumFramesPerBlock)
407 Если (AttackTrigger.NumTriggeredInBlock() > 0)
409   Записывает в NextAttackFrame значение AttackTrigger[0]
410   Операция — AttackTriggerIndex++
412 Иначе
414   Записывает в NextAttackFrame значение NumFramesPerBlock
417 Если (ReleaseTrigger.NumTriggeredInBlock() > 0)
419   Записывает в NextReleaseFrame значение ReleaseTrigger[0]
420   Операция — ReleaseTriggerIndex++
422 Иначе
424   Записывает в NextReleaseFrame значение NumFramesPerBlock
```

<a id="sym-691379"></a>

## Metasound::TADSREnvelopeNodeOperator::FTriggerIterator::NextTrigger

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 428 · function

```
FTriggerInfo Metasound::TADSREnvelopeNodeOperator::FTriggerIterator::NextTrigger(bool EnvelopeIsTriggered)
```

AST · строки 428–490

```
430 Объявляет — FTriggerInfo Info;
438 Если (NextAttackFrame == NextReleaseFrame && EnvelopeIsTriggered && NextReleaseFrame < NumFramesPerBlock)
440   Записывает в Info.Type значение ETriggerType::Release
441   Записывает в Info.FrameIndex значение NextReleaseFrame
443   Если (ReleaseTriggerIndex < ReleaseTrigger.NumTriggeredInBlock())
445     Записывает в NextReleaseFrame значение ReleaseTrigger[ReleaseTriggerIndex]
446     Операция — ReleaseTriggerIndex++
448   Иначе
450     Записывает в NextReleaseFrame значение NumFramesPerBlock
453 Иначе
453   Если ((NextAttackFrame <= NextReleaseFrame) && (NextAttackFrame < NumFramesPerBlock))
455     Записывает в Info.Type значение ETriggerType::Attack
456     Записывает в Info.FrameIndex значение NextAttackFrame
458     Если (AttackTriggerIndex < AttackTrigger.NumTriggeredInBlock())
460       Записывает в NextAttackFrame значение AttackTrigger[AttackTriggerIndex]
461       Операция — AttackTriggerIndex++
463     Иначе
465       Записывает в NextAttackFrame значение NumFramesPerBlock
468   Иначе
468     Если (NextReleaseFrame < NumFramesPerBlock)
470       Записывает в Info.Type значение ETriggerType::Release
471       Записывает в Info.FrameIndex значение NextReleaseFrame
473       Если (ReleaseTriggerIndex < ReleaseTrigger.NumTriggeredInBlock())
475         Записывает в NextReleaseFrame значение ReleaseTrigger[ReleaseTriggerIndex]
476         Операция — ReleaseTriggerIndex++
478       Иначе
480         Записывает в NextReleaseFrame значение NumFramesPerBlock
483     Иначе
485       Записывает в Info.Type значение ETriggerType::None
486       Записывает в Info.FrameIndex значение NumFramesPerBlock
489 Возвращает Info
```

<a id="sym-691380"></a>

## Metasound::TADSREnvelopeNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 505 · function

```
const FVertexInterface & Metasound::TADSREnvelopeNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 505–533

```
507 Объявляет — using namespace ADSREnvelopeVertexNames;
509 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReleaseTrigger)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackTime), 0.01f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDecayTime), 0.2f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSustainLevel), 0.5f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReleaseTime), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackCurve), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDecayCurve), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReleaseCurve), 1.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputHardReset), false) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnAttackTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnDecayTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSustainTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnReleaseTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnDone)), TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputEnvelopeValue)) ) );
532 Возвращает DefaultInterface
```

<a id="sym-691381"></a>

## Metasound::TADSREnvelopeNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 535 · function

```
const FNodeClassMetadata & Metasound::TADSREnvelopeNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 535–565

```
537 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = "ADSR Envelope"; const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ADSREnvelopeDisplayNamePattern", "ADSR Envelope ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("ADSREnevelopeDesc", "Generates an attack-decay-sustain-release envelope value output when triggered."); const FVertexInterface NodeInterface = GetDefaultInterface(); const FNodeClassMetadata Metadata { FNodeClassName { "ADSR Envelope", OperatorName, DataTypeName }, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Envelopes }, { }, FNodeDisplayStyle() }; return Metadata; };
563 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
564 Возвращает Metadata
```

<a id="sym-691382"></a>

## Metasound::TADSREnvelopeNodeOperator::GetNodeInfo::__anon1b37c30a0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 538 · function

```
FNodeClassMetadata Metasound::TADSREnvelopeNodeOperator::GetNodeInfo::__anon1b37c30a0102()
```

Лямбда AST · строки 538–561

```
537 Захват лямбды — []
539 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
540 Объявляет — const FName OperatorName = "ADSR Envelope";
541 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ADSREnvelopeDisplayNamePattern", "ADSR Envelope ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
542 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ADSREnevelopeDesc", "Generates an attack-decay-sustain-release envelope value output when triggered.");
543 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
545 Объявляет — const FNodeClassMetadata Metadata { FNodeClassName { "ADSR Envelope", OperatorName, DataTypeName }, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Envelopes }, { }, FNodeDisplayStyle() };
560 Возвращает Metadata
```

<a id="sym-691383"></a>

## Metasound::TADSREnvelopeNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 581 · function

```
TUniquePtr<IOperator> Metasound::TADSREnvelopeNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 581–603

```
583 Объявляет — using namespace ADSREnvelopeVertexNames;
585 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
587 Объявляет — FOperatorArgs Args { InParams, InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputAttackTrigger), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReleaseTrigger), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputAttackTime), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputDecayTime), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputSustainLevel), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputReleaseTime), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputAttackCurve), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDecayCurve), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputReleaseCurve), InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputHardReset), InParams.OperatorSettings) };
602 Возвращает MakeUnique<TADSREnvelopeNodeOperator<EnvelopeClass, ValueType>>(Args)
```

<a id="sym-691384"></a>

## Metasound::TADSREnvelopeNodeOperator::TADSREnvelopeNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 605 · function

```
Metasound::TADSREnvelopeNodeOperator::TADSREnvelopeNodeOperator(const FOperatorArgs & InArgs)
```

AST · строки 605–622

```
606 Инициализирует — : TriggerAttackIn(InArgs.TriggerAttackIn) , TriggerReleaseIn(InArgs.TriggerReleaseIn) , AttackTime(InArgs.AttackTime) , DecayTime(InArgs.DecayTime) , SustainLevel(InArgs.SustainLevel) , ReleaseTime(InArgs.ReleaseTime) , AttackCurveFactor(InArgs.AttackCurveFactor) , DecayCurveFactor(InArgs.DecayCurveFactor) , ReleaseCurveFactor(InArgs.ReleaseCurveFactor) , bHardReset(InArgs.bInHardReset) , OnDecayTrigger(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InArgs.BuildOperatorParams.OperatorSettings)) , OnSustainTrigger(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InArgs.BuildOperatorParams.OperatorSettings)) , OnDone(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InArgs.BuildOperatorParams.OperatorSettings)) , OutputEnvelope(TDataWriteReferenceFactory<ValueType>::CreateExplicitArgs(InArgs.BuildOperatorParams.OperatorSettings))
621 Вызывает Reset(InArgs.BuildOperatorParams)
```

<a id="sym-691385"></a>

## Metasound::TADSREnvelopeNodeOperator::~TADSREnvelopeNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 624 · prototype

```
Metasound::TADSREnvelopeNodeOperator::~TADSREnvelopeNodeOperator()
```

Явное объявление · строки 624–624

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691386"></a>

## Metasound::TADSREnvelopeNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 626 · function

```
void Metasound::TADSREnvelopeNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 626–640

```
628 Объявляет — using namespace ADSREnvelopeVertexNames;
630 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackTrigger), TriggerAttackIn)
631 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReleaseTrigger), TriggerReleaseIn)
632 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackTime), AttackTime)
633 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDecayTime), DecayTime)
634 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSustainLevel), SustainLevel)
635 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReleaseTime), ReleaseTime)
636 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackCurve), AttackCurveFactor)
637 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDecayCurve), DecayCurveFactor)
638 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReleaseCurve), ReleaseCurveFactor)
639 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputHardReset), bHardReset)
```

<a id="sym-691387"></a>

## Metasound::TADSREnvelopeNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 642 · function

```
void Metasound::TADSREnvelopeNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 642–652

```
644 Объявляет — using namespace ADSREnvelopeVertexNames;
646 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnAttackTrigger), TriggerAttackIn)
647 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnDecayTrigger), OnDecayTrigger)
648 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnSustainTrigger), OnSustainTrigger)
649 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnReleaseTrigger), TriggerReleaseIn)
650 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnDone), OnDone)
651 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputEnvelopeValue), OutputEnvelope)
```

<a id="sym-691388"></a>

## Metasound::TADSREnvelopeNodeOperator::UpdateParams

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 654 · function

```
void Metasound::TADSREnvelopeNodeOperator::UpdateParams()
```

AST · строки 654–671

```
658 Объявляет — static constexpr float MaxSegmentSampleCount = static_cast<float>(TNumericLimits<int32>::Max() / 4);
660 Объявляет — float AttackTimeSeconds = AttackTime->GetSeconds();
661 Объявляет — float DecayTimeSeconds = DecayTime->GetSeconds();
662 Объявляет — float ReleaseTimeSeconds = ReleaseTime->GetSeconds();
663 Записывает в EnvState.AttackSampleCount значение FMath::Max(1, static_cast<int32>(FMath::Min(SampleRate * FMath::Max(0.0f, AttackTimeSeconds), MaxSegmentSampleCount)))
664 Записывает в EnvState.DecaySampleCount значение FMath::Max(0, static_cast<int32>(FMath::Min(SampleRate * FMath::Max(0.0f, DecayTimeSeconds), MaxSegmentSampleCount)))
665 Записывает в EnvState.SustainLevel значение FMath::Clamp(*SustainLevel, 0.0f, 1.0f)
666 Записывает в EnvState.ReleaseSampleCount значение FMath::Max(0, static_cast<int32>(FMath::Min(SampleRate * FMath::Max(0.0f, ReleaseTimeSeconds), MaxSegmentSampleCount)))
667 Записывает в EnvState.AttackCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, *AttackCurveFactor)
668 Записывает в EnvState.DecayCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, *DecayCurveFactor)
669 Записывает в EnvState.ReleaseCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, *ReleaseCurveFactor)
670 Записывает в EnvState.bHardReset значение *bHardReset
```

<a id="sym-691389"></a>

## Metasound::TADSREnvelopeNodeOperator::ProcessEnvelopeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 673 · function

```
void Metasound::TADSREnvelopeNodeOperator::ProcessEnvelopeOutput(int32 InStartFrame,int32 InEndFrame)
```

AST · строки 673–694

```
675 Объявляет — TArray<int32> OnDecayFrames;
676 Объявляет — TArray<int32> OnSustainFrames;
677 Объявляет — TArray<int32> OnDoneFrames;
678 Вызывает EnvelopeClass::GetNextEnvelopeOutput(EnvState, InStartFrame, InEndFrame, OnDecayFrames, OnSustainFrames, OnDoneFrames, *OutputEnvelope)
680 Перебор — for (int32 OnDecayFrame : OnDecayFrames)
682   Вызывает OnDecayTrigger->TriggerFrame(OnDecayFrame)
685 Перебор — for (int32 OnSustainFrame : OnSustainFrames)
687   Вызывает OnSustainTrigger->TriggerFrame(OnSustainFrame)
690 Перебор — for (int32 OnDoneFrame : OnDoneFrames)
692   Вызывает OnDone->TriggerFrame(OnDoneFrame)
```

<a id="sym-691390"></a>

## Metasound::TADSREnvelopeNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 696 · function

```
void Metasound::TADSREnvelopeNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 696–707

```
698 Записывает в NumFramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
700 Записывает в SampleRate значение EnvelopeClass::GetSampleRate(InParams.OperatorSettings)
701 Вызывает EnvelopeClass::GetInitialOutputEnvelope(*OutputEnvelope)
702 Вызывает EnvState.Reset()
704 Вызывает OnDecayTrigger->Reset()
705 Вызывает OnSustainTrigger->Reset()
706 Вызывает OnDone->Reset()
```

<a id="sym-691391"></a>

## Metasound::TADSREnvelopeNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundADSREnvelopeNode.cpp, строка 709 · function

```
void Metasound::TADSREnvelopeNodeOperator::Execute()
```

AST · строки 709–758

```
711 Объявляет — using namespace ADSREnvelopeNodePrivate;
713 Вызывает OnDecayTrigger->AdvanceBlock()
714 Вызывает OnSustainTrigger->AdvanceBlock()
715 Вызывает OnDone->AdvanceBlock()
717 Объявляет — FTriggerIterator TriggerIter(*TriggerAttackIn, *TriggerReleaseIn, NumFramesPerBlock);
719 Объявляет — FTriggerInfo NextTrigger = TriggerIter.NextTrigger(EnvState.IsTriggered());
720 Если (NextTrigger.FrameIndex > 0)
723   Вызывает ProcessEnvelopeOutput(0, NextTrigger.FrameIndex)
726 Цикл с условием — while (NextTrigger.Type != ETriggerType::None)
728   Объявляет — FTriggerInfo CurrentTrigger = NextTrigger;
729   Записывает в NextTrigger значение TriggerIter.NextTrigger(EnvState.IsTriggered())
731   Выбор ветви — switch (CurrentTrigger.Type)
733     Ветка ETriggerType::Attack
735       Вызывает UpdateParams()
737       Записывает в EnvState.CurrentSampleIndex значение 0
738       Записывает в EnvState.StartingEnvelopeValue значение EnvState.bHardReset ? 0 : EnvState.CurrentEnvelopeValue
739       Вызывает EnvState.EnvEase.SetValue(EnvState.StartingEnvelopeValue, true /* bInit */)
740       Записывает в EnvState.bIsInRelease значение false
742       Выходит из ближайшего цикла или switch — break;
744     Ветка ETriggerType::Release
746       Записывает в EnvState.bIsInRelease значение true
748       Выходит из ближайшего цикла или switch — break;
750     Ветка default
752       Вызывает checkNoEntry()
756   Вызывает ProcessEnvelopeOutput(CurrentTrigger.FrameIndex, NextTrigger.FrameIndex)
```

<a id="sym-691392"></a>

## Metasound::MetasoundAbsNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 28 · function

```
FNodeClassMetadata Metasound::MetasoundAbsNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 28–46

```
30 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "AbsoluteValue", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Math }, { }, FNodeDisplayStyle{} };
45 Возвращает Metadata
```

<a id="sym-691393"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 57 · function

```
void Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs(const int32 In,int32 & OutAbs)
```

AST · строки 57–60

```
59 Записывает в OutAbs значение FMath::Abs(In)
```

<a id="sym-691394"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 62 · function

```
TDataReadReference<int32> Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef(const FBuildOperatorParams & InParams)
```

AST · строки 62–67

```
64 Объявляет — using namespace AbsVertexNames;
65 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
66 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691395"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 73 · function

```
void Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs(const float In,float & OutAbs)
```

AST · строки 73–76

```
75 Записывает в OutAbs значение FMath::Abs(In)
```

<a id="sym-691396"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 78 · function

```
TDataReadReference<float> Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef(const FBuildOperatorParams & InParams)
```

AST · строки 78–83

```
80 Объявляет — using namespace AbsVertexNames;
81 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
82 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691397"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::IsAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 85 · function

```
bool Metasound::MetasoundAbsNodePrivate::TAbs::IsAudioBuffer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-691398"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 91 · function

```
void Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs(const FTime & In,FTime & OutAbs)
```

AST · строки 91–94

```
93 Записывает в OutAbs значение FTime(FMath::Abs(In.GetSeconds()))
```

<a id="sym-691399"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 96 · function

```
TDataReadReference<FTime> Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef(const FBuildOperatorParams & InParams)
```

AST · строки 96–101

```
98 Объявляет — using namespace AbsVertexNames;
99 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
100 Возвращает InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691400"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::IsAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 103 · function

```
bool Metasound::MetasoundAbsNodePrivate::TAbs::IsAudioBuffer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-691401"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 109 · function

```
void Metasound::MetasoundAbsNodePrivate::TAbs::GetAbs(const FAudioBuffer & In,FAudioBuffer & OutAbs)
```

AST · строки 109–115

```
111 Объявляет — TArrayView<float> OutAbsView(OutAbs.GetData(), OutAbs.Num());
112 Объявляет — TArrayView<const float> InView(In.GetData(), OutAbs.Num());
114 Вызывает Audio::ArrayAbs(InView, OutAbsView)
```

<a id="sym-691402"></a>

## Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 117 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundAbsNodePrivate::TAbs::CreateInRef(const FBuildOperatorParams & InParams)
```

AST · строки 117–122

```
119 Объявляет — using namespace AbsVertexNames;
120 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
121 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691403"></a>

## Metasound::TAbsNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 130 · function

```
const FVertexInterface & Metasound::TAbsNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 130–145

```
132 Объявляет — using namespace AbsVertexNames;
133 Объявляет — using namespace MetasoundAbsNodePrivate;
135 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValue)) ), FOutputVertexInterface( TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
144 Возвращает DefaultInterface
```

<a id="sym-691404"></a>

## Metasound::TAbsNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 147 · function

```
const FNodeClassMetadata & Metasound::TAbsNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 147–162

```
149 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = TEXT("Abs"); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("AbsDisplayNamePattern", "Abs ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("AbsDesc", "Returns the Absolute Value of the input."); const FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundAbsNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
160 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
161 Возвращает Metadata
```

<a id="sym-691405"></a>

## Metasound::TAbsNodeOperator::GetNodeInfo::__anondd9930110102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 150 · function

```
FNodeClassMetadata Metasound::TAbsNodeOperator::GetNodeInfo::__anondd9930110102()
```

Лямбда AST · строки 150–158

```
149 Захват лямбды — []
151 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
152 Объявляет — const FName OperatorName = TEXT("Abs");
153 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("AbsDisplayNamePattern", "Abs ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
154 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("AbsDesc", "Returns the Absolute Value of the input.");
155 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
157 Возвращает MetasoundAbsNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-691406"></a>

## Metasound::TAbsNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 164 · function

```
TUniquePtr<IOperator> Metasound::TAbsNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 164–172

```
166 Объявляет — using namespace AbsVertexNames;
167 Объявляет — using namespace MetasoundAbsNodePrivate;
169 Объявляет — TDataReadReference<ValueType> Input = TAbs<ValueType>::CreateInRef(InParams);
171 Возвращает MakeUnique<TAbsNodeOperator<ValueType>>(InParams.OperatorSettings, Input)
```

<a id="sym-691407"></a>

## Metasound::TAbsNodeOperator::TAbsNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 175 · function

```
Metasound::TAbsNodeOperator::TAbsNodeOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InInput)
```

AST · строки 175–181

```
177 Инициализирует — : Input(InInput) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings))
180 Вызывает GetAbs()
```

<a id="sym-691408"></a>

## Metasound::TAbsNodeOperator::~TAbsNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 183 · prototype

```
Metasound::TAbsNodeOperator::~TAbsNodeOperator()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691409"></a>

## Metasound::TAbsNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 186 · function

```
void Metasound::TAbsNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 186–190

```
188 Объявляет — using namespace AbsVertexNames;
189 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), Input)
```

<a id="sym-691410"></a>

## Metasound::TAbsNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 192 · function

```
void Metasound::TAbsNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 192–196

```
194 Объявляет — using namespace AbsVertexNames;
195 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-691411"></a>

## Metasound::TAbsNodeOperator::GetAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 198 · function

```
void Metasound::TAbsNodeOperator::GetAbs()
```

AST · строки 198–203

```
200 Объявляет — using namespace MetasoundAbsNodePrivate;
202 Вызывает TAbs<ValueType>::GetAbs(*Input, *OutputValue)
```

<a id="sym-691412"></a>

## Metasound::TAbsNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 205 · function

```
void Metasound::TAbsNodeOperator::Execute()
```

Передаёт управление GetAbs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает GetAbs()
```

<a id="sym-691413"></a>

## Metasound::TAbsNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAbsoluteValueNodes.cpp, строка 210 · function

```
void Metasound::TAbsNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление GetAbs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает GetAbs()
```

<a id="sym-691414"></a>

## Metasound::FAdditiveSynthOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 37 · function

```
const FNodeClassMetadata & Metasound::FAdditiveSynthOperator::GetNodeInfo()
```

Границы Ctags · строки 37–62

```
39 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName OperatorName = "Additive Synth"; const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_AdditiveSynthNodeDisplayName", "Additive Synth"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_AdditiveSynthNodeDescription", "Synthesizes audio output given input array of sinusoids."); FNodeClassMetadata Info; Info.ClassName = { Metasound::StandardNodes::Namespace, OperatorName, FName() }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = { METASOUND_LOCTEXT("AdditiveSynthesisKeyword", "Synthesis") }; return Info; };
60 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
61 Возвращает Info
```

<a id="sym-691415"></a>

## Metasound::FAdditiveSynthOperator::GetNodeInfo::__anonee01d4a20102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 40 · function

```
FNodeClassMetadata Metasound::FAdditiveSynthOperator::GetNodeInfo::__anonee01d4a20102()
```

Лямбда AST · строки 40–58

```
39 Захват лямбды — []
41 Объявляет — const FName OperatorName = "Additive Synth";
42 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_AdditiveSynthNodeDisplayName", "Additive Synth");
43 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_AdditiveSynthNodeDescription", "Synthesizes audio output given input array of sinusoids.");
45 Объявляет — FNodeClassMetadata Info;
46 Записывает в Info.ClassName значение { Metasound::StandardNodes::Namespace, OperatorName, FName() }
47 Записывает в Info.MajorVersion значение 1
48 Записывает в Info.MinorVersion значение 0
49 Записывает в Info.DisplayName значение NodeDisplayName
50 Записывает в Info.Description значение NodeDescription
51 Записывает в Info.Author значение PluginAuthor
52 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
53 Записывает в Info.DefaultInterface значение GetVertexInterface()
54 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
55 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("AdditiveSynthesisKeyword", "Synthesis") }
57 Возвращает Info
```

<a id="sym-691416"></a>

## Metasound::FAdditiveSynthOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 64 · function

```
const FVertexInterface & Metasound::FAdditiveSynthOperator::GetVertexInterface()
```

Границы Ctags · строки 64–83

```
66 Объявляет — using namespace AdditiveSynthVertexNames;
68 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(BaseFrequency), 440.0f), TInputDataVertex<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME_AND_METADATA(HarmonicMultipliers)), TInputDataVertex<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Amplitudes)), TInputDataVertex<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME_AND_METADATA(Phases)), TInputDataVertex<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME_AND_METADATA(PanAmounts)) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(LeftAudioOut)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(RightAudioOut)) ) );
82 Возвращает Interface
```

<a id="sym-691417"></a>

## Metasound::FAdditiveSynthOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 85 · function

```
TUniquePtr<IOperator> Metasound::FAdditiveSynthOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 85–98

```
87 Объявляет — using namespace AdditiveSynthVertexNames;
89 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
91 Объявляет — FFloatReadRef InputBaseFrequency = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(BaseFrequency), InParams.OperatorSettings);
92 Объявляет — FInputFloatArrayReadRef InputHarmonicMultipliers = InputData.GetOrCreateDefaultDataReadReference<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME(HarmonicMultipliers), InParams.OperatorSettings);
93 Объявляет — FInputFloatArrayReadRef InputAmplitudes = InputData.GetOrCreateDefaultDataReadReference<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME(Amplitudes), InParams.OperatorSettings);
94 Объявляет — FInputFloatArrayReadRef InputPhases = InputData.GetOrCreateDefaultDataReadReference<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME(Phases), InParams.OperatorSettings);
95 Объявляет — FInputFloatArrayReadRef InputPanAmounts = InputData.GetOrCreateDefaultDataReadReference<FInputFloatArrayType>(METASOUND_GET_PARAM_NAME(PanAmounts), InParams.OperatorSettings);
97 Возвращает MakeUnique<FAdditiveSynthOperator>(InParams.OperatorSettings, InputBaseFrequency, InputHarmonicMultipliers, InputAmplitudes, InputPhases, InputPanAmounts)
```

<a id="sym-691418"></a>

## Metasound::FAdditiveSynthOperator::FAdditiveSynthOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 100 · function

```
Metasound::FAdditiveSynthOperator::FAdditiveSynthOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InputBaseFrequency,const FInputFloatArrayReadRef & InputHarmonicMultipliers,const FInputFloatArrayReadRef & InputAmplitudes,const FInputFloatArrayReadRef & InputPhases,const FInputFloatArrayReadRef & InputPanAmounts)
```

AST · строки 100–116

```
106 Инициализирует — : BaseFrequency(InputBaseFrequency) , HarmonicMultipliers(InputHarmonicMultipliers) , Amplitudes(InputAmplitudes) , Phases(InputPhases) , PanAmounts(InputPanAmounts) , LeftAudioOut(FAudioBufferWriteRef::CreateNew(InSettings)) , RightAudioOut(FAudioBufferWriteRef::CreateNew(InSettings)) , SampleRate(InSettings.GetSampleRate())
115 Вызывает CreateSinusoids()
```

<a id="sym-691419"></a>

## Metasound::FAdditiveSynthOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 118 · function

```
void Metasound::FAdditiveSynthOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 118–127

```
120 Объявляет — using namespace AdditiveSynthVertexNames;
122 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(BaseFrequency), BaseFrequency)
123 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(HarmonicMultipliers), HarmonicMultipliers)
124 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Amplitudes), Amplitudes)
125 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Phases), Phases)
126 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(PanAmounts), PanAmounts)
```

<a id="sym-691420"></a>

## Metasound::FAdditiveSynthOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 129 · function

```
void Metasound::FAdditiveSynthOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 129–135

```
131 Объявляет — using namespace AdditiveSynthVertexNames;
133 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LeftAudioOut), LeftAudioOut)
134 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(RightAudioOut), RightAudioOut)
```

<a id="sym-691421"></a>

## Metasound::FAdditiveSynthOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 137 · function

```
void Metasound::FAdditiveSynthOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 137–142

```
139 Вызывает CreateSinusoids()
140 Вызывает LeftAudioOut->Zero()
141 Вызывает RightAudioOut->Zero()
```

<a id="sym-691422"></a>

## Metasound::FAdditiveSynthOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 144 · function

```
void Metasound::FAdditiveSynthOperator::Execute()
```

AST · строки 144–255

```
146 Объявляет — int32 NumSamples = LeftAudioOut->Num();
149 Вызывает FMemory::Memzero(LeftAudioOut->GetData(), sizeof(float) * NumSamples)
150 Вызывает FMemory::Memzero(RightAudioOut->GetData(), sizeof(float) * NumSamples)
152 Если (ScratchBuffer.Num() != NumSamples)
154   Вызывает ScratchBuffer.Reset()
155   Вызывает ScratchBuffer.Init(0, NumSamples)
158 Объявляет — int32 NumSinusoids = HarmonicMultipliers->Num();
161 Если (NumSinusoids != SinusoidData.Num())
163   Вызывает CreateSinusoids()
167 Объявляет — bool UpdateFrequency = false;
168 Объявляет — float Frequency = *BaseFrequency;
170 Объявляет — const float Nyquist = SampleRate / 2.0f;
171 Записывает в Frequency значение FMath::Clamp(Frequency, 0.0f, Nyquist)
172 Если (!FMath::IsNearlyEqual(Frequency, PreviousBaseFrequency))
174   Записывает в PreviousBaseFrequency значение Frequency
175   Записывает в UpdateFrequency значение true
179 Цикл — for (int32 SinusoidIndex = 0; SinusoidIndex < NumSinusoids; ++SinusoidIndex)
181   Объявляет — Audio::FSineWaveTableOsc& WaveTableOsc = SinusoidData[SinusoidIndex];
184   Объявляет — float HarmonicMultiplier = (*HarmonicMultipliers)[SinusoidIndex];
186   Записывает в HarmonicMultiplier значение FMath::Clamp(HarmonicMultiplier, 0.0f, Nyquist / Frequency)
187   Если (!FMath::IsNearlyEqual(HarmonicMultiplier, PreviousHarmonicMultipliers[SinusoidIndex]))
189     Записывает в PreviousHarmonicMultipliers[SinusoidIndex] значение HarmonicMultiplier
190     Записывает в UpdateFrequency значение true
193   Если (UpdateFrequency)
195     Вызывает WaveTableOsc.SetFrequencyHz(Frequency * HarmonicMultiplier)
201   Объявляет — float Phase = 0.0f;
202   Если (Phases->Num() == 0)
204     Если (!FMath::IsNearlyEqual(Phase, PreviousPhases[SinusoidIndex]))
206       Записывает в PreviousPhases[SinusoidIndex] значение Phase
207       Вызывает WaveTableOsc.SetPhase(Phase)
210   Иначе
212     Объявляет — int32 PhaseModIndex = SinusoidIndex % Phases->Num();
213     Записывает в Phase значение FMath::Clamp((*Phases)[PhaseModIndex], 0.0f, 360.0f)
214     Если (!FMath::IsNearlyEqual(Phase, PreviousPhases[PhaseModIndex]))
216       Записывает в PreviousPhases[PhaseModIndex] значение Phase
217       Вызывает WaveTableOsc.SetPhase(Phase / 360.0f)
222   Вызывает WaveTableOsc.Generate(ScratchBuffer.GetData(), NumSamples)
225   Объявляет — float LeftPanGain = 1.0f;
226   Объявляет — float RightPanGain = 1.0f;
230   Если (PanAmounts->Num() > 0)
232     Объявляет — float Fraction = 0.5f * (FMath::Clamp((*PanAmounts)[SinusoidIndex % PanAmounts->Num()], -1.0f, 1.0f) + 1.0f);
234     Вызывает FMath::SinCos(&RightPanGain, &LeftPanGain, 0.5f * PI * Fraction)
238   Объявляет — float BaseGain = 1.0f;
239   Если (Amplitudes->Num() > 0)
241     Записывает в BaseGain значение FMath::Clamp((*Amplitudes)[SinusoidIndex % Amplitudes->Num()], 0.0f, 1.0f)
245   Объявляет — float NewLeftGain = LeftPanGain * BaseGain;
246   Объявляет — float NewRightGain = RightPanGain * BaseGain;
249   Объявляет — TArrayView<const float> ScratchBufferView(ScratchBuffer.GetData(), NumSamples);
250   Объявляет — TArrayView<float> LeftAudioOutView(LeftAudioOut->GetData(), NumSamples);
251   Объявляет — TArrayView<float> RightAudioOutView(RightAudioOut->GetData(), NumSamples);
252   Вызывает Audio::ArrayMixIn(ScratchBufferView, LeftAudioOutView, NewLeftGain)
253   Вызывает Audio::ArrayMixIn(ScratchBufferView, RightAudioOutView, NewRightGain)
```

<a id="sym-691423"></a>

## Metasound::FAdditiveSynthOperator::CreateSinusoids

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAdditiveSynthNode.cpp, строка 258 · function

```
void Metasound::FAdditiveSynthOperator::CreateSinusoids()
```

AST · строки 258–282

```
260 Объявляет — int32 NumSinusoids = HarmonicMultipliers->Num();
261 Вызывает SinusoidData.Reset(NumSinusoids)
262 Вызывает PreviousHarmonicMultipliers.Reset(NumSinusoids)
263 Вызывает PreviousPhases.Reset(NumSinusoids)
266 Записывает в PreviousHarmonicMultipliers значение *HarmonicMultipliers
267 Записывает в PreviousPhases значение *Phases
268 Если (PreviousPhases.Num() < NumSinusoids)
270   Вызывает PreviousPhases.AddZeroed(NumSinusoids - PreviousPhases.Num())
272 Записывает в PreviousBaseFrequency значение *BaseFrequency
274 Цикл — for (int32 SinusoidIndex = 0; SinusoidIndex < NumSinusoids; ++SinusoidIndex)
277   Объявляет — Audio::FSineWaveTableOsc WaveTableOsc = Audio::FSineWaveTableOsc();
278   Объявляет — float Phase = Phases->Num() > 0 ? (*Phases)[SinusoidIndex % Phases->Num()] : 0.0f;
279   Вызывает WaveTableOsc.Init(SampleRate, (*HarmonicMultipliers)[SinusoidIndex] * (*BaseFrequency), Phase / 360.0f)
280   Вызывает SinusoidData.Add(WaveTableOsc)
```

<a id="sym-691424"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 21 · function

```
Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat()
```

AST · строки 21–24

```
22 Инициализирует — : NumChannels(0)
23 Пустое тело функции.
```

<a id="sym-691425"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 26 · function

```
Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(int32 InNumFrames,int32 InNumChannels)
```

AST · строки 26–43

```
27 Инициализирует — : NumChannels(InNumChannels)
29 Записывает в NumChannels значение FMath::Max(0, NumChannels)
30 Записывает в InNumFrames значение FMath::Max(0, InNumFrames)
32 Цикл — for (int32 i = 0; i < NumChannels; i++)
34   Объявляет — FAudioBufferWriteRef Audio = FAudioBufferWriteRef::CreateNew(InNumFrames);
35   Вызывает Audio->Zero()
37   Вызывает WritableBufferStorage.Add(Audio)
38   Вызывает ReadableBufferStorage.Add(Audio)
41 Записывает в WritableBuffers значение WritableBufferStorage
42 Записывает в ReadableBuffers значение ReadableBufferStorage
```

<a id="sym-691426"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 45 · function

```
Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(const FOperatorSettings & InSettings,int32 InNumChannels)
```

AST · строки 45–47

```
46 Инициализирует — : FMultichannelAudioFormat(InSettings.GetNumFramesPerBlock(), InNumChannels)
47 Пустое тело функции.
```

<a id="sym-691427"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 49 · function

```
Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(TArrayView<const FAudioBufferWriteRef> InWriteRefs)
```

AST · строки 49–67

```
50 Инициализирует — : NumChannels(InWriteRefs.Num())
52 Если (NumChannels > 0)
54   Объявляет — const int32 NumFrames = InWriteRefs[0]->Num();
56   Перебор — for (const FAudioBufferWriteRef& Ref : InWriteRefs)
58     Вызывает checkf(NumFrames == Ref->Num(), TEXT("All buffers must have same number of frames (%d != %d)"), NumFrames, Ref->Num())
60     Вызывает WritableBufferStorage.Add(Ref)
61     Вызывает ReadableBufferStorage.Add(Ref)
64   Записывает в WritableBuffers значение WritableBufferStorage
65   Записывает в ReadableBuffers значение ReadableBufferStorage
```

<a id="sym-691428"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 69 · function

```
Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(TArrayView<const FAudioBufferReadRef> InReadRefs)
```

AST · строки 69–87

```
70 Инициализирует — : NumChannels(InReadRefs.Num())
72 Если (NumChannels > 0)
74   Объявляет — const int32 NumFrames = InReadRefs[0]->Num();
76   Перебор — for (const FAudioBufferReadRef& Ref : InReadRefs)
78     Вызывает checkf(NumFrames == Ref->Num(), TEXT("All buffers must have same number of frames (%d != %d)"), NumFrames, Ref->Num())
80     Вызывает WritableBufferStorage.Add(WriteCast(Ref))
81     Вызывает ReadableBufferStorage.Add(Ref)
84   Записывает в WritableBuffers значение WritableBufferStorage
85   Записывает в ReadableBuffers значение ReadableBufferStorage
```

<a id="sym-691429"></a>

## Metasound::TOutputNode::FOutputOperator::FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 105 · function

```
Metasound::TOutputNode::FOutputOperator::FOutputOperator(const FVertexName & InOutputName,TDataReadReference<FAudioBuffer> InLeft,TDataReadReference<FAudioBuffer> InRight,TDataReadReference<FStereoAudioFormat> InStereo)
```

AST · строки 105–111

```
106 Инициализирует — : OutputName(InOutputName) , Left(InLeft) , Right(InRight) , Stereo(InStereo)
110 Пустое тело функции.
```

<a id="sym-691430"></a>

## Metasound::TOutputNode::FOutputOperator::~FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 113 · function

```
Metasound::TOutputNode::FOutputOperator::~FOutputOperator()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-691431"></a>

## Metasound::TOutputNode::FOutputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 116 · function

```
void Metasound::TOutputNode::FOutputOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–122

```
118 Объявляет — using namespace StereoAudioFormatVertexKeys;
120 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LeftChannelVertex), Left)
121 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(RightChannelVertex), Right)
```

<a id="sym-691432"></a>

## Metasound::TOutputNode::FOutputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 124 · function

```
void Metasound::TOutputNode::FOutputOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами OutputName, Stereo. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает InOutVertexData.BindReadVertex(OutputName, Stereo)
```

<a id="sym-691433"></a>

## Metasound::TOutputNode::FOutputOperatorFactory::FOutputOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 140 · function

```
Metasound::TOutputNode::FOutputOperatorFactory::FOutputOperatorFactory(const FVertexName & InOutputName)
```

AST · строки 140–143

```
141 Инициализирует — : OutputName(InOutputName)
142 Пустое тело функции.
```

<a id="sym-691434"></a>

## Metasound::TOutputNode::FOutputOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 145 · function

```
TUniquePtr<IOperator> Metasound::TOutputNode::FOutputOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 145–156

```
147 Объявляет — using namespace StereoAudioFormatVertexKeys;
150 Объявляет — TDataReadReference<FAudioBuffer> Left = InParams.InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(LeftChannelVertex), InParams.OperatorSettings);
151 Объявляет — TDataReadReference<FAudioBuffer> Right = InParams.InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(RightChannelVertex), InParams.OperatorSettings);
153 Объявляет — TDataReadReference<FStereoAudioFormat> Stereo = TDataReadReferenceFactory<FStereoAudioFormat>::CreateExplicitArgs(InParams.OperatorSettings, WriteCast(Left), WriteCast(Right));
155 Возвращает MakeUnique<FOutputOperator>(OutputName, Left, Right, Stereo)
```

<a id="sym-691435"></a>

## Metasound::TOutputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 162 · function

```
FVertexInterface Metasound::TOutputNode::CreateVertexInterface(const FVertexName & InVertexName)
```

AST · строки 162–175

```
164 Объявляет — using namespace StereoAudioFormatVertexKeys;
166 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(LeftChannelVertex)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(RightChannelVertex)) ), FOutputVertexInterface( TOutputDataVertex<FStereoAudioFormat>(InVertexName, FDataVertexMetadata{METASOUND_LOCTEXT("Metasound_StereoOutputVertexDescription", "Stereo Output.")}) ) )
```

<a id="sym-691436"></a>

## Metasound::TOutputNode::TOutputNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 180 · function

```
Metasound::TOutputNode::TOutputNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FVertexName & InVertexName)
```

AST · строки 180–185

```
181 Инициализирует — : FNode(InInstanceName, InInstanceID, CreateNodeClassMetadata(InVertexName)) , VertexInterface(CreateVertexInterface(InVertexName)) , Factory(MakeShared<FOutputOperatorFactory, ESPMode::ThreadSafe>(InVertexName))
184 Пустое тело функции.
```

<a id="sym-691437"></a>

## Metasound::TOutputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 187 · function

```
FNodeClassMetadata Metasound::TOutputNode::CreateNodeClassMetadata(const FVertexName & InOutputName)
```

AST · строки 187–202

```
189 Объявляет — FNodeClassMetadata Info;
191 Записывает в Info.ClassName значение { "Output", GetMetasoundDataTypeName<FStereoAudioFormat>(), "" }
192 Записывает в Info.MajorVersion значение 1
193 Записывает в Info.MinorVersion значение 0
194 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_OutputNodeDisplayNameFormat", "Output {0}", GetMetasoundDataTypeDisplayText<FStereoAudioFormat>())
195 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_OutputNodeDescription", "Output from the parent Metasound graph.")
196 Записывает в Info.Author значение PluginAuthor
197 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
198 Записывает в Info.DefaultInterface значение CreateVertexInterface(InOutputName)
199 Записывает в Info.AccessFlags значение ENodeClassAccessFlags::Deprecated
201 Возвращает Info
```

<a id="sym-691438"></a>

## Metasound::TOutputNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 204 · function

```
const FVertexInterface & Metasound::TOutputNode::GetVertexInterface() const
```

Границы Ctags · строки 204–207

```
206 Возвращает VertexInterface
```

<a id="sym-691439"></a>

## Metasound::TOutputNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 209 · function

```
TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::TOutputNode::GetDefaultOperatorFactory() const
```

AST · строки 209–212

```
211 Возвращает Factory
```

<a id="sym-691440"></a>

## Metasound::TInputNode::FInputOperator::FInputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 230 · function

```
Metasound::TInputNode::FInputOperator::FInputOperator(const FVertexName & InInputName,TDataReadReference<FAudioBuffer> InLeft,TDataReadReference<FAudioBuffer> InRight,TDataReadReference<FStereoAudioFormat> InStereo)
```

AST · строки 230–236

```
231 Инициализирует — : InputName(InInputName) , Left(InLeft) , Right(InRight) , Stereo(InStereo)
235 Пустое тело функции.
```

<a id="sym-691441"></a>

## Metasound::TInputNode::FInputOperator::~FInputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 238 · function

```
Metasound::TInputNode::FInputOperator::~FInputOperator()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-691442"></a>

## Metasound::TInputNode::FInputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 240 · function

```
void Metasound::TInputNode::FInputOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами InputName, Stereo. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает InOutVertexData.BindReadVertex(InputName, Stereo)
```

<a id="sym-691443"></a>

## Metasound::TInputNode::FInputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 245 · function

```
void Metasound::TInputNode::FInputOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 245–250

```
247 Объявляет — using namespace StereoAudioFormatVertexKeys;
248 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LeftChannelVertex), Left)
249 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(RightChannelVertex), Right)
```

<a id="sym-691444"></a>

## Metasound::TInputNode::FInputOperatorFactory::FInputOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 263 · function

```
Metasound::TInputNode::FInputOperatorFactory::FInputOperatorFactory(const FVertexName & InInputName)
```

AST · строки 263–266

```
264 Инициализирует — : InputName(InInputName)
265 Пустое тело функции.
```

<a id="sym-691445"></a>

## Metasound::TInputNode::FInputOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 268 · function

```
TUniquePtr<IOperator> Metasound::TInputNode::FInputOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 268–276

```
271 Объявляет — TDataReadReference<FStereoAudioFormat> Stereo = InParams.InputData.GetOrCreateDefaultDataReadReference<FStereoAudioFormat>(InputName, InParams.OperatorSettings);
272 Объявляет — TDataReadReference<FAudioBuffer> Left = Stereo->GetLeft();
273 Объявляет — TDataReadReference<FAudioBuffer> Right = Stereo->GetRight();
275 Возвращает MakeUnique<FInputOperator>(InputName, Left, Right, Stereo)
```

<a id="sym-691446"></a>

## Metasound::TInputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 282 · function

```
FVertexInterface Metasound::TInputNode::CreateVertexInterface(const FVertexName & InVertexName)
```

AST · строки 282–295

```
284 Объявляет — using namespace StereoAudioFormatVertexKeys;
286 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FStereoAudioFormat>(InVertexName, FDataVertexMetadata{METASOUND_LOCTEXT("Metasound_StereoInputVertexDescription", "Stereo Input.")}) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(LeftChannelVertex)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(RightChannelVertex)) ) )
```

<a id="sym-691447"></a>

## Metasound::TInputNode::TInputNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 302 · function

```
Metasound::TInputNode::TInputNode(FInputNodeConstructorParams && InParams)
```

AST · строки 302–305

```
303 Инициализирует — : FInputNode(MoveTemp(InParams), GetMetasoundDataTypeName<FStereoAudioFormat>(), EVertexAccessType::Reference, MakeShared<FInputOperatorFactory>(InParams.VertexName))
304 Пустое тело функции.
```

<a id="sym-691448"></a>

## Metasound::TInputNode::TInputNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 307 · function

```
Metasound::TInputNode::TInputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 307–310

```
308 Инициализирует — : FInputNode(MakeShared<FInputOperatorFactory>(InVertexName), MoveTemp(InNodeData), MoveTemp(InClassMetadata))
309 Пустое тело функции.
```

<a id="sym-691449"></a>

## Metasound::TInputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 312 · function

```
FNodeClassMetadata Metasound::TInputNode::CreateNodeClassMetadata(const FVertexName & InInputName)
```

AST · строки 312–327

```
314 Объявляет — FNodeClassMetadata Info;
316 Записывает в Info.ClassName значение { "Input", GetMetasoundDataTypeName<FStereoAudioFormat>(), "" }
317 Записывает в Info.MajorVersion значение 1
318 Записывает в Info.MinorVersion значение 0
319 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_InputNodeDisplayNameFormat", "Input {0}", GetMetasoundDataTypeDisplayText<FStereoAudioFormat>())
320 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_InputNodeDescription", "Input from the parent Metasound graph.")
321 Записывает в Info.Author значение PluginAuthor
322 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
323 Записывает в Info.DefaultInterface значение CreateVertexInterface(InInputName)
324 Записывает в Info.AccessFlags значение ENodeClassAccessFlags::Deprecated
326 Возвращает Info
```

<a id="sym-691450"></a>

## Metasound::TOutputNode::FOutputOperator::FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 338 · function

```
Metasound::TOutputNode::FOutputOperator::FOutputOperator(const FVertexName & InOutputName,TDataReadReference<FAudioBuffer> InCenter,TDataReadReference<FMonoAudioFormat> InMono)
```

AST · строки 338–343

```
339 Инициализирует — : OutputName(InOutputName) , Center(InCenter) , Mono(InMono)
342 Пустое тело функции.
```

<a id="sym-691451"></a>

## Metasound::TOutputNode::FOutputOperator::~FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 345 · function

```
Metasound::TOutputNode::FOutputOperator::~FOutputOperator()
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-691452"></a>

## Metasound::TOutputNode::FOutputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 347 · function

```
void Metasound::TOutputNode::FOutputOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами OutputName, Center. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает InOutVertexData.BindReadVertex(OutputName, Center)
```

<a id="sym-691453"></a>

## Metasound::TOutputNode::FOutputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 352 · function

```
void Metasound::TOutputNode::FOutputOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами OutputName, Mono. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает InOutVertexData.BindReadVertex(OutputName, Mono)
```

<a id="sym-691454"></a>

## Metasound::TOutputNode::FOutputOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 357 · function

```
FExecuteFunction Metasound::TOutputNode::FOutputOperator::GetExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 357–360

```
359 Возвращает nullptr
```

<a id="sym-691455"></a>

## Metasound::TOutputNode::FOutputOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 362 · function

```
FResetFunction Metasound::TOutputNode::FOutputOperator::GetResetFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 362–365

```
364 Возвращает nullptr
```

<a id="sym-691456"></a>

## Metasound::TOutputNode::FOutputOperatorFactory::FOutputOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 377 · function

```
Metasound::TOutputNode::FOutputOperatorFactory::FOutputOperatorFactory(const FVertexName & InOutputName)
```

AST · строки 377–380

```
378 Инициализирует — : OutputName(InOutputName)
379 Пустое тело функции.
```

<a id="sym-691457"></a>

## Metasound::TOutputNode::FOutputOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 382 · function

```
TUniquePtr<IOperator> Metasound::TOutputNode::FOutputOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 382–389

```
384 Объявляет — TDataReadReference<FAudioBuffer> Center = InParams.InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(OutputName, InParams.OperatorSettings);
386 Объявляет — TDataReadReference<FMonoAudioFormat> Mono = TDataReadReferenceFactory<FMonoAudioFormat>::CreateExplicitArgs(InParams.OperatorSettings, WriteCast(Center));
388 Возвращает MakeUnique<FOutputOperator>(OutputName, Center, Mono)
```

<a id="sym-691458"></a>

## Metasound::TOutputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 395 · function

```
FVertexInterface Metasound::TOutputNode::CreateVertexInterface(const FVertexName & InVertexName)
```

AST · строки 395–405

```
397 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(InVertexName, FDataVertexMetadata{METASOUND_LOCTEXT("Metasound_CenterMonoOutputVertexDescription", "Center channel audio output.")}) ), FOutputVertexInterface( TOutputDataVertex<FMonoAudioFormat>(InVertexName, FDataVertexMetadata{METASOUND_LOCTEXT("Metasound_MonoOutputVertexDescription", "Mono Output.")}) ) )
```

<a id="sym-691459"></a>

## Metasound::TOutputNode::TOutputNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 410 · function

```
Metasound::TOutputNode::TOutputNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FVertexName & InVertexName)
```

AST · строки 410–415

```
411 Инициализирует — : FNode(InInstanceName, InInstanceID, CreateNodeClassMetadata(InVertexName)) , VertexInterface(CreateVertexInterface(InVertexName)) , Factory(MakeShared<FOutputOperatorFactory, ESPMode::ThreadSafe>(InVertexName))
414 Пустое тело функции.
```

<a id="sym-691460"></a>

## Metasound::TOutputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 417 · function

```
FNodeClassMetadata Metasound::TOutputNode::CreateNodeClassMetadata(const FVertexName & InOutputName)
```

AST · строки 417–432

```
419 Объявляет — FNodeClassMetadata Info;
421 Записывает в Info.ClassName значение { "Output", GetMetasoundDataTypeName<FMonoAudioFormat>(), "" }
422 Записывает в Info.MajorVersion значение 1
423 Записывает в Info.MinorVersion значение 0
424 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_OutputNodeDisplayNameFormat", "Output {0}", GetMetasoundDataTypeDisplayText<FMonoAudioFormat>())
425 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_OutputNodeDescription", "Output from the parent Metasound graph.")
426 Записывает в Info.Author значение PluginAuthor
427 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
428 Записывает в Info.DefaultInterface значение CreateVertexInterface(InOutputName)
429 Записывает в Info.AccessFlags значение ENodeClassAccessFlags::Deprecated
431 Возвращает Info
```

<a id="sym-691461"></a>

## Metasound::TOutputNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 434 · function

```
const FVertexInterface & Metasound::TOutputNode::GetVertexInterface() const
```

Границы Ctags · строки 434–437

```
436 Возвращает VertexInterface
```

<a id="sym-691462"></a>

## Metasound::TOutputNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 439 · function

```
TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::TOutputNode::GetDefaultOperatorFactory() const
```

AST · строки 439–442

```
441 Возвращает Factory
```

<a id="sym-691463"></a>

## Metasound::TInputNode::FInputOperator::FInputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 460 · function

```
Metasound::TInputNode::FInputOperator::FInputOperator(const FVertexName & InInputName,TDataReadReference<FAudioBuffer> InCenter,TDataReadReference<FMonoAudioFormat> InMono)
```

AST · строки 460–465

```
461 Инициализирует — : InputName(InInputName) , Center(InCenter) , Mono(InMono)
464 Пустое тело функции.
```

<a id="sym-691464"></a>

## Metasound::TInputNode::FInputOperator::~FInputOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 467 · function

```
Metasound::TInputNode::FInputOperator::~FInputOperator()
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-691465"></a>

## Metasound::TInputNode::FInputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 469 · function

```
void Metasound::TInputNode::FInputOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами InputName, Mono. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает InOutVertexData.BindReadVertex(InputName, Mono)
```

<a id="sym-691466"></a>

## Metasound::TInputNode::FInputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 474 · function

```
void Metasound::TInputNode::FInputOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами InputName, Center. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает InOutVertexData.BindReadVertex(InputName, Center)
```

<a id="sym-691467"></a>

## Metasound::TInputNode::FInputOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 479 · function

```
FExecuteFunction Metasound::TInputNode::FInputOperator::GetExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 479–482

```
481 Возвращает nullptr
```

<a id="sym-691468"></a>

## Metasound::TInputNode::FInputOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 484 · function

```
FResetFunction Metasound::TInputNode::FInputOperator::GetResetFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 484–487

```
486 Возвращает nullptr
```

<a id="sym-691469"></a>

## Metasound::TInputNode::FInputOperatorFactory::FInputOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 499 · function

```
Metasound::TInputNode::FInputOperatorFactory::FInputOperatorFactory(const FVertexName & InInputName)
```

AST · строки 499–502

```
500 Инициализирует — : InputName(InInputName)
501 Пустое тело функции.
```

<a id="sym-691470"></a>

## Metasound::TInputNode::FInputOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 504 · function

```
TUniquePtr<IOperator> Metasound::TInputNode::FInputOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 504–510

```
506 Объявляет — TDataReadReference<FMonoAudioFormat> Mono = InParams.InputData.GetOrCreateDefaultDataReadReference<FMonoAudioFormat>(InputName, InParams.OperatorSettings);
507 Объявляет — TDataReadReference<FAudioBuffer> Center = Mono->GetCenter();
509 Возвращает MakeUnique<FInputOperator>(InputName, Center, Mono)
```

<a id="sym-691471"></a>

## Metasound::TInputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 516 · function

```
FVertexInterface Metasound::TInputNode::CreateVertexInterface(const FVertexName & InVertexName)
```

AST · строки 516–526

```
518 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FMonoAudioFormat>(InVertexName, FDataVertexMetadata{METASOUND_LOCTEXT("Metasound_MonoInputVertexDescription", "Mono Input.")}) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(InVertexName, FDataVertexMetadata{METASOUND_LOCTEXT("Metasound_CenterMonoInputVertexDescription", "Center channel audio output.")}) ) )
```

<a id="sym-691472"></a>

## Metasound::TInputNode::TInputNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 531 · function

```
Metasound::TInputNode::TInputNode(FInputNodeConstructorParams && InParams)
```

AST · строки 531–534

```
532 Инициализирует — : FInputNode(MoveTemp(InParams), GetMetasoundDataTypeName<FMonoAudioFormat>(), EVertexAccessType::Reference, MakeShared<FInputOperatorFactory>(InParams.VertexName))
533 Пустое тело функции.
```

<a id="sym-691473"></a>

## Metasound::TInputNode::TInputNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 536 · function

```
Metasound::TInputNode::TInputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 536–539

```
537 Инициализирует — : FInputNode(MakeShared<FInputOperatorFactory>(InVertexName), MoveTemp(InNodeData), MoveTemp(InClassMetadata))
538 Пустое тело функции.
```

<a id="sym-691474"></a>

## Metasound::TInputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundAudioFormats.cpp, строка 541 · function

```
FNodeClassMetadata Metasound::TInputNode::CreateNodeClassMetadata(const FVertexName & InInputName)
```

AST · строки 541–556

```
543 Объявляет — FNodeClassMetadata Info;
545 Записывает в Info.ClassName значение { "Input", GetMetasoundDataTypeName<FMonoAudioFormat>(), "" }
546 Записывает в Info.MajorVersion значение 1
547 Записывает в Info.MinorVersion значение 0
548 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_InputNodeDisplayNameFormat", "Input {0}", GetMetasoundDataTypeDisplayText<FMonoAudioFormat>())
549 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_InputNodeDescription", "Input from the parent Metasound graph.")
550 Записывает в Info.Author значение PluginAuthor
551 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
552 Записывает в Info.DefaultInterface значение CreateVertexInterface(InInputName)
553 Записывает в Info.AccessFlags значение ENodeClassAccessFlags::Deprecated
555 Возвращает Info
```

<a id="sym-691475"></a>

## Metasound::FBPMToSecondsOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 30 · prototype

```
const FNodeClassMetadata & Metasound::FBPMToSecondsOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691491)

<a id="sym-691476"></a>

## Metasound::FBPMToSecondsOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 31 · prototype

```
const FVertexInterface & Metasound::FBPMToSecondsOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691490)

<a id="sym-691477"></a>

## Metasound::FBPMToSecondsOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 32 · prototype

```
TUniquePtr<IOperator> Metasound::FBPMToSecondsOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691493)

<a id="sym-691478"></a>

## Metasound::FBPMToSecondsOperator::FBPMToSecondsOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 34 · prototype

```
Metasound::FBPMToSecondsOperator::FBPMToSecondsOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InBPM,const FFloatReadRef & InBeatMultiplier,const FFloatReadRef & InDivOfWholeNote)
```

[Разбор связанной реализации](symbols-0692.md#sym-691484)

<a id="sym-691479"></a>

## Metasound::FBPMToSecondsOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 37 · prototype

```
void Metasound::FBPMToSecondsOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691485)

<a id="sym-691480"></a>

## Metasound::FBPMToSecondsOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 38 · prototype

```
void Metasound::FBPMToSecondsOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691486)

<a id="sym-691481"></a>

## Metasound::FBPMToSecondsOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 39 · prototype

```
void Metasound::FBPMToSecondsOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691488)

<a id="sym-691482"></a>

## Metasound::FBPMToSecondsOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 40 · prototype

```
void Metasound::FBPMToSecondsOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691489)

<a id="sym-691483"></a>

## Metasound::FBPMToSecondsOperator::UpdateTime

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 43 · prototype

```
void Metasound::FBPMToSecondsOperator::UpdateTime()
```

[Разбор связанной реализации](symbols-0692.md#sym-691487)

<a id="sym-691484"></a>

## Metasound::FBPMToSecondsOperator::FBPMToSecondsOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 65 · function

```
Metasound::FBPMToSecondsOperator::FBPMToSecondsOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InBPM,const FFloatReadRef & InBeatMultiplier,const FFloatReadRef & InDivOfWholeNote)
```

AST · строки 65–72

```
66 Инициализирует — : BPM(InBPM) , BeatMultiplier(InBeatMultiplier) , DivOfWholeNote(InDivOfWholeNote) , TimeSeconds(TDataWriteReferenceFactory<FTime>::CreateExplicitArgs(InParams.OperatorSettings))
71 Вызывает Reset(InParams)
```

<a id="sym-691485"></a>

## Metasound::FBPMToSecondsOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 74 · function

```
void Metasound::FBPMToSecondsOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 74–81

```
76 Объявляет — using namespace BPMToSecondsVertexNames;
78 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputBPM), BPM)
79 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputBeatMultiplier), BeatMultiplier)
80 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDivOfWholeNote), DivOfWholeNote)
```

<a id="sym-691486"></a>

## Metasound::FBPMToSecondsOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 83 · function

```
void Metasound::FBPMToSecondsOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 83–88

```
85 Объявляет — using namespace BPMToSecondsVertexNames;
87 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTimeSeconds), TimeSeconds)
```

<a id="sym-691487"></a>

## Metasound::FBPMToSecondsOperator::UpdateTime

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 90 · function

```
void Metasound::FBPMToSecondsOperator::UpdateTime()
```

AST · строки 90–111

```
92 Объявляет — float CurrBPM = FMath::Clamp(*BPM, MinBPM, MaxBPM);
93 Объявляет — float CurrBeatMultiplier = FMath::Clamp(*BeatMultiplier, MinBeatMultiplier, MaxBeatMultiplier);
94 Объявляет — float CurrDivOfWholeNote = FMath::Clamp(*DivOfWholeNote, MinDivOfWholeNote, MaxDivOfWholeNote);
96 Если (!FMath::IsNearlyEqual(PrevBPM, CurrBPM) || !FMath::IsNearlyEqual(PrevBeatMultiplier, CurrBeatMultiplier) || !FMath::IsNearlyEqual(PrevDivOfWholeNote, CurrDivOfWholeNote))
100   Записывает в PrevBPM значение CurrBPM
101   Записывает в PrevBeatMultiplier значение CurrBeatMultiplier
102   Записывает в PrevDivOfWholeNote значение CurrDivOfWholeNote
104   Вызывает check(CurrBPM > 0.0f)
105   Вызывает check(CurrDivOfWholeNote > 0.0f)
106   Объявляет — const float QuarterNoteTime = 60.0f / CurrBPM;
107   Объявляет — float NewTimeSeconds = 4.0f * (float)CurrBeatMultiplier * QuarterNoteTime / CurrDivOfWholeNote;
108   Записывает в *TimeSeconds значение FTime(NewTimeSeconds)
```

<a id="sym-691488"></a>

## Metasound::FBPMToSecondsOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 113 · function

```
void Metasound::FBPMToSecondsOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление UpdateTime без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает UpdateTime()
```

<a id="sym-691489"></a>

## Metasound::FBPMToSecondsOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 118 · function

```
void Metasound::FBPMToSecondsOperator::Execute()
```

Передаёт управление UpdateTime без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает UpdateTime()
```

<a id="sym-691490"></a>

## Metasound::FBPMToSecondsOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 123 · function

```
const FVertexInterface & Metasound::FBPMToSecondsOperator::GetVertexInterface()
```

Границы Ctags · строки 123–139

```
125 Объявляет — using namespace BPMToSecondsVertexNames;
127 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputBPM), 90.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputBeatMultiplier), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDivOfWholeNote), 4.0f) ), FOutputVertexInterface( TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTimeSeconds)) ) );
138 Возвращает Interface
```

<a id="sym-691491"></a>

## Metasound::FBPMToSecondsOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 141 · function

```
const FNodeClassMetadata & Metasound::FBPMToSecondsOperator::GetNodeInfo()
```

Границы Ctags · строки 141–163

```
143 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, "BPMToSeconds", "" }; Info.MajorVersion = 1; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("BPMToSecondsNode_DisplayName", "BPM To Seconds"); Info.Description = METASOUND_LOCTEXT("BPMToSecondsNode_Desc", "Calculates a beat time in seconds from the given BPM, beat multiplier and divisions of a whole note."); Info.Author = PluginAuthor; Info.CategoryHierarchy = { NodeCategories::Conversions }; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.Keywords = { METASOUND_LOCTEXT("BPMNodeRhythmKeyword", "Rhythm"), METASOUND_LOCTEXT("BPMNodeTempoKeyword", "Tempo") }; return Info; };
160 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
162 Возвращает Info
```

<a id="sym-691492"></a>

## Metasound::FBPMToSecondsOperator::GetNodeInfo::__anon38c533f30102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 144 · function

```
FNodeClassMetadata Metasound::FBPMToSecondsOperator::GetNodeInfo::__anon38c533f30102()
```

Лямбда AST · строки 144–158

```
143 Захват лямбды — []
145 Объявляет — FNodeClassMetadata Info;
146 Записывает в Info.ClassName значение { StandardNodes::Namespace, "BPMToSeconds", "" }
147 Записывает в Info.MajorVersion значение 1
148 Записывает в Info.MinorVersion значение 1
149 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("BPMToSecondsNode_DisplayName", "BPM To Seconds")
150 Записывает в Info.Description значение METASOUND_LOCTEXT("BPMToSecondsNode_Desc", "Calculates a beat time in seconds from the given BPM, beat multiplier and divisions of a whole note.")
151 Записывает в Info.Author значение PluginAuthor
152 Записывает в Info.CategoryHierarchy значение { NodeCategories::Conversions }
153 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
154 Записывает в Info.DefaultInterface значение GetVertexInterface()
155 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("BPMNodeRhythmKeyword", "Rhythm"), METASOUND_LOCTEXT("BPMNodeTempoKeyword", "Tempo") }
157 Возвращает Info
```

<a id="sym-691493"></a>

## Metasound::FBPMToSecondsOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 165 · function

```
TUniquePtr<IOperator> Metasound::FBPMToSecondsOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 165–176

```
167 Объявляет — using namespace BPMToSecondsVertexNames;
169 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
171 Объявляет — FFloatReadRef InBPM = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputBPM), InParams.OperatorSettings);
172 Объявляет — FFloatReadRef InBeatMultiplier = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputBeatMultiplier), InParams.OperatorSettings);
173 Объявляет — FFloatReadRef InDivOfWholeNote = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDivOfWholeNote), InParams.OperatorSettings);
175 Возвращает MakeUnique<FBPMToSecondsOperator>(InParams, InBPM, InBeatMultiplier, InDivOfWholeNote)
```

<a id="sym-691494"></a>

## Metasound::FBPMToSecondsNode::FBPMToSecondsNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 178 · function

```
Metasound::FBPMToSecondsNode::FBPMToSecondsNode(const FNodeInitData & InitData)
```

AST · строки 178–181

```
179 Инициализирует — : FBPMToSecondsNode(FNodeData(InitData.InstanceName, InitData.InstanceID, FBPMToSecondsOperator::GetNodeInfo().DefaultInterface), MakeShared<const FNodeClassMetadata>(FBPMToSecondsOperator::GetNodeInfo()))
180 Пустое тело функции.
```

<a id="sym-691495"></a>

## Metasound::FBPMToSecondsNode::FBPMToSecondsNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 183 · function

```
Metasound::FBPMToSecondsNode::FBPMToSecondsNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 183–186

```
184 Инициализирует — : FNodeFacade(MoveTemp(InNodeData), MoveTemp(InClassMetadata), TFacadeOperatorClass<FBPMToSecondsOperator>())
185 Пустое тело функции.
```

<a id="sym-691496"></a>

## Metasound::FBPMToSecondsNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBPMToSecondsNode.cpp, строка 188 · function

```
FNodeClassMetadata Metasound::FBPMToSecondsNode::CreateNodeClassMetadata()
```

Возвращает результат FBPMToSecondsOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FBPMToSecondsOperator::GetNodeInfo()
```

<a id="sym-691497"></a>

## Metasound::TBandSplitterOperator::TBandSplitterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 48 · function

```
Metasound::TBandSplitterOperator::TBandSplitterOperator(const FOperatorSettings & InSettings,const TArray<FAudioBufferReadRef> && InInputBuffers,const TArray<FFloatReadRef> && InCrossoverFrequencies,const FEnumBandSplitterFilterOrderReadRef & InFilterOrder,const FBoolReadRef & InPhaseCompensate)
```

AST · строки 48–81

```
54 Инициализирует — : AudioInputs(InInputBuffers) , CrossoverFrequencies(InCrossoverFrequencies) , FilterOrder(InFilterOrder) , bPhaseCompensate(InPhaseCompensate) , Settings(InSettings)
61 Вызывает Crossovers.Reset()
62 Вызывает Crossovers.AddUninitialized(NumBands - 1)
63 Вызывает CopyClampCrossovers()
65 Записывает в bPrevPhaseCompensate значение *bPhaseCompensate
66 Записывает в PrevFilterOrder значение GetFilterOrder(*InFilterOrder)
68 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
70   Вызывает MultiBandBuffers.AddDefaulted()
71   Вызывает Filters.AddDefaulted()
73   Вызывает MultiBandBuffers[ChannelIndex].SetBands(NumBands)
74   Вызывает Filters[ChannelIndex].Init(1, InSettings.GetSampleRate(), PrevFilterOrder, bPrevPhaseCompensate, Crossovers)
76   Цикл — for (uint32 BandIndex = 0; BandIndex < NumBands; ++BandIndex)
78     Вызывает AudioOutputs.Add(FAudioBufferWriteRef::CreateNew(InSettings))
```

<a id="sym-691498"></a>

## Metasound::TBandSplitterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 83 · function

```
const FNodeClassMetadata & Metasound::TBandSplitterOperator::GetNodeInfo()
```

Границы Ctags · строки 83–122

```
86 Объявляет — auto CreateNodeClassMetadataMono = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Band Splitter (Mono, %d)"), NumBands); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("BandSplitterDisplayNamePattern1", "Mono Band Splitter ({0})", NumBands); const FText NodeDescription = METASOUND_LOCTEXT("BandSplitterDescription1", "Will split incoming audio into separate frequency bands."); FVertexInterface NodeInterface = GetDefaultInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
97 Объявляет — auto CreateNodeClassMetadataStereo = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Band Splitter (Stereo, %d)"), NumBands); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("BandSplitterDisplayNamePattern2", "Stereo Band Splitter ({0})", NumBands); const FText NodeDescription = METASOUND_LOCTEXT("BandSplitterDescription2", "Will split incoming audio into separate frequency bands."); FVertexInterface NodeInterface = GetDefaultInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
108 Объявляет — auto CreateNodeClassMetadataMultiChan = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Band Splitter (%d-Channel, %d)"), NumChannels, NumBands); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("BandSplitterDisplayNamePattern3", "{0}-channel Band Splitter ({1})", NumChannels, NumBands); const FText NodeDescription = METASOUND_LOCTEXT("BandSplitterDescription3", "Will split incoming audio into separate frequency bands."); FVertexInterface NodeInterface = GetDefaultInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
118 Объявляет — static const FNodeClassMetadata Metadata = (NumChannels == 1) ? CreateNodeClassMetadataMono() : (NumChannels == 2) ? CreateNodeClassMetadataStereo() : CreateNodeClassMetadataMultiChan();
121 Возвращает Metadata
```

<a id="sym-691499"></a>

## Metasound::TBandSplitterOperator::GetNodeInfo::__anona52189ee0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 87 · function

```
FNodeClassMetadata Metasound::TBandSplitterOperator::GetNodeInfo::__anona52189ee0102()
```

Лямбда AST · строки 87–94

```
86 Захват лямбды — []
88 Объявляет — FName OperatorName = *FString::Printf(TEXT("Band Splitter (Mono, %d)"), NumBands);
89 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("BandSplitterDisplayNamePattern1", "Mono Band Splitter ({0})", NumBands);
90 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("BandSplitterDescription1", "Will split incoming audio into separate frequency bands.");
91 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
93 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-691500"></a>

## Metasound::TBandSplitterOperator::GetNodeInfo::__anona52189ee0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 98 · function

```
FNodeClassMetadata Metasound::TBandSplitterOperator::GetNodeInfo::__anona52189ee0202()
```

Лямбда AST · строки 98–105

```
97 Захват лямбды — []
99 Объявляет — FName OperatorName = *FString::Printf(TEXT("Band Splitter (Stereo, %d)"), NumBands);
100 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("BandSplitterDisplayNamePattern2", "Stereo Band Splitter ({0})", NumBands);
101 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("BandSplitterDescription2", "Will split incoming audio into separate frequency bands.");
102 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
104 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-691501"></a>

## Metasound::TBandSplitterOperator::GetNodeInfo::__anona52189ee0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 109 · function

```
FNodeClassMetadata Metasound::TBandSplitterOperator::GetNodeInfo::__anona52189ee0302()
```

Лямбда AST · строки 109–116

```
108 Захват лямбды — []
110 Объявляет — FName OperatorName = *FString::Printf(TEXT("Band Splitter (%d-Channel, %d)"), NumChannels, NumBands);
111 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("BandSplitterDisplayNamePattern3", "{0}-channel Band Splitter ({1})", NumChannels, NumBands);
112 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("BandSplitterDescription3", "Will split incoming audio into separate frequency bands.");
113 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
115 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-691502"></a>

## Metasound::TBandSplitterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 125 · function

```
void Metasound::TBandSplitterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 125–141

```
127 Объявляет — using namespace BandSplitterNode;
129 Цикл — for (uint32 Chan = 0; Chan < NumChannels; ++Chan)
131   Вызывает InOutVertexData.BindReadVertex(AudioInputNames[Chan], AudioInputs[Chan])
134 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFilterOrder), FilterOrder)
135 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPhaseCompensate), bPhaseCompensate)
137 Цикл — for (uint32 BandIndex = 0; BandIndex < NumBands - 1; ++BandIndex)
139   Вызывает InOutVertexData.BindReadVertex(CrossoverInputNames[BandIndex], CrossoverFrequencies[BandIndex])
```

<a id="sym-691503"></a>

## Metasound::TBandSplitterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 143 · function

```
void Metasound::TBandSplitterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 143–152

```
145 Цикл — for (uint32 BandIndex = 0; BandIndex < NumBands; ++BandIndex)
147   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
149     Вызывает InOutVertexData.BindReadVertex(GetAudioOutputName(BandIndex, ChannelIndex), AudioOutputs[BandIndex * NumChannels + ChannelIndex])
```

<a id="sym-691504"></a>

## Metasound::TBandSplitterOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 154 · function

```
const FVertexInterface & Metasound::TBandSplitterOperator::GetDefaultInterface()
```

Границы Ctags · строки 154–223

```
156 Объявляет — using namespace BandSplitterNode;
158 Объявляет — auto CreateDefaultInterface = []()-> FVertexInterface { // inputs FInputVertexInterface InputInterface; // audio channels for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++) { #if WITH_EDITOR const FDataVertexMetadata AudioInputMetadata { GetAudioInputDescription(ChannelIndex), GetAudioInputDisplayName(ChannelIndex) }; #else const FDataVertexMetadata AudioInputMetadata; #endif // WITH_EDITOR InputInterface.Add(TInputDataVertex<FAudioBuffer>(AudioInputNames[ChannelIndex], AudioInputMetadata)); } InputInterface.Add(TInputDataVertex<FEnumBandSplitterFilterOrder>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFilterOrder))); InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPhaseCompensate), true)); // Crossover frequencies for (uint32 InputIndex = 0; InputIndex < NumBands - 1; InputIndex++) { #if WITH_EDITOR const FDataVertexMetadata CrossoverInputMetadata { GetCrossoverInputDescription(InputIndex), GetCrossoverInputDisplayName(InputIndex) }; #else const FDataVertexMetadata CrossoverInputMetadata; #endif // WITH_EDITOR InputInterface.Add(TInputDataVertex<float>(CrossoverInputNames[InputIndex], CrossoverInputMetadata, (1 + InputIndex) * 500.0f)); } // outputs FOutputVertexInterface OutputInterface; for (uint32 OutputIndex = 0; OutputIndex < NumBands; OutputIndex++) { for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++) { #if WITH_EDITOR const FDataVertexMetadata AudioOutputMetadata { GetAudioOutputDescription(OutputIndex, ChannelIndex), GetAudioOutputDisplayName(OutputIndex, ChannelIndex) }; #else const FDataVertexMetadata AudioOutputMetadata; #endif // WITH_EDITOR OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(GetAudioOutputName(OutputIndex, ChannelIndex), AudioOutputMetadata)); } } return FVertexInterface(InputInterface, OutputInterface); };
221 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
222 Возвращает DefaultInterface
```

<a id="sym-691505"></a>

## Metasound::TBandSplitterOperator::GetDefaultInterface::__anona52189ee0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 159 · function

```
FVertexInterface Metasound::TBandSplitterOperator::GetDefaultInterface::__anona52189ee0402()
```

Лямбда AST · строки 159–219

```
158 Захват лямбды — []
161 Объявляет — FInputVertexInterface InputInterface;
164 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
166   Ветка препроцессора — #if WITH_EDITOR
167     Объявляет — const FDataVertexMetadata AudioInputMetadata { GetAudioInputDescription(ChannelIndex), GetAudioInputDisplayName(ChannelIndex) };
172     Ветка препроцессора — #else
173       Объявляет — const FDataVertexMetadata AudioInputMetadata;
176   Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(AudioInputNames[ChannelIndex], AudioInputMetadata))
179 Вызывает InputInterface.Add(TInputDataVertex<FEnumBandSplitterFilterOrder>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFilterOrder)))
180 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPhaseCompensate), true))
183 Цикл — for (uint32 InputIndex = 0; InputIndex < NumBands - 1; InputIndex++)
185   Ветка препроцессора — #if WITH_EDITOR
186     Объявляет — const FDataVertexMetadata CrossoverInputMetadata { GetCrossoverInputDescription(InputIndex), GetCrossoverInputDisplayName(InputIndex) };
191     Ветка препроцессора — #else
192       Объявляет — const FDataVertexMetadata CrossoverInputMetadata;
195   Вызывает InputInterface.Add(TInputDataVertex<float>(CrossoverInputNames[InputIndex], CrossoverInputMetadata, (1 + InputIndex) * 500.0f))
199 Объявляет — FOutputVertexInterface OutputInterface;
200 Цикл — for (uint32 OutputIndex = 0; OutputIndex < NumBands; OutputIndex++)
202   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
204     Ветка препроцессора — #if WITH_EDITOR
205       Объявляет — const FDataVertexMetadata AudioOutputMetadata { GetAudioOutputDescription(OutputIndex, ChannelIndex), GetAudioOutputDisplayName(OutputIndex, ChannelIndex) };
210       Ветка препроцессора — #else
211         Объявляет — const FDataVertexMetadata AudioOutputMetadata;
214     Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(GetAudioOutputName(OutputIndex, ChannelIndex), AudioOutputMetadata))
218 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-691506"></a>

## Metasound::TBandSplitterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 225 · function

```
TUniquePtr<IOperator> Metasound::TBandSplitterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 225–248

```
227 Объявляет — using namespace BandSplitterNode;
229 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
231 Объявляет — TArray<FAudioBufferReadRef> InputBuffers;
232 Объявляет — TArray<FFloatReadRef> InputCrossovers;
234 Объявляет — FEnumBandSplitterFilterOrderReadRef FilterOrderIn = InputData.GetOrCreateDefaultDataReadReference<FEnumBandSplitterFilterOrder>(METASOUND_GET_PARAM_NAME(InputFilterOrder), InParams.OperatorSettings);
235 Объявляет — FBoolReadRef bPhaseCompensateIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputPhaseCompensate), InParams.OperatorSettings);
237 Цикл — for (uint32 Chan = 0; Chan < NumChannels; Chan++)
239   Вызывает InputBuffers.Add(InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(AudioInputNames[Chan], InParams.OperatorSettings))
242 Цикл — for (uint32 Band = 0; Band < NumBands - 1; Band++)
244   Вызывает InputCrossovers.Add(InputData.GetOrCreateDefaultDataReadReference<float>(CrossoverInputNames[Band], InParams.OperatorSettings))
247 Возвращает MakeUnique<TBandSplitterOperator<NumBands, NumChannels>>(InParams.OperatorSettings, MoveTemp(InputBuffers), MoveTemp(InputCrossovers), FilterOrderIn, bPhaseCompensateIn)
```

<a id="sym-691507"></a>

## Metasound::TBandSplitterOperator::UpdateFilterSettings

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 250 · function

```
void Metasound::TBandSplitterOperator::UpdateFilterSettings()
```

AST · строки 250–281

```
252 Объявляет — bool bNeedsReinitFilters = false;
253 Объявляет — bool bNeedsUpdateCrossovers = CopyClampCrossovers();
255 Если (*bPhaseCompensate != bPrevPhaseCompensate)
257   Записывает в bNeedsReinitFilters значение true
258   Записывает в bPrevPhaseCompensate значение *bPhaseCompensate
261 Если (PrevFilterOrder != GetFilterOrder(*FilterOrder))
263   Записывает в bNeedsReinitFilters значение true
264   Записывает в PrevFilterOrder значение GetFilterOrder(*FilterOrder)
267 Если (bNeedsReinitFilters)
269   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
271     Вызывает Filters[ChannelIndex].Init(1, Settings.GetSampleRate(), PrevFilterOrder, bPrevPhaseCompensate, Crossovers)
274 Иначе
274   Если (bNeedsUpdateCrossovers)
276     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
278       Вызывает Filters[ChannelIndex].SetCrossovers(Crossovers)
```

<a id="sym-691508"></a>

## Metasound::TBandSplitterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 283 · function

```
void Metasound::TBandSplitterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 283–300

```
285 Вызывает CopyClampCrossovers()
287 Записывает в bPrevPhaseCompensate значение *bPhaseCompensate
288 Записывает в PrevFilterOrder значение GetFilterOrder(*FilterOrder)
290 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
292   Вызывает MultiBandBuffers[ChannelIndex].Reset()
293   Вызывает Filters[ChannelIndex].Init(1, InParams.OperatorSettings.GetSampleRate(), PrevFilterOrder, bPrevPhaseCompensate, Crossovers)
296 Перебор — for (const TDataWriteReference<FAudioBuffer>& AudioOutput : AudioOutputs)
298   Вызывает AudioOutput->Zero()
```

<a id="sym-691509"></a>

## Metasound::TBandSplitterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 302 · function

```
void Metasound::TBandSplitterOperator::Execute()
```

AST · строки 302–319

```
304 Вызывает UpdateFilterSettings()
306 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
308   Объявляет — const int32 NumFrames = AudioInputs[ChannelIndex]->Num();
310   Вызывает MultiBandBuffers[ChannelIndex].SetSamples(NumFrames)
312   Вызывает Filters[ChannelIndex].ProcessAudioBuffer(AudioInputs[ChannelIndex]->GetData(), MultiBandBuffers[ChannelIndex], NumFrames)
314   Цикл — for (int32 BandIndex = 0; BandIndex < NumBands; BandIndex++)
316     Вызывает FMemory::Memcpy(AudioOutputs[BandIndex * NumChannels + ChannelIndex]->GetData(), MultiBandBuffers[ChannelIndex][BandIndex], NumFrames * sizeof(float))
```

<a id="sym-691510"></a>

## Metasound::TBandSplitterOperator::CopyClampCrossovers

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 323 · function

```
bool Metasound::TBandSplitterOperator::CopyClampCrossovers()
```

AST · строки 323–346

```
325 Вызывает check(Crossovers.Num() == CrossoverFrequencies.Num())
327 Объявляет — bool bDidUpdate = false;
329 Объявляет — const float MaxFrequency = 0.95f * Settings.GetSampleRate() / 2.f;
330 Объявляет — const float MinFrequency = FMath::Min(20.f, MaxFrequency);
332 Объявляет — const TDataReadReference<float>* InputFreqs = CrossoverFrequencies.GetData();
333 Объявляет — float* CrossoverData = Crossovers.GetData();
335 Цикл — for (int32 i = 0; i < CrossoverFrequencies.Num(); ++i)
337   Объявляет — const float NewCrossover = FMath::Clamp(*InputFreqs[i], MinFrequency, MaxFrequency);
338   Если (NewCrossover != CrossoverData[i])
340     Записывает в bDidUpdate значение true
341     Записывает в CrossoverData[i] значение NewCrossover
345 Возвращает bDidUpdate
```

<a id="sym-691511"></a>

## Metasound::TBandSplitterOperator::InitializeAudioInputNames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 349 · function

```
TArray<FVertexName> Metasound::TBandSplitterOperator::InitializeAudioInputNames()
```

AST · строки 349–371

```
351 Объявляет — TArray<FVertexName> Names;
352 Вызывает Names.AddUninitialized(NumChannels)
354 Цикл — for (int ChanIndex = 0; ChanIndex < NumChannels; ++ChanIndex)
356   Если (NumChannels == 1)
358     Записывает в Names[ChanIndex] значение *FString::Printf(TEXT("In"))
360   Иначе
360     Если (NumChannels == 2)
362       Записывает в Names[ChanIndex] значение *FString::Printf(TEXT("In %s"), (ChanIndex == 0) ? TEXT("L") : TEXT("R"))
364     Иначе
366       Записывает в Names[ChanIndex] значение *FString::Printf(TEXT("In %i"), ChanIndex)
370 Возвращает Names
```

<a id="sym-691512"></a>

## Metasound::TBandSplitterOperator::InitializeCrossoverInputNames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 373 · function

```
TArray<FVertexName> Metasound::TBandSplitterOperator::InitializeCrossoverInputNames()
```

AST · строки 373–384

```
375 Объявляет — TArray<FVertexName> Names;
376 Вызывает Names.AddUninitialized(NumBands)
378 Цикл — for (int InputIndex = 0; InputIndex < NumBands; ++InputIndex)
380   Записывает в Names[InputIndex] значение *FString::Printf(TEXT("Crossover %i"), InputIndex)
383 Возвращает Names
```

<a id="sym-691513"></a>

## Metasound::TBandSplitterOperator::InitializeAudioOutputNames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 386 · function

```
TArray<FVertexName> Metasound::TBandSplitterOperator::InitializeAudioOutputNames()
```

AST · строки 386–411

```
388 Объявляет — TArray<FVertexName> Names;
389 Вызывает Names.AddUninitialized(NumBands * NumChannels)
391 Цикл — for (int BandIndex = 0; BandIndex < NumBands; ++BandIndex)
393   Цикл — for (int ChanIndex = 0; ChanIndex < NumChannels; ++ChanIndex)
395     Если (NumChannels == 1)
397       Записывает в Names[BandIndex * NumChannels + ChanIndex] значение *FString::Printf(TEXT("Band %i Out"), BandIndex)
399     Иначе
399       Если (NumChannels == 2)
401         Записывает в Names[BandIndex * NumChannels + ChanIndex] значение *FString::Printf(TEXT("Band %i %s"), BandIndex, (ChanIndex == 0) ? TEXT("L") : TEXT("R"))
403       Иначе
405         Записывает в Names[BandIndex * NumChannels + ChanIndex] значение *FString::Printf(TEXT("Band %i Out %i"), BandIndex, ChanIndex)
410 Возвращает Names
```

<a id="sym-691514"></a>

## Metasound::TBandSplitterOperator::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 436 · function

```
FNodeClassMetadata Metasound::TBandSplitterOperator::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 436–454

```
438 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "BandSplitter", InOperatorName, FName() }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle{} };
453 Возвращает Metadata
```

<a id="sym-691515"></a>

## Metasound::TBandSplitterOperator::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 456 · function

```
const FVertexName Metasound::TBandSplitterOperator::GetAudioOutputName(uint32 OutputIndex,uint32 ChannelIndex)
```

AST · строки 456–459

```
458 Возвращает AudioOutputNames[OutputIndex * NumChannels + ChannelIndex]
```

<a id="sym-691516"></a>

## Metasound::TBandSplitterOperator::GetAudioInputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 462 · function

```
const FText Metasound::TBandSplitterOperator::GetAudioInputDescription(uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "BandSplitterAudioInputDescription", "Audio Channel: {0}", ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает METASOUND_LOCTEXT_FORMAT("BandSplitterAudioInputDescription", "Audio Channel: {0}", ChannelIndex)
```

<a id="sym-691517"></a>

## Metasound::TBandSplitterOperator::GetAudioInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 467 · function

```
const FText Metasound::TBandSplitterOperator::GetAudioInputDisplayName(uint32 ChannelIndex)
```

AST · строки 467–486

```
469 Если (NumChannels == 1)
471   Возвращает METASOUND_LOCTEXT("BandsplitterAudioInputIn1", "In")
473 Иначе
473   Если (NumChannels == 2)
475     Если (ChannelIndex == 0)
477       Возвращает METASOUND_LOCTEXT("BandsplitterAudioInputIn2L", "In L")
479     Иначе
481       Возвращает METASOUND_LOCTEXT("BandsplitterAudioInputIn2R", "In R")
485 Возвращает METASOUND_LOCTEXT_FORMAT("BandsplitterAudioInputIn", "In {0}", ChannelIndex)
```

<a id="sym-691518"></a>

## Metasound::TBandSplitterOperator::GetCrossoverInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 488 · function

```
const FText Metasound::TBandSplitterOperator::GetCrossoverInputDisplayName(uint32 InputIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "BandsplitterCrossoverInputDisplayName", "Crossover {0}", InputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает METASOUND_LOCTEXT_FORMAT("BandsplitterCrossoverInputDisplayName", "Crossover {0}", InputIndex)
```

<a id="sym-691519"></a>

## Metasound::TBandSplitterOperator::GetCrossoverInputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 493 · function

```
const FText Metasound::TBandSplitterOperator::GetCrossoverInputDescription(uint32 InputIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "BandSplitterCrossoverInputDescription", "Crossover Input #: {0}", InputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает METASOUND_LOCTEXT_FORMAT("BandSplitterCrossoverInputDescription", "Crossover Input #: {0}", InputIndex)
```

<a id="sym-691520"></a>

## Metasound::TBandSplitterOperator::GetAudioOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 498 · function

```
const FText Metasound::TBandSplitterOperator::GetAudioOutputDescription(uint32 OutputIndex,uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "BandSplitterAudioOutputDescription", "Channel {0} Output for Band {1}", ChannelIndex, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает METASOUND_LOCTEXT_FORMAT("BandSplitterAudioOutputDescription", "Channel {0} Output for Band {1}", ChannelIndex, OutputIndex)
```

<a id="sym-691521"></a>

## Metasound::TBandSplitterOperator::GetAudioOutputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 503 · function

```
const FText Metasound::TBandSplitterOperator::GetAudioOutputDisplayName(uint32 OutputIndex,uint32 ChannelIndex)
```

AST · строки 503–522

```
505 Если (NumChannels == 1)
507   Возвращает METASOUND_LOCTEXT_FORMAT("BandsplitterAudioOutputOut1", "Band {0} Out", OutputIndex)
509 Иначе
509   Если (NumChannels == 2)
511     Если (ChannelIndex == 0)
513       Возвращает METASOUND_LOCTEXT_FORMAT("BandsplitterAudioOutputOut2L", "Band {0} L", OutputIndex)
515     Иначе
517       Возвращает METASOUND_LOCTEXT_FORMAT("BandsplitterAudioOutputOut2R", "Band {0} R", OutputIndex)
521 Возвращает METASOUND_LOCTEXT_FORMAT("BandsplitterAudioOutputOut", "Band {0} Out {1}", OutputIndex, ChannelIndex)
```

<a id="sym-691522"></a>

## Metasound::TBandSplitterOperator::GetFilterOrder

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBandsplitterNode.cpp, строка 525 · function

```
Audio::EFilterOrder Metasound::TBandSplitterOperator::GetFilterOrder(EBandSplitterFilterOrder InFilterOrder) const
```

Границы Ctags · строки 525–549

```
527 Объявляет — using namespace Audio;
529 Выбор ветви — switch (InFilterOrder)
531   Ветка EBandSplitterFilterOrder::TwoPole
532     Возвращает EFilterOrder::TwoPole
533     Выходит из ближайшего цикла или switch — break;
534   Ветка EBandSplitterFilterOrder::FourPole
535     Возвращает EFilterOrder::FourPole
536     Выходит из ближайшего цикла или switch — break;
537   Ветка EBandSplitterFilterOrder::SixPole
538     Возвращает EFilterOrder::SixPole
539     Выходит из ближайшего цикла или switch — break;
540   Ветка EBandSplitterFilterOrder::EightPole
541     Возвращает EFilterOrder::EightPole
542     Выходит из ближайшего цикла или switch — break;
543   Ветка default
544     Вызывает ensureMsgf(false, TEXT("Unhandled case converting EBandSplitterFilterOrder!"))
545     Выходит из ближайшего цикла или switch — break;
548 Возвращает EFilterOrder::TwoPole
```

<a id="sym-691523"></a>

## Metasound::FLadderFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 93 · prototype

```
const FNodeClassMetadata & Metasound::FLadderFilterOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691531)

<a id="sym-691524"></a>

## Metasound::FLadderFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 95 · prototype

```
FVertexInterface Metasound::FLadderFilterOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691533)

<a id="sym-691525"></a>

## Metasound::FLadderFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 97 · prototype

```
TUniquePtr<IOperator> Metasound::FLadderFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691534)

<a id="sym-691526"></a>

## Metasound::FLadderFilterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 99 · function

```
void Metasound::FLadderFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 99–104

```
101 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioInput), AudioInput)
102 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Frequency)
103 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamResonance), Resonance)
```

<a id="sym-691527"></a>

## Metasound::FLadderFilterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 106 · function

```
void Metasound::FLadderFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 106–109

```
108 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioOutput), AudioOutput)
```

<a id="sym-691528"></a>

## Metasound::FLadderFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 111 · prototype

```
void Metasound::FLadderFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691535)

<a id="sym-691529"></a>

## Metasound::FLadderFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 112 · prototype

```
void Metasound::FLadderFilterOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691536)

<a id="sym-691530"></a>

## Metasound::FLadderFilterOperator::FLadderFilterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 139 · function

```
Metasound::FLadderFilterOperator::FLadderFilterOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InFrequency,const FFloatReadRef & InResonance)
```

AST · строки 139–157

```
145 Инициализирует — : AudioInput(InAudioInput) , Frequency(InFrequency) , Resonance(InResonance) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate()) , MaxCutoffFrequency(0.5f * SampleRate)
154 Вызывает check(AudioOutput->Num() == BlockSize)
156 Вызывает LadderFilter.Init(SampleRate, 1)
```

<a id="sym-691531"></a>

## Metasound::FLadderFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 160 · function

```
const FNodeClassMetadata & Metasound::FLadderFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 160–182

```
162 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Ladder Filter"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_LadderFilterNodeDisplayName", "Ladder Filter"); Info.Description = METASOUND_LOCTEXT("Ladder_Filter_NodeDescription", "Ladder filter"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Filters); Info.Keywords = LowPassKeywords; return Info; };
179 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
181 Возвращает Info
```

<a id="sym-691532"></a>

## Metasound::FLadderFilterOperator::GetNodeInfo::__anon606a1e570102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 163 · function

```
FNodeClassMetadata Metasound::FLadderFilterOperator::GetNodeInfo::__anon606a1e570102()
```

Лямбда AST · строки 163–177

```
162 Захват лямбды — []
164 Объявляет — FNodeClassMetadata Info;
165 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Ladder Filter"), StandardNodes::AudioVariant }
166 Записывает в Info.MajorVersion значение 1
167 Записывает в Info.MinorVersion значение 0
168 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_LadderFilterNodeDisplayName", "Ladder Filter")
169 Записывает в Info.Description значение METASOUND_LOCTEXT("Ladder_Filter_NodeDescription", "Ladder filter")
170 Записывает в Info.Author значение PluginAuthor
171 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
172 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
173 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Filters)
174 Записывает в Info.Keywords значение LowPassKeywords
176 Возвращает Info
```

<a id="sym-691533"></a>

## Metasound::FLadderFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 184 · function

```
FVertexInterface Metasound::FLadderFilterOperator::DeclareVertexInterface()
```

AST · строки 184–198

```
186 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 20000.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamResonance), 1.f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioOutput)) ) );
197 Возвращает Interface
```

<a id="sym-691534"></a>

## Metasound::FLadderFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 200 · function

```
TUniquePtr<IOperator> Metasound::FLadderFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 200–215

```
202 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
205 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(ParamAudioInput), InParams.OperatorSettings);
206 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), InParams.OperatorSettings);
207 Объявляет — FFloatReadRef ResonanceIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamResonance), InParams.OperatorSettings);
209 Возвращает MakeUnique<FLadderFilterOperator>( InParams.OperatorSettings , AudioIn , FrequencyIn , ResonanceIn )
```

<a id="sym-691535"></a>

## Metasound::FLadderFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 217 · function

```
void Metasound::FLadderFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 217–223

```
219 Записывает в PreviousFrequency значение InvalidValue
220 Записывает в PreviousResonance значение InvalidValue
221 Вызывает AudioOutput->Zero()
222 Вызывает LadderFilter.Init(SampleRate, 1 /* NumChannels */)
```

<a id="sym-691536"></a>

## Metasound::FLadderFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 225 · function

```
void Metasound::FLadderFilterOperator::Execute()
```

AST · строки 225–246

```
227 Объявляет — const float CurrentFrequency = FMath::Clamp(*Frequency, 0.f, MaxCutoffFrequency);
228 Объявляет — const float CurrentResonance = FMath::Clamp(*Resonance, 1.0f, 10.0f);
230 Объявляет — const bool bNeedsUpdate = (!FMath::IsNearlyEqual(PreviousFrequency, CurrentFrequency)) || (!FMath::IsNearlyEqual(PreviousResonance, CurrentResonance));
234 Если (bNeedsUpdate)
236   Вызывает LadderFilter.SetQ(CurrentResonance)
237   Вызывает LadderFilter.SetFrequency(CurrentFrequency)
239   Вызывает LadderFilter.Update()
241   Записывает в PreviousFrequency значение CurrentFrequency
242   Записывает в PreviousResonance значение CurrentResonance
245 Вызывает LadderFilter.ProcessAudio(AudioInput->GetData(), AudioInput->Num(), AudioOutput->GetData())
```

<a id="sym-691537"></a>

## Metasound::FStateVariableFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 258 · prototype

```
const FNodeClassMetadata & Metasound::FStateVariableFilterOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691545)

<a id="sym-691538"></a>

## Metasound::FStateVariableFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 260 · prototype

```
FVertexInterface Metasound::FStateVariableFilterOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691547)

<a id="sym-691539"></a>

## Metasound::FStateVariableFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 262 · prototype

```
TUniquePtr<IOperator> Metasound::FStateVariableFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691548)

<a id="sym-691540"></a>

## Metasound::FStateVariableFilterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 264 · function

```
void Metasound::FStateVariableFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 264–270

```
266 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioInput), AudioInput)
267 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Frequency)
268 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamResonance), Resonance)
269 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamBandStopControl), BandStopControl)
```

<a id="sym-691541"></a>

## Metasound::FStateVariableFilterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 272 · function

```
void Metasound::FStateVariableFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 272–278

```
274 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamLowPassOutput), LowPassOutput)
275 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamHighPassOutput), HighPassOutput)
276 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamBandPassOutput), BandPassOutput)
277 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamBandStopOutput), BandStopOutput)
```

<a id="sym-691542"></a>

## Metasound::FStateVariableFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 280 · prototype

```
void Metasound::FStateVariableFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691549)

<a id="sym-691543"></a>

## Metasound::FStateVariableFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 281 · prototype

```
void Metasound::FStateVariableFilterOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691550)

<a id="sym-691544"></a>

## Metasound::FStateVariableFilterOperator::FStateVariableFilterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 313 · function

```
Metasound::FStateVariableFilterOperator::FStateVariableFilterOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InFrequency,const FFloatReadRef & InResonance,const FFloatReadRef & InBandStopControl)
```

AST · строки 313–339

```
320 Инициализирует — : AudioInput(InAudioInput) , Frequency(InFrequency) , Resonance(InResonance) , BandStopControl(InBandStopControl) , LowPassOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , HighPassOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BandPassOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BandStopOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate()) , MaxCutoffFrequency(0.5f * SampleRate)
333 Вызывает check(LowPassOutput->Num() == BlockSize)
334 Вызывает check(HighPassOutput->Num() == BlockSize)
335 Вызывает check(BandPassOutput->Num() == BlockSize)
336 Вызывает check(BandPassOutput->Num() == BlockSize)
338 Вызывает StateVariableFilter.Init(SampleRate, 1)
```

<a id="sym-691545"></a>

## Metasound::FStateVariableFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 342 · function

```
const FNodeClassMetadata & Metasound::FStateVariableFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 342–367

```
344 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("State Variable Filter"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_StateVariableFilterNodeDisplayName", "State Variable Filter"); Info.Description = METASOUND_LOCTEXT("State_Variable_Filter_NodeDescription", "State Variable filter"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Filters); Info.Keywords.Append(LowPassKeywords); Info.Keywords.Append(HighPassKeywords); Info.Keywords.Append(BandPassKeywords); Info.Keywords.Append(NotchKeywords); return Info; };
364 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
366 Возвращает Info
```

<a id="sym-691546"></a>

## Metasound::FStateVariableFilterOperator::GetNodeInfo::__anon606a1e570202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 345 · function

```
FNodeClassMetadata Metasound::FStateVariableFilterOperator::GetNodeInfo::__anon606a1e570202()
```

Лямбда AST · строки 345–362

```
344 Захват лямбды — []
346 Объявляет — FNodeClassMetadata Info;
347 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("State Variable Filter"), StandardNodes::AudioVariant }
348 Записывает в Info.MajorVersion значение 1
349 Записывает в Info.MinorVersion значение 0
350 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_StateVariableFilterNodeDisplayName", "State Variable Filter")
351 Записывает в Info.Description значение METASOUND_LOCTEXT("State_Variable_Filter_NodeDescription", "State Variable filter")
352 Записывает в Info.Author значение PluginAuthor
353 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
354 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
355 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Filters)
356 Вызывает Info.Keywords.Append(LowPassKeywords)
357 Вызывает Info.Keywords.Append(HighPassKeywords)
358 Вызывает Info.Keywords.Append(BandPassKeywords)
359 Вызывает Info.Keywords.Append(NotchKeywords)
361 Возвращает Info
```

<a id="sym-691547"></a>

## Metasound::FStateVariableFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 369 · function

```
FVertexInterface Metasound::FStateVariableFilterOperator::DeclareVertexInterface()
```

AST · строки 369–387

```
371 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 20000.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamResonance), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamBandStopControl), 0.f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamLowPassOutput)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamHighPassOutput)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamBandPassOutput)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamBandStopOutput)) ) );
386 Возвращает Interface
```

<a id="sym-691548"></a>

## Metasound::FStateVariableFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 389 · function

```
TUniquePtr<IOperator> Metasound::FStateVariableFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 389–406

```
391 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
394 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(ParamAudioInput), InParams.OperatorSettings);
395 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), InParams.OperatorSettings);
396 Объявляет — FFloatReadRef ResonanceIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamResonance), InParams.OperatorSettings);
397 Объявляет — FFloatReadRef PassBandGainCompensationIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamBandStopControl), InParams.OperatorSettings);
399 Возвращает MakeUnique<FStateVariableFilterOperator>( InParams.OperatorSettings , AudioIn , FrequencyIn , ResonanceIn , PassBandGainCompensationIn )
```

<a id="sym-691549"></a>

## Metasound::FStateVariableFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 408 · function

```
void Metasound::FStateVariableFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 408–421

```
410 Записывает в PreviousFrequency значение InvalidValue
411 Записывает в PreviousResonance значение InvalidValue
412 Записывает в PreviousBandStopControl значение InvalidValue
415 Вызывает LowPassOutput->Zero()
416 Вызывает HighPassOutput->Zero()
417 Вызывает BandPassOutput->Zero()
418 Вызывает BandStopOutput->Zero()
420 Вызывает StateVariableFilter.Init(SampleRate, 1 /* NumChannels */)
```

<a id="sym-691550"></a>

## Metasound::FStateVariableFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 423 · function

```
void Metasound::FStateVariableFilterOperator::Execute()
```

AST · строки 423–455

```
425 Объявляет — const float CurrentFrequency = FMath::Clamp(*Frequency, 0.f, MaxCutoffFrequency);
426 Объявляет — const float CurrentResonance = FMath::Clamp(*Resonance, 0.f, 10.f);
427 Объявляет — const float CurrentBandStopControl = FMath::Clamp(*BandStopControl, 0.f, 1.f);
429 Объявляет — bool bNeedsUpdate = (!FMath::IsNearlyEqual(PreviousFrequency, CurrentFrequency)) || (!FMath::IsNearlyEqual(PreviousResonance, CurrentResonance)) || (!FMath::IsNearlyEqual(PreviousBandStopControl, CurrentBandStopControl));
434 Если (bNeedsUpdate)
436   Вызывает StateVariableFilter.SetQ(CurrentResonance)
437   Вызывает StateVariableFilter.SetFrequency(CurrentFrequency)
438   Вызывает StateVariableFilter.SetBandStopControl(CurrentBandStopControl)
440   Вызывает StateVariableFilter.Update()
442   Записывает в PreviousFrequency значение CurrentFrequency
443   Записывает в PreviousResonance значение CurrentResonance
444   Записывает в PreviousBandStopControl значение CurrentBandStopControl
447 Вызывает StateVariableFilter.ProcessAudio( AudioInput->GetData() , AudioInput->Num() , LowPassOutput->GetData() , HighPassOutput->GetData() , BandPassOutput->GetData() , BandStopOutput->GetData() )
```

<a id="sym-691551"></a>

## Metasound::FOnePoleLowPassFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 467 · prototype

```
const FNodeClassMetadata & Metasound::FOnePoleLowPassFilterOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691559)

<a id="sym-691552"></a>

## Metasound::FOnePoleLowPassFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 469 · prototype

```
FVertexInterface Metasound::FOnePoleLowPassFilterOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691561)

<a id="sym-691553"></a>

## Metasound::FOnePoleLowPassFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 471 · prototype

```
TUniquePtr<IOperator> Metasound::FOnePoleLowPassFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691562)

<a id="sym-691554"></a>

## Metasound::FOnePoleLowPassFilterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 473 · function

```
void Metasound::FOnePoleLowPassFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 473–477

```
475 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioInput), AudioInput)
476 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Frequency)
```

<a id="sym-691555"></a>

## Metasound::FOnePoleLowPassFilterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 479 · function

```
void Metasound::FOnePoleLowPassFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 479–482

```
481 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioOutput), AudioOutput)
```

<a id="sym-691556"></a>

## Metasound::FOnePoleLowPassFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 484 · prototype

```
void Metasound::FOnePoleLowPassFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691563)

<a id="sym-691557"></a>

## Metasound::FOnePoleLowPassFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 485 · prototype

```
void Metasound::FOnePoleLowPassFilterOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691564)

<a id="sym-691558"></a>

## Metasound::FOnePoleLowPassFilterOperator::FOnePoleLowPassFilterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 506 · function

```
Metasound::FOnePoleLowPassFilterOperator::FOnePoleLowPassFilterOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InFrequency)
```

AST · строки 506–521

```
511 Инициализирует — : AudioInput(InAudioInput) , Frequency(InFrequency) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate())
518 Вызывает check(AudioOutput->Num() == BlockSize)
520 Вызывает OnePoleLowPassFilter.Init(SampleRate, 1)
```

<a id="sym-691559"></a>

## Metasound::FOnePoleLowPassFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 524 · function

```
const FNodeClassMetadata & Metasound::FOnePoleLowPassFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 524–546

```
526 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("One-Pole Low Pass Filter"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_OnePoleLpfNodeDisplayName", "One-Pole Low Pass Filter"); Info.Description = METASOUND_LOCTEXT("One_Pole_Low_Pass_Filter_NodeDescription", "One-Pole Low Pass Filter"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Filters); Info.Keywords = LowPassKeywords; return Info; };
543 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
545 Возвращает Info
```

<a id="sym-691560"></a>

## Metasound::FOnePoleLowPassFilterOperator::GetNodeInfo::__anon606a1e570302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 527 · function

```
FNodeClassMetadata Metasound::FOnePoleLowPassFilterOperator::GetNodeInfo::__anon606a1e570302()
```

Лямбда AST · строки 527–541

```
526 Захват лямбды — []
528 Объявляет — FNodeClassMetadata Info;
529 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("One-Pole Low Pass Filter"), StandardNodes::AudioVariant }
530 Записывает в Info.MajorVersion значение 1
531 Записывает в Info.MinorVersion значение 0
532 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_OnePoleLpfNodeDisplayName", "One-Pole Low Pass Filter")
533 Записывает в Info.Description значение METASOUND_LOCTEXT("One_Pole_Low_Pass_Filter_NodeDescription", "One-Pole Low Pass Filter")
534 Записывает в Info.Author значение PluginAuthor
535 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
536 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
537 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Filters)
538 Записывает в Info.Keywords значение LowPassKeywords
540 Возвращает Info
```

<a id="sym-691561"></a>

## Metasound::FOnePoleLowPassFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 548 · function

```
FVertexInterface Metasound::FOnePoleLowPassFilterOperator::DeclareVertexInterface()
```

AST · строки 548–561

```
550 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 20000.f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioOutput)) ) );
560 Возвращает Interface
```

<a id="sym-691562"></a>

## Metasound::FOnePoleLowPassFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 563 · function

```
TUniquePtr<IOperator> Metasound::FOnePoleLowPassFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 563–576

```
565 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
568 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(ParamAudioInput), InParams.OperatorSettings);
569 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), InParams.OperatorSettings);
571 Возвращает MakeUnique<FOnePoleLowPassFilterOperator>( InParams.OperatorSettings , AudioIn , FrequencyIn )
```

<a id="sym-691563"></a>

## Metasound::FOnePoleLowPassFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 578 · function

```
void Metasound::FOnePoleLowPassFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 578–582

```
580 Вызывает AudioOutput->Zero()
581 Вызывает OnePoleLowPassFilter.Init(SampleRate, 1 /* NumChannels */)
```

<a id="sym-691564"></a>

## Metasound::FOnePoleLowPassFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 584 · function

```
void Metasound::FOnePoleLowPassFilterOperator::Execute()
```

AST · строки 584–590

```
586 Объявляет — float ClampedFreq = FMath::Clamp(*Frequency, 0.0f, SampleRate);
587 Вызывает OnePoleLowPassFilter.StartFrequencyInterpolation(ClampedFreq, AudioInput->Num())
588 Вызывает OnePoleLowPassFilter.ProcessAudioBuffer(AudioInput->GetData(), AudioOutput->GetData(), AudioInput->Num())
589 Вызывает OnePoleLowPassFilter.StopFrequencyInterpolation()
```

<a id="sym-691565"></a>

## Metasound::FOnePoleHighPassFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 602 · prototype

```
const FNodeClassMetadata & Metasound::FOnePoleHighPassFilterOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691573)

<a id="sym-691566"></a>

## Metasound::FOnePoleHighPassFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 604 · prototype

```
FVertexInterface Metasound::FOnePoleHighPassFilterOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691575)

<a id="sym-691567"></a>

## Metasound::FOnePoleHighPassFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 606 · prototype

```
TUniquePtr<IOperator> Metasound::FOnePoleHighPassFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691576)

<a id="sym-691568"></a>

## Metasound::FOnePoleHighPassFilterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 608 · function

```
void Metasound::FOnePoleHighPassFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 608–612

```
610 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioInput), AudioInput)
611 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Frequency)
```

<a id="sym-691569"></a>

## Metasound::FOnePoleHighPassFilterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 614 · function

```
void Metasound::FOnePoleHighPassFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 614–617

```
616 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioOutput), AudioOutput)
```

<a id="sym-691570"></a>

## Metasound::FOnePoleHighPassFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 619 · prototype

```
void Metasound::FOnePoleHighPassFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691577)

<a id="sym-691571"></a>

## Metasound::FOnePoleHighPassFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 620 · prototype

```
void Metasound::FOnePoleHighPassFilterOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691578)

<a id="sym-691572"></a>

## Metasound::FOnePoleHighPassFilterOperator::FOnePoleHighPassFilterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 641 · function

```
Metasound::FOnePoleHighPassFilterOperator::FOnePoleHighPassFilterOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InFrequency)
```

AST · строки 641–656

```
646 Инициализирует — : AudioInput(InAudioInput) , Frequency(InFrequency) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate())
653 Вызывает check(AudioOutput->Num() == BlockSize)
655 Вызывает OnePoleHighPassFilter.Init(SampleRate, 1)
```

<a id="sym-691573"></a>

## Metasound::FOnePoleHighPassFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 659 · function

```
const FNodeClassMetadata & Metasound::FOnePoleHighPassFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 659–681

```
661 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("One-Pole High Pass Filter"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_OnePoleHpfNodeDisplayName", "One-Pole High Pass Filter"); Info.Description = METASOUND_LOCTEXT("One_Pole_High_Pass_Filter_NodeDescription", "One-Pole High Pass Filter"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Filters); Info.Keywords = HighPassKeywords; return Info; };
678 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
680 Возвращает Info
```

<a id="sym-691574"></a>

## Metasound::FOnePoleHighPassFilterOperator::GetNodeInfo::__anon606a1e570402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 662 · function

```
FNodeClassMetadata Metasound::FOnePoleHighPassFilterOperator::GetNodeInfo::__anon606a1e570402()
```

Лямбда AST · строки 662–676

```
661 Захват лямбды — []
663 Объявляет — FNodeClassMetadata Info;
664 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("One-Pole High Pass Filter"), StandardNodes::AudioVariant }
665 Записывает в Info.MajorVersion значение 1
666 Записывает в Info.MinorVersion значение 0
667 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_OnePoleHpfNodeDisplayName", "One-Pole High Pass Filter")
668 Записывает в Info.Description значение METASOUND_LOCTEXT("One_Pole_High_Pass_Filter_NodeDescription", "One-Pole High Pass Filter")
669 Записывает в Info.Author значение PluginAuthor
670 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
671 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
672 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Filters)
673 Записывает в Info.Keywords значение HighPassKeywords
675 Возвращает Info
```

<a id="sym-691575"></a>

## Metasound::FOnePoleHighPassFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 683 · function

```
FVertexInterface Metasound::FOnePoleHighPassFilterOperator::DeclareVertexInterface()
```

AST · строки 683–696

```
685 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 10.f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioOutput)) ) );
695 Возвращает Interface
```

<a id="sym-691576"></a>

## Metasound::FOnePoleHighPassFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 698 · function

```
TUniquePtr<IOperator> Metasound::FOnePoleHighPassFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 698–711

```
700 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
703 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(ParamAudioInput), InParams.OperatorSettings);
704 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), InParams.OperatorSettings);
706 Возвращает MakeUnique<FOnePoleHighPassFilterOperator>( InParams.OperatorSettings , AudioIn , FrequencyIn )
```

<a id="sym-691577"></a>

## Metasound::FOnePoleHighPassFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 713 · function

```
void Metasound::FOnePoleHighPassFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 713–717

```
715 Вызывает AudioOutput->Zero()
716 Вызывает OnePoleHighPassFilter.Init(SampleRate, 1 /* NumChannels */)
```

<a id="sym-691578"></a>

## Metasound::FOnePoleHighPassFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 719 · function

```
void Metasound::FOnePoleHighPassFilterOperator::Execute()
```

AST · строки 719–725

```
721 Объявляет — float ClampedFreq = FMath::Clamp(*Frequency, 0.0f, SampleRate);
722 Вызывает OnePoleHighPassFilter.StartFrequencyInterpolation(ClampedFreq, BlockSize)
723 Вызывает OnePoleHighPassFilter.ProcessAudioBuffer(AudioInput->GetData(), AudioOutput->GetData(), AudioInput->Num())
724 Вызывает OnePoleHighPassFilter.StopFrequencyInterpolation()
```

<a id="sym-691579"></a>

## Metasound::FBiquadFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 737 · prototype

```
const FNodeClassMetadata & Metasound::FBiquadFilterOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691588)

<a id="sym-691580"></a>

## Metasound::FBiquadFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 739 · prototype

```
FVertexInterface Metasound::FBiquadFilterOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691590)

<a id="sym-691581"></a>

## Metasound::FBiquadFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 741 · prototype

```
TUniquePtr<IOperator> Metasound::FBiquadFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691591)

<a id="sym-691582"></a>

## Metasound::FBiquadFilterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 743 · function

```
void Metasound::FBiquadFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 743–750

```
745 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioInput), AudioInput)
746 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Frequency)
747 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamBandwidth), Bandwidth)
748 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamGainDb), FilterGainDb)
749 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamFilterType), FilterType)
```

<a id="sym-691583"></a>

## Metasound::FBiquadFilterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 752 · function

```
void Metasound::FBiquadFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 752–755

```
754 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioOutput), AudioOutput)
```

<a id="sym-691584"></a>

## Metasound::FBiquadFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 757 · prototype

```
void Metasound::FBiquadFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691592)

<a id="sym-691585"></a>

## Metasound::FBiquadFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 758 · prototype

```
void Metasound::FBiquadFilterOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691594)

<a id="sym-691586"></a>

## Metasound::FBiquadFilterOperator::ResetInternal

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 762 · prototype

```
void Metasound::FBiquadFilterOperator::ResetInternal()
```

[Разбор связанной реализации](symbols-0692.md#sym-691593)

<a id="sym-691587"></a>

## Metasound::FBiquadFilterOperator::FBiquadFilterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 791 · function

```
Metasound::FBiquadFilterOperator::FBiquadFilterOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InFrequency,const FFloatReadRef & InBandwidth,const FFloatReadRef & InFilterGainDb,const FEnumBiQuadFilterReadRef & InFilterType)
```

AST · строки 791–811

```
799 Инициализирует — : AudioInput(InAudioInput) , Frequency(InFrequency) , Bandwidth(InBandwidth) , FilterGainDb(InFilterGainDb) , FilterType(InFilterType) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , BlockSize(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate()) , MaxCutoffFrequency(0.5f * SampleRate) , PreviousFilterType(*FilterType)
810 Вызывает ResetInternal()
```

<a id="sym-691588"></a>

## Metasound::FBiquadFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 814 · function

```
const FNodeClassMetadata & Metasound::FBiquadFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 814–844

```
816 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Biquad Filter"), StandardNodes::AudioVariant }; Info.MajorVersion = 2; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_BiquadFilterNodeDisplayName", "Biquad Filter"); Info.Description = METASOUND_LOCTEXT("Biquad_Filter_NodeDescription", "Biquad filter"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Filters); Info.Keywords.Append(LowPassKeywords); Info.Keywords.Append(HighPassKeywords); Info.Keywords.Append(BandPassKeywords); Info.Keywords.Append(NotchKeywords); Info.Keywords.Append(ParametricEQKeywords); Info.Keywords.Append(AllPassKeywords); Info.Keywords.Append(LowShelfKeywords); Info.Keywords.Append(HighShelfKeywords); Info.Keywords.Append(ButterworthKeywords); return Info; };
841 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
843 Возвращает Info
```

<a id="sym-691589"></a>

## Metasound::FBiquadFilterOperator::GetNodeInfo::__anon606a1e570502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 817 · function

```
FNodeClassMetadata Metasound::FBiquadFilterOperator::GetNodeInfo::__anon606a1e570502()
```

Лямбда AST · строки 817–839

```
816 Захват лямбды — []
818 Объявляет — FNodeClassMetadata Info;
819 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Biquad Filter"), StandardNodes::AudioVariant }
820 Записывает в Info.MajorVersion значение 2
821 Записывает в Info.MinorVersion значение 0
822 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_BiquadFilterNodeDisplayName", "Biquad Filter")
823 Записывает в Info.Description значение METASOUND_LOCTEXT("Biquad_Filter_NodeDescription", "Biquad filter")
824 Записывает в Info.Author значение PluginAuthor
825 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
826 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
827 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Filters)
828 Вызывает Info.Keywords.Append(LowPassKeywords)
829 Вызывает Info.Keywords.Append(HighPassKeywords)
830 Вызывает Info.Keywords.Append(BandPassKeywords)
831 Вызывает Info.Keywords.Append(NotchKeywords)
832 Вызывает Info.Keywords.Append(ParametricEQKeywords)
833 Вызывает Info.Keywords.Append(AllPassKeywords)
834 Вызывает Info.Keywords.Append(LowShelfKeywords)
835 Вызывает Info.Keywords.Append(HighShelfKeywords)
836 Вызывает Info.Keywords.Append(ButterworthKeywords)
838 Возвращает Info
```

<a id="sym-691590"></a>

## Metasound::FBiquadFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 846 · function

```
FVertexInterface Metasound::FBiquadFilterOperator::DeclareVertexInterface()
```

AST · строки 846–871

```
848 Объявляет — static const FDataVertexMetadata GainPinMetaData { METASOUND_GET_PARAM_TT(ParamGainDb) // description , METASOUND_LOCTEXT("Biquad_Filter_DisplayName", "Gain (dB)") // display name };
854 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 20000.f), // This bandwidth is equivalent to a Q factor of 1/sqrt(2), // and results in a gradual attenuation of filtered frequencies without added resonance around the cutoff frequency // See https://ccrma.stanford.edu/software/stk/classstk_1_1BiQuad.html TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamBandwidth), 1.89997f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(ParamGainDb), GainPinMetaData, 0.f), TInputDataVertex<FEnumEBiquadFilterType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamFilterType)) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioOutput)) ) );
870 Возвращает Interface
```

<a id="sym-691591"></a>

## Metasound::FBiquadFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 873 · function

```
TUniquePtr<IOperator> Metasound::FBiquadFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 873–892

```
875 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
878 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(ParamAudioInput), InParams.OperatorSettings);
879 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), InParams.OperatorSettings);
880 Объявляет — FFloatReadRef BandwidthIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamBandwidth), InParams.OperatorSettings);
881 Объявляет — FFloatReadRef FilterGainDbIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamGainDb), InParams.OperatorSettings);
882 Объявляет — FEnumBiQuadFilterReadRef FilterType = InputData.GetOrCreateDefaultDataReadReference<FEnumEBiquadFilterType>(METASOUND_GET_PARAM_NAME(ParamFilterType), InParams.OperatorSettings);
884 Возвращает MakeUnique<FBiquadFilterOperator>( InParams.OperatorSettings , AudioIn , FrequencyIn , BandwidthIn , FilterGainDbIn , FilterType )
```

<a id="sym-691592"></a>

## Metasound::FBiquadFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 894 · function

```
void Metasound::FBiquadFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление ResetInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 894–897

```
896 Вызывает ResetInternal()
```

<a id="sym-691593"></a>

## Metasound::FBiquadFilterOperator::ResetInternal

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 899 · function

```
void Metasound::FBiquadFilterOperator::ResetInternal()
```

AST · строки 899–908

```
901 Записывает в PreviousFrequency значение InvalidValue
902 Записывает в PreviousBandwidth значение InvalidValue
903 Записывает в PreviousFilterGainDb значение InvalidValue
904 Записывает в PreviousFilterType значение *FilterType
906 Вызывает AudioOutput->Zero()
907 Вызывает BiquadFilter.Init(SampleRate, 1, *FilterType)
```

<a id="sym-691594"></a>

## Metasound::FBiquadFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 910 · function

```
void Metasound::FBiquadFilterOperator::Execute()
```

AST · строки 910–941

```
912 Объявляет — const float CurrentFrequency = FMath::Clamp(*Frequency, 0.f, MaxCutoffFrequency);
913 Объявляет — const float CurrentBandwidth = FMath::Max(*Bandwidth, 0.f);
914 Объявляет — const float CurrentFilterGainDb = FMath::Clamp(*FilterGainDb, -90.0f, 20.0f);
916 Если (!FMath::IsNearlyEqual(PreviousFrequency, CurrentFrequency))
918   Вызывает BiquadFilter.SetFrequency(CurrentFrequency)
919   Записывает в PreviousFrequency значение CurrentFrequency
922 Если (!FMath::IsNearlyEqual(PreviousBandwidth, CurrentBandwidth))
924   Вызывает BiquadFilter.SetBandwidth(CurrentBandwidth)
925   Записывает в PreviousBandwidth значение CurrentBandwidth
928 Если (!FMath::IsNearlyEqual(PreviousFilterGainDb, CurrentFilterGainDb))
930   Вызывает BiquadFilter.SetGainDB(CurrentFilterGainDb)
931   Записывает в PreviousFilterGainDb значение CurrentFilterGainDb
934 Если (*FilterType != PreviousFilterType)
936   Вызывает BiquadFilter.SetType(*FilterType)
937   Записывает в PreviousFilterType значение *FilterType
940 Вызывает BiquadFilter.ProcessAudio(AudioInput->GetData(), AudioInput->Num(), AudioOutput->GetData())
```

<a id="sym-691595"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 957 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FLadderFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-691596"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 958 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FStateVariableFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-691597"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 959 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FOnePoleLowPassFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-691598"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 960 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FOnePoleHighPassFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-691599"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBasicFilters.cpp, строка 961 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FBiquadFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-691600"></a>

## Metasound::FBitcrusherOperator::FBitcrusherOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 36 · function

```
Metasound::FBitcrusherOperator::FBitcrusherOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudio,const FFloatReadRef & InCrushedSampleRate,const FFloatReadRef & InCrushedBitDepth)
```

AST · строки 36–47

```
40 Инициализирует — : AudioInput(InAudio) , AudioOutput(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , CrushedSampleRate(InCrushedSampleRate) , CrushedBitDepth(InCrushedBitDepth) , MaxSampleRate(InParams.OperatorSettings.GetSampleRate())
46 Вызывает Reset(InParams)
```

<a id="sym-691601"></a>

## Metasound::FBitcrusherOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 49 · function

```
const FNodeClassMetadata & Metasound::FBitcrusherOperator::GetNodeInfo()
```

Границы Ctags · строки 49–75

```
51 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Bitcrusher", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("BitcrusherDisplayName", "Bitcrusher"), METASOUND_LOCTEXT("BitcrusherDesc", "Downsamples and lowers the bit-depth of an incoming audio signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle() }; return Metadata; };
73 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
74 Возвращает Metadata
```

<a id="sym-691602"></a>

## Metasound::FBitcrusherOperator::GetNodeInfo::__anon9086665d0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 52 · function

```
FNodeClassMetadata Metasound::FBitcrusherOperator::GetNodeInfo::__anon9086665d0102()
```

Лямбда AST · строки 52–71

```
51 Захват лямбды — []
53 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
55 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Bitcrusher", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("BitcrusherDisplayName", "Bitcrusher"), METASOUND_LOCTEXT("BitcrusherDesc", "Downsamples and lowers the bit-depth of an incoming audio signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle() };
70 Возвращает Metadata
```

<a id="sym-691603"></a>

## Metasound::FBitcrusherOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 77 · function

```
const FVertexInterface & Metasound::FBitcrusherOperator::DeclareVertexInterface()
```

Границы Ctags · строки 77–93

```
79 Объявляет — using namespace BitcrusherVertexNames;
81 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSampleRate), 8000.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputBitDepth), 8.0f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
92 Возвращает Interface
```

<a id="sym-691604"></a>

## Metasound::FBitcrusherOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 96 · function

```
void Metasound::FBitcrusherOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 96–103

```
98 Объявляет — using namespace BitcrusherVertexNames;
100 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
101 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSampleRate), CrushedSampleRate)
102 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputBitDepth), CrushedBitDepth)
```

<a id="sym-691605"></a>

## Metasound::FBitcrusherOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 105 · function

```
void Metasound::FBitcrusherOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 105–110

```
107 Объявляет — using namespace BitcrusherVertexNames;
109 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
```

<a id="sym-691606"></a>

## Metasound::FBitcrusherOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 112 · function

```
TUniquePtr<IOperator> Metasound::FBitcrusherOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 112–122

```
114 Объявляет — using namespace BitcrusherVertexNames;
115 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
117 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
118 Объявляет — FFloatReadRef SampleRateIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputSampleRate), InParams.OperatorSettings);
119 Объявляет — FFloatReadRef BitDepthIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputBitDepth), InParams.OperatorSettings);
121 Возвращает MakeUnique<FBitcrusherOperator>(InParams, AudioIn, SampleRateIn, BitDepthIn)
```

<a id="sym-691607"></a>

## Metasound::FBitcrusherOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 124 · function

```
void Metasound::FBitcrusherOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 124–139

```
126 Вызывает AudioOutput->Zero()
129 Вызывает Bitcrusher.Init(InParams.OperatorSettings.GetSampleRate(), 1)
131 Объявляет — const float CurSampleRate = FMath::Clamp(*CrushedSampleRate, 1.0f, MaxSampleRate);
132 Объявляет — const float CurBitDepth = FMath::Clamp(*CrushedBitDepth, 1.0f, Bitcrusher.GetMaxBitDepth());
134 Вызывает Bitcrusher.SetSampleRateCrush(CurSampleRate)
135 Вызывает Bitcrusher.SetBitDepthCrush(CurBitDepth)
137 Записывает в PrevSampleRate значение CurSampleRate
138 Записывает в PrevBitDepth значение CurBitDepth
```

<a id="sym-691608"></a>

## Metasound::FBitcrusherOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundBitcrusherNode.cpp, строка 141 · function

```
void Metasound::FBitcrusherOperator::Execute()
```

AST · строки 141–164

```
143 Объявляет — const int32 NumFrames = AudioInput->Num();
144 Если (NumFrames != AudioOutput->Num())
146   Завершает вызов без значения
149 Объявляет — const float CurrSampleRate = FMath::Clamp(*CrushedSampleRate, 1.0f, MaxSampleRate);
150 Если (!FMath::IsNearlyEqual(PrevSampleRate, CurrSampleRate))
152   Вызывает Bitcrusher.SetSampleRateCrush(CurrSampleRate)
153   Записывает в PrevSampleRate значение CurrSampleRate
156 Объявляет — const float CurrBitDepth = FMath::Clamp(*CrushedBitDepth, 1.0f, Bitcrusher.GetMaxBitDepth());
157 Если (!FMath::IsNearlyEqual(PrevBitDepth, CurrBitDepth))
159   Вызывает Bitcrusher.SetBitDepthCrush(CurrBitDepth)
160   Записывает в PrevBitDepth значение CurrBitDepth
163 Вызывает Bitcrusher.ProcessAudio(AudioInput->GetData(), NumFrames, AudioOutput->GetData())
```

<a id="sym-691609"></a>

## Metasound::MetasoundClampNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 26 · function

```
FNodeClassMetadata Metasound::MetasoundClampNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 26–44

```
28 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "Clamp", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { METASOUND_LOCTEXT("ClampCategory", "Math") }, { METASOUND_LOCTEXT("ClampKeyword", "Clamp") }, FNodeDisplayStyle() };
43 Возвращает Metadata
```

<a id="sym-691610"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::GetClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 55 · function

```
void Metasound::MetasoundClampNodePrivate::TClamp::GetClamped(int32 InValue,int32 InMin,int32 InMax,int32 & OutClamped)
```

AST · строки 55–58

```
57 Записывает в OutClamped значение FMath::Clamp(InValue, InMin, InMax)
```

<a id="sym-691611"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 60 · function

```
TDataReadReference<int32> Metasound::MetasoundClampNodePrivate::TClamp::CreateInValue(const FBuildOperatorParams & InParams)
```

AST · строки 60–65

```
62 Объявляет — using namespace ClampVertexNames;
63 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
64 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691612"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 67 · function

```
TDataReadReference<int32> Metasound::MetasoundClampNodePrivate::TClamp::CreateInMin(const FBuildOperatorParams & InParams)
```

AST · строки 67–72

```
69 Объявляет — using namespace ClampVertexNames;
70 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
71 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputMinValue), InParams.OperatorSettings)
```

<a id="sym-691613"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 74 · function

```
TDataReadReference<int32> Metasound::MetasoundClampNodePrivate::TClamp::CreateInMax(const FBuildOperatorParams & InParams)
```

AST · строки 74–79

```
76 Объявляет — using namespace ClampVertexNames;
77 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
78 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputMaxValue), InParams.OperatorSettings)
```

<a id="sym-691614"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::GetClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 86 · function

```
void Metasound::MetasoundClampNodePrivate::TClamp::GetClamped(float InValue,float InMin,float InMax,float & OutClamped)
```

AST · строки 86–89

```
88 Записывает в OutClamped значение FMath::Clamp(InValue, InMin, InMax)
```

<a id="sym-691615"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 91 · function

```
TDataReadReference<float> Metasound::MetasoundClampNodePrivate::TClamp::CreateInValue(const FBuildOperatorParams & InParams)
```

AST · строки 91–96

```
93 Объявляет — using namespace ClampVertexNames;
94 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
95 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691616"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 98 · function

```
TDataReadReference<float> Metasound::MetasoundClampNodePrivate::TClamp::CreateInMin(const FBuildOperatorParams & InParams)
```

AST · строки 98–103

```
100 Объявляет — using namespace ClampVertexNames;
101 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
102 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputMinValue), InParams.OperatorSettings)
```

<a id="sym-691617"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 105 · function

```
TDataReadReference<float> Metasound::MetasoundClampNodePrivate::TClamp::CreateInMax(const FBuildOperatorParams & InParams)
```

AST · строки 105–110

```
107 Объявляет — using namespace ClampVertexNames;
108 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
109 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputMaxValue), InParams.OperatorSettings)
```

<a id="sym-691618"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::GetClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 116 · function

```
void Metasound::MetasoundClampNodePrivate::TClamp::GetClamped(const FAudioBuffer & InValue,const FAudioBuffer & InMin,const FAudioBuffer & InMax,FAudioBuffer & OutClamped)
```

AST · строки 116–127

```
118 Объявляет — float* OutClampedBufferPtr = OutClamped.GetData();
119 Объявляет — const float* InBufferPtr = InValue.GetData();
120 Объявляет — const float* MinBufferPtr = InMin.GetData();
121 Объявляет — const float* MaxBufferPtr = InMax.GetData();
122 Объявляет — int32 NumSamples = InValue.Num();
123 Цикл — for (int32 i = 0; i < NumSamples; ++i)
125   Записывает в OutClampedBufferPtr[i] значение FMath::Clamp(InBufferPtr[i], MinBufferPtr[i], MaxBufferPtr[i])
```

<a id="sym-691619"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 129 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundClampNodePrivate::TClamp::CreateInValue(const FBuildOperatorParams & InParams)
```

AST · строки 129–134

```
131 Объявляет — using namespace ClampVertexNames;
132 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
133 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691620"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 136 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundClampNodePrivate::TClamp::CreateInMin(const FBuildOperatorParams & InParams)
```

AST · строки 136–141

```
138 Объявляет — using namespace ClampVertexNames;
139 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
140 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputMinValue), InParams.OperatorSettings)
```

<a id="sym-691621"></a>

## Metasound::MetasoundClampNodePrivate::TClamp::CreateInMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 143 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundClampNodePrivate::TClamp::CreateInMax(const FBuildOperatorParams & InParams)
```

AST · строки 143–148

```
145 Объявляет — using namespace ClampVertexNames;
146 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
147 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputMaxValue), InParams.OperatorSettings)
```

<a id="sym-691622"></a>

## Metasound::TClampNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 156 · function

```
const FVertexInterface & Metasound::TClampNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 156–173

```
158 Объявляет — using namespace ClampVertexNames;
159 Объявляет — using namespace MetasoundClampNodePrivate;
161 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValue)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMinValue)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMaxValue)) ), FOutputVertexInterface( TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
172 Возвращает DefaultInterface
```

<a id="sym-691623"></a>

## Metasound::TClampNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 175 · function

```
const FNodeClassMetadata & Metasound::TClampNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 175–190

```
177 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = "Clamp"; const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ClampDisplayNamePattern", "Clamp ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("ClampDesc", "Returns the clamped value of the input within the given value range."); const FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundClampNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
188 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
189 Возвращает Metadata
```

<a id="sym-691624"></a>

## Metasound::TClampNodeOperator::GetNodeInfo::__anonf634b0af0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 178 · function

```
FNodeClassMetadata Metasound::TClampNodeOperator::GetNodeInfo::__anonf634b0af0102()
```

Лямбда AST · строки 178–186

```
177 Захват лямбды — []
179 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
180 Объявляет — const FName OperatorName = "Clamp";
181 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ClampDisplayNamePattern", "Clamp ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
182 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ClampDesc", "Returns the clamped value of the input within the given value range.");
183 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
185 Возвращает MetasoundClampNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-691625"></a>

## Metasound::TClampNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 192 · function

```
TUniquePtr<IOperator> Metasound::TClampNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 192–202

```
194 Объявляет — using namespace ClampVertexNames;
195 Объявляет — using namespace MetasoundClampNodePrivate;
197 Объявляет — TDataReadReference<ValueType> InputValue = TClamp<ValueType>::CreateInValue(InParams);
198 Объявляет — TDataReadReference<ValueType> InputMinValue = TClamp<ValueType>::CreateInMin(InParams);
199 Объявляет — TDataReadReference<ValueType> InputMaxValue = TClamp<ValueType>::CreateInMax(InParams);
201 Возвращает MakeUnique<TClampNodeOperator<ValueType>>(InParams.OperatorSettings, InputValue, InputMinValue, InputMaxValue)
```

<a id="sym-691626"></a>

## Metasound::TClampNodeOperator::TClampNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 205 · function

```
Metasound::TClampNodeOperator::TClampNodeOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InInputValue,const TDataReadReference<ValueType> & InInputMinValue,const TDataReadReference<ValueType> & InInputMaxValue)
```

AST · строки 205–215

```
209 Инициализирует — : InputValue(InInputValue) , InputMinValue(InInputMinValue) , InputMaxValue(InInputMaxValue) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings))
214 Вызывает GetClamped()
```

<a id="sym-691627"></a>

## Metasound::TClampNodeOperator::~TClampNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 217 · prototype

```
Metasound::TClampNodeOperator::~TClampNodeOperator()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691628"></a>

## Metasound::TClampNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 219 · function

```
void Metasound::TClampNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 219–226

```
221 Объявляет — using namespace ClampVertexNames;
223 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), InputValue)
224 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMinValue), InputMinValue)
225 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMaxValue), InputMaxValue)
```

<a id="sym-691629"></a>

## Metasound::TClampNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 228 · function

```
void Metasound::TClampNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 228–233

```
230 Объявляет — using namespace ClampVertexNames;
232 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-691630"></a>

## Metasound::TClampNodeOperator::GetClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 235 · function

```
void Metasound::TClampNodeOperator::GetClamped()
```

AST · строки 235–240

```
237 Объявляет — using namespace MetasoundClampNodePrivate;
239 Вызывает TClamp<ValueType>::GetClamped(*InputValue, *InputMinValue, *InputMaxValue, *OutputValue)
```

<a id="sym-691631"></a>

## Metasound::TClampNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 242 · function

```
void Metasound::TClampNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление GetClamped без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает GetClamped()
```

<a id="sym-691632"></a>

## Metasound::TClampNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundClampNode.cpp, строка 247 · function

```
void Metasound::TClampNodeOperator::Execute()
```

Передаёт управление GetClamped без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает GetClamped()
```

<a id="sym-691633"></a>

## Metasound::FCompressorOperator::FCompressorOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 49 · function

```
Metasound::FCompressorOperator::FCompressorOperator(const FOperatorSettings & InSettings,const FBoolReadRef & bInIsBypassed,const FAudioBufferReadRef & InAudio,const FFloatReadRef & InRatio,const FFloatReadRef & InThresholdDb,const FTimeReadRef & InAttackTime,const FTimeReadRef & InReleaseTime,const FTimeReadRef & InLookaheadTime,const FFloatReadRef & InKnee,const bool & bInUseSidechain,const FAudioBufferReadRef & InSidechain,const FEnvelopePeakModeReadRef & InEnvelopeMode,const FBoolReadRef & bInIsAnalog,const FBoolReadRef & bInIsUpwards,const FFloatReadRef & InWetDryMix)
```

AST · строки 49–124

```
64 Инициализирует — : bIsBypassedInput(bInIsBypassed) , AudioInput(InAudio) , RatioInput(InRatio) , ThresholdDbInput(InThresholdDb) , AttackTimeInput(InAttackTime) , ReleaseTimeInput(InReleaseTime) , LookaheadTimeInput(InLookaheadTime) , KneeInput(InKnee) , SidechainInput(InSidechain) , EnvelopeModeInput(InEnvelopeMode) , bIsAnalogInput(bInIsAnalog) , bIsUpwardsInput(bInIsUpwards) , WetDryMixInput(InWetDryMix) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , EnvelopeOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , InputDelay(FMath::CeilToInt(InSettings.GetSampleRate() * Compressor.GetMaxLookaheadMsec() / 1000.f) + 1, InSettings.GetSampleRate() * 10.0f / 1000.0f) , DelayedInputSignal(InSettings.GetNumFramesPerBlock()) , bEnvelopeOutputIsZero(false) , bUseSidechain(bInUseSidechain) , MsToSamples(InSettings.GetSampleRate() / 1000.0f) , PrevAttackTime(FMath::Max(FTime::ToMilliseconds(*InAttackTime), 0.0)) , PrevReleaseTime(FMath::Max(FTime::ToMilliseconds(*InReleaseTime), 0.0)) , PrevLookaheadTime(FMath::Max(FTime::ToMilliseconds(*InLookaheadTime), 0.0)) , PrevKneeInput(*KneeInput) , PrevPeakMode(*EnvelopeModeInput) , bPrevIsUpwardsInput(*bIsUpwardsInput) , PrevClampedRatio(GetClampedRatio()) , PrevThreshold(*ThresholdDbInput)
93 Вызывает Compressor.Init(InSettings.GetSampleRate(), 1)
94 Вызывает Compressor.SetKeyNumChannels(1)
95 Вызывает Compressor.SetRatio(GetClampedRatio())
96 Вызывает Compressor.SetThreshold(*ThresholdDbInput)
97 Вызывает Compressor.SetAttackTime(PrevAttackTime)
98 Вызывает Compressor.SetReleaseTime(PrevReleaseTime)
99 Вызывает Compressor.SetLookaheadMsec(PrevLookaheadTime)
100 Вызывает Compressor.SetKneeBandwidth(*KneeInput)
102 Если (*bIsUpwardsInput)
104   Вызывает Compressor.SetProcessingMode(Audio::EDynamicsProcessingMode::UpwardsCompressor)
106 Иначе
108   Вызывает Compressor.SetProcessingMode(Audio::EDynamicsProcessingMode::Compressor)
111 Выбор ветви — switch (*EnvelopeModeInput)
113   Ветка default
114   Ветка EEnvelopePeakMode::MeanSquared
115     Вызывает Compressor.SetPeakMode(Audio::EPeakMode::MeanSquared)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка EEnvelopePeakMode::RootMeanSquared
118     Вызывает Compressor.SetPeakMode(Audio::EPeakMode::RootMeanSquared)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка EEnvelopePeakMode::Peak
121     Вызывает Compressor.SetPeakMode(Audio::EPeakMode::Peak)
122     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-691634"></a>

## Metasound::FCompressorOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 126 · function

```
const FNodeClassMetadata & Metasound::FCompressorOperator::GetNodeInfo()
```

Границы Ctags · строки 126–152

```
128 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Compressor", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("CompressorDisplayName", "Compressor"), METASOUND_LOCTEXT("CompressorDesc", "Lowers the dynamic range of a signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Dynamics }, { METASOUND_LOCTEXT("SidechainKeyword", "Sidechain"), METASOUND_LOCTEXT("UpwardsKeyword", "Upwards Compressor")}, FNodeDisplayStyle() }; return Metadata; };
150 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
151 Возвращает Metadata
```

<a id="sym-691635"></a>

## Metasound::FCompressorOperator::GetNodeInfo::__anond2593b2f0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 129 · function

```
FNodeClassMetadata Metasound::FCompressorOperator::GetNodeInfo::__anond2593b2f0102()
```

Лямбда AST · строки 129–148

```
128 Захват лямбды — []
130 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
132 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Compressor", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("CompressorDisplayName", "Compressor"), METASOUND_LOCTEXT("CompressorDesc", "Lowers the dynamic range of a signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Dynamics }, { METASOUND_LOCTEXT("SidechainKeyword", "Sidechain"), METASOUND_LOCTEXT("UpwardsKeyword", "Upwards Compressor")}, FNodeDisplayStyle() };
147 Возвращает Metadata
```

<a id="sym-691636"></a>

## Metasound::FCompressorOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 154 · function

```
const FVertexInterface & Metasound::FCompressorOperator::DeclareVertexInterface()
```

Границы Ctags · строки 154–181

```
156 Объявляет — using namespace CompressorVertexNames;
158 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIsBypassed), false), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputRatio), 1.5f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputThreshold), -6.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackTime), 0.01f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReleaseTime), 0.1f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLookaheadTime), 0.01f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputKnee), 10.0f), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSidechain)), TInputDataVertex<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEnvelopeMode), (int32)EEnvelopePeakMode::Peak), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIsAnalog), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIsUpwards), false), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputWetDryMix), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputEnvelope)) ) );
180 Возвращает Interface
```

<a id="sym-691637"></a>

## Metasound::FCompressorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 183 · function

```
void Metasound::FCompressorOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 183–200

```
185 Объявляет — using namespace CompressorVertexNames;
187 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIsBypassed), bIsBypassedInput)
188 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
189 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRatio), RatioInput)
190 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputThreshold), ThresholdDbInput)
191 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackTime), AttackTimeInput)
192 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReleaseTime), ReleaseTimeInput)
193 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLookaheadTime), LookaheadTimeInput)
194 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputKnee), KneeInput)
195 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSidechain), SidechainInput)
196 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEnvelopeMode), EnvelopeModeInput)
197 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIsUpwards), bIsUpwardsInput)
198 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIsAnalog), bIsAnalogInput)
199 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputWetDryMix), WetDryMixInput)
```

<a id="sym-691638"></a>

## Metasound::FCompressorOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 202 · function

```
void Metasound::FCompressorOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 202–208

```
204 Объявляет — using namespace CompressorVertexNames;
206 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
207 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputEnvelope), EnvelopeOutput)
```

<a id="sym-691639"></a>

## Metasound::FCompressorOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 210 · function

```
TUniquePtr<IOperator> Metasound::FCompressorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 210–233

```
212 Объявляет — using namespace CompressorVertexNames;
214 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
216 Объявляет — FBoolReadRef bIsBypassedIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputIsBypassed), InParams.OperatorSettings);
217 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
218 Объявляет — FFloatReadRef RatioIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputRatio), InParams.OperatorSettings);
219 Объявляет — FFloatReadRef ThresholdDbIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputThreshold), InParams.OperatorSettings);
220 Объявляет — FTimeReadRef AttackTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputAttackTime), InParams.OperatorSettings);
221 Объявляет — FTimeReadRef ReleaseTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputReleaseTime), InParams.OperatorSettings);
222 Объявляет — FTimeReadRef LookaheadTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputLookaheadTime), InParams.OperatorSettings);
223 Объявляет — FFloatReadRef KneeIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputKnee), InParams.OperatorSettings);
224 Объявляет — FAudioBufferReadRef SidechainIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputSidechain), InParams.OperatorSettings);
225 Объявляет — FEnvelopePeakModeReadRef EnvelopeModeIn = InputData.GetOrCreateDefaultDataReadReference<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME(InputEnvelopeMode), InParams.OperatorSettings);
226 Объявляет — FBoolReadRef bIsAnalogIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputIsAnalog), InParams.OperatorSettings);
227 Объявляет — FBoolReadRef bIsUpwardsIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputIsUpwards), InParams.OperatorSettings);
228 Объявляет — FFloatReadRef WetDryMixIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputWetDryMix), InParams.OperatorSettings);
230 Объявляет — bool bIsSidechainConnected = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(InputSidechain));
232 Возвращает MakeUnique<FCompressorOperator>(InParams.OperatorSettings, bIsBypassedIn, AudioIn, RatioIn, ThresholdDbIn, AttackTimeIn, ReleaseTimeIn, LookaheadTimeIn, KneeIn, bIsSidechainConnected, SidechainIn, EnvelopeModeIn, bIsAnalogIn, bIsUpwardsIn, WetDryMixIn)
```

<a id="sym-691640"></a>

## Metasound::FCompressorOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 235 · function

```
void Metasound::FCompressorOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 235–286

```
238 Вызывает AudioOutput->Zero()
239 Вызывает EnvelopeOutput->Zero()
240 Записывает в bEnvelopeOutputIsZero значение true
241 Вызывает InputDelay.Reset()
242 Вызывает DelayedInputSignal.Zero()
245 Записывает в PrevAttackTime значение FMath::Max(FTime::ToMilliseconds(*AttackTimeInput), 0.0)
246 Записывает в PrevReleaseTime значение FMath::Max(FTime::ToMilliseconds(*ReleaseTimeInput), 0.0)
247 Записывает в PrevLookaheadTime значение FMath::Max(FTime::ToMilliseconds(*LookaheadTimeInput), 0.0)
250 Вызывает Compressor.Init(InParams.OperatorSettings.GetSampleRate(), 1)
251 Вызывает Compressor.SetKeyNumChannels(1)
252 Записывает в PrevClampedRatio значение GetClampedRatio()
253 Вызывает Compressor.SetRatio(PrevClampedRatio)
254 Вызывает Compressor.SetThreshold(*ThresholdDbInput)
255 Записывает в PrevThreshold значение *ThresholdDbInput
256 Вызывает Compressor.SetAttackTime(PrevAttackTime)
257 Вызывает Compressor.SetReleaseTime(PrevReleaseTime)
258 Вызывает Compressor.SetLookaheadMsec(PrevLookaheadTime)
259 Вызывает Compressor.SetKneeBandwidth(*KneeInput)
260 Записывает в PrevKneeInput значение *KneeInput
262 Если (*bIsUpwardsInput)
264   Вызывает Compressor.SetProcessingMode(Audio::EDynamicsProcessingMode::UpwardsCompressor)
266 Иначе
268   Вызывает Compressor.SetProcessingMode(Audio::EDynamicsProcessingMode::Compressor)
270 Записывает в bPrevIsUpwardsInput значение *bIsUpwardsInput
272 Выбор ветви — switch (*EnvelopeModeInput)
274   Ветка default
275   Ветка EEnvelopePeakMode::MeanSquared
276     Вызывает Compressor.SetPeakMode(Audio::EPeakMode::MeanSquared)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка EEnvelopePeakMode::RootMeanSquared
279     Вызывает Compressor.SetPeakMode(Audio::EPeakMode::RootMeanSquared)
280     Выходит из ближайшего цикла или switch — break;
281   Ветка EEnvelopePeakMode::Peak
282     Вызывает Compressor.SetPeakMode(Audio::EPeakMode::Peak)
283     Выходит из ближайшего цикла или switch — break;
285 Записывает в PrevPeakMode значение *EnvelopeModeInput
```

<a id="sym-691641"></a>

## Metasound::FCompressorOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 288 · function

```
void Metasound::FCompressorOperator::Execute()
```

AST · строки 288–398

```
290 Если (*bIsBypassedInput)
292   Вызывает FMemory::Memcpy(AudioOutput->GetData(), AudioInput->GetData(), AudioInput->Num() * sizeof(float))
293   Если (!bEnvelopeOutputIsZero)
295     Вызывает EnvelopeOutput->Zero()
296     Записывает в bEnvelopeOutputIsZero значение true
298   Завершает вызов без значения
304 Объявляет — float UpdatedClampedRatio = GetClampedRatio();
305 Если (PrevClampedRatio != UpdatedClampedRatio)
307   Вызывает Compressor.SetRatio(UpdatedClampedRatio)
308   Записывает в PrevClampedRatio значение UpdatedClampedRatio
310 Если (PrevThreshold != *ThresholdDbInput)
312   Вызывает Compressor.SetThreshold(*ThresholdDbInput)
313   Записывает в PrevThreshold значение *ThresholdDbInput
317 Объявляет — float CurrAttack = FMath::Max(FTime::ToMilliseconds(*AttackTimeInput), 0.0f);
318 Если (FMath::IsNearlyEqual(CurrAttack, PrevAttackTime) == false)
320   Вызывает Compressor.SetAttackTime(CurrAttack)
321   Записывает в PrevAttackTime значение CurrAttack
325 Объявляет — float CurrRelease = FMath::Max(FTime::ToMilliseconds(*ReleaseTimeInput), 0.0f);
326 Если (FMath::IsNearlyEqual(CurrRelease, PrevReleaseTime) == false)
328   Вызывает Compressor.SetReleaseTime(CurrRelease)
329   Записывает в PrevReleaseTime значение CurrRelease
332 Объявляет — float CurrLookahead = FMath::Clamp(FTime::ToMilliseconds(*LookaheadTimeInput), 0.0f, Compressor.GetMaxLookaheadMsec());
333 Если (FMath::IsNearlyEqual(CurrLookahead, PrevLookaheadTime) == false)
335   Вызывает Compressor.SetLookaheadMsec(CurrLookahead)
336   Записывает в PrevLookaheadTime значение CurrLookahead
338 Вызывает InputDelay.SetDelayLengthSamples(CurrLookahead * MsToSamples)
340 Если (*KneeInput != PrevKneeInput)
342   Вызывает Compressor.SetKneeBandwidth(*KneeInput)
343   Записывает в PrevKneeInput значение *KneeInput
346 Если (*bIsUpwardsInput != bPrevIsUpwardsInput)
348   Если (*bIsUpwardsInput)
350     Вызывает Compressor.SetProcessingMode(Audio::EDynamicsProcessingMode::UpwardsCompressor)
352   Иначе
354     Вызывает Compressor.SetProcessingMode(Audio::EDynamicsProcessingMode::Compressor)
356   Записывает в bPrevIsUpwardsInput значение *bIsUpwardsInput
359 Если (*EnvelopeModeInput != PrevPeakMode)
361   Выбор ветви — switch (*EnvelopeModeInput)
363     Ветка default
364     Ветка EEnvelopePeakMode::MeanSquared
365       Вызывает Compressor.SetPeakMode(Audio::EPeakMode::MeanSquared)
366       Выходит из ближайшего цикла или switch — break;
368     Ветка EEnvelopePeakMode::RootMeanSquared
369       Вызывает Compressor.SetPeakMode(Audio::EPeakMode::RootMeanSquared)
370       Выходит из ближайшего цикла или switch — break;
372     Ветка EEnvelopePeakMode::Peak
373       Вызывает Compressor.SetPeakMode(Audio::EPeakMode::Peak)
374       Выходит из ближайшего цикла или switch — break;
376   Записывает в PrevPeakMode значение *EnvelopeModeInput
380 Вызывает InputDelay.ProcessAudio(*AudioInput, TArrayView<float>(DelayedInputSignal))
382 Объявляет — const float* InSamples = AudioInput->GetData();
383 Объявляет — float* OutSamples = AudioOutput->GetData();
384 Объявляет — const float* InKey = SidechainInput->GetData();
385 Объявляет — float* OutEnvelope = EnvelopeOutput->GetData();
387 Вызывает Compressor.ProcessAudio(&InSamples, AudioInput->Num(), &OutSamples, bUseSidechain ? &InKey : nullptr, &OutEnvelope)
389 Записывает в bEnvelopeOutputIsZero значение false
392 Объявляет — float NewWetDryMix = FMath::Clamp(*WetDryMixInput, 0.0f, 1.0f);
394 Вызывает Audio::ArrayMultiplyByConstantInPlace(*AudioOutput, NewWetDryMix)
396 Вызывает Audio::ArrayMultiplyAddInPlace(DelayedInputSignal, 1.0f - NewWetDryMix, *AudioOutput)
```

<a id="sym-691642"></a>

## Metasound::FCompressorOperator::GetClampedRatio

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCompressorNode.cpp, строка 400 · function

```
float Metasound::FCompressorOperator::GetClampedRatio() const
```

Возвращает результат FMath::Max с аргументами *RatioInput, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает FMath::Max(*RatioInput, 1.0f)
```

<a id="sym-691643"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 40 · function

```
TDataReadReference<float> Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef(const FVertexInterface & Interface,const FBuildOperatorParams & InParams)
```

AST · строки 40–46

```
42 Объявляет — using namespace ConversionNodeVertexNames;
44 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
45 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691644"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 48 · function

```
void Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue(float InValue,FTime & OutValue)
```

AST · строки 48–51

```
50 Записывает в OutValue значение FTime(InValue)
```

<a id="sym-691645"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 57 · function

```
TDataReadReference<float> Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef(const FVertexInterface & Interface,const FBuildOperatorParams & InParams)
```

AST · строки 57–63

```
59 Объявляет — using namespace ConversionNodeVertexNames;
61 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
62 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691646"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 65 · function

```
void Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue(float InValue,FAudioBuffer & OutValue)
```

AST · строки 65–73

```
67 Объявляет — int32 NumSamples = OutValue.Num();
68 Объявляет — float* OutValuePtr = OutValue.GetData();
69 Цикл — for (int32 i = 0; i < NumSamples; ++i)
71   Записывает в OutValuePtr[i] значение InValue
```

<a id="sym-691647"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 79 · function

```
TDataReadReference<int32> Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef(const FVertexInterface & Interface,const FBuildOperatorParams & InParams)
```

AST · строки 79–85

```
81 Объявляет — using namespace ConversionNodeVertexNames;
83 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
84 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691648"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 87 · function

```
void Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue(int32 InValue,FTime & OutValue)
```

AST · строки 87–90

```
89 Записывает в OutValue значение FTime((float)InValue)
```

<a id="sym-691649"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 96 · function

```
TDataReadReference<FTime> Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef(const FVertexInterface & Interface,const FBuildOperatorParams & InParams)
```

AST · строки 96–102

```
98 Объявляет — using namespace ConversionNodeVertexNames;
100 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
101 Возвращает InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691650"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 104 · function

```
void Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue(const FTime & InValue,float & OutValue)
```

AST · строки 104–107

```
106 Записывает в OutValue значение InValue.GetSeconds()
```

<a id="sym-691651"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 113 · function

```
TDataReadReference<FTime> Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef(const FVertexInterface & Interface,const FBuildOperatorParams & InParams)
```

AST · строки 113–119

```
115 Объявляет — using namespace ConversionNodeVertexNames;
117 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
118 Возвращает InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691652"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 121 · function

```
void Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue(const FTime & InValue,int32 & OutValue)
```

AST · строки 121–124

```
123 Записывает в OutValue значение (int32)InValue.GetSeconds()
```

<a id="sym-691653"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 130 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::CreateInputRef(const FVertexInterface & Interface,const FBuildOperatorParams & InParams)
```

AST · строки 130–135

```
132 Объявляет — using namespace ConversionNodeVertexNames;
133 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
134 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings)
```

<a id="sym-691654"></a>

## Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 137 · function

```
void Metasound::MetasoundConversionNodePrivate::TConversionNodeSpecialization::GetConvertedValue(const FAudioBuffer & InValue,float & OutValue)
```

AST · строки 137–147

```
139 Записывает в OutValue значение 0.0f
140 Объявляет — int32 NumSamples = InValue.Num();
141 Объявляет — const float* InValuePtr = InValue.GetData();
142 Цикл — for (int32 i = 0; i < NumSamples; ++i)
144   Обновляет OutValue операцией += с InValuePtr[i]
146 Обновляет OutValue операцией /= с NumSamples
```

<a id="sym-691655"></a>

## Metasound::TConversionOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 155 · function

```
const FVertexInterface & Metasound::TConversionOperator::GetDefaultInterface()
```

Границы Ctags · строки 155–172

```
157 Объявляет — using namespace ConversionNodeVertexNames;
159 Объявляет — static FText InputDesc = METASOUND_LOCTEXT_FORMAT("ConvDisplayNamePatternFrom", "Input {0} value.", GetMetasoundDataTypeDisplayText<FromType>());
160 Объявляет — static FText OutputDesc = METASOUND_LOCTEXT_FORMAT("ConvDisplayNamePatternTo", "Output {0} value.", GetMetasoundDataTypeDisplayText<ToType>());
162 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FromType>(METASOUND_GET_PARAM_NAME(InputValue), FDataVertexMetadata{InputDesc}) ), FOutputVertexInterface( TOutputDataVertex<ToType>(METASOUND_GET_PARAM_NAME(OutputValue), FDataVertexMetadata{OutputDesc}) ) );
171 Возвращает DefaultInterface
```

<a id="sym-691656"></a>

## Metasound::TConversionOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 174 · function

```
const FNodeClassMetadata & Metasound::TConversionOperator::GetNodeInfo()
```

Границы Ctags · строки 174–210

```
176 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeDisplayStyle DisplayStyle; DisplayStyle.bShowName = false; DisplayStyle.ImageName = TEXT("MetasoundEditor.Graph.Node.Conversion"); DisplayStyle.bShowInputNames = false; DisplayStyle.bShowOutputNames = false; const FText& FromTypeText = GetMetasoundDataTypeDisplayText<FromType>(); const FText& ToTypeText = GetMetasoundDataTypeDisplayText<ToType>(); const FString& FromTypeString = GetMetasoundDataTypeString<FromType>(); const FString& ToTypeString = GetMetasoundDataTypeString<ToType>(); const FName ClassName = *FString::Format(TEXT("Conversion{0}To{1}"), { FromTypeString, ToTypeString }); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ConverterNodeDisplayName", "{0} To {1}", FromTypeText, ToTypeText); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, ClassName, "" }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = GetNodeDescription(); Info.Author = PluginAuthor; Info.DisplayStyle = DisplayStyle; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetDefaultInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Conversions); return Info; };
208 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
209 Возвращает Info
```

<a id="sym-691657"></a>

## Metasound::TConversionOperator::GetNodeInfo::__anonbc532a3b0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 177 · function

```
FNodeClassMetadata Metasound::TConversionOperator::GetNodeInfo::__anonbc532a3b0102()
```

Лямбда AST · строки 177–206

```
176 Захват лямбды — []
178 Объявляет — FNodeDisplayStyle DisplayStyle;
179 Записывает в DisplayStyle.bShowName значение false
180 Записывает в DisplayStyle.ImageName значение TEXT("MetasoundEditor.Graph.Node.Conversion")
181 Записывает в DisplayStyle.bShowInputNames значение false
182 Записывает в DisplayStyle.bShowOutputNames значение false
184 Объявляет — const FText& FromTypeText = GetMetasoundDataTypeDisplayText<FromType>();
185 Объявляет — const FText& ToTypeText = GetMetasoundDataTypeDisplayText<ToType>();
187 Объявляет — const FString& FromTypeString = GetMetasoundDataTypeString<FromType>();
188 Объявляет — const FString& ToTypeString = GetMetasoundDataTypeString<ToType>();
190 Объявляет — const FName ClassName = *FString::Format(TEXT("Conversion{0}To{1}"), { FromTypeString, ToTypeString });
191 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ConverterNodeDisplayName", "{0} To {1}", FromTypeText, ToTypeText);
193 Объявляет — FNodeClassMetadata Info;
194 Записывает в Info.ClassName значение { StandardNodes::Namespace, ClassName, "" }
195 Записывает в Info.MajorVersion значение 1
196 Записывает в Info.MinorVersion значение 0
197 Записывает в Info.DisplayName значение NodeDisplayName
198 Записывает в Info.Description значение GetNodeDescription()
199 Записывает в Info.Author значение PluginAuthor
200 Записывает в Info.DisplayStyle значение DisplayStyle
201 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
202 Записывает в Info.DefaultInterface значение GetDefaultInterface()
203 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Conversions)
205 Возвращает Info
```

<a id="sym-691658"></a>

## Metasound::TConversionOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 212 · function

```
TUniquePtr<IOperator> Metasound::TConversionOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 212–217

```
214 Объявляет — using namespace MetasoundConversionNodePrivate;
215 Объявляет — TDataReadReference<FromType> InputValue = TConversionNodeSpecialization<FromType, ToType>::CreateInputRef(GetDefaultInterface(), InParams);
216 Возвращает MakeUnique<TConversionOperator<FromType, ToType>>(InParams.OperatorSettings, InputValue)
```

<a id="sym-691659"></a>

## Metasound::TConversionOperator::TConversionOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 220 · function

```
Metasound::TConversionOperator::TConversionOperator(const FOperatorSettings & InSettings,TDataReadReference<FromType> InInputValue)
```

AST · строки 220–226

```
221 Инициализирует — : InputValue(InInputValue) , OutputValue(TDataWriteReferenceFactory<ToType>::CreateAny(InSettings))
224 Объявляет — using namespace MetasoundConversionNodePrivate;
225 Вызывает TConversionNodeSpecialization<FromType, ToType>::GetConvertedValue(*InputValue, *OutputValue)
```

<a id="sym-691660"></a>

## Metasound::TConversionOperator::~TConversionOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 228 · prototype

```
Metasound::TConversionOperator::~TConversionOperator()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691661"></a>

## Metasound::TConversionOperator::GetNodeDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 230 · function

```
FText Metasound::TConversionOperator::GetNodeDescription()
```

AST · строки 230–244

```
232 Если (std::is_same<FromType, float>::value && std::is_same<ToType, FAudioBuffer>::value)
234   Возвращает METASOUND_LOCTEXT("FloatToAudioConverterDescription", "Converts from float to audio buffer with each sample set to the given float value.")
236 Иначе
236   Если (std::is_same<FromType, FAudioBuffer>::value && std::is_same<ToType, float>::value)
238     Возвращает METASOUND_LOCTEXT("AudioToFloatConverterDescription", "Converts from audio buffer to float by averaging sample values over the buffer. ")
240   Иначе
242     Возвращает METASOUND_LOCTEXT_FORMAT("ConverterNodeDesc", "Converts from {0} to {1}.", GetMetasoundDataTypeDisplayText<FromType>(), GetMetasoundDataTypeDisplayText<ToType>())
```

<a id="sym-691662"></a>

## Metasound::TConversionOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 246 · function

```
void Metasound::TConversionOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 246–250

```
248 Объявляет — using namespace ConversionNodeVertexNames;
249 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), InputValue)
```

<a id="sym-691663"></a>

## Metasound::TConversionOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 252 · function

```
void Metasound::TConversionOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 252–256

```
254 Объявляет — using namespace ConversionNodeVertexNames;
255 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-691664"></a>

## Metasound::TConversionOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 258 · function

```
void Metasound::TConversionOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 258–262

```
260 Объявляет — using namespace MetasoundConversionNodePrivate;
261 Вызывает TConversionNodeSpecialization<FromType, ToType>::GetConvertedValue(*InputValue, *OutputValue)
```

<a id="sym-691665"></a>

## Metasound::TConversionOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 264 · function

```
void Metasound::TConversionOperator::Execute()
```

AST · строки 264–268

```
266 Объявляет — using namespace MetasoundConversionNodePrivate;
267 Вызывает TConversionNodeSpecialization<FromType, ToType>::GetConvertedValue(*InputValue, *OutputValue)
```

<a id="sym-691666"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundConversionNodes.cpp, строка 299 · function

```
Metasound::METASOUND_REGISTER_NODE(FConversionAudioToFloat)
```

Границы Ctags · строки 299–323

```
305 Операция — using FConverterNodeRegistryKey = ::Metasound::Frontend::FConverterNodeRegistryKey;
306 Операция — using FConverterNodeInfo = ::Metasound::Frontend::FConverterNodeInfo;
308 Объявляет — FName FromType = ::Metasound::TDataReferenceTypeInfo<TFromType>::TypeName;
309 Объявляет — FName ToType = ::Metasound::TDataReferenceTypeInfo<TToType>::TypeName;
311 Объявляет — FConverterNodeRegistryKey RegistryKey = { FromType, ToType };
313 Объявляет — const FNodeClassMetadata& Metadata = TConversionOperator<TFromType, TToType>::GetNodeInfo();
315 Объявляет — FConverterNodeInfo ConverterNodeInfo = { FromType, ToType, Metasound::Frontend::FNodeRegistryKey(Metadata) };
322 Возвращает FMetasoundFrontendRegistryContainer::Get()->RegisterConversionNode(RegistryKey, ConverterNodeInfo)
```

<a id="sym-691667"></a>

## Metasound::CrossfadeVertexNames::GetInputName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 32 · function

```
Metasound::CrossfadeVertexNames::GetInputName(uint32 InIndex)
```

AST · строки 32–35

```
34 Возвращает *FString::Format(TEXT("In {0}"), { InIndex })
```

<a id="sym-691668"></a>

## Metasound::CrossfadeVertexNames::GetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 37 · function

```
const FText Metasound::CrossfadeVertexNames::GetInputDescription(uint32 InIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "CrossfadeInputDesc", "Cross fade {0} input.", InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает METASOUND_LOCTEXT_FORMAT("CrossfadeInputDesc", "Cross fade {0} input.", InIndex)
```

<a id="sym-691669"></a>

## Metasound::CrossfadeVertexNames::GetInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 42 · function

```
const FText Metasound::CrossfadeVertexNames::GetInputDisplayName(uint32 InIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "CrossfadeInputDisplayName", "In {0}", InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает METASOUND_LOCTEXT_FORMAT("CrossfadeInputDisplayName", "In {0}", InIndex)
```

<a id="sym-691670"></a>

## Metasound::TCrossfadeHelper::TCrossfadeHelper

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 58 · function

```
Metasound::TCrossfadeHelper::TCrossfadeHelper(int32 NumFramesPerBlock)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-691671"></a>

## Metasound::TCrossfadeHelper::GetCrossfadeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 60 · function

```
void Metasound::TCrossfadeHelper::GetCrossfadeOutput(int32 IndexA,int32 IndexB,float Alpha,const TArray<FFloatReadRef> & InCurrentValues,float & OutValue)
```

AST · строки 60–65

```
62 Объявляет — const FFloatReadRef& InA = InCurrentValues[IndexA];
63 Объявляет — const FFloatReadRef& InB = InCurrentValues[IndexB];
64 Записывает в OutValue значение FMath::Lerp(*InA, *InB, Alpha)
```

<a id="sym-691672"></a>

## Metasound::TCrossfadeHelper::TCrossfadeHelper

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 73 · function

```
Metasound::TCrossfadeHelper::TCrossfadeHelper(int32 InNumFramesPerBlock)
```

AST · строки 73–79

```
74 Инициализирует — : NumFramesPerBlock(InNumFramesPerBlock)
76 Вызывает PrevGains.AddZeroed(NumInputs)
77 Вызывает CurrentGains.AddZeroed(NumInputs)
78 Вызывает NeedsMixing.AddZeroed(NumInputs)
```

<a id="sym-691673"></a>

## Metasound::TCrossfadeHelper::GetCrossfadeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 81 · function

```
void Metasound::TCrossfadeHelper::GetCrossfadeOutput(int32 IndexA,int32 IndexB,float Alpha,const TArray<FAudioBufferReadRef> & InAudioBuffersValues,FAudioBuffer & OutAudioBuffer)
```

AST · строки 81–130

```
84 Цикл — for (int32 i = 0; i < NumInputs; ++i)
86   Если (i == IndexA)
88     Записывает в CurrentGains[i] значение 1.0f - Alpha
89     Записывает в NeedsMixing[i] значение true
91   Иначе
91     Если (i == IndexB)
93       Записывает в CurrentGains[i] значение Alpha
94       Записывает в NeedsMixing[i] значение true
96     Иначе
98       Записывает в CurrentGains[i] значение 0.0f
101       Если (PrevGains[i] == 0.0f)
103         Записывает в NeedsMixing[i] значение false
109 Вызывает OutAudioBuffer.Zero()
110 Объявляет — TArrayView<float> OutAudioBufferView(OutAudioBuffer.GetData(), OutAudioBuffer.Num());
113 Цикл — for (int32 i = 0; i < NumInputs; ++i)
116   Если (NeedsMixing[i])
119     Объявляет — const FAudioBufferReadRef& InBuff = InAudioBuffersValues[i];
120     Объявляет — TArrayView<const float> BufferView((*InBuff).GetData(), NumFramesPerBlock);
121     Объявляет — const float* BufferPtr = (*InBuff).GetData();
124     Вызывает Audio::ArrayMixIn(BufferView, OutAudioBufferView, PrevGains[i], CurrentGains[i])
129 Записывает в PrevGains значение CurrentGains
```

<a id="sym-691674"></a>

## Metasound::TCrossfadeOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 143 · function

```
const FVertexInterface & Metasound::TCrossfadeOperator::GetVertexInterface()
```

Границы Ctags · строки 143–172

```
145 Объявляет — using namespace CrossfadeVertexNames;
147 Объявляет — auto CreateDefaultInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputCrossfadeValue))); for (uint32 i = 0; i < NumInputs; ++i) { const FDataVertexMetadata InputMetadata { GetInputDescription(i), GetInputDisplayName(i) }; InputInterface.Add(TInputDataVertex<ValueType>(GetInputName(i), InputMetadata)); } FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger))); return FVertexInterface(InputInterface, OutputInterface); };
170 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
171 Возвращает DefaultInterface
```

<a id="sym-691675"></a>

## Metasound::TCrossfadeOperator::GetVertexInterface::__anon493b0f5c0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 148 · function

```
FVertexInterface Metasound::TCrossfadeOperator::GetVertexInterface::__anon493b0f5c0102()
```

Лямбда AST · строки 148–168

```
147 Захват лямбды — []
149 Объявляет — FInputVertexInterface InputInterface;
151 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputCrossfadeValue)))
153 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
155   Объявляет — const FDataVertexMetadata InputMetadata { GetInputDescription(i), GetInputDisplayName(i) };
161   Вызывает InputInterface.Add(TInputDataVertex<ValueType>(GetInputName(i), InputMetadata))
164 Объявляет — FOutputVertexInterface OutputInterface;
165 Вызывает OutputInterface.Add(TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger)))
167 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-691676"></a>

## Metasound::TCrossfadeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 174 · function

```
const FNodeClassMetadata & Metasound::TCrossfadeOperator::GetNodeInfo()
```

Границы Ctags · строки 174–203

```
176 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); FName OperatorName = *FString::Printf(TEXT("Trigger Route (%s, %d)"), *DataTypeName.ToString(), NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("CrossfadeDisplayNamePattern", "Crossfade ({0}, {1})", GetMetasoundDataTypeDisplayText<ValueType>(), NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("CrossfadeDescription", "Crossfades inputs to outputs."); FVertexInterface NodeInterface = GetVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { "Crossfade", OperatorName, DataTypeName }, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Envelopes }, { }, FNodeDisplayStyle() }; return Metadata; };
201 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
202 Возвращает Metadata
```

<a id="sym-691677"></a>

## Metasound::TCrossfadeOperator::GetNodeInfo::__anon493b0f5c0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 177 · function

```
FNodeClassMetadata Metasound::TCrossfadeOperator::GetNodeInfo::__anon493b0f5c0202()
```

Лямбда AST · строки 177–199

```
176 Захват лямбды — []
178 Объявляет — FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
179 Объявляет — FName OperatorName = *FString::Printf(TEXT("Trigger Route (%s, %d)"), *DataTypeName.ToString(), NumInputs);
180 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("CrossfadeDisplayNamePattern", "Crossfade ({0}, {1})", GetMetasoundDataTypeDisplayText<ValueType>(), NumInputs);
181 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("CrossfadeDescription", "Crossfades inputs to outputs.");
182 Объявляет — FVertexInterface NodeInterface = GetVertexInterface();
184 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "Crossfade", OperatorName, DataTypeName }, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Envelopes }, { }, FNodeDisplayStyle() };
198 Возвращает Metadata
```

<a id="sym-691678"></a>

## Metasound::TCrossfadeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 205 · function

```
TUniquePtr<IOperator> Metasound::TCrossfadeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 205–220

```
207 Объявляет — using namespace CrossfadeVertexNames;
209 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
211 Объявляет — FFloatReadRef CrossfadeValue = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputCrossfadeValue), InParams.OperatorSettings);
213 Объявляет — TArray<TDataReadReference<ValueType>> InputValues;
214 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
216   Вызывает InputValues.Add(InputData.GetOrCreateDefaultDataReadReference<ValueType>(GetInputName(i), InParams.OperatorSettings))
219 Возвращает MakeUnique<TCrossfadeOperator<ValueType, NumInputs>>(InParams.OperatorSettings, CrossfadeValue, MoveTemp(InputValues))
```

<a id="sym-691679"></a>

## Metasound::TCrossfadeOperator::TCrossfadeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 223 · function

```
Metasound::TCrossfadeOperator::TCrossfadeOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InCrossfadeValue,TArray<TDataReadReference<ValueType>> && InInputValues)
```

AST · строки 223–230

```
224 Инициализирует — : CrossfadeValue(InCrossfadeValue) , InputValues(MoveTemp(InInputValues)) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings)) , Crossfader(InSettings.GetNumFramesPerBlock())
229 Вызывает PerformCrossfadeOutput()
```

<a id="sym-691680"></a>

## Metasound::TCrossfadeOperator::~TCrossfadeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 232 · prototype

```
Metasound::TCrossfadeOperator::~TCrossfadeOperator()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691681"></a>

## Metasound::TCrossfadeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 235 · function

```
void Metasound::TCrossfadeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 235–244

```
237 Объявляет — using namespace CrossfadeVertexNames;
238 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputCrossfadeValue), CrossfadeValue)
240 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
242   Вызывает InOutVertexData.BindReadVertex(GetInputName(i), InputValues[i])
```

<a id="sym-691682"></a>

## Metasound::TCrossfadeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 246 · function

```
void Metasound::TCrossfadeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 246–250

```
248 Объявляет — using namespace CrossfadeVertexNames;
249 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTrigger), OutputValue)
```

<a id="sym-691683"></a>

## Metasound::TCrossfadeOperator::PerformCrossfadeOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 252 · function

```
void Metasound::TCrossfadeOperator::PerformCrossfadeOutput()
```

AST · строки 252–268

```
255 Объявляет — float CurrentCrossfadeValue = FMath::Clamp(*CrossfadeValue, 0.0f, (float)(NumInputs - 1));
258 Если (!FMath::IsNearlyEqual(CurrentCrossfadeValue, PrevCrossfadeValue))
260   Записывает в PrevCrossfadeValue значение CurrentCrossfadeValue
261   Записывает в IndexA значение (int32)FMath::Floor(CurrentCrossfadeValue)
262   Записывает в IndexB значение FMath::Clamp(IndexA + 1, 0.0f, (float)(NumInputs - 1))
263   Записывает в Alpha значение CurrentCrossfadeValue - (float)IndexA
267 Вызывает Crossfader.GetCrossfadeOutput(IndexA, IndexB, Alpha, InputValues, *OutputValue)
```

<a id="sym-691684"></a>

## Metasound::TCrossfadeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 270 · function

```
void Metasound::TCrossfadeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление PerformCrossfadeOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает PerformCrossfadeOutput()
```

<a id="sym-691685"></a>

## Metasound::TCrossfadeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundCrossfadeNode.cpp, строка 275 · function

```
void Metasound::TCrossfadeOperator::Execute()
```

Передаёт управление PerformCrossfadeOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает PerformCrossfadeOutput()
```

<a id="sym-691686"></a>

## Metasound::MetasoundPrintLogNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 20 · function

```
FNodeClassMetadata Metasound::MetasoundPrintLogNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 20–38

```
22 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "Print Log", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Debug }, { }, FNodeDisplayStyle() };
37 Возвращает Metadata
```

<a id="sym-691687"></a>

## Metasound::TPrintLogOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 56 · function

```
const FVertexInterface & Metasound::TPrintLogOperator::GetDefaultInterface()
```

Границы Ctags · строки 56–71

```
58 Объявляет — using namespace PrintLogVertexNames;
59 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)), TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLabel)), TInputDataVertex<PrintLogType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValueToLog)) ), FOutputVertexInterface( ) );
70 Возвращает DefaultInterface
```

<a id="sym-691688"></a>

## Metasound::TPrintLogOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 73 · function

```
const FNodeClassMetadata & Metasound::TPrintLogOperator::GetNodeInfo()
```

Границы Ctags · строки 73–88

```
75 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FName DataTypeName = GetMetasoundDataTypeName<PrintLogType>(); FName OperatorName = TEXT("Print Log"); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("PrintLogDisplayNamePattern", "Print Log ({0})", GetMetasoundDataTypeDisplayText<PrintLogType>()); const FText NodeDescription = METASOUND_LOCTEXT("PrintLogOpDescription", "Used to record values to the log, on trigger"); FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundPrintLogNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
86 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
87 Возвращает Metadata
```

<a id="sym-691689"></a>

## Metasound::TPrintLogOperator::GetNodeInfo::__anon5348dc8b0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 76 · function

```
FNodeClassMetadata Metasound::TPrintLogOperator::GetNodeInfo::__anon5348dc8b0102()
```

Лямбда AST · строки 76–84

```
75 Захват лямбды — []
77 Объявляет — FName DataTypeName = GetMetasoundDataTypeName<PrintLogType>();
78 Объявляет — FName OperatorName = TEXT("Print Log");
79 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("PrintLogDisplayNamePattern", "Print Log ({0})", GetMetasoundDataTypeDisplayText<PrintLogType>());
80 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("PrintLogOpDescription", "Used to record values to the log, on trigger");
81 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
83 Возвращает MetasoundPrintLogNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-691690"></a>

## Metasound::TPrintLogOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 90 · function

```
TUniquePtr<IOperator> Metasound::TPrintLogOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 90–102

```
92 Объявляет — using namespace PrintLogVertexNames;
94 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
96 Объявляет — FTriggerReadRef Trigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
98 Объявляет — TDataReadReference<FString> Label = InputData.GetOrCreateDefaultDataReadReference<FString>(METASOUND_GET_PARAM_NAME(InputLabel), InParams.OperatorSettings);
99 Объявляет — TDataReadReference<PrintLogType> ValueToLog = InputData.GetOrCreateDefaultDataReadReference<PrintLogType>(METASOUND_GET_PARAM_NAME(InputValueToLog), InParams.OperatorSettings);
101 Возвращает MakeUnique<TPrintLogOperator<PrintLogType>>(InParams, Trigger, Label, ValueToLog)
```

<a id="sym-691691"></a>

## Metasound::TPrintLogOperator::TPrintLogOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 105 · function

```
Metasound::TPrintLogOperator::TPrintLogOperator(const FBuildOperatorParams & InParams,TDataReadReference<FTrigger> InTrigger,TDataReadReference<FString> InLabelPrintLog,TDataReadReference<PrintLogType> InValueToLogPrintLog)
```

AST · строки 105–111

```
106 Инициализирует — : Trigger(InTrigger) , Label(InLabelPrintLog) , ValueToLog(InValueToLogPrintLog)
110 Вызывает Reset(InParams)
```

<a id="sym-691692"></a>

## Metasound::TPrintLogOperator::~TPrintLogOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 113 · prototype

```
Metasound::TPrintLogOperator::~TPrintLogOperator()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691693"></a>

## Metasound::TPrintLogOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 115 · function

```
void Metasound::TPrintLogOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 115–121

```
117 Объявляет — using namespace PrintLogVertexNames;
118 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), Trigger)
119 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLabel), Label)
120 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValueToLog), ValueToLog)
```

<a id="sym-691694"></a>

## Metasound::TPrintLogOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 123 · function

```
void Metasound::TPrintLogOperator::BindOutputs(FOutputVertexInterfaceData &)
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-691695"></a>

## Metasound::TPrintLogOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 127 · function

```
void Metasound::TPrintLogOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 127–147

```
129 Записывает в GraphName значение TEXT("")
130 Записывает в InstanceID значение INDEX_NONE
132 Если (InParams.Environment.Contains<FString>(Frontend::SourceInterface::Environment::GraphName))
134   Объявляет — FString GraphNameFull = InParams.Environment.GetValue<FString>(Frontend::SourceInterface::Environment::GraphName);
135   Объявляет — TArray<FString> ParsedString;
136   Вызывает GraphNameFull.ParseIntoArray(ParsedString, TEXT("."), true)
137   Если (ParsedString.Num() > 0)
139     Записывает в GraphName значение ParsedString.Last()
143 Если (InParams.Environment.Contains<uint64>(Frontend::SourceInterface::Environment::TransmitterID))
145   Записывает в InstanceID значение InParams.Environment.GetValue<uint64>(Frontend::SourceInterface::Environment::TransmitterID)
```

<a id="sym-691696"></a>

## Metasound::TPrintLogOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugLogNode.cpp, строка 149 · function

```
void Metasound::TPrintLogOperator::Execute()
```

AST · строки 149–155

```
151 Если (*Trigger)
153   Вызывает UE_LOGF(LogMetaSound, Display, "[%ls:%llu]: %ls %ls", *GraphName, InstanceID, *(*Label), *LexToString(*ValueToLog))
```

<a id="sym-691697"></a>

## Metasound::FTriggerOnNanOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 34 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerOnNanOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691712)

<a id="sym-691698"></a>

## Metasound::FTriggerOnNanOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 35 · prototype

```
const FVertexInterface & Metasound::FTriggerOnNanOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691711)

<a id="sym-691699"></a>

## Metasound::FTriggerOnNanOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 36 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerOnNanOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691710)

<a id="sym-691700"></a>

## Metasound::FTriggerOnNanOperator::FTriggerOnNanOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 38 · prototype

```
Metasound::FTriggerOnNanOperator::FTriggerOnNanOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FBoolReadRef & InTriggerOnce)
```

[Разбор связанной реализации](symbols-0692.md#sym-691705)

<a id="sym-691701"></a>

## Metasound::FTriggerOnNanOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 40 · prototype

```
void Metasound::FTriggerOnNanOperator::Reset(const IOperator::FResetParams &)
```

[Разбор связанной реализации](symbols-0692.md#sym-691706)

<a id="sym-691702"></a>

## Metasound::FTriggerOnNanOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 42 · prototype

```
void Metasound::FTriggerOnNanOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691707)

<a id="sym-691703"></a>

## Metasound::FTriggerOnNanOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 43 · prototype

```
void Metasound::FTriggerOnNanOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691708)

<a id="sym-691704"></a>

## Metasound::FTriggerOnNanOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 44 · prototype

```
void Metasound::FTriggerOnNanOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691709)

<a id="sym-691705"></a>

## Metasound::FTriggerOnNanOperator::FTriggerOnNanOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 56 · function

```
Metasound::FTriggerOnNanOperator::FTriggerOnNanOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FBoolReadRef & InTriggerOnce)
```

AST · строки 56–65

```
60 Инициализирует — : AudioInput(InAudioInput) , bTriggerOnce(InTriggerOnce) , TriggerOutput(FTriggerWriteRef::CreateNew(InSettings)) , bHasTriggered(false)
64 Пустое тело функции.
```

<a id="sym-691706"></a>

## Metasound::FTriggerOnNanOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 67 · function

```
void Metasound::FTriggerOnNanOperator::Reset(const IOperator::FResetParams &)
```

AST · строки 67–71

```
69 Вызывает TriggerOutput->Reset()
70 Записывает в bHasTriggered значение false
```

<a id="sym-691707"></a>

## Metasound::FTriggerOnNanOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 73 · function

```
void Metasound::FTriggerOnNanOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 73–79

```
75 Объявляет — using namespace TriggerOnNanVertexNames;
77 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AudioInput), AudioInput)
78 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(TriggerOnce), bTriggerOnce)
```

<a id="sym-691708"></a>

## Metasound::FTriggerOnNanOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 81 · function

```
void Metasound::FTriggerOnNanOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 81–85

```
83 Объявляет — using namespace TriggerOnNanVertexNames;
84 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnNan), TriggerOutput)
```

<a id="sym-691709"></a>

## Metasound::FTriggerOnNanOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 87 · function

```
void Metasound::FTriggerOnNanOperator::Execute()
```

AST · строки 87–104

```
89 Объявляет — const bool bShouldTriggerOnce = *bTriggerOnce;
90 Вызывает TriggerOutput->AdvanceBlock()
92 Объявляет — const float* AudioPtr = AudioInput->GetData();
93 Объявляет — const int32 NumSamples = AudioInput->Num();
95 Цикл — for(int32 i = 0; i < NumSamples; ++i)
97   Объявляет — const bool bSuppressTriggers = (bShouldTriggerOnce && bHasTriggered);
98   Если (!bSuppressTriggers && !FMath::IsFinite(AudioPtr[i]))
100     Вызывает TriggerOutput->TriggerFrame(i)
101     Записывает в bHasTriggered значение true
```

<a id="sym-691710"></a>

## Metasound::FTriggerOnNanOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 107 · function

```
TUniquePtr<IOperator> Metasound::FTriggerOnNanOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 107–117

```
109 Объявляет — using namespace TriggerOnNanVertexNames;
111 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
113 Объявляет — FAudioBufferReadRef AudioInput = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(AudioInput), InParams.OperatorSettings);
114 Объявляет — FBoolReadRef bTriggerOnce = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(TriggerOnce), InParams.OperatorSettings);
116 Возвращает MakeUnique<FTriggerOnNanOperator>(InParams.OperatorSettings, AudioInput, bTriggerOnce)
```

<a id="sym-691711"></a>

## Metasound::FTriggerOnNanOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 119 · function

```
const FVertexInterface & Metasound::FTriggerOnNanOperator::GetVertexInterface()
```

Границы Ctags · строки 119–134

```
121 Объявляет — using namespace TriggerOnNanVertexNames;
123 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(AudioInput)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(TriggerOnce)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnNan)) ) );
133 Возвращает Interface
```

<a id="sym-691712"></a>

## Metasound::FTriggerOnNanOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 136 · function

```
const FNodeClassMetadata & Metasound::FTriggerOnNanOperator::GetNodeInfo()
```

Границы Ctags · строки 136–157

```
138 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { Metasound::StandardNodes::Namespace, "Trigger On Nan", FName() }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerOnNanNodeDisplayName", "Trigger On Nan"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerOnNanNodeDescription", "Sends an output trigger the first time the node is triggered, and ignores all others (can be re-opened)."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
154 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
156 Возвращает Info
```

<a id="sym-691713"></a>

## Metasound::FTriggerOnNanOperator::GetNodeInfo::__anon732b34170102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDebugTriggerOnNanNode.cpp, строка 139 · function

```
FNodeClassMetadata Metasound::FTriggerOnNanOperator::GetNodeInfo::__anon732b34170102()
```

Лямбда AST · строки 139–152

```
138 Захват лямбды — []
140 Объявляет — FNodeClassMetadata Info;
141 Записывает в Info.ClassName значение { Metasound::StandardNodes::Namespace, "Trigger On Nan", FName() }
142 Записывает в Info.MajorVersion значение 1
143 Записывает в Info.MinorVersion значение 0
144 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerOnNanNodeDisplayName", "Trigger On Nan")
145 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerOnNanNodeDescription", "Sends an output trigger the first time the node is triggered, and ignores all others (can be re-opened).")
146 Записывает в Info.Author значение PluginAuthor
147 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
148 Записывает в Info.DefaultInterface значение GetVertexInterface()
149 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
151 Возвращает Info
```

<a id="sym-691714"></a>

## Metasound::FDecibelsToLinearGainOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 30 · prototype

```
const FNodeClassMetadata & Metasound::FDecibelsToLinearGainOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691728)

<a id="sym-691715"></a>

## Metasound::FDecibelsToLinearGainOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 31 · prototype

```
const FVertexInterface & Metasound::FDecibelsToLinearGainOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691727)

<a id="sym-691716"></a>

## Metasound::FDecibelsToLinearGainOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 32 · prototype

```
TUniquePtr<IOperator> Metasound::FDecibelsToLinearGainOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691730)

<a id="sym-691717"></a>

## Metasound::FDecibelsToLinearGainOperator::FDecibelsToLinearGainOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 34 · prototype

```
Metasound::FDecibelsToLinearGainOperator::FDecibelsToLinearGainOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InDecibelGain)
```

[Разбор связанной реализации](symbols-0692.md#sym-691722)

<a id="sym-691718"></a>

## Metasound::FDecibelsToLinearGainOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 36 · prototype

```
void Metasound::FDecibelsToLinearGainOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691723)

<a id="sym-691719"></a>

## Metasound::FDecibelsToLinearGainOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 37 · prototype

```
void Metasound::FDecibelsToLinearGainOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691724)

<a id="sym-691720"></a>

## Metasound::FDecibelsToLinearGainOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 38 · prototype

```
void Metasound::FDecibelsToLinearGainOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691725)

<a id="sym-691721"></a>

## Metasound::FDecibelsToLinearGainOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 39 · prototype

```
void Metasound::FDecibelsToLinearGainOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691726)

<a id="sym-691722"></a>

## Metasound::FDecibelsToLinearGainOperator::FDecibelsToLinearGainOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 49 · function

```
Metasound::FDecibelsToLinearGainOperator::FDecibelsToLinearGainOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InDecibelGain)
```

AST · строки 49–54

```
50 Инициализирует — : DecibelGainInput(InDecibelGain) , LinearGainOutput(FFloatWriteRef::CreateNew())
53 Вызывает Reset(InParams)
```

<a id="sym-691723"></a>

## Metasound::FDecibelsToLinearGainOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 56 · function

```
void Metasound::FDecibelsToLinearGainOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 56–60

```
58 Объявляет — using namespace DecibelsToLinearGainVertexNames;
59 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDecibelGain), DecibelGainInput)
```

<a id="sym-691724"></a>

## Metasound::FDecibelsToLinearGainOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 62 · function

```
void Metasound::FDecibelsToLinearGainOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 62–66

```
64 Объявляет — using namespace DecibelsToLinearGainVertexNames;
65 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputLinearGain), LinearGainOutput)
```

<a id="sym-691725"></a>

## Metasound::FDecibelsToLinearGainOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 68 · function

```
void Metasound::FDecibelsToLinearGainOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Execute()
```

<a id="sym-691726"></a>

## Metasound::FDecibelsToLinearGainOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 73 · function

```
void Metasound::FDecibelsToLinearGainOperator::Execute()
```

AST · строки 73–76

```
75 Записывает в *LinearGainOutput значение Audio::ConvertToLinear(*DecibelGainInput)
```

<a id="sym-691727"></a>

## Metasound::FDecibelsToLinearGainOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 78 · function

```
const FVertexInterface & Metasound::FDecibelsToLinearGainOperator::GetVertexInterface()
```

Границы Ctags · строки 78–92

```
80 Объявляет — using namespace DecibelsToLinearGainVertexNames;
82 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDecibelGain), 0.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputLinearGain)) ) );
91 Возвращает Interface
```

<a id="sym-691728"></a>

## Metasound::FDecibelsToLinearGainOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 94 · function

```
const FNodeClassMetadata & Metasound::FDecibelsToLinearGainOperator::GetNodeInfo()
```

Границы Ctags · строки 94–120

```
96 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<float>(); const FName OperatorName = TEXT("Decibels to Linear Gain"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_DecibelsToLinearGainName", "Decibels to Linear Gain"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_DecibelsToLinearGainDescription", "Converts a logarithmic (dB) gain value to a linear gain value."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Dynamics); return Info; };
117 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
119 Возвращает Info
```

<a id="sym-691729"></a>

## Metasound::FDecibelsToLinearGainOperator::GetNodeInfo::__anoned0dfeb40102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 97 · function

```
FNodeClassMetadata Metasound::FDecibelsToLinearGainOperator::GetNodeInfo::__anoned0dfeb40102()
```

Лямбда AST · строки 97–115

```
96 Захват лямбды — []
98 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<float>();
99 Объявляет — const FName OperatorName = TEXT("Decibels to Linear Gain");
100 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_DecibelsToLinearGainName", "Decibels to Linear Gain");
101 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_DecibelsToLinearGainDescription", "Converts a logarithmic (dB) gain value to a linear gain value.");
103 Объявляет — FNodeClassMetadata Info;
104 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, DataTypeName }
105 Записывает в Info.MajorVersion значение 1
106 Записывает в Info.MinorVersion значение 0
107 Записывает в Info.DisplayName значение NodeDisplayName
108 Записывает в Info.Description значение NodeDescription
109 Записывает в Info.Author значение PluginAuthor
110 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
111 Записывает в Info.DefaultInterface значение GetVertexInterface()
112 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Dynamics)
114 Возвращает Info
```

<a id="sym-691730"></a>

## Metasound::FDecibelsToLinearGainOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDecibelsToLinearGain.cpp, строка 122 · function

```
TUniquePtr<IOperator> Metasound::FDecibelsToLinearGainOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 122–131

```
124 Объявляет — using namespace DecibelsToLinearGainVertexNames;
126 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
128 Объявляет — FFloatReadRef InDecibelGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDecibelGain), InParams.OperatorSettings);
130 Возвращает MakeUnique<FDecibelsToLinearGainOperator>(InParams, InDecibelGain)
```

<a id="sym-691731"></a>

## Metasound::DelayNodePrivate::TDelay::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 47 · function

```
FNodeClassName Metasound::DelayNodePrivate::TDelay::GetClassName(const FName & InOperatorName)
```

AST · строки 47–51

```
50 Возвращает FNodeClassName{ StandardNodes::Namespace, InOperatorName, StandardNodes::AudioVariant }
```

<a id="sym-691732"></a>

## Metasound::DelayNodePrivate::TDelay::GetDelayLengthSeconds

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 53 · function

```
float Metasound::DelayNodePrivate::TDelay::GetDelayLengthSeconds(TDataReadReference<FTime> & InDelayParam,int32 InFrameIndex=0)
```

AST · строки 53–56

```
55 Возвращает (float)InDelayParam->GetSeconds()
```

<a id="sym-691733"></a>

## Metasound::DelayNodePrivate::TDelay::CreateInRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 58 · function

```
TDataReadReference<FTime> Metasound::DelayNodePrivate::TDelay::CreateInRef(const FBuildOperatorParams & InParams)
```

AST · строки 58–62

```
60 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
61 Возвращает InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InParamDelayTime), InParams.OperatorSettings)
```

<a id="sym-691734"></a>

## Metasound::DelayNodePrivate::TDelay::IsAudioType

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 64 · function

```
bool Metasound::DelayNodePrivate::TDelay::IsAudioType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-691735"></a>

## Metasound::DelayNodePrivate::TDelay::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 70 · function

```
FNodeClassName Metasound::DelayNodePrivate::TDelay::GetClassName(const FName & InOperatorName)
```

AST · строки 70–74

```
73 Возвращает FNodeClassName{ "Delay", InOperatorName, "AudioBufferDelayTime" }
```

<a id="sym-691736"></a>

## Metasound::DelayNodePrivate::TDelay::GetDelayLengthSeconds

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 76 · function

```
float Metasound::DelayNodePrivate::TDelay::GetDelayLengthSeconds(TDataReadReference<FAudioBuffer> & InDelayParam,int32 InFrameIndex=0)
```

AST · строки 76–84

```
78 Если (InFrameIndex < 0 || InFrameIndex >= InDelayParam->Num())
79   Возвращает 0.0f
81 Объявляет — const float* Data = InDelayParam->GetData();
83 Возвращает Data[InFrameIndex]
```

<a id="sym-691737"></a>

## Metasound::DelayNodePrivate::TDelay::CreateInRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 86 · function

```
TDataReadReference<FAudioBuffer> Metasound::DelayNodePrivate::TDelay::CreateInRef(const FBuildOperatorParams & InParams)
```

AST · строки 86–90

```
88 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
89 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InParamDelayTime), InParams.OperatorSettings)
```

<a id="sym-691738"></a>

## Metasound::DelayNodePrivate::TDelay::IsAudioType

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 92 · function

```
bool Metasound::DelayNodePrivate::TDelay::IsAudioType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-691739"></a>

## Metasound::TDelayNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 100 · function

```
const FVertexInterface & Metasound::TDelayNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 100–123

```
102 Объявляет — using namespace DelayNodePrivate;
104 Объявляет — FDataVertexMetadata MaxDelayTimeMetadata = METASOUND_GET_PARAM_METADATA(InParamMaxDelayTime);
105 Записывает в MaxDelayTimeMetadata.bIsAdvancedDisplay значение true
107 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamAudioInput)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamDelayTime), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamDryLevel), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamWetLevel), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamFeedbackAmount), 0.0f), TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME(InParamMaxDelayTime), MaxDelayTimeMetadata, DefaultMaxDelaySeconds), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetDelay)) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParamAudio)) ) );
122 Возвращает DefaultInterface
```

<a id="sym-691740"></a>

## Metasound::TDelayNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 125 · function

```
const FNodeClassMetadata & Metasound::TDelayNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 125–149

```
127 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { DelayNodePrivate::TDelay<ValueType>::GetClassName(TEXT("Delay")), 1, // Major Version 1, // Minor Version METASOUND_LOCTEXT_FORMAT("DelayDisplayNamePattern", "Delay ({0})", GetMetasoundDataTypeDisplayText<ValueType>()), METASOUND_LOCTEXT("DelayDesc", "Delays an audio buffer by the specified amount."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::Delays }, { }, FNodeDisplayStyle{} }; return Metadata; };
147 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
148 Возвращает Metadata
```

<a id="sym-691741"></a>

## Metasound::TDelayNodeOperator::GetNodeInfo::__anon91c921d10102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 128 · function

```
FNodeClassMetadata Metasound::TDelayNodeOperator::GetNodeInfo::__anon91c921d10102()
```

Лямбда AST · строки 128–145

```
127 Захват лямбды — []
129 Объявляет — FNodeClassMetadata Metadata { DelayNodePrivate::TDelay<ValueType>::GetClassName(TEXT("Delay")), 1, // Major Version 1, // Minor Version METASOUND_LOCTEXT_FORMAT("DelayDisplayNamePattern", "Delay ({0})", GetMetasoundDataTypeDisplayText<ValueType>()), METASOUND_LOCTEXT("DelayDesc", "Delays an audio buffer by the specified amount."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::Delays }, { }, FNodeDisplayStyle{} };
144 Возвращает Metadata
```

<a id="sym-691742"></a>

## Metasound::TDelayNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 151 · function

```
TUniquePtr<IOperator> Metasound::TDelayNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 151–166

```
153 Объявляет — using namespace DelayNodePrivate;
155 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
157 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InParamAudioInput), InParams.OperatorSettings);
158 Объявляет — TDataReadReference<ValueType> DelayTime = TDelay<ValueType>::CreateInRef(InParams);
159 Объявляет — FFloatReadRef DryLevel = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InParamDryLevel), InParams.OperatorSettings);
160 Объявляет — FFloatReadRef WetLevel = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InParamWetLevel), InParams.OperatorSettings);
161 Объявляет — FFloatReadRef Feedback = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InParamFeedbackAmount), InParams.OperatorSettings);
162 Объявляет — FTime MaxDelayTime = InputData.GetOrCreateDefaultValue<FTime>(METASOUND_GET_PARAM_NAME(InParamMaxDelayTime), InParams.OperatorSettings);
163 Объявляет — FTriggerReadRef TriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputResetDelay), InParams.OperatorSettings);
165 Возвращает MakeUnique<TDelayNodeOperator<ValueType>>(InParams, AudioIn, DelayTime, DryLevel, WetLevel, Feedback, MaxDelayTime.GetSeconds(), TriggerReset)
```

<a id="sym-691743"></a>

## Metasound::TDelayNodeOperator::TDelayNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 168 · function

```
Metasound::TDelayNodeOperator::TDelayNodeOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudioInput,const TDataReadReference<ValueType> & InDelayTime,const FFloatReadRef & InDryLevel,const FFloatReadRef & InWetLevel,const FFloatReadRef & InFeedback,float InMaxDelayTimeSeconds,const FTriggerReadRef & InTriggerReset)
```

AST · строки 168–188

```
177 Инициализирует — : AudioInput(InAudioInput) , DelayTime(InDelayTime) , DryLevel(InDryLevel) , WetLevel(InWetLevel) , Feedback(InFeedback) , AudioOutput(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , TriggerReset(InTriggerReset)
185 Записывает в MaxDelayTimeSeconds значение FMath::Clamp(InMaxDelayTimeSeconds, DelayNodePrivate::MinMaxDelaySeconds, DelayNodePrivate::MaxMaxDelaySeconds)
187 Вызывает Reset(InParams)
```

<a id="sym-691744"></a>

## Metasound::TDelayNodeOperator::~TDelayNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 190 · prototype

```
Metasound::TDelayNodeOperator::~TDelayNodeOperator()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691745"></a>

## Metasound::TDelayNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 193 · function

```
void Metasound::TDelayNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 193–203

```
195 Объявляет — using namespace DelayNodePrivate;
196 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamAudioInput), AudioInput)
197 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamDelayTime), DelayTime)
198 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamDryLevel), DryLevel)
199 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamWetLevel), WetLevel)
200 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamFeedbackAmount), Feedback)
201 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(InParamMaxDelayTime), FTime::FromSeconds(MaxDelayTimeSeconds))
202 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetDelay), TriggerReset)
```

<a id="sym-691746"></a>

## Metasound::TDelayNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 205 · function

```
void Metasound::TDelayNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 205–209

```
207 Объявляет — using namespace DelayNodePrivate;
208 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParamAudio), AudioOutput)
```

<a id="sym-691747"></a>

## Metasound::TDelayNodeOperator::GetClampedDelayTimeMsec

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 211 · function

```
float Metasound::TDelayNodeOperator::GetClampedDelayTimeMsec(float InDelayTime) const
```

AST · строки 211–215

```
214 Возвращает 1000.0f * FMath::Clamp(InDelayTime, 0.0f, MaxDelayTimeSeconds)
```

<a id="sym-691748"></a>

## Metasound::TDelayNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 217 · function

```
void Metasound::TDelayNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 217–227

```
219 Объявляет — using namespace DelayNodePrivate;
221 Записывает в FeedbackSample значение 0.f
222 Записывает в PrevDelayTimeMsec значение -1.0f
225 Вызывает DelayBuffer.Init(InParams.OperatorSettings.GetSampleRate(), MaxDelayTimeSeconds)
226 Вызывает AudioOutput->Zero()
```

<a id="sym-691749"></a>

## Metasound::TDelayNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 229 · function

```
void Metasound::TDelayNodeOperator::Execute()
```

AST · строки 229–257

```
235 Если (PrevDelayTimeMsec < 0.0f)
237   Объявляет — using namespace DelayNodePrivate;
239   Объявляет — float InitialDelayInSeconds = TDelay<ValueType>::GetDelayLengthSeconds(DelayTime);
240   Записывает в PrevDelayTimeMsec значение GetClampedDelayTimeMsec(InitialDelayInSeconds)
242   Вызывает DelayBuffer.SetDelayMsec(PrevDelayTimeMsec)
245 Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { ExecuteInternal(StartFrame, EndFrame); }, [&, this](int32 StartFrame, int32 EndFrame) { FeedbackSample = 0.f; DelayBuffer.ResetWithFade(); ExecuteInternal(StartFrame, EndFrame); } )
```

<a id="sym-691750"></a>

## Metasound::TDelayNodeOperator::Execute::__anon91c921d10202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 247 · function

```
Metasound::TDelayNodeOperator::Execute::__anon91c921d10202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&]
248 Вызывает ExecuteInternal(StartFrame, EndFrame)
```

<a id="sym-691751"></a>

## Metasound::TDelayNodeOperator::Execute::__anon91c921d10302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 251 · function

```
Metasound::TDelayNodeOperator::Execute::__anon91c921d10302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 251–255

```
250 Захват лямбды — [&, this]
252 Записывает в FeedbackSample значение 0.f
253 Вызывает DelayBuffer.ResetWithFade()
254 Вызывает ExecuteInternal(StartFrame, EndFrame)
```

<a id="sym-691752"></a>

## Metasound::TDelayNodeOperator::ExecuteInternal

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDelayNode.cpp, строка 259 · function

```
void Metasound::TDelayNodeOperator::ExecuteInternal(int32 StartFrame,int32 EndFrame)
```

AST · строки 259–327

```
261 Объявляет — using namespace DelayNodePrivate;
263 Объявляет — const float* InputAudio = AudioInput->GetData();
265 Объявляет — float* OutputAudio = AudioOutput->GetData();
266 Объявляет — int32 NumFrames = AudioInput->Num();
269 Объявляет — float CurrentFeedbackAmount = FMath::Clamp(*Feedback, 0.0f, 1.0f - SMALL_NUMBER);
270 Объявляет — float CurrentDryLevel = FMath::Clamp(*DryLevel, 0.0f, 1.0f);
271 Объявляет — float CurrentWetLevel = FMath::Clamp(*WetLevel, 0.0f, 1.0f);
274 Если (TDelay<ValueType>::IsAudioType())
276   Если (FMath::IsNearlyZero(CurrentFeedbackAmount))
278     Записывает в FeedbackSample значение 0.0f
279     Цикл — for (int32 FrameIndex = StartFrame; FrameIndex < EndFrame; ++FrameIndex)
281       Вызывает DelayBuffer.SetDelayMsec(GetClampedDelayTimeMsec(TDelay<ValueType>::GetDelayLengthSeconds(DelayTime, FrameIndex)))
282       Записывает в OutputAudio[FrameIndex] значение CurrentWetLevel * DelayBuffer.ProcessAudioSample(InputAudio[FrameIndex]) + CurrentDryLevel * InputAudio[FrameIndex]
285   Иначе
288     Цикл — for (int32 FrameIndex = StartFrame; FrameIndex < EndFrame; ++FrameIndex)
290       Вызывает DelayBuffer.SetDelayMsec(GetClampedDelayTimeMsec(TDelay<ValueType>::GetDelayLengthSeconds(DelayTime, FrameIndex)))
291       Записывает в OutputAudio[FrameIndex] значение CurrentWetLevel * DelayBuffer.ProcessAudioSample(InputAudio[FrameIndex] + FeedbackSample * CurrentFeedbackAmount) + CurrentDryLevel * InputAudio[FrameIndex]
292       Записывает в FeedbackSample значение OutputAudio[FrameIndex]
296 Иначе
299   Объявляет — float CurrentInputDelayTime = GetClampedDelayTimeMsec(TDelay<ValueType>::GetDelayLengthSeconds(DelayTime));
302   Если (!FMath::IsNearlyEqual(PrevDelayTimeMsec, CurrentInputDelayTime))
304     Записывает в PrevDelayTimeMsec значение CurrentInputDelayTime
305     Вызывает DelayBuffer.SetEasedDelayMsec(PrevDelayTimeMsec)
308   Если (FMath::IsNearlyZero(CurrentFeedbackAmount))
310     Записывает в FeedbackSample значение 0.0f
312     Цикл — for (int32 FrameIndex = StartFrame; FrameIndex < EndFrame; ++FrameIndex)
314       Записывает в OutputAudio[FrameIndex] значение CurrentWetLevel * DelayBuffer.ProcessAudioSample(InputAudio[FrameIndex]) + CurrentDryLevel * InputAudio[FrameIndex]
317   Иначе
320     Цикл — for (int32 FrameIndex = StartFrame; FrameIndex < EndFrame; ++FrameIndex)
322       Записывает в OutputAudio[FrameIndex] значение CurrentWetLevel * DelayBuffer.ProcessAudioSample(InputAudio[FrameIndex] + FeedbackSample * CurrentFeedbackAmount) + CurrentDryLevel * InputAudio[FrameIndex]
323       Записывает в FeedbackSample значение OutputAudio[FrameIndex]
```

<a id="sym-691753"></a>

## Metasound::FDiffuserOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 37 · function

```
const FNodeClassMetadata & Metasound::FDiffuserOperator::GetNodeInfo()
```

Границы Ctags · строки 37–58

```
39 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Diffuser"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_DiffuserDisplayName", "Diffuser"); Info.Description = METASOUND_LOCTEXT("Metasound_DiffuserNodeDescription", "Applies diffusion to incoming audio."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { NodeCategories::Delays }; return Info; };
55 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
57 Возвращает Info
```

<a id="sym-691754"></a>

## Metasound::FDiffuserOperator::GetNodeInfo::__anonfe33d37a0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 40 · function

```
FNodeClassMetadata Metasound::FDiffuserOperator::GetNodeInfo::__anonfe33d37a0102()
```

Лямбда AST · строки 40–53

```
39 Захват лямбды — []
41 Объявляет — FNodeClassMetadata Info;
42 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Diffuser"), StandardNodes::AudioVariant }
43 Записывает в Info.MajorVersion значение 1
44 Записывает в Info.MinorVersion значение 0
45 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_DiffuserDisplayName", "Diffuser")
46 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_DiffuserNodeDescription", "Applies diffusion to incoming audio.")
47 Записывает в Info.Author значение PluginAuthor
48 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
49 Записывает в Info.DefaultInterface значение GetVertexInterface()
50 Записывает в Info.CategoryHierarchy значение { NodeCategories::Delays }
52 Возвращает Info
```

<a id="sym-691755"></a>

## Metasound::FDiffuserOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 60 · function

```
const FVertexInterface & Metasound::FDiffuserOperator::GetVertexInterface()
```

Границы Ctags · строки 60–76

```
62 Объявляет — using namespace DiffuserNode;
64 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDiffusionDepth), 4), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFeedbackGain), 0.707f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
75 Возвращает Interface
```

<a id="sym-691756"></a>

## Metasound::FDiffuserOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 78 · function

```
TUniquePtr<IOperator> Metasound::FDiffuserOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 78–89

```
80 Объявляет — using namespace DiffuserNode;
82 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
84 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
85 Объявляет — FInt32ReadRef DepthIn = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputDiffusionDepth), InParams.OperatorSettings);
86 Объявляет — FFloatReadRef FeedbackIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputFeedbackGain), InParams.OperatorSettings);
88 Возвращает MakeUnique<FDiffuserOperator>(InParams.OperatorSettings, AudioIn, DepthIn, FeedbackIn)
```

<a id="sym-691757"></a>

## Metasound::FDiffuserOperator::FDiffuserOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 91 · function

```
Metasound::FDiffuserOperator::FDiffuserOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FInt32ReadRef & InDepth,const FFloatReadRef & InFeedback)
```

AST · строки 91–117

```
95 Инициализирует — : AudioInput(InAudioInput) , Depth(InDepth) , Feedback(InFeedback) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings))
100 Объявляет — using namespace DiffuserNode;
102 Записывает в ClampedDepth значение FMath::Clamp(*InDepth, 1, MaxNumAPFs)
104 Объявляет — const float FeedbackGain = FMath::Clamp(*InFeedback, 0.0f, 1.0f - KINDA_SMALL_NUMBER);
105 Объявляет — const float SampleRatio = InSettings.GetSampleRate() / 1000.f;
107 Вызывает Delays.Reset(ClampedDepth)
109 Цикл — for (int32 FilterIdx = 0; FilterIdx < ClampedDepth; ++FilterIdx)
112   Объявляет — TUniquePtr<Audio::FLongDelayAPF>& NewDelay = GetDelayFromIndex(FilterIdx);
113   Записывает в NewDelay значение MakeUnique<Audio::FLongDelayAPF>(FeedbackGain, SampleRatio * APFLengthsMs[FilterIdx], MaxBufferLengthSamples)
115   Вызывает Delays.Add(NewDelay.Get())
```

<a id="sym-691758"></a>

## Metasound::FDiffuserOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 119 · function

```
void Metasound::FDiffuserOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 119–125

```
121 Объявляет — using namespace DiffuserNode;
122 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
123 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDiffusionDepth), Depth)
124 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFeedbackGain), Feedback)
```

<a id="sym-691759"></a>

## Metasound::FDiffuserOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 127 · function

```
void Metasound::FDiffuserOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 127–131

```
129 Объявляет — using namespace DiffuserNode;
130 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
```

<a id="sym-691760"></a>

## Metasound::FDiffuserOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 133 · function

```
void Metasound::FDiffuserOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 133–142

```
135 Объявляет — using namespace DiffuserNode;
137 Перебор — for (Audio::FLongDelayAPF* Delay : Delays)
139   Вызывает Delay->Reset()
141 Вызывает AudioOutput->Zero()
```

<a id="sym-691761"></a>

## Metasound::FDiffuserOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 144 · function

```
void Metasound::FDiffuserOperator::Execute()
```

AST · строки 144–157

```
146 Объявляет — const int32 NumSamples = AudioInput->Num();
148 Вызывает FMemory::Memcpy(AudioOutput->GetData(), AudioInput->GetData(), NumSamples * sizeof(float))
150 Объявляет — const float FeedbackClamped = FMath::Clamp(*Feedback, 0.0f, 1.0f - KINDA_SMALL_NUMBER);
152 Перебор — for (Audio::FLongDelayAPF* Delay : Delays)
154   Вызывает Delay->SetG(FeedbackClamped)
155   Вызывает Delay->ProcessAudio(*AudioOutput)
```

<a id="sym-691762"></a>

## Metasound::FDiffuserOperator::GetDelayFromIndex

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDiffuserNode.cpp, строка 184 · function

```
TUniquePtr<Audio::FLongDelayAPF> & Metasound::FDiffuserOperator::GetDelayFromIndex(int32 Idx)
```

Границы Ctags · строки 184–205

```
186 Выбор ветви — switch (Idx)
188   Ветка 0
189     Возвращает Delay_0
190   Ветка 1
191     Возвращает Delay_1
192   Ветка 2
193     Возвращает Delay_2
194   Ветка 3
195     Возвращает Delay_3
196   Ветка 4
197     Возвращает Delay_4
198   Ветка 5
199     Возвращает Delay_5
200   Ветка default
201     Вызывает ensure(false)
204 Возвращает Delay_0
```

<a id="sym-691763"></a>

## Metasound::FDopplerPitchShiftOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 29 · prototype

```
const FNodeClassMetadata & Metasound::FDopplerPitchShiftOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691777)

<a id="sym-691764"></a>

## Metasound::FDopplerPitchShiftOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 30 · prototype

```
const FVertexInterface & Metasound::FDopplerPitchShiftOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691776)

<a id="sym-691765"></a>

## Metasound::FDopplerPitchShiftOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 31 · prototype

```
TUniquePtr<IOperator> Metasound::FDopplerPitchShiftOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691779)

<a id="sym-691766"></a>

## Metasound::FDopplerPitchShiftOperator::FDopplerPitchShiftOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 33 · prototype

```
Metasound::FDopplerPitchShiftOperator::FDopplerPitchShiftOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InPitchShift,const FFloatReadRef & InDelayLength)
```

[Разбор связанной реализации](symbols-0692.md#sym-691771)

<a id="sym-691767"></a>

## Metasound::FDopplerPitchShiftOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 35 · prototype

```
void Metasound::FDopplerPitchShiftOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691772)

<a id="sym-691768"></a>

## Metasound::FDopplerPitchShiftOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 36 · prototype

```
void Metasound::FDopplerPitchShiftOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691773)

<a id="sym-691769"></a>

## Metasound::FDopplerPitchShiftOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 37 · prototype

```
void Metasound::FDopplerPitchShiftOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691774)

<a id="sym-691770"></a>

## Metasound::FDopplerPitchShiftOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 38 · prototype

```
void Metasound::FDopplerPitchShiftOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691775)

<a id="sym-691771"></a>

## Metasound::FDopplerPitchShiftOperator::FDopplerPitchShiftOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 49 · function

```
Metasound::FDopplerPitchShiftOperator::FDopplerPitchShiftOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InPitchShift,const FFloatReadRef & InDelayLength)
```

AST · строки 49–60

```
54 Инициализирует — : AudioInput(InAudioInput) , PitchShift(InPitchShift) , DelayLength(InDelayLength) , AudioOutput(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
59 Вызывает Reset(InParams)
```

<a id="sym-691772"></a>

## Metasound::FDopplerPitchShiftOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 62 · function

```
void Metasound::FDopplerPitchShiftOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 62–68

```
64 Объявляет — using namespace DopplerPitchShift;
65 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamAudioInput), AudioInput)
66 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamPitchShift), PitchShift)
67 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamDelayLength), DelayLength)
```

<a id="sym-691773"></a>

## Metasound::FDopplerPitchShiftOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 70 · function

```
void Metasound::FDopplerPitchShiftOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 70–74

```
72 Объявляет — using namespace DopplerPitchShift;
73 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParamAudio), AudioOutput)
```

<a id="sym-691774"></a>

## Metasound::FDopplerPitchShiftOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 76 · function

```
void Metasound::FDopplerPitchShiftOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 76–81

```
78 Вызывает AudioOutput->Zero()
79 Вызывает DelayBuffer.Init(InParams.OperatorSettings.GetSampleRate(), 0.001f * Audio::FTapDelayPitchShifter::MaxDelayLength)
80 Вызывает DelayPitchShifter.Init(InParams.OperatorSettings.GetSampleRate(), *PitchShift, *DelayLength)
```

<a id="sym-691775"></a>

## Metasound::FDopplerPitchShiftOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 83 · function

```
void Metasound::FDopplerPitchShiftOperator::Execute()
```

AST · строки 83–88

```
85 Вызывает DelayPitchShifter.SetDelayLength(*DelayLength)
86 Вызывает DelayPitchShifter.SetPitchShift(*PitchShift)
87 Вызывает DelayPitchShifter.ProcessAudio(DelayBuffer, AudioInput->GetData(), AudioInput->Num(), AudioOutput->GetData())
```

<a id="sym-691776"></a>

## Metasound::FDopplerPitchShiftOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 90 · function

```
const FVertexInterface & Metasound::FDopplerPitchShiftOperator::GetVertexInterface()
```

Границы Ctags · строки 90–106

```
92 Объявляет — using namespace DopplerPitchShift;
94 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamPitchShift), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamDelayLength), 30.0f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParamAudio)) ) );
105 Возвращает Interface
```

<a id="sym-691777"></a>

## Metasound::FDopplerPitchShiftOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 108 · function

```
const FNodeClassMetadata & Metasound::FDopplerPitchShiftOperator::GetNodeInfo()
```

Границы Ctags · строки 108–128

```
110 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, "Delay Pitch Shift", StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("DopperDelayPitchShift_DisplayName", "Delay Pitch Shift"); Info.Description = METASOUND_LOCTEXT("DopperDelayPitchShift_Description", "Pitch shifts the audio buffer using a delay-based doppler-shift method."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Delays); return Info; };
125 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
127 Возвращает Info
```

<a id="sym-691778"></a>

## Metasound::FDopplerPitchShiftOperator::GetNodeInfo::__anon4690d9ee0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 111 · function

```
FNodeClassMetadata Metasound::FDopplerPitchShiftOperator::GetNodeInfo::__anon4690d9ee0102()
```

Лямбда AST · строки 111–123

```
110 Захват лямбды — []
112 Объявляет — FNodeClassMetadata Info;
113 Записывает в Info.ClassName значение { StandardNodes::Namespace, "Delay Pitch Shift", StandardNodes::AudioVariant }
114 Записывает в Info.MajorVersion значение 1
115 Записывает в Info.MinorVersion значение 0
116 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("DopperDelayPitchShift_DisplayName", "Delay Pitch Shift")
117 Записывает в Info.Description значение METASOUND_LOCTEXT("DopperDelayPitchShift_Description", "Pitch shifts the audio buffer using a delay-based doppler-shift method.")
118 Записывает в Info.Author значение PluginAuthor
119 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
120 Записывает в Info.DefaultInterface значение GetVertexInterface()
121 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Delays)
122 Возвращает Info
```

<a id="sym-691779"></a>

## Metasound::FDopplerPitchShiftOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDopplerPitchShiftNode.cpp, строка 130 · function

```
TUniquePtr<IOperator> Metasound::FDopplerPitchShiftOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 130–141

```
132 Объявляет — using namespace DopplerPitchShift;
134 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
136 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InParamAudioInput), InParams.OperatorSettings);
137 Объявляет — FFloatReadRef PitchShift = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InParamPitchShift), InParams.OperatorSettings);
138 Объявляет — FFloatReadRef DelayLength = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InParamDelayLength), InParams.OperatorSettings);
140 Возвращает MakeUnique<FDopplerPitchShiftOperator>(InParams, AudioIn, PitchShift, DelayLength)
```

<a id="sym-691780"></a>

## Metasound::FDynamicFilterOperator::FDynamicFilterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 59 · function

```
Metasound::FDynamicFilterOperator::FDynamicFilterOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FAudioBufferReadRef & InSidechainInput,const FEnumEDynamicFilterReadRef & InFilterType,const FFloatReadRef & InFrequency,const FFloatReadRef & InQ,const FFloatReadRef & InThresholdDB,const FFloatReadRef & InRatio,const FFloatReadRef & InKneeDB,const FFloatReadRef & InRange,const FFloatReadRef & InGainDB,const FTimeReadRef & InAttackTime,const FTimeReadRef & InReleaseTime,const FEnvelopePeakModeReadRef & InEnvelopeMode,const FBoolReadRef & InAnalogMode,const bool & bInUseSidechain)
```

AST · строки 59–96

```
77 Инициализирует — : AudioInput(InAudioInput) , SidechainInput(InSidechainInput) , FilterType(InFilterType) , Frequency(InFrequency) , Q(InQ) , ThresholdDB(InThresholdDB) , Ratio(InRatio) , KneeDB(InKneeDB) , Range(InRange) , GainDB(InGainDB) , AttackTime(InAttackTime) , ReleaseTime(InReleaseTime) , EnvelopeMode(InEnvelopeMode) , bAnalogMode(InAnalogMode) , bUseSidechain(bInUseSidechain) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings))
94 Вызывает Filter.Init(InSettings.GetSampleRate(), 1)
95 Вызывает UpdateFilterSettings()
```

<a id="sym-691781"></a>

## Metasound::FDynamicFilterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 98 · function

```
const FNodeClassMetadata & Metasound::FDynamicFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 98–124

```
100 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "DynamicFilter", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("DynamicFilterDisplayName", "Dynamic Filter"), METASOUND_LOCTEXT("DynamicFilterDesc", "Filters a band of audio based on the strength of the input signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle() }; return Metadata; };
122 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
123 Возвращает Metadata
```

<a id="sym-691782"></a>

## Metasound::FDynamicFilterOperator::GetNodeInfo::__anon8f666d8d0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 101 · function

```
FNodeClassMetadata Metasound::FDynamicFilterOperator::GetNodeInfo::__anon8f666d8d0102()
```

Лямбда AST · строки 101–120

```
100 Захват лямбды — []
102 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
104 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "DynamicFilter", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("DynamicFilterDisplayName", "Dynamic Filter"), METASOUND_LOCTEXT("DynamicFilterDesc", "Filters a band of audio based on the strength of the input signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle() };
119 Возвращает Metadata
```

<a id="sym-691783"></a>

## Metasound::FDynamicFilterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 127 · function

```
void Metasound::FDynamicFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 127–145

```
129 Объявляет — using namespace DynamicFilterNode;
131 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
132 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSidechain), SidechainInput)
133 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFilterType), FilterType)
134 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFrequency), Frequency)
135 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputQ), Q)
136 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputThreshold), ThresholdDB)
137 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRatio), Ratio)
138 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputKnee), KneeDB)
139 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRange), Range)
140 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputGain), GainDB)
141 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAttackTime), AttackTime)
142 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReleaseTime), ReleaseTime)
143 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEnvelopeMode), EnvelopeMode)
144 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAnalogMode), bAnalogMode)
```

<a id="sym-691784"></a>

## Metasound::FDynamicFilterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 147 · function

```
void Metasound::FDynamicFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 147–152

```
149 Объявляет — using namespace DynamicFilterNode;
151 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
```

<a id="sym-691785"></a>

## Metasound::FDynamicFilterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 154 · function

```
const FVertexInterface & Metasound::FDynamicFilterOperator::DeclareVertexInterface()
```

Границы Ctags · строки 154–185

```
156 Объявляет — using namespace DynamicFilterNode;
158 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSidechain)), TInputDataVertex<FEnumEDynamicFilterType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFilterType)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFrequency), 1000.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputQ), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputThreshold), -12.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputRatio), 4.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputKnee), 12.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputRange), -60.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(InputGain), { METASOUND_GET_PARAM_TT(InputGain), METASOUND_LOCTEXT("InputGainName", "Gain (dB)") }, 0.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAttackTime), 0.01f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReleaseTime), 0.1f), TInputDataVertex<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEnvelopeMode), (int32)EEnvelopePeakMode::MeanSquared), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAnalogMode), true) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
184 Возвращает Interface
```

<a id="sym-691786"></a>

## Metasound::FDynamicFilterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 187 · function

```
TUniquePtr<IOperator> Metasound::FDynamicFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 187–212

```
189 Объявляет — using namespace DynamicFilterNode;
192 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
194 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
195 Объявляет — FAudioBufferReadRef SidechainIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputSidechain), InParams.OperatorSettings);
196 Объявляет — FEnumEDynamicFilterReadRef FilterTypeIn = InputData.GetOrCreateDefaultDataReadReference<FEnumEDynamicFilterType>(METASOUND_GET_PARAM_NAME(InputFilterType), InParams.OperatorSettings);
197 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputFrequency), InParams.OperatorSettings);
198 Объявляет — FFloatReadRef QIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputQ), InParams.OperatorSettings);
199 Объявляет — FFloatReadRef ThresholdIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputThreshold), InParams.OperatorSettings);
200 Объявляет — FFloatReadRef RatioIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputRatio), InParams.OperatorSettings);
201 Объявляет — FFloatReadRef KneeIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputKnee), InParams.OperatorSettings);
202 Объявляет — FFloatReadRef RangeIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputRange), InParams.OperatorSettings);
203 Объявляет — FFloatReadRef GainIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputGain), InParams.OperatorSettings);
204 Объявляет — FTimeReadRef AttackTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputAttackTime), InParams.OperatorSettings);
205 Объявляет — FTimeReadRef ReleaseTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputReleaseTime), InParams.OperatorSettings);
206 Объявляет — FEnvelopePeakModeReadRef EnvelopeModeIn = InputData.GetOrCreateDefaultDataReadReference<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME(InputEnvelopeMode), InParams.OperatorSettings);
207 Объявляет — FBoolReadRef bAnalogIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputAnalogMode), InParams.OperatorSettings);
209 Объявляет — bool bIsSidechainConnected = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(InputSidechain));
211 Возвращает MakeUnique<FDynamicFilterOperator>(InParams.OperatorSettings, AudioIn, SidechainIn, FilterTypeIn, FrequencyIn, QIn, ThresholdIn, RatioIn, KneeIn, RangeIn, GainIn, AttackTimeIn, ReleaseTimeIn, EnvelopeModeIn, bAnalogIn, bIsSidechainConnected)
```

<a id="sym-691787"></a>

## Metasound::FDynamicFilterOperator::UpdateFilterSettings

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 214 · function

```
void Metasound::FDynamicFilterOperator::UpdateFilterSettings()
```

AST · строки 214–244

```
216 Вызывает Filter.SetFrequency(*Frequency)
217 Вызывает Filter.SetQ(*Q)
218 Вызывает Filter.SetDynamicRange(*Range)
219 Вызывает Filter.SetRatio(*Ratio)
220 Вызывает Filter.SetThreshold(*ThresholdDB)
221 Вызывает Filter.SetAttackTime(FTime::ToMilliseconds(*AttackTime))
222 Вызывает Filter.SetReleaseTime(FTime::ToMilliseconds(*ReleaseTime))
223 Вызывает Filter.SetKnee(*KneeDB)
224 Вызывает Filter.SetGain(*GainDB)
225 Вызывает Filter.SetAnalog(*bAnalogMode)
227 Вызывает Filter.SetFilterType(*FilterType)
229 Выбор ветви — switch (*EnvelopeMode)
231   Ветка default
232   Ветка EEnvelopePeakMode::MeanSquared
233     Вызывает Filter.SetEnvMode(Audio::EPeakMode::MeanSquared)
234     Выходит из ближайшего цикла или switch — break;
236   Ветка EEnvelopePeakMode::RootMeanSquared
237     Вызывает Filter.SetEnvMode(Audio::EPeakMode::RootMeanSquared)
238     Выходит из ближайшего цикла или switch — break;
240   Ветка EEnvelopePeakMode::Peak
241     Вызывает Filter.SetEnvMode(Audio::EPeakMode::Peak)
242     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-691788"></a>

## Metasound::FDynamicFilterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 246 · function

```
void Metasound::FDynamicFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 246–251

```
248 Вызывает AudioOutput->Zero()
249 Вызывает Filter.Reset()
250 Вызывает UpdateFilterSettings()
```

<a id="sym-691789"></a>

## Metasound::FDynamicFilterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundDynamicFilterNode.cpp, строка 253 · function

```
void Metasound::FDynamicFilterOperator::Execute()
```

AST · строки 253–270

```
255 Объявляет — const float* InputAudio = AudioInput->GetData();
257 Объявляет — float* OutputAudio = AudioOutput->GetData();
258 Объявляет — int32 NumFrames = AudioInput->Num();
260 Вызывает UpdateFilterSettings()
262 Если (bUseSidechain)
264   Вызывает Filter.ProcessAudio(InputAudio, OutputAudio, SidechainInput->GetData(), NumFrames)
266 Иначе
268   Вызывает Filter.ProcessAudio(InputAudio, OutputAudio, NumFrames)
```

<a id="sym-691790"></a>

## Metasound::FEnvelopeFollowerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 44 · prototype

```
const FNodeClassMetadata & Metasound::FEnvelopeFollowerOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691804)

<a id="sym-691791"></a>

## Metasound::FEnvelopeFollowerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 45 · prototype

```
const FVertexInterface & Metasound::FEnvelopeFollowerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691803)

<a id="sym-691792"></a>

## Metasound::FEnvelopeFollowerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 46 · prototype

```
TUniquePtr<IOperator> Metasound::FEnvelopeFollowerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691806)

<a id="sym-691793"></a>

## Metasound::FEnvelopeFollowerOperator::FEnvelopeFollowerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 48 · prototype

```
Metasound::FEnvelopeFollowerOperator::FEnvelopeFollowerOperator(const FBuildOperatorParams & InOperatorSettings,const FBoolReadRef & InEnable,const FAudioBufferReadRef & InAudioInput,const FTimeReadRef & InAttackTime,const FTimeReadRef & InReleaseTime,const FEnvelopePeakModeReadRef & InEnvelopeMode)
```

[Разбор связанной реализации](symbols-0692.md#sym-691798)

<a id="sym-691794"></a>

## Metasound::FEnvelopeFollowerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 55 · prototype

```
void Metasound::FEnvelopeFollowerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691799)

<a id="sym-691795"></a>

## Metasound::FEnvelopeFollowerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 56 · prototype

```
void Metasound::FEnvelopeFollowerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691800)

<a id="sym-691796"></a>

## Metasound::FEnvelopeFollowerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 57 · prototype

```
void Metasound::FEnvelopeFollowerOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691801)

<a id="sym-691797"></a>

## Metasound::FEnvelopeFollowerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 58 · prototype

```
void Metasound::FEnvelopeFollowerOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691802)

<a id="sym-691798"></a>

## Metasound::FEnvelopeFollowerOperator::FEnvelopeFollowerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 89 · function

```
Metasound::FEnvelopeFollowerOperator::FEnvelopeFollowerOperator(const FBuildOperatorParams & InParams,const FBoolReadRef & InEnable,const FAudioBufferReadRef & InAudioInput,const FTimeReadRef & InAttackTime,const FTimeReadRef & InReleaseTime,const FEnvelopePeakModeReadRef & InEnvelopeMode)
```

AST · строки 89–104

```
95 Инициализирует — : EnableInput(InEnable) , AudioInput(InAudioInput) , AttackTimeInput(InAttackTime) , ReleaseTimeInput(InReleaseTime) , FollowModeInput(InEnvelopeMode) , EnvelopeFloatOutput(FFloatWriteRef::CreateNew()) , EnvelopeAudioOutput(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
103 Вызывает Reset(InParams)
```

<a id="sym-691799"></a>

## Metasound::FEnvelopeFollowerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 106 · function

```
void Metasound::FEnvelopeFollowerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 106–115

```
108 Объявляет — using namespace EnvelopeFollowerVertexNames;
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamEnable), EnableInput)
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamAudioInput), AudioInput)
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamAttackTime), AttackTimeInput)
113 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamReleaseTime), ReleaseTimeInput)
114 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamFollowMode), FollowModeInput)
```

<a id="sym-691800"></a>

## Metasound::FEnvelopeFollowerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 117 · function

```
void Metasound::FEnvelopeFollowerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 117–123

```
119 Объявляет — using namespace EnvelopeFollowerVertexNames;
121 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParamEnvelope), EnvelopeFloatOutput)
122 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioEnvelope), EnvelopeAudioOutput)
```

<a id="sym-691801"></a>

## Metasound::FEnvelopeFollowerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 125 · function

```
void Metasound::FEnvelopeFollowerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 125–142

```
127 Записывает в OutputNeedsResetOnDisable значение true
129 Записывает в PrevAttackTime значение FMath::Max(FTime::ToMilliseconds(*AttackTimeInput), 0.0)
130 Записывает в PrevReleaseTime значение FMath::Max(FTime::ToMilliseconds(*ReleaseTimeInput), 0.0)
132 Объявляет — Audio::FEnvelopeFollowerInitParams EnvelopeParamsInitParams;
134 Записывает в EnvelopeParamsInitParams.SampleRate значение InParams.OperatorSettings.GetSampleRate()
135 Записывает в EnvelopeParamsInitParams.NumChannels значение 1
136 Записывает в EnvelopeParamsInitParams.AttackTimeMsec значение PrevAttackTime
137 Записывает в EnvelopeParamsInitParams.ReleaseTimeMsec значение PrevReleaseTime
139 Вызывает EnvelopeFollower.Init(EnvelopeParamsInitParams)
140 Записывает в *EnvelopeFloatOutput значение 0.f
141 Вызывает EnvelopeAudioOutput->Zero()
```

<a id="sym-691802"></a>

## Metasound::FEnvelopeFollowerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 144 · function

```
void Metasound::FEnvelopeFollowerOperator::Execute()
```

AST · строки 144–204

```
147 Если (!*EnableInput)
149   Если (OutputNeedsResetOnDisable)
151     Вызывает EnvelopeAudioOutput->Zero()
152     Записывает в *EnvelopeFloatOutput значение 0
153     Записывает в OutputNeedsResetOnDisable значение false
156   Завершает вызов без значения
159 Записывает в OutputNeedsResetOnDisable значение true
162 Объявляет — double CurrentAttackTime = FMath::Max(FTime::ToMilliseconds(*AttackTimeInput), 0.0);
163 Если (!FMath::IsNearlyEqual(CurrentAttackTime, PrevAttackTime))
165   Записывает в PrevAttackTime значение CurrentAttackTime
166   Вызывает EnvelopeFollower.SetAttackTime(CurrentAttackTime)
169 Объявляет — double CurrentReleaseTime = FMath::Max(FTime::ToMilliseconds(*ReleaseTimeInput), 0.0);
170 Если (!FMath::IsNearlyEqual(CurrentReleaseTime, PrevReleaseTime))
172   Записывает в PrevReleaseTime значение CurrentReleaseTime
173   Вызывает EnvelopeFollower.SetReleaseTime(CurrentReleaseTime)
176 Если (PrevFollowMode != *FollowModeInput)
178   Записывает в PrevFollowMode значение *FollowModeInput
179   Выбор ветви — switch (PrevFollowMode)
181     Ветка EEnvelopePeakMode::MeanSquared
182     Ветка default
183       Вызывает EnvelopeFollower.SetMode(Audio::EPeakMode::Type::MeanSquared)
184       Выходит из ближайшего цикла или switch — break;
185     Ветка EEnvelopePeakMode::RootMeanSquared
186       Вызывает EnvelopeFollower.SetMode(Audio::EPeakMode::Type::RootMeanSquared)
187       Выходит из ближайшего цикла или switch — break;
188     Ветка EEnvelopePeakMode::Peak
189       Вызывает EnvelopeFollower.SetMode(Audio::EPeakMode::Type::Peak)
190       Выходит из ближайшего цикла или switch — break;
195 Вызывает EnvelopeFollower.ProcessAudio(AudioInput->GetData(), AudioInput->Num(), EnvelopeAudioOutput->GetData())
196 Если (const float* MaxElement = Algo::MaxElement(EnvelopeFollower.GetEnvelopeValues()))
198   Записывает в *EnvelopeFloatOutput значение *MaxElement
200 Иначе
202   Записывает в *EnvelopeFloatOutput значение 0.f
```

<a id="sym-691803"></a>

## Metasound::FEnvelopeFollowerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 206 · function

```
const FVertexInterface & Metasound::FEnvelopeFollowerOperator::GetVertexInterface()
```

Границы Ctags · строки 206–225

```
208 Объявляет — using namespace EnvelopeFollowerVertexNames;
210 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamEnable), true), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamAudioInput)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamAttackTime), 0.01f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamReleaseTime), 0.1f), TInputDataVertex<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamFollowMode), (int32)EEnvelopePeakMode::Peak) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParamEnvelope)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioEnvelope)) ) );
224 Возвращает Interface
```

<a id="sym-691804"></a>

## Metasound::FEnvelopeFollowerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 227 · function

```
const FNodeClassMetadata & Metasound::FEnvelopeFollowerOperator::GetNodeInfo()
```

Границы Ctags · строки 227–248

```
229 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Envelope Follower"), TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 3; Info.DisplayName = METASOUND_LOCTEXT("Metasound_EnvelopeFollowerDisplayName", "Envelope Follower"); Info.Description = METASOUND_LOCTEXT("Metasound_EnvelopeFollowerDescription", "Outputs an envelope from an input audio signal."); Info.Author = PluginAuthor; Info.CategoryHierarchy = { NodeCategories::Envelopes }; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
245 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
247 Возвращает Info
```

<a id="sym-691805"></a>

## Metasound::FEnvelopeFollowerOperator::GetNodeInfo::__anon82fbc0ea0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 230 · function

```
FNodeClassMetadata Metasound::FEnvelopeFollowerOperator::GetNodeInfo::__anon82fbc0ea0102()
```

Лямбда AST · строки 230–243

```
229 Захват лямбды — []
231 Объявляет — FNodeClassMetadata Info;
232 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Envelope Follower"), TEXT("") }
233 Записывает в Info.MajorVersion значение 1
234 Записывает в Info.MinorVersion значение 3
235 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_EnvelopeFollowerDisplayName", "Envelope Follower")
236 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_EnvelopeFollowerDescription", "Outputs an envelope from an input audio signal.")
237 Записывает в Info.Author значение PluginAuthor
238 Записывает в Info.CategoryHierarchy значение { NodeCategories::Envelopes }
239 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
240 Записывает в Info.DefaultInterface значение GetVertexInterface()
242 Возвращает Info
```

<a id="sym-691806"></a>

## Metasound::FEnvelopeFollowerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 250 · function

```
TUniquePtr<IOperator> Metasound::FEnvelopeFollowerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 250–263

```
252 Объявляет — using namespace EnvelopeFollowerVertexNames;
254 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
256 Объявляет — FBoolReadRef EnableIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InParamEnable), InParams.OperatorSettings);
257 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InParamAudioInput), InParams.OperatorSettings);
258 Объявляет — FTimeReadRef AttackTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InParamAttackTime), InParams.OperatorSettings);
259 Объявляет — FTimeReadRef ReleaseTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InParamReleaseTime), InParams.OperatorSettings);
260 Объявляет — FEnvelopePeakModeReadRef EnvelopeModeIn = InputData.GetOrCreateDefaultDataReadReference<FEnumEnvelopePeakMode>(METASOUND_GET_PARAM_NAME(InParamFollowMode), InParams.OperatorSettings);
262 Возвращает MakeUnique<FEnvelopeFollowerOperator>(InParams, EnableIn, AudioIn, AttackTime, ReleaseTime, EnvelopeModeIn)
```

<a id="sym-691807"></a>

## Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 265 · function

```
Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode(const FNodeInitData & InitData)
```

AST · строки 265–268

```
266 Инициализирует — : FEnvelopeFollowerNode(FNodeData(InitData.InstanceName, InitData.InstanceID, FEnvelopeFollowerOperator::GetNodeInfo().DefaultInterface), MakeShared<const FNodeClassMetadata>(FEnvelopeFollowerOperator::GetNodeInfo()))
267 Пустое тело функции.
```

<a id="sym-691808"></a>

## Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 270 · function

```
Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 270–273

```
271 Инициализирует — : FNodeFacade(MoveTemp(InNodeData), MoveTemp(InClassMetadata), TFacadeOperatorClass<FEnvelopeFollowerOperator>())
272 Пустое тело функции.
```

<a id="sym-691809"></a>

## Metasound::FEnvelopeFollowerNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundEnvelopeFollowerNode.cpp, строка 275 · function

```
FNodeClassMetadata Metasound::FEnvelopeFollowerNode::CreateNodeClassMetadata()
```

Возвращает результат FEnvelopeFollowerOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FEnvelopeFollowerOperator::GetNodeInfo()
```

<a id="sym-691810"></a>

## Metasound::FConvertQToBandwidthNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 28 · function

```
const FVertexInterface & Metasound::FConvertQToBandwidthNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 28–42

```
30 Объявляет — using namespace QToBandwidth;
32 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputQ), 1.f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputBandwidth)) ) );
41 Возвращает DefaultInterface
```

<a id="sym-691811"></a>

## Metasound::FConvertQToBandwidthNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 44 · function

```
const FNodeClassMetadata & Metasound::FConvertQToBandwidthNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 44–68

```
46 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Convert Filter Q To Bandwidth", "" }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("ConvertQToBandwidthNode_Name", "Filter Q To Bandwidth"), METASOUND_LOCTEXT("ConvertQToBandwidthNode_Description", "Converts Filter Q To Bandwidth."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::Math }, { }, { } }; return Metadata; };
66 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
67 Возвращает Metadata
```

<a id="sym-691812"></a>

## Metasound::FConvertQToBandwidthNodeOperator::GetNodeInfo::__anon9d8cd8b10102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 47 · function

```
FNodeClassMetadata Metasound::FConvertQToBandwidthNodeOperator::GetNodeInfo::__anon9d8cd8b10102()
```

Лямбда AST · строки 47–64

```
46 Захват лямбды — []
48 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Convert Filter Q To Bandwidth", "" }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("ConvertQToBandwidthNode_Name", "Filter Q To Bandwidth"), METASOUND_LOCTEXT("ConvertQToBandwidthNode_Description", "Converts Filter Q To Bandwidth."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::Math }, { }, { } };
63 Возвращает Metadata
```

<a id="sym-691813"></a>

## Metasound::FConvertQToBandwidthNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 70 · function

```
TUniquePtr<IOperator> Metasound::FConvertQToBandwidthNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 70–79

```
72 Объявляет — using namespace QToBandwidth;
74 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
76 Объявляет — FFloatReadRef FloatInput = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputQ), InParams.OperatorSettings);
78 Возвращает MakeUnique<FConvertQToBandwidthNodeOperator>(InParams.OperatorSettings, FloatInput)
```

<a id="sym-691814"></a>

## Metasound::FConvertQToBandwidthNodeOperator::FConvertQToBandwidthNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 81 · function

```
Metasound::FConvertQToBandwidthNodeOperator::FConvertQToBandwidthNodeOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InInValue)
```

AST · строки 81–86

```
82 Инициализирует — : InValue(InInValue) , OutValue(TDataWriteReferenceFactory<float>::CreateAny(InSettings))
85 Вызывает Execute()
```

<a id="sym-691815"></a>

## Metasound::FConvertQToBandwidthNodeOperator::~FConvertQToBandwidthNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 88 · prototype

```
Metasound::FConvertQToBandwidthNodeOperator::~FConvertQToBandwidthNodeOperator()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-691816"></a>

## Metasound::FConvertQToBandwidthNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 90 · function

```
void Metasound::FConvertQToBandwidthNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 90–95

```
92 Объявляет — using namespace QToBandwidth;
94 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputQ), InValue)
```

<a id="sym-691817"></a>

## Metasound::FConvertQToBandwidthNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 97 · function

```
void Metasound::FConvertQToBandwidthNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 97–101

```
99 Объявляет — using namespace QToBandwidth;
100 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputBandwidth), OutValue)
```

<a id="sym-691818"></a>

## Metasound::FConvertQToBandwidthNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 103 · function

```
void Metasound::FConvertQToBandwidthNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 103–106

```
105 Записывает в *OutValue значение Audio::GetBandwidthFromQ(FMath::Max(*InValue, KINDA_SMALL_NUMBER))
```

<a id="sym-691819"></a>

## Metasound::FConvertQToBandwidthNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFilterQToBandwidthNode.cpp, строка 108 · function

```
void Metasound::FConvertQToBandwidthNodeOperator::Execute()
```

AST · строки 108–111

```
110 Записывает в *OutValue значение Audio::GetBandwidthFromQ(FMath::Max(*InValue, KINDA_SMALL_NUMBER))
```

<a id="sym-691820"></a>

## Metasound::FFlangerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 35 · function

```
const FNodeClassMetadata & Metasound::FFlangerOperator::GetNodeInfo()
```

Границы Ctags · строки 35–59

```
37 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName OperatorName = TEXT("Flanger"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_FlangerNodeDisplayName", "Flanger"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_FlangerNodeDescription", "Applies a flanger effect to input audio."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.CategoryHierarchy = { NodeCategories::Filters }; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
57 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
58 Возвращает Info
```

<a id="sym-691821"></a>

## Metasound::FFlangerOperator::GetNodeInfo::__anonad27ba810102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 38 · function

```
FNodeClassMetadata Metasound::FFlangerOperator::GetNodeInfo::__anonad27ba810102()
```

Лямбда AST · строки 38–55

```
37 Захват лямбды — []
39 Объявляет — const FName OperatorName = TEXT("Flanger");
40 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_FlangerNodeDisplayName", "Flanger");
41 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_FlangerNodeDescription", "Applies a flanger effect to input audio.");
43 Объявляет — FNodeClassMetadata Info;
44 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, TEXT("") }
45 Записывает в Info.MajorVersion значение 1
46 Записывает в Info.MinorVersion значение 0
47 Записывает в Info.DisplayName значение NodeDisplayName
48 Записывает в Info.Description значение NodeDescription
49 Записывает в Info.Author значение PluginAuthor
50 Записывает в Info.CategoryHierarchy значение { NodeCategories::Filters }
51 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
52 Записывает в Info.DefaultInterface значение GetVertexInterface()
54 Возвращает Info
```

<a id="sym-691822"></a>

## Metasound::FFlangerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 61 · function

```
const FVertexInterface & Metasound::FFlangerOperator::GetVertexInterface()
```

Границы Ctags · строки 61–79

```
63 Объявляет — using namespace FlangerVertexNames;
65 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputModulationRate), 0.5f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputModulationDepth), 0.5f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputCenterDelay), 0.5f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMixLevel), 0.5f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
78 Возвращает Interface
```

<a id="sym-691823"></a>

## Metasound::FFlangerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 81 · function

```
TUniquePtr<IOperator> Metasound::FFlangerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 81–94

```
83 Объявляет — using namespace FlangerVertexNames;
85 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
87 Объявляет — FAudioBufferReadRef AudioInput = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
88 Объявляет — FFloatReadRef ModulationRate = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputModulationRate), InParams.OperatorSettings);
89 Объявляет — FFloatReadRef ModulationDepth = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputModulationDepth), InParams.OperatorSettings);
90 Объявляет — FFloatReadRef CenterDelay = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputCenterDelay), InParams.OperatorSettings);
91 Объявляет — FFloatReadRef MixLevel = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputMixLevel), InParams.OperatorSettings);
93 Возвращает MakeUnique<FFlangerOperator>(InParams, AudioInput, ModulationRate, ModulationDepth, CenterDelay, MixLevel)
```

<a id="sym-691824"></a>

## Metasound::FFlangerOperator::FFlangerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 96 · function

```
Metasound::FFlangerOperator::FFlangerOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InputModulationRate,const FFloatReadRef & InputModulationDepth,const FFloatReadRef & InputCenterDelay,const FFloatReadRef & InMixLevel)
```

AST · строки 96–112

```
103 Инициализирует — : AudioIn(InAudioInput) , ModulationRate(InputModulationRate) , ModulationDepth(InputModulationDepth) , CenterDelay(InputCenterDelay) , MixLevel(InMixLevel) , AudioOut(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , Flanger()
111 Вызывает Reset(InParams)
```

<a id="sym-691825"></a>

## Metasound::FFlangerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 114 · function

```
void Metasound::FFlangerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 114–123

```
116 Объявляет — using namespace FlangerVertexNames;
118 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioIn)
119 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputModulationRate), ModulationRate)
120 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputModulationDepth), ModulationDepth)
121 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputCenterDelay), CenterDelay)
122 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMixLevel), MixLevel)
```

<a id="sym-691826"></a>

## Metasound::FFlangerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 125 · function

```
void Metasound::FFlangerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 125–129

```
127 Объявляет — using namespace FlangerVertexNames;
128 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOut)
```

<a id="sym-691827"></a>

## Metasound::FFlangerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 131 · function

```
void Metasound::FFlangerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 131–135

```
133 Вызывает AudioOut->Zero()
134 Вызывает Flanger.Init(InParams.OperatorSettings.GetSampleRate())
```

<a id="sym-691828"></a>

## Metasound::FFlangerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFlangerNode.cpp, строка 137 · function

```
void Metasound::FFlangerOperator::Execute()
```

AST · строки 137–148

```
140 Вызывает Flanger.SetModulationRate(*ModulationRate)
141 Вызывает Flanger.SetCenterDelay(*CenterDelay)
142 Вызывает Flanger.SetModulationDepth(*ModulationDepth)
143 Вызывает Flanger.SetMixLevel(*MixLevel)
145 Объявляет — int32 NumFrames = AudioIn->Num();
147 Вызывает Flanger.ProcessAudio(*AudioIn, NumFrames, *AudioOut)
```

<a id="sym-691829"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 31 · prototype

```
const FNodeClassMetadata & Metasound::FFrequencyMultiplierToSemitoneOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691843)

<a id="sym-691830"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 32 · prototype

```
const FVertexInterface & Metasound::FFrequencyMultiplierToSemitoneOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691842)

<a id="sym-691831"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 33 · prototype

```
TUniquePtr<IOperator> Metasound::FFrequencyMultiplierToSemitoneOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691845)

<a id="sym-691832"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::FFrequencyMultiplierToSemitoneOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 35 · prototype

```
Metasound::FFrequencyMultiplierToSemitoneOperator::FFrequencyMultiplierToSemitoneOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InFrequencyMultiplier)
```

[Разбор связанной реализации](symbols-0692.md#sym-691837)

<a id="sym-691833"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 37 · prototype

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691838)

<a id="sym-691834"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 38 · prototype

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691839)

<a id="sym-691835"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 39 · prototype

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691840)

<a id="sym-691836"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 40 · prototype

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691841)

<a id="sym-691837"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::FFrequencyMultiplierToSemitoneOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 53 · function

```
Metasound::FFrequencyMultiplierToSemitoneOperator::FFrequencyMultiplierToSemitoneOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InFrequencyMultiplier)
```

AST · строки 53–58

```
54 Инициализирует — : FrequencyMultiplierInput(InFrequencyMultiplier) , SemitoneOutput(FFloatWriteRef::CreateNew(Audio::GetSemitones(*InFrequencyMultiplier))) , PrevFrequencyMultiplier(*InFrequencyMultiplier)
57 Пустое тело функции.
```

<a id="sym-691838"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 61 · function

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 61–65

```
63 Объявляет — using namespace FrequencyMultiplierToSemitoneVertexNames;
64 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFrequencyMultiplier), FrequencyMultiplierInput)
```

<a id="sym-691839"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 67 · function

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 67–71

```
69 Объявляет — using namespace FrequencyMultiplierToSemitoneVertexNames;
70 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputSemitone), SemitoneOutput)
```

<a id="sym-691840"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 73 · function

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 73–77

```
75 Записывает в PrevFrequencyMultiplier значение *FrequencyMultiplierInput
76 Записывает в *SemitoneOutput значение Audio::GetSemitones(*FrequencyMultiplierInput)
```

<a id="sym-691841"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 79 · function

```
void Metasound::FFrequencyMultiplierToSemitoneOperator::Execute()
```

AST · строки 79–87

```
82 Если (!FMath::IsNearlyEqual(*FrequencyMultiplierInput, PrevFrequencyMultiplier))
84   Записывает в PrevFrequencyMultiplier значение *FrequencyMultiplierInput
85   Записывает в *SemitoneOutput значение Audio::GetSemitones(*FrequencyMultiplierInput)
```

<a id="sym-691842"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 89 · function

```
const FVertexInterface & Metasound::FFrequencyMultiplierToSemitoneOperator::GetVertexInterface()
```

Границы Ctags · строки 89–103

```
91 Объявляет — using namespace FrequencyMultiplierToSemitoneVertexNames;
93 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFrequencyMultiplier), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputSemitone)) ) );
102 Возвращает Interface
```

<a id="sym-691843"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 105 · function

```
const FNodeClassMetadata & Metasound::FFrequencyMultiplierToSemitoneOperator::GetNodeInfo()
```

Границы Ctags · строки 105–131

```
107 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<float>(); const FName OperatorName = TEXT("Frequency Multiplier to Semitone"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_FrequencyMultiplierToSemitoneName", "Frequency Multiplier to Semitone"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_FrequencyMultiplierToSemitoneDescription", "Converts a frequency multiplier to the corresponding difference in semitones."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Conversions); return Info; };
128 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
130 Возвращает Info
```

<a id="sym-691844"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::GetNodeInfo::__anonc68f427e0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 108 · function

```
FNodeClassMetadata Metasound::FFrequencyMultiplierToSemitoneOperator::GetNodeInfo::__anonc68f427e0102()
```

Лямбда AST · строки 108–126

```
107 Захват лямбды — []
109 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<float>();
110 Объявляет — const FName OperatorName = TEXT("Frequency Multiplier to Semitone");
111 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_FrequencyMultiplierToSemitoneName", "Frequency Multiplier to Semitone");
112 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_FrequencyMultiplierToSemitoneDescription", "Converts a frequency multiplier to the corresponding difference in semitones.");
114 Объявляет — FNodeClassMetadata Info;
115 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, DataTypeName }
116 Записывает в Info.MajorVersion значение 1
117 Записывает в Info.MinorVersion значение 0
118 Записывает в Info.DisplayName значение NodeDisplayName
119 Записывает в Info.Description значение NodeDescription
120 Записывает в Info.Author значение PluginAuthor
121 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
122 Записывает в Info.DefaultInterface значение GetVertexInterface()
123 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Conversions)
125 Возвращает Info
```

<a id="sym-691845"></a>

## Metasound::FFrequencyMultiplierToSemitoneOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqMultiplierToSemitoneNode.cpp, строка 133 · function

```
TUniquePtr<IOperator> Metasound::FFrequencyMultiplierToSemitoneOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 133–142

```
135 Объявляет — using namespace FrequencyMultiplierToSemitoneVertexNames;
137 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
139 Объявляет — FFloatReadRef InFrequencyMultiplier = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputFrequencyMultiplier), InParams.OperatorSettings);
141 Возвращает MakeUnique<FFrequencyMultiplierToSemitoneOperator>(InParams.OperatorSettings, InFrequencyMultiplier)
```

<a id="sym-691846"></a>

## Metasound::FFreqToMidiOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 27 · prototype

```
const FNodeClassMetadata & Metasound::FFreqToMidiOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691860)

<a id="sym-691847"></a>

## Metasound::FFreqToMidiOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 28 · prototype

```
const FVertexInterface & Metasound::FFreqToMidiOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691859)

<a id="sym-691848"></a>

## Metasound::FFreqToMidiOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 29 · prototype

```
TUniquePtr<IOperator> Metasound::FFreqToMidiOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691862)

<a id="sym-691849"></a>

## Metasound::FFreqToMidiOperator::FFreqToMidiOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 31 · prototype

```
Metasound::FFreqToMidiOperator::FFreqToMidiOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InMidiNote)
```

[Разбор связанной реализации](symbols-0692.md#sym-691854)

<a id="sym-691850"></a>

## Metasound::FFreqToMidiOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 33 · prototype

```
void Metasound::FFreqToMidiOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691855)

<a id="sym-691851"></a>

## Metasound::FFreqToMidiOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 34 · prototype

```
void Metasound::FFreqToMidiOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691856)

<a id="sym-691852"></a>

## Metasound::FFreqToMidiOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 35 · prototype

```
void Metasound::FFreqToMidiOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691857)

<a id="sym-691853"></a>

## Metasound::FFreqToMidiOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 36 · prototype

```
void Metasound::FFreqToMidiOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691858)

<a id="sym-691854"></a>

## Metasound::FFreqToMidiOperator::FFreqToMidiOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 49 · function

```
Metasound::FFreqToMidiOperator::FFreqToMidiOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InFreq)
```

AST · строки 49–54

```
50 Инициализирует — : FreqInput(InFreq) , MidiOutput(FFloatWriteRef::CreateNew(Audio::GetMidiFromFrequency(*InFreq))) , PrevFreq(*InFreq)
53 Пустое тело функции.
```

<a id="sym-691855"></a>

## Metasound::FFreqToMidiOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 56 · function

```
void Metasound::FFreqToMidiOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 56–60

```
58 Объявляет — using namespace FrequencyToMidiVertexNames;
59 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFreq), FreqInput)
```

<a id="sym-691856"></a>

## Metasound::FFreqToMidiOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 62 · function

```
void Metasound::FFreqToMidiOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 62–66

```
64 Объявляет — using namespace FrequencyToMidiVertexNames;
65 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputMidi), MidiOutput)
```

<a id="sym-691857"></a>

## Metasound::FFreqToMidiOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 68 · function

```
void Metasound::FFreqToMidiOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 68–72

```
70 Записывает в PrevFreq значение *FreqInput
71 Записывает в *MidiOutput значение Audio::GetMidiFromFrequency(PrevFreq)
```

<a id="sym-691858"></a>

## Metasound::FFreqToMidiOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 74 · function

```
void Metasound::FFreqToMidiOperator::Execute()
```

AST · строки 74–83

```
77 Если (!FMath::IsNearlyEqual(*FreqInput, PrevFreq))
79   Записывает в PrevFreq значение *FreqInput
81   Записывает в *MidiOutput значение Audio::GetMidiFromFrequency(PrevFreq)
```

<a id="sym-691859"></a>

## Metasound::FFreqToMidiOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 85 · function

```
const FVertexInterface & Metasound::FFreqToMidiOperator::GetVertexInterface()
```

Границы Ctags · строки 85–99

```
87 Объявляет — using namespace FrequencyToMidiVertexNames;
89 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFreq), 440.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputMidi)) ) );
98 Возвращает Interface
```

<a id="sym-691860"></a>

## Metasound::FFreqToMidiOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 101 · function

```
const FNodeClassMetadata & Metasound::FFreqToMidiOperator::GetNodeInfo()
```

Границы Ctags · строки 101–128

```
103 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<float>(); const FName OperatorName = TEXT("Frequency to MIDI"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_FreqToMidiNodeName", "Frequency To MIDI"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_FreqToMidiNodeDescription", "Converts a frequency (Hz) value to a Midi Note value."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Music); Info.Keywords.Add(METASOUND_LOCTEXT("FreqToMIDIPitchKeyword", "Pitch")); return Info; };
125 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
127 Возвращает Info
```

<a id="sym-691861"></a>

## Metasound::FFreqToMidiOperator::GetNodeInfo::__anon43ed11b60102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 104 · function

```
FNodeClassMetadata Metasound::FFreqToMidiOperator::GetNodeInfo::__anon43ed11b60102()
```

Лямбда AST · строки 104–123

```
103 Захват лямбды — []
105 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<float>();
106 Объявляет — const FName OperatorName = TEXT("Frequency to MIDI");
107 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_FreqToMidiNodeName", "Frequency To MIDI");
108 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_FreqToMidiNodeDescription", "Converts a frequency (Hz) value to a Midi Note value.");
110 Объявляет — FNodeClassMetadata Info;
111 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, DataTypeName }
112 Записывает в Info.MajorVersion значение 1
113 Записывает в Info.MinorVersion значение 0
114 Записывает в Info.DisplayName значение NodeDisplayName
115 Записывает в Info.Description значение NodeDescription
116 Записывает в Info.Author значение PluginAuthor
117 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
118 Записывает в Info.DefaultInterface значение GetVertexInterface()
119 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Music)
120 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("FreqToMIDIPitchKeyword", "Pitch"))
122 Возвращает Info
```

<a id="sym-691862"></a>

## Metasound::FFreqToMidiOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundFreqToMIDINode.cpp, строка 130 · function

```
TUniquePtr<IOperator> Metasound::FFreqToMidiOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 130–139

```
132 Объявляет — using namespace FrequencyToMidiVertexNames;
134 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
136 Объявляет — FFloatReadRef InFreq = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputFreq), InParams.OperatorSettings);
138 Возвращает MakeUnique<FFreqToMidiOperator>(InParams.OperatorSettings, InFreq)
```

<a id="sym-691863"></a>

## Metasound::FGrainDelayOperator::FGrainDelayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 55 · prototype

```
Metasound::FGrainDelayOperator::FGrainDelayOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FTriggerReadRef & InGrainSpawnTrigger,const FFloatReadRef & InGrainDelay,const FFloatReadRef & InGrainDelayDelta,const FFloatReadRef & InGrainDuration,const FFloatReadRef & InGrainDurationDelta,const FFloatReadRef & InGrainPitchShift,const FFloatReadRef & InGrainPitchShiftDelta,const FGrainDelayEnvelopeReadRef & InGrainDelayEnvelope,const FInt32ReadRef & InGrainMaxCount,const FFloatReadRef & InGrainDelayFeedbackAmount,float InGrainMaxDelaySeconds)
```

[Разбор связанной реализации](symbols-0692.md#sym-691871)

<a id="sym-691864"></a>

## Metasound::FGrainDelayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 70 · prototype

```
const FNodeClassMetadata & Metasound::FGrainDelayOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691872)

<a id="sym-691865"></a>

## Metasound::FGrainDelayOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 71 · prototype

```
const FVertexInterface & Metasound::FGrainDelayOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691874)

<a id="sym-691866"></a>

## Metasound::FGrainDelayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 72 · prototype

```
TUniquePtr<IOperator> Metasound::FGrainDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691876)

<a id="sym-691867"></a>

## Metasound::FGrainDelayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 73 · prototype

```
void Metasound::FGrainDelayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691877)

<a id="sym-691868"></a>

## Metasound::FGrainDelayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 74 · prototype

```
void Metasound::FGrainDelayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691878)

<a id="sym-691869"></a>

## Metasound::FGrainDelayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 75 · prototype

```
void Metasound::FGrainDelayOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691879)

<a id="sym-691870"></a>

## Metasound::FGrainDelayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 76 · prototype

```
void Metasound::FGrainDelayOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691880)

<a id="sym-691871"></a>

## Metasound::FGrainDelayOperator::FGrainDelayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 107 · function

```
Metasound::FGrainDelayOperator::FGrainDelayOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FTriggerReadRef & InGrainSpawnTrigger,const FFloatReadRef & InGrainDelay,const FFloatReadRef & InGrainDelayDelta,const FFloatReadRef & InGrainDuration,const FFloatReadRef & InGrainDurationDelta,const FFloatReadRef & InGrainPitchShift,const FFloatReadRef & InGrainPitchShiftDelta,const FGrainDelayEnvelopeReadRef & InGrainDelayEnvelope,const FInt32ReadRef & InGrainMaxCount,const FFloatReadRef & InGrainDelayFeedbackAmount,float InGrainMaxDelayTimeSeconds)
```

AST · строки 107–142

```
120 Инициализирует — : OperatorSettings(InSettings), AudioInput(InAudioInput), GrainSpawnTrigger(InGrainSpawnTrigger), GrainDelay(InGrainDelay), GrainDelayDelta(InGrainDelayDelta), GrainDuration(InGrainDuration), GrainDurationDelta(InGrainDurationDelta), GrainPitchShift(InGrainPitchShift), GrainPitchShiftDelta(InGrainPitchShiftDelta), GrainDelayEnvelope(InGrainDelayEnvelope), GrainMaxCount(InGrainMaxCount), GrainDelayFeedbackAmount(InGrainDelayFeedbackAmount), GrainMaxDelayTimeSeconds(InGrainMaxDelayTimeSeconds), AudioOutput(FAudioBufferWriteRef::CreateNew(OperatorSettings)), GrainDelayProcessor(OperatorSettings.GetSampleRate(), GrainMaxDelayTimeSeconds)
136 Записывает в PreviousGrainDelayMsec значение GrainDelayProcessor.GetGrainDelayClamped(*GrainDelay)
137 Записывает в PreviousGrainEnvelopeType значение *InGrainDelayEnvelope
138 Записывает в PreviousPitchShift значение GrainDelayProcessor.GetGrainPitchShiftClamped(*GrainPitchShift)
140 Вызывает GrainDelayProcessor.SetGrainEnvelope(*GrainDelayEnvelope)
141 Вызывает GrainDelayProcessor.SetGrainBasePitchShiftRatio(GrainDelayProcessor.GetGrainPitchShiftFrameRatio(PreviousPitchShift))
```

<a id="sym-691872"></a>

## Metasound::FGrainDelayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 144 · function

```
const FNodeClassMetadata & Metasound::FGrainDelayOperator::GetNodeInfo()
```

Границы Ctags · строки 144–164

```
146 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace,TEXT("GrainDelayNode"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("GrainDelayNodeDisplayName", "Grain Delay"); Info.Description = METASOUND_LOCTEXT("Metasound_GrainDelayNodeDescription", "Performs delayed audio granulation on an input audio buffer."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Delays); return Info; };
161 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
163 Возвращает Info
```

<a id="sym-691873"></a>

## Metasound::FGrainDelayOperator::GetNodeInfo::__anonb58799e20102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 147 · function

```
FNodeClassMetadata Metasound::FGrainDelayOperator::GetNodeInfo::__anonb58799e20102()
```

Лямбда AST · строки 147–159

```
146 Захват лямбды — []
148 Объявляет — FNodeClassMetadata Info;
149 Записывает в Info.ClassName значение { StandardNodes::Namespace,TEXT("GrainDelayNode"), StandardNodes::AudioVariant }
150 Записывает в Info.MajorVersion значение 1
151 Записывает в Info.MinorVersion значение 0
152 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("GrainDelayNodeDisplayName", "Grain Delay")
153 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_GrainDelayNodeDescription", "Performs delayed audio granulation on an input audio buffer.")
154 Записывает в Info.Author значение PluginAuthor
155 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
156 Записывает в Info.DefaultInterface значение GetVertexInterface()
157 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Delays)
158 Возвращает Info
```

<a id="sym-691874"></a>

## Metasound::FGrainDelayOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 166 · function

```
const FVertexInterface & Metasound::FGrainDelayOperator::GetVertexInterface()
```

Границы Ctags · строки 166–197

```
168 Объявляет — using namespace GrainDelay;
170 Объявляет — auto CreateDefaultInterface = []()-> FVertexInterface { FDataVertexMetadata MaxDelayTimeMetadata = METASOUND_GET_PARAM_METADATA(InGrainMaxDelayTimeSeconds); MaxDelayTimeMetadata.bIsAdvancedDisplay = true; FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InAudio))); InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainSpawnTrigger))); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelay), 128.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelayDelta), 0.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDuration), 128.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDurationDelta), 0.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainPitchShift), 0.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainPitchShiftDelta), 0.0f)); InputInterface.Add(TInputDataVertex<FEnumGrainDelayEnvelope>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelayEnvelope), (int32)Audio::Grain::EEnvelope::Gaussian)); InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainMaxCount), 16)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelayFeedbackAmount), 0.0f)); InputInterface.Add(TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME(InGrainMaxDelayTimeSeconds), MaxDelayTimeMetadata, 2.0f)); FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio))); return FVertexInterface(InputInterface, OutputInterface); };
195 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
196 Возвращает DefaultInterface
```

<a id="sym-691875"></a>

## Metasound::FGrainDelayOperator::GetVertexInterface::__anonb58799e20202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 171 · function

```
FVertexInterface Metasound::FGrainDelayOperator::GetVertexInterface::__anonb58799e20202()
```

Лямбда AST · строки 171–193

```
170 Захват лямбды — []
172 Объявляет — FDataVertexMetadata MaxDelayTimeMetadata = METASOUND_GET_PARAM_METADATA(InGrainMaxDelayTimeSeconds);
173 Записывает в MaxDelayTimeMetadata.bIsAdvancedDisplay значение true
175 Объявляет — FInputVertexInterface InputInterface;
176 Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InAudio)))
177 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainSpawnTrigger)))
178 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelay), 128.0f))
179 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelayDelta), 0.0f))
180 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDuration), 128.0f))
181 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDurationDelta), 0.0f))
182 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainPitchShift), 0.0f))
183 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainPitchShiftDelta), 0.0f))
184 Вызывает InputInterface.Add(TInputDataVertex<FEnumGrainDelayEnvelope>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelayEnvelope), (int32)Audio::Grain::EEnvelope::Gaussian))
185 Вызывает InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainMaxCount), 16))
186 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InGrainDelayFeedbackAmount), 0.0f))
187 Вызывает InputInterface.Add(TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME(InGrainMaxDelayTimeSeconds), MaxDelayTimeMetadata, 2.0f))
189 Объявляет — FOutputVertexInterface OutputInterface;
190 Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)))
192 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-691876"></a>

## Metasound::FGrainDelayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 199 · function

```
TUniquePtr<IOperator> Metasound::FGrainDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 199–231

```
201 Объявляет — using namespace GrainDelay;
203 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
205 Объявляет — FAudioBufferReadRef AudioInput = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InAudio), InParams.OperatorSettings);
206 Объявляет — FTriggerReadRef GrainSpawnTrigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InGrainSpawnTrigger), InParams.OperatorSettings);
207 Объявляет — FFloatReadRef GrainDelay = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainDelay), InParams.OperatorSettings);
208 Объявляет — FFloatReadRef GrainDelayDelta = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainDelayDelta), InParams.OperatorSettings);
209 Объявляет — FFloatReadRef GrainDuration = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainDuration), InParams.OperatorSettings);
210 Объявляет — FFloatReadRef GrainDurationDelta = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainDurationDelta), InParams.OperatorSettings);
211 Объявляет — FFloatReadRef GrainPitchShift = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainPitchShift), InParams.OperatorSettings);
212 Объявляет — FFloatReadRef GrainPitchShiftDelta = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainPitchShiftDelta), InParams.OperatorSettings);
213 Объявляет — FGrainDelayEnvelopeReadRef GrainDelayEnvelope = InputData.GetOrCreateDefaultDataReadReference<FEnumGrainDelayEnvelope>(METASOUND_GET_PARAM_NAME(InGrainDelayEnvelope), InParams.OperatorSettings);
214 Объявляет — FInt32ReadRef GrainMaxCount = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InGrainMaxCount), InParams.OperatorSettings);
215 Объявляет — FFloatReadRef GrainDelayFeedbackAmount = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InGrainDelayFeedbackAmount), InParams.OperatorSettings);
216 Объявляет — FTime GrainMaxDelayTimeSeconds = InputData.GetOrCreateDefaultValue<FTime>(METASOUND_GET_PARAM_NAME(InGrainMaxDelayTimeSeconds), InParams.OperatorSettings);
218 Возвращает MakeUnique<FGrainDelayOperator>(InParams.OperatorSettings, AudioInput, GrainSpawnTrigger, GrainDelay, GrainDelayDelta, GrainDuration, GrainDurationDelta, GrainPitchShift, GrainPitchShiftDelta, GrainDelayEnvelope, GrainMaxCount, GrainDelayFeedbackAmount, GrainMaxDelayTimeSeconds.GetSeconds())
```

<a id="sym-691877"></a>

## Metasound::FGrainDelayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 233 · function

```
void Metasound::FGrainDelayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 233–249

```
235 Объявляет — using namespace GrainDelay;
237 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InAudio), AudioInput)
238 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainSpawnTrigger), GrainSpawnTrigger)
239 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainDelay), GrainDelay)
240 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainDelayDelta), GrainDelayDelta)
241 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainDuration), GrainDuration)
242 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainDurationDelta), GrainDurationDelta)
243 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainPitchShift), GrainPitchShift)
244 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainPitchShiftDelta), GrainPitchShiftDelta)
245 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainDelayEnvelope), GrainDelayEnvelope)
246 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainMaxCount), GrainMaxCount)
247 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InGrainDelayFeedbackAmount), GrainDelayFeedbackAmount)
248 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(InGrainMaxDelayTimeSeconds), FTime::FromSeconds(GrainMaxDelayTimeSeconds))
```

<a id="sym-691878"></a>

## Metasound::FGrainDelayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 251 · function

```
void Metasound::FGrainDelayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 251–256

```
253 Объявляет — using namespace GrainDelay;
255 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutAudio), AudioOutput)
```

<a id="sym-691879"></a>

## Metasound::FGrainDelayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 258 · function

```
void Metasound::FGrainDelayOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 258–269

```
260 Вызывает AudioOutput->Zero()
262 Вызывает GrainDelayProcessor.Reset()
263 Записывает в PreviousGrainDelayMsec значение GrainDelayProcessor.GetGrainDelayClamped(*GrainDelay)
264 Записывает в PreviousGrainEnvelopeType значение *GrainDelayEnvelope
265 Записывает в PreviousPitchShift значение GrainDelayProcessor.GetGrainPitchShiftClamped(*GrainPitchShift)
267 Вызывает GrainDelayProcessor.SetGrainEnvelope(*GrainDelayEnvelope)
268 Вызывает GrainDelayProcessor.SetGrainBasePitchShiftRatio(GrainDelayProcessor.GetGrainPitchShiftFrameRatio(PreviousPitchShift))
```

<a id="sym-691880"></a>

## Metasound::FGrainDelayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundGrainDelayNode.cpp, строка 271 · function

```
void Metasound::FGrainDelayOperator::Execute()
```

AST · строки 271–353

```
274 Объявляет — int32 SpawnTrigIndex = 0;
275 Объявляет — int32 NextSpawnFrame = 0;
276 Объявляет — const int32 NumSpawnTriggers = GrainSpawnTrigger->NumTriggeredInBlock();
278 Объявляет — int32 CurrAudioFrame = 0;
279 Объявляет — int32 NextAudioFrame = 0;
280 Объявляет — const int32 LastAudioFrame = OperatorSettings.GetNumFramesPerBlock() - 1;
281 Объявляет — const int32 NoTrigger = OperatorSettings.GetNumFramesPerBlock() << 1;
283 Вызывает GrainDelayProcessor.SetMaxGrains(FMath::Clamp(*GrainMaxCount, 1, 1000))
286 Если (PreviousGrainEnvelopeType != *GrainDelayEnvelope)
288   Записывает в PreviousGrainEnvelopeType значение *GrainDelayEnvelope
289   Вызывает GrainDelayProcessor.SetGrainEnvelope(PreviousGrainEnvelopeType)
293 Объявляет — const float CurrentPitchShiftClamped = GrainDelayProcessor.GetGrainPitchShiftClamped(*GrainPitchShift);
294 Если (!FMath::IsNearlyEqual(PreviousPitchShift, CurrentPitchShiftClamped))
296   Записывает в PreviousPitchShift значение CurrentPitchShiftClamped
297   Вызывает GrainDelayProcessor.SetGrainBasePitchShiftRatio(GrainDelayProcessor.GetGrainPitchShiftFrameRatio(PreviousPitchShift))
300 Объявляет — const float CurrentDelayLengthMsec = GrainDelayProcessor.GetGrainDelayClamped(*GrainDelay);
301 Если (!FMath::IsNearlyEqual(CurrentDelayLengthMsec, PreviousGrainDelayMsec))
303   Записывает в PreviousGrainDelayMsec значение CurrentDelayLengthMsec
306 Объявляет — const float GrainDelayFeedbackAmountClamped = FMath::Clamp(*GrainDelayFeedbackAmount, 0.0f, 1.0f);
307 Вызывает GrainDelayProcessor.SetFeedbackAmount(GrainDelayFeedbackAmountClamped)
309 Объявляет — const float NewDurationSeconds = GrainDelayProcessor.GetGrainDurationClamped(*GrainDuration + FMath::RandRange(-0.5f * *GrainDurationDelta, 0.5f * *GrainDurationDelta));
311 Объявляет — const float NewDelay = GrainDelayProcessor.GetGrainDelayClamped(CurrentDelayLengthMsec + FMath::RandRange(-0.5f * *GrainDelayDelta, 0.5f * *GrainDelayDelta));
313 Объявляет — const float ClampedPitchShiftDelta = GrainDelayProcessor.GetGrainPitchShiftClamped(*GrainPitchShift + FMath::RandRange(-0.5f * *GrainPitchShiftDelta, 0.5f * *GrainPitchShiftDelta));
314 Объявляет — const float NewPitchShiftRatioOffset = GrainDelayProcessor.GetGrainPitchShiftFrameRatio(ClampedPitchShiftDelta);
317 Цикл с условием — while (NextAudioFrame < LastAudioFrame)
319   Если (SpawnTrigIndex < NumSpawnTriggers)
321     Записывает в NextSpawnFrame значение (*GrainSpawnTrigger)[SpawnTrigIndex]
323   Иначе
325     Записывает в NextSpawnFrame значение NoTrigger
328   Записывает в NextAudioFrame значение FMath::Min(NextSpawnFrame, LastAudioFrame)
331   Если (NextAudioFrame == NoTrigger)
333     Записывает в NextAudioFrame значение OperatorSettings.GetNumFramesPerBlock()
337   Цикл с условием — while (CurrAudioFrame != NextAudioFrame)
339     Вызывает GrainDelayProcessor.SynthesizeAudio(CurrAudioFrame, NextAudioFrame, AudioInput->GetData(), AudioOutput->GetData())
341     Записывает в CurrAudioFrame значение NextAudioFrame
345   Если (CurrAudioFrame == NextSpawnFrame)
347     Операция — ++SpawnTrigIndex
350     Вызывает GrainDelayProcessor.SpawnGrain(NewDelay, NewDurationSeconds, NewPitchShiftRatioOffset)
```

<a id="sym-691881"></a>

## Metasound::FITDPannerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 39 · prototype

```
const FNodeClassMetadata & Metasound::FITDPannerOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691897)

<a id="sym-691882"></a>

## Metasound::FITDPannerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 40 · prototype

```
const FVertexInterface & Metasound::FITDPannerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691896)

<a id="sym-691883"></a>

## Metasound::FITDPannerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 41 · prototype

```
TUniquePtr<IOperator> Metasound::FITDPannerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691899)

<a id="sym-691884"></a>

## Metasound::FITDPannerOperator::FITDPannerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 43 · prototype

```
Metasound::FITDPannerOperator::FITDPannerOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InPanningAngle,const FFloatReadRef & InDistanceFactor,const FFloatReadRef & InHeadWidth)
```

[Разбор связанной реализации](symbols-0692.md#sym-691890)

<a id="sym-691885"></a>

## Metasound::FITDPannerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 49 · prototype

```
void Metasound::FITDPannerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691891)

<a id="sym-691886"></a>

## Metasound::FITDPannerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 50 · prototype

```
void Metasound::FITDPannerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691892)

<a id="sym-691887"></a>

## Metasound::FITDPannerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 51 · prototype

```
void Metasound::FITDPannerOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691894)

<a id="sym-691888"></a>

## Metasound::FITDPannerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 52 · prototype

```
void Metasound::FITDPannerOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691895)

<a id="sym-691889"></a>

## Metasound::FITDPannerOperator::UpdateParams

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 55 · prototype

```
void Metasound::FITDPannerOperator::UpdateParams(bool bIsInit)
```

[Разбор связанной реализации](symbols-0692.md#sym-691893)

<a id="sym-691890"></a>

## Metasound::FITDPannerOperator::FITDPannerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 82 · function

```
Metasound::FITDPannerOperator::FITDPannerOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InPanningAngle,const FFloatReadRef & InDistanceFactor,const FFloatReadRef & InHeadWidth)
```

AST · строки 82–109

```
87 Инициализирует — : AudioInput(InAudioInput) , PanningAngle(InPanningAngle) , DistanceFactor(InDistanceFactor) , HeadWidth(InHeadWidth) , AudioLeftOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , AudioRightOutput(FAudioBufferWriteRef::CreateNew(InSettings))
94 Вызывает LeftDelay.Init(InSettings.GetSampleRate(), 0.5f)
95 Вызывает RightDelay.Init(InSettings.GetSampleRate(), 0.5f)
97 Объявляет — const float EaseFactor = Audio::FExponentialEase::GetFactorForTau(0.1f, InSettings.GetSampleRate());
98 Вызывает LeftDelay.SetEaseFactor(EaseFactor)
99 Вызывает RightDelay.SetEaseFactor(EaseFactor)
101 Записывает в CurrAngle значение FMath::Clamp(*PanningAngle, 0.0f, 360.0f)
102 Записывает в CurrDistanceFactor значение FMath::Clamp(*DistanceFactor, 0.0f, 1.0f)
103 Записывает в CurrHeadWidth значение FMath::Max(*InHeadWidth, 0.0f)
105 Вызывает UpdateParams(true)
107 Записывает в PrevLeftGain значение CurrLeftGain
108 Записывает в PrevRightGain значение CurrRightGain
```

<a id="sym-691891"></a>

## Metasound::FITDPannerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 111 · function

```
void Metasound::FITDPannerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 111–119

```
113 Объявляет — using namespace ITDPannerVertexNames;
115 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
116 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPanAngle), PanningAngle)
117 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDistanceFactor), DistanceFactor)
118 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputHeadWidth), HeadWidth)
```

<a id="sym-691892"></a>

## Metasound::FITDPannerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 121 · function

```
void Metasound::FITDPannerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 121–127

```
123 Объявляет — using namespace ITDPannerVertexNames;
125 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioLeft), AudioLeftOutput)
126 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioRight), AudioRightOutput)
```

<a id="sym-691893"></a>

## Metasound::FITDPannerOperator::UpdateParams

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 129 · function

```
void Metasound::FITDPannerOperator::UpdateParams(bool bIsInit)
```

AST · строки 129–173

```
133 Объявляет — const float CurrRadians = (CurrAngle / 360.0f) * 2.0f * PI;
134 Вызывает FMath::SinCos(&CurrY, &CurrX, CurrRadians)
138 Объявляет — const float HeadRadiusMeters = 0.005f * CurrHeadWidth;
141 Объявляет — const float Fraction = (CurrX + 1.0f) * 0.5f;
144 Объявляет — float PanLeft;
145 Объявляет — float PanRight;
146 Вызывает FMath::SinCos(&PanRight, &PanLeft, 0.5f * PI * Fraction)
149 Записывает в CurrLeftGain значение FMath::Lerp(PanLeft, 0.5f, CurrDistanceFactor)
150 Записывает в CurrRightGain значение FMath::Lerp(PanRight, 0.5f, CurrDistanceFactor)
156 Объявляет — const float DistToLeftEar = FMath::Sqrt((CurrY * CurrY) + FMath::Square(HeadRadiusMeters + CurrX));
157 Объявляет — const float DistToRightEar = FMath::Sqrt((CurrY * CurrY) + FMath::Square(HeadRadiusMeters - CurrX));
160 Объявляет — constexpr float SpeedOfSound = 343.0f;
161 Объявляет — const float DeltaTimeSeconds = (DistToLeftEar - DistToRightEar) / SpeedOfSound;
163 Если (DeltaTimeSeconds > 0.0f)
165   Вызывает LeftDelay.SetEasedDelayMsec(1000.0f * DeltaTimeSeconds, bIsInit)
166   Вызывает RightDelay.SetEasedDelayMsec(0.0f, bIsInit)
168 Иначе
170   Вызывает LeftDelay.SetEasedDelayMsec(0.0f, bIsInit)
171   Вызывает RightDelay.SetEasedDelayMsec(-1000.0f * DeltaTimeSeconds, bIsInit)
```

<a id="sym-691894"></a>

## Metasound::FITDPannerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 176 · function

```
void Metasound::FITDPannerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 176–192

```
178 Вызывает AudioLeftOutput->Zero()
179 Вызывает AudioRightOutput->Zero()
181 Вызывает LeftDelay.Reset()
182 Вызывает RightDelay.Reset()
184 Записывает в CurrAngle значение FMath::Clamp(*PanningAngle, 0.0f, 360.0f)
185 Записывает в CurrDistanceFactor значение FMath::Clamp(*DistanceFactor, 0.0f, 1.0f)
186 Записывает в CurrHeadWidth значение FMath::Max(*HeadWidth, 0.0f)
188 Вызывает UpdateParams(true)
190 Записывает в PrevLeftGain значение CurrLeftGain
191 Записывает в PrevRightGain значение CurrRightGain
```

<a id="sym-691895"></a>

## Metasound::FITDPannerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 194 · function

```
void Metasound::FITDPannerOperator::Execute()
```

AST · строки 194–239

```
196 Объявляет — float NewHeadWidth = FMath::Max(*HeadWidth, 0.0f);
197 Объявляет — float NewAngle = FMath::Clamp(*PanningAngle, 0.0f, 360.0f);
198 Объявляет — float NewDistanceFactor = FMath::Clamp(*DistanceFactor, 0.0f, 1.0f);
200 Если (!FMath::IsNearlyEqual(NewAngle, CurrHeadWidth) || !FMath::IsNearlyEqual(NewDistanceFactor, CurrAngle) || !FMath::IsNearlyEqual(NewHeadWidth, CurrDistanceFactor))
204   Записывает в CurrHeadWidth значение NewHeadWidth
205   Записывает в CurrAngle значение NewAngle
206   Записывает в CurrDistanceFactor значение NewDistanceFactor
208   Вызывает UpdateParams(false)
211 Объявляет — const float* InputBufferPtr = AudioInput->GetData();
212 Объявляет — int32 InputSampleCount = AudioInput->Num();
213 Объявляет — float* OutputLeftBufferPtr = AudioLeftOutput->GetData();
214 Объявляет — float* OutputRightBufferPtr = AudioRightOutput->GetData();
215 Объявляет — TArrayView<float> OutputLeftBufferView(AudioLeftOutput->GetData(), InputSampleCount);
216 Объявляет — TArrayView<float> OutputRightBufferView(AudioRightOutput->GetData(), InputSampleCount);
219 Цикл — for (int32 i = 0; i < InputSampleCount; ++i)
221   Записывает в OutputLeftBufferPtr[i] значение LeftDelay.ProcessAudioSample(InputBufferPtr[i])
222   Записывает в OutputRightBufferPtr[i] значение RightDelay.ProcessAudioSample(InputBufferPtr[i])
226 Если (FMath::IsNearlyEqual(PrevLeftGain, CurrLeftDelay))
228   Вызывает Audio::ArrayMultiplyByConstantInPlace(OutputLeftBufferView, PrevLeftGain)
229   Вызывает Audio::ArrayMultiplyByConstantInPlace(OutputRightBufferView, PrevRightGain)
231 Иначе
233   Вызывает Audio::ArrayFade(OutputLeftBufferView, PrevLeftGain, CurrLeftGain)
234   Вызывает Audio::ArrayFade(OutputRightBufferView, PrevRightGain, CurrRightGain)
236   Записывает в PrevLeftGain значение CurrLeftGain
237   Записывает в PrevRightGain значение CurrRightGain
```

<a id="sym-691896"></a>

## Metasound::FITDPannerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 241 · function

```
const FVertexInterface & Metasound::FITDPannerOperator::GetVertexInterface()
```

Границы Ctags · строки 241–259

```
243 Объявляет — using namespace ITDPannerVertexNames;
245 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPanAngle), 90.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDistanceFactor), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputHeadWidth), 34.0f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioRight)) ) );
258 Возвращает Interface
```

<a id="sym-691897"></a>

## Metasound::FITDPannerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 261 · function

```
const FNodeClassMetadata & Metasound::FITDPannerOperator::GetNodeInfo()
```

Границы Ctags · строки 261–282

```
263 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("ITD Panner"), TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_ITDPannerDisplayName", "ITD Panner"); Info.Description = METASOUND_LOCTEXT("Metasound_ITDPannerNodeDescription", "Pans an input audio signal using an inter-aural time delay method."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Spatialization); Info.Keywords = { METASOUND_LOCTEXT("ITDBinauralKeyword", "Binaural"), METASOUND_LOCTEXT("ITDInterauralKeyword", "Interaural Time Delay")}; return Info; };
279 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
281 Возвращает Info
```

<a id="sym-691898"></a>

## Metasound::FITDPannerOperator::GetNodeInfo::__anon6c525d070102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 264 · function

```
FNodeClassMetadata Metasound::FITDPannerOperator::GetNodeInfo::__anon6c525d070102()
```

Лямбда AST · строки 264–277

```
263 Захват лямбды — []
265 Объявляет — FNodeClassMetadata Info;
266 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("ITD Panner"), TEXT("") }
267 Записывает в Info.MajorVersion значение 1
268 Записывает в Info.MinorVersion значение 0
269 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_ITDPannerDisplayName", "ITD Panner")
270 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_ITDPannerNodeDescription", "Pans an input audio signal using an inter-aural time delay method.")
271 Записывает в Info.Author значение PluginAuthor
272 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
273 Записывает в Info.DefaultInterface значение GetVertexInterface()
274 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Spatialization)
275 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("ITDBinauralKeyword", "Binaural"), METASOUND_LOCTEXT("ITDInterauralKeyword", "Interaural Time Delay")}
276 Возвращает Info
```

<a id="sym-691899"></a>

## Metasound::FITDPannerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundITDPannerNode.cpp, строка 284 · function

```
TUniquePtr<IOperator> Metasound::FITDPannerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 284–297

```
287 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
289 Объявляет — using namespace ITDPannerVertexNames;
291 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
292 Объявляет — FFloatReadRef PanningAngle = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputPanAngle), InParams.OperatorSettings);
293 Объявляет — FFloatReadRef DistanceFactor = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDistanceFactor), InParams.OperatorSettings);
294 Объявляет — FFloatReadRef HeadWidth = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputHeadWidth), InParams.OperatorSettings);
296 Возвращает MakeUnique<FITDPannerOperator>(InParams.OperatorSettings, AudioIn, PanningAngle, DistanceFactor, HeadWidth)
```

<a id="sym-691900"></a>

## Metasound::FInterpToOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 32 · prototype

```
const FNodeClassMetadata & Metasound::FInterpToOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691914)

<a id="sym-691901"></a>

## Metasound::FInterpToOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 33 · prototype

```
const FVertexInterface & Metasound::FInterpToOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691913)

<a id="sym-691902"></a>

## Metasound::FInterpToOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 34 · prototype

```
TUniquePtr<IOperator> Metasound::FInterpToOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691916)

<a id="sym-691903"></a>

## Metasound::FInterpToOperator::FInterpToOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 36 · prototype

```
Metasound::FInterpToOperator::FInterpToOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InTargetValue,const FTimeReadRef & InInterpTime)
```

[Разбор связанной реализации](symbols-0692.md#sym-691908)

<a id="sym-691904"></a>

## Metasound::FInterpToOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 38 · prototype

```
void Metasound::FInterpToOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691909)

<a id="sym-691905"></a>

## Metasound::FInterpToOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 39 · prototype

```
void Metasound::FInterpToOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691910)

<a id="sym-691906"></a>

## Metasound::FInterpToOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 40 · prototype

```
void Metasound::FInterpToOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691911)

<a id="sym-691907"></a>

## Metasound::FInterpToOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 41 · prototype

```
void Metasound::FInterpToOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691912)

<a id="sym-691908"></a>

## Metasound::FInterpToOperator::FInterpToOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 63 · function

```
Metasound::FInterpToOperator::FInterpToOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InTargetValue,const FTimeReadRef & InInterpTime)
```

AST · строки 63–69

```
64 Инициализирует — : TargetValue(InTargetValue) , InterpTime(InInterpTime) , ValueOutput(FFloatWriteRef::CreateNew(*TargetValue))
68 Вызывает Reset(InParams)
```

<a id="sym-691909"></a>

## Metasound::FInterpToOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 71 · function

```
void Metasound::FInterpToOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 71–77

```
73 Объявляет — using namespace InterpToVertexNames;
75 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamTarget), TargetValue)
76 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamInterpTime), InterpTime)
```

<a id="sym-691910"></a>

## Metasound::FInterpToOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 79 · function

```
void Metasound::FInterpToOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 79–84

```
81 Объявляет — using namespace InterpToVertexNames;
83 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParamValue), ValueOutput)
```

<a id="sym-691911"></a>

## Metasound::FInterpToOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 86 · function

```
void Metasound::FInterpToOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 86–98

```
89 Вызывает VolumeFader.SetVolume(*TargetValue)
91 Объявляет — float BlockRate = InParams.OperatorSettings.GetActualBlockRate();
92 Записывает в BlockTimeDelta значение 1.0f / BlockRate
94 Записывает в PreviousTargetValue значение *TargetValue
96 Записывает в *ValueOutput значение *TargetValue
```

<a id="sym-691912"></a>

## Metasound::FInterpToOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 100 · function

```
void Metasound::FInterpToOperator::Execute()
```

AST · строки 100–119

```
103 Если (!FMath::IsNearlyEqual(PreviousTargetValue, *TargetValue))
105   Записывает в PreviousTargetValue значение *TargetValue
107   Объявляет — float FadeSeconds = (float)InterpTime->GetSeconds();
108   Вызывает VolumeFader.StartFade(*TargetValue, FadeSeconds, Audio::EFaderCurve::Linear)
112 Если (VolumeFader.IsFading())
114   Вызывает VolumeFader.Update(BlockTimeDelta)
118 Записывает в *ValueOutput значение VolumeFader.GetVolume()
```

<a id="sym-691913"></a>

## Metasound::FInterpToOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 121 · function

```
const FVertexInterface & Metasound::FInterpToOperator::GetVertexInterface()
```

Границы Ctags · строки 121–136

```
123 Объявляет — using namespace InterpToVertexNames;
125 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamInterpTime), 0.1f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamTarget), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParamValue)) ) );
135 Возвращает Interface
```

<a id="sym-691914"></a>

## Metasound::FInterpToOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 138 · function

```
const FNodeClassMetadata & Metasound::FInterpToOperator::GetNodeInfo()
```

Границы Ctags · строки 138–160

```
140 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("InterpTo"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_InterpDisplayName", "InterpTo"); Info.Description = METASOUND_LOCTEXT("Metasound_InterpNodeDescription", "Interpolates between the current value and a target value over the specified time."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.CategoryHierarchy = { NodeCategories::Math }; Info.DefaultInterface = GetVertexInterface(); Info.Keywords.Add(METASOUND_LOCTEXT("LerpKeyword", "Lerp")); return Info; };
157 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
159 Возвращает Info
```

<a id="sym-691915"></a>

## Metasound::FInterpToOperator::GetNodeInfo::__anon94ada4d70102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 141 · function

```
FNodeClassMetadata Metasound::FInterpToOperator::GetNodeInfo::__anon94ada4d70102()
```

Лямбда AST · строки 141–155

```
140 Захват лямбды — []
142 Объявляет — FNodeClassMetadata Info;
143 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("InterpTo"), StandardNodes::AudioVariant }
144 Записывает в Info.MajorVersion значение 1
145 Записывает в Info.MinorVersion значение 0
146 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_InterpDisplayName", "InterpTo")
147 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_InterpNodeDescription", "Interpolates between the current value and a target value over the specified time.")
148 Записывает в Info.Author значение PluginAuthor
149 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
150 Записывает в Info.CategoryHierarchy значение { NodeCategories::Math }
151 Записывает в Info.DefaultInterface значение GetVertexInterface()
152 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("LerpKeyword", "Lerp"))
154 Возвращает Info
```

<a id="sym-691916"></a>

## Metasound::FInterpToOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundInterpToNode.cpp, строка 162 · function

```
TUniquePtr<IOperator> Metasound::FInterpToOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 162–172

```
164 Объявляет — using namespace InterpToVertexNames;
166 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
168 Объявляет — FFloatReadRef TargetValue = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InParamTarget), InParams.OperatorSettings);
169 Объявляет — FTimeReadRef InterpTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InParamInterpTime), InParams.OperatorSettings);
171 Возвращает MakeUnique<FInterpToOperator>(InParams, TargetValue, InterpTime)
```

<a id="sym-691917"></a>

## Metasound::FLimiterOperator::FLimiterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 55 · function

```
Metasound::FLimiterOperator::FLimiterOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InAudio,const FFloatReadRef & InGainDb,const FFloatReadRef & InThresholdDb,const FTimeReadRef & InReleaseTime,const FKneeModeReadRef & InKneeMode)
```

AST · строки 55–73

```
61 Инициализирует — : AudioInput(InAudio) , InGainDbInput(InGainDb) , ThresholdDbInput(InThresholdDb) , ReleaseTimeInput(InReleaseTime) , KneeModeInput(InKneeMode) , AudioOutput(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , Limiter() , PrevInGainDb(*InGainDb) , PrevThresholdDb(*InThresholdDb) , PrevReleaseTime(FMath::Max(FTime::ToMilliseconds(*InReleaseTime), 0.0))
72 Вызывает Reset(InParams)
```

<a id="sym-691918"></a>

## Metasound::FLimiterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 75 · function

```
const FNodeClassMetadata & Metasound::FLimiterOperator::GetNodeInfo()
```

Границы Ctags · строки 75–101

```
77 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName{StandardNodes::Namespace, TEXT("Limiter"), StandardNodes::AudioVariant}, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("LimiterDisplayName", "Limiter"), METASOUND_LOCTEXT("LimiterDesc", "Prevents a signal from going above a given threshold."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, {NodeCategories::Dynamics}, {}, FNodeDisplayStyle{} }; return Metadata; };
99 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
100 Возвращает Metadata
```

<a id="sym-691919"></a>

## Metasound::FLimiterOperator::GetNodeInfo::__anon587c73980102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 78 · function

```
FNodeClassMetadata Metasound::FLimiterOperator::GetNodeInfo::__anon587c73980102()
```

Лямбда AST · строки 78–97

```
77 Захват лямбды — []
79 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
81 Объявляет — FNodeClassMetadata Metadata { FNodeClassName{StandardNodes::Namespace, TEXT("Limiter"), StandardNodes::AudioVariant}, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("LimiterDisplayName", "Limiter"), METASOUND_LOCTEXT("LimiterDesc", "Prevents a signal from going above a given threshold."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, {NodeCategories::Dynamics}, {}, FNodeDisplayStyle{} };
96 Возвращает Metadata
```

<a id="sym-691920"></a>

## Metasound::FLimiterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 103 · function

```
const FVertexInterface & Metasound::FLimiterOperator::DeclareVertexInterface()
```

Границы Ctags · строки 103–121

```
105 Объявляет — using namespace LimiterVertexNames;
107 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInGainDb), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputThresholdDb), 0.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReleaseTime), 0.1f), TInputDataVertex<FEnumKneeMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputKneeMode), (int32)EKneeMode::Hard) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
120 Возвращает Interface
```

<a id="sym-691921"></a>

## Metasound::FLimiterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 123 · function

```
void Metasound::FLimiterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 123–132

```
125 Объявляет — using namespace LimiterVertexNames;
127 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
128 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInGainDb), InGainDbInput)
129 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputThresholdDb), ThresholdDbInput)
130 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReleaseTime), ReleaseTimeInput)
131 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputKneeMode), KneeModeInput)
```

<a id="sym-691922"></a>

## Metasound::FLimiterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 134 · function

```
void Metasound::FLimiterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 134–139

```
136 Объявляет — using namespace LimiterVertexNames;
138 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
```

<a id="sym-691923"></a>

## Metasound::FLimiterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 141 · function

```
TUniquePtr<IOperator> Metasound::FLimiterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 141–154

```
143 Объявляет — using namespace LimiterVertexNames;
145 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
147 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
148 Объявляет — FFloatReadRef InGainDbIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputInGainDb), InParams.OperatorSettings);
149 Объявляет — FFloatReadRef ThresholdDbIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputThresholdDb), InParams.OperatorSettings);
150 Объявляет — FTimeReadRef ReleaseTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputReleaseTime), InParams.OperatorSettings);
151 Объявляет — FKneeModeReadRef KneeModeIn = InputData.GetOrCreateDefaultDataReadReference<FEnumKneeMode>(METASOUND_GET_PARAM_NAME(InputKneeMode), InParams.OperatorSettings);
153 Возвращает MakeUnique<FLimiterOperator>(InParams, AudioIn, InGainDbIn, ThresholdDbIn, ReleaseTimeIn, KneeModeIn)
```

<a id="sym-691924"></a>

## Metasound::FLimiterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 156 · function

```
void Metasound::FLimiterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 156–186

```
158 Вызывает AudioOutput->Zero()
160 Объявляет — const float ClampedInGainDb = FMath::Min(*InGainDbInput, MaxInputGain);
161 Объявляет — const float ClampedReleaseTime = FMath::Max(FTime::ToMilliseconds(*ReleaseTimeInput), 0.0);
163 Вызывает Limiter.Init(InParams.OperatorSettings.GetSampleRate(), 1)
164 Вызывает Limiter.SetProcessingMode(Audio::EDynamicsProcessingMode::Limiter)
165 Вызывает Limiter.SetInputGain(ClampedInGainDb)
166 Вызывает Limiter.SetThreshold(*ThresholdDbInput)
167 Вызывает Limiter.SetAttackTime(0.0f)
168 Вызывает Limiter.SetReleaseTime(ClampedReleaseTime)
169 Вызывает Limiter.SetPeakMode(Audio::EPeakMode::Peak)
171 Выбор ветви — switch (*KneeModeInput)
173   Ветка default
174   Ветка EKneeMode::Hard
175     Вызывает Limiter.SetKneeBandwidth(HardKneeBandwitdh)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка EKneeMode::Soft
178     Вызывает Limiter.SetKneeBandwidth(SoftKneeBandwitdh)
179     Выходит из ближайшего цикла или switch — break;
182 Записывает в PrevInGainDb значение ClampedInGainDb
183 Записывает в PrevReleaseTime значение ClampedReleaseTime
184 Записывает в PrevThresholdDb значение *ThresholdDbInput
185 Записывает в PrevKneeMode значение *KneeModeInput
```

<a id="sym-691925"></a>

## Metasound::FLimiterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLimiterNode.cpp, строка 188 · function

```
void Metasound::FLimiterOperator::Execute()
```

AST · строки 188–227

```
191 Объявляет — float ClampedInGainDb = FMath::Min(*InGainDbInput, MaxInputGain);
192 Если (!FMath::IsNearlyEqual(ClampedInGainDb, PrevInGainDb))
194   Вызывает Limiter.SetInputGain(ClampedInGainDb)
195   Записывает в PrevInGainDb значение ClampedInGainDb
198 Если (!FMath::IsNearlyEqual(*ThresholdDbInput, PrevThresholdDb))
200   Вызывает Limiter.SetThreshold(*ThresholdDbInput)
201   Записывает в PrevThresholdDb значение *ThresholdDbInput
204 Объявляет — double CurrRelease = FMath::Max(FTime::ToMilliseconds(*ReleaseTimeInput), 0.0f);
205 Если (!FMath::IsNearlyEqual(CurrRelease, PrevReleaseTime))
207   Вызывает Limiter.SetReleaseTime(CurrRelease)
208   Записывает в PrevReleaseTime значение CurrRelease
211 Если (PrevKneeMode != *KneeModeInput)
213   Выбор ветви — switch (*KneeModeInput)
215     Ветка default
216     Ветка EKneeMode::Hard
217       Вызывает Limiter.SetKneeBandwidth(HardKneeBandwitdh)
218       Выходит из ближайшего цикла или switch — break;
219     Ветка EKneeMode::Soft
220       Вызывает Limiter.SetKneeBandwidth(SoftKneeBandwitdh)
221       Выходит из ближайшего цикла или switch — break;
223   Записывает в PrevKneeMode значение *KneeModeInput
226 Вызывает Limiter.ProcessAudio(AudioInput->GetData(), AudioInput->Num(), AudioOutput->GetData())
```

<a id="sym-691926"></a>

## Metasound::FLinearGainToDecibelsOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 28 · prototype

```
const FNodeClassMetadata & Metasound::FLinearGainToDecibelsOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691940)

<a id="sym-691927"></a>

## Metasound::FLinearGainToDecibelsOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 29 · prototype

```
const FVertexInterface & Metasound::FLinearGainToDecibelsOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691939)

<a id="sym-691928"></a>

## Metasound::FLinearGainToDecibelsOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 30 · prototype

```
TUniquePtr<IOperator> Metasound::FLinearGainToDecibelsOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691942)

<a id="sym-691929"></a>

## Metasound::FLinearGainToDecibelsOperator::FLinearGainToDecibelsOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 32 · prototype

```
Metasound::FLinearGainToDecibelsOperator::FLinearGainToDecibelsOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InLinearGain)
```

[Разбор связанной реализации](symbols-0692.md#sym-691934)

<a id="sym-691930"></a>

## Metasound::FLinearGainToDecibelsOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 34 · prototype

```
void Metasound::FLinearGainToDecibelsOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691935)

<a id="sym-691931"></a>

## Metasound::FLinearGainToDecibelsOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 35 · prototype

```
void Metasound::FLinearGainToDecibelsOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691936)

<a id="sym-691932"></a>

## Metasound::FLinearGainToDecibelsOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 36 · prototype

```
void Metasound::FLinearGainToDecibelsOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691937)

<a id="sym-691933"></a>

## Metasound::FLinearGainToDecibelsOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 37 · prototype

```
void Metasound::FLinearGainToDecibelsOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691938)

<a id="sym-691934"></a>

## Metasound::FLinearGainToDecibelsOperator::FLinearGainToDecibelsOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 47 · function

```
Metasound::FLinearGainToDecibelsOperator::FLinearGainToDecibelsOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InLinearGain)
```

AST · строки 47–52

```
48 Инициализирует — : LinearGainInput(InLinearGain) , DecibelOutput(FFloatWriteRef::CreateNew(0))
51 Вызывает Reset(InParams)
```

<a id="sym-691935"></a>

## Metasound::FLinearGainToDecibelsOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 54 · function

```
void Metasound::FLinearGainToDecibelsOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 54–59

```
56 Объявляет — using namespace LinearGainToDecibelsVertexNames;
58 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLinearGain), LinearGainInput)
```

<a id="sym-691936"></a>

## Metasound::FLinearGainToDecibelsOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 61 · function

```
void Metasound::FLinearGainToDecibelsOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 61–66

```
63 Объявляет — using namespace LinearGainToDecibelsVertexNames;
65 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputDecibels), DecibelOutput)
```

<a id="sym-691937"></a>

## Metasound::FLinearGainToDecibelsOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 68 · function

```
void Metasound::FLinearGainToDecibelsOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Execute()
```

<a id="sym-691938"></a>

## Metasound::FLinearGainToDecibelsOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 73 · function

```
void Metasound::FLinearGainToDecibelsOperator::Execute()
```

AST · строки 73–81

```
76 Объявляет — const float ClampedInput = FMath::Max(*LinearGainInput, TNumericLimits<float>::Min());
78 Объявляет — const float UnclampedDBOutput = Audio::ConvertToDecibels(ClampedInput, TNumericLimits<float>::Min());
80 Записывает в *DecibelOutput значение FMath::Max(UnclampedDBOutput, -240.0f)
```

<a id="sym-691939"></a>

## Metasound::FLinearGainToDecibelsOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 83 · function

```
const FVertexInterface & Metasound::FLinearGainToDecibelsOperator::GetVertexInterface()
```

Границы Ctags · строки 83–97

```
85 Объявляет — using namespace LinearGainToDecibelsVertexNames;
87 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLinearGain), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputDecibels)) ) );
96 Возвращает Interface
```

<a id="sym-691940"></a>

## Metasound::FLinearGainToDecibelsOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 99 · function

```
const FNodeClassMetadata & Metasound::FLinearGainToDecibelsOperator::GetNodeInfo()
```

Границы Ctags · строки 99–125

```
101 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<float>(); const FName OperatorName = TEXT("Linear Gain to Decibels"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_LinearGainToDecibelsName", "Linear Gain to Decibels"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_LinearGainToDecibelsDescription", "Converts a linear gain value to a logarithmic (dB) gain value."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Dynamics); return Info; };
122 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
124 Возвращает Info
```

<a id="sym-691941"></a>

## Metasound::FLinearGainToDecibelsOperator::GetNodeInfo::__anonc21b91f40102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 102 · function

```
FNodeClassMetadata Metasound::FLinearGainToDecibelsOperator::GetNodeInfo::__anonc21b91f40102()
```

Лямбда AST · строки 102–120

```
101 Захват лямбды — []
103 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<float>();
104 Объявляет — const FName OperatorName = TEXT("Linear Gain to Decibels");
105 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_LinearGainToDecibelsName", "Linear Gain to Decibels");
106 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_LinearGainToDecibelsDescription", "Converts a linear gain value to a logarithmic (dB) gain value.");
108 Объявляет — FNodeClassMetadata Info;
109 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, DataTypeName }
110 Записывает в Info.MajorVersion значение 1
111 Записывает в Info.MinorVersion значение 0
112 Записывает в Info.DisplayName значение NodeDisplayName
113 Записывает в Info.Description значение NodeDescription
114 Записывает в Info.Author значение PluginAuthor
115 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
116 Записывает в Info.DefaultInterface значение GetVertexInterface()
117 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Dynamics)
119 Возвращает Info
```

<a id="sym-691942"></a>

## Metasound::FLinearGainToDecibelsOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearGainToDecibels.cpp, строка 127 · function

```
TUniquePtr<IOperator> Metasound::FLinearGainToDecibelsOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 127–136

```
129 Объявляет — using namespace LinearGainToDecibelsVertexNames;
131 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
133 Объявляет — FFloatReadRef InLinearGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputLinearGain), InParams.OperatorSettings);
135 Возвращает MakeUnique<FLinearGainToDecibelsOperator>(InParams, InLinearGain)
```

<a id="sym-691943"></a>

## Metasound::FLinearToLogFrequencyOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 31 · function

```
const FNodeClassMetadata & Metasound::FLinearToLogFrequencyOperator::GetNodeInfo()
```

Границы Ctags · строки 31–57

```
33 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FName OperatorName = TEXT("Linear To Log Frequency"); FText NodeDisplayName = METASOUND_LOCTEXT("LinearToLogFrequencyName", "Linear To Log Frequency"); const FText NodeDescription = METASOUND_LOCTEXT("LinearToLogFrequencyDescription", "Converts a linear space input value to log-frequency space."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Math); Info.Keywords.Add(METASOUND_LOCTEXT("LinearToLogPitchKeyword", "Pitch")); return Info; };
54 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
56 Возвращает Info
```

<a id="sym-691944"></a>

## Metasound::FLinearToLogFrequencyOperator::GetNodeInfo::__anona9d23cd40102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 34 · function

```
FNodeClassMetadata Metasound::FLinearToLogFrequencyOperator::GetNodeInfo::__anona9d23cd40102()
```

Лямбда AST · строки 34–52

```
33 Захват лямбды — []
35 Объявляет — FName OperatorName = TEXT("Linear To Log Frequency");
36 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT("LinearToLogFrequencyName", "Linear To Log Frequency");
37 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("LinearToLogFrequencyDescription", "Converts a linear space input value to log-frequency space.");
39 Объявляет — FNodeClassMetadata Info;
40 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, TEXT("") }
41 Записывает в Info.MajorVersion значение 1
42 Записывает в Info.MinorVersion значение 0
43 Записывает в Info.DisplayName значение NodeDisplayName
44 Записывает в Info.Description значение NodeDescription
45 Записывает в Info.Author значение PluginAuthor
46 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
47 Записывает в Info.DefaultInterface значение GetVertexInterface()
48 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Math)
49 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("LinearToLogPitchKeyword", "Pitch"))
51 Возвращает Info
```

<a id="sym-691945"></a>

## Metasound::FLinearToLogFrequencyOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 59 · function

```
const FVertexInterface & Metasound::FLinearToLogFrequencyOperator::GetVertexInterface()
```

Границы Ctags · строки 59–77

```
61 Объявляет — using namespace LinearToLogFrequencyVertexNames;
63 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValue), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDomainMin), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDomainMax), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputRangeMin), 20.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputRangeMax), 20000.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputFreq)) ) );
76 Возвращает Interface
```

<a id="sym-691946"></a>

## Metasound::FLinearToLogFrequencyOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 79 · function

```
TUniquePtr<IOperator> Metasound::FLinearToLogFrequencyOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 79–92

```
81 Объявляет — using namespace LinearToLogFrequencyVertexNames;
83 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
85 Объявляет — TDataReadReference<float> InValue = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings);
86 Объявляет — TDataReadReference<float> InDomainMin = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDomainMin), InParams.OperatorSettings);
87 Объявляет — TDataReadReference<float> InDomainMax = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDomainMax), InParams.OperatorSettings);
88 Объявляет — TDataReadReference<float> InRangeMin = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputRangeMin), InParams.OperatorSettings);
89 Объявляет — TDataReadReference<float> InRangeMax = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputRangeMax), InParams.OperatorSettings);
91 Возвращает MakeUnique<FLinearToLogFrequencyOperator>(InValue, InDomainMin, InDomainMax, InRangeMin, InRangeMax)
```

<a id="sym-691947"></a>

## Metasound::FLinearToLogFrequencyOperator::FLinearToLogFrequencyOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 94 · function

```
Metasound::FLinearToLogFrequencyOperator::FLinearToLogFrequencyOperator(const TDataReadReference<float> & InValue,const TDataReadReference<float> & InDomainMin,const TDataReadReference<float> & InDomainMax,const TDataReadReference<float> & InRangeMin,const TDataReadReference<float> & InRangeMax)
```

AST · строки 94–108

```
100 Инициализирует — : Value(InValue) , DomainMin(InDomainMin) , DomainMax(InDomainMax) , RangeMin(InRangeMin) , RangeMax(InRangeMax) , FreqOutput(FFloatWriteRef::CreateNew(GetOutputValue())) , PrevInputValue(*Value)
107 Пустое тело функции.
```

<a id="sym-691948"></a>

## Metasound::FLinearToLogFrequencyOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 110 · function

```
void Metasound::FLinearToLogFrequencyOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 110–119

```
112 Объявляет — using namespace LinearToLogFrequencyVertexNames;
114 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), Value)
115 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDomainMin), DomainMin)
116 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDomainMax), DomainMax)
117 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRangeMin), RangeMin)
118 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRangeMax), RangeMax)
```

<a id="sym-691949"></a>

## Metasound::FLinearToLogFrequencyOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 121 · function

```
void Metasound::FLinearToLogFrequencyOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 121–126

```
123 Объявляет — using namespace LinearToLogFrequencyVertexNames;
125 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputFreq), FreqOutput)
```

<a id="sym-691950"></a>

## Metasound::FLinearToLogFrequencyOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 128 · function

```
void Metasound::FLinearToLogFrequencyOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 128–132

```
130 Записывает в PrevInputValue значение *Value
131 Записывает в *FreqOutput значение GetOutputValue()
```

<a id="sym-691951"></a>

## Metasound::FLinearToLogFrequencyOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 134 · function

```
void Metasound::FLinearToLogFrequencyOperator::Execute()
```

AST · строки 134–143

```
136 Объявляет — using namespace LinearToLogFrequencyVertexNames;
138 Если (!FMath::IsNearlyEqual(*Value, PrevInputValue))
140   Записывает в PrevInputValue значение *Value
141   Записывает в *FreqOutput значение GetOutputValue()
```

<a id="sym-691952"></a>

## Metasound::FLinearToLogFrequencyOperator::GetOutputValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLinearToLogFrequencyNode.cpp, строка 146 · function

```
float Metasound::FLinearToLogFrequencyOperator::GetOutputValue() const
```

AST · строки 146–152

```
148 Объявляет — float RangeMinClamped = FMath::Max(*RangeMin, SMALL_NUMBER);
149 Объявляет — float RangeMaxClamped = FMath::Max(*RangeMax, SMALL_NUMBER);
150 Объявляет — float Result = Audio::GetLogFrequencyClamped(*Value, { *DomainMin, *DomainMax }, { RangeMinClamped, RangeMaxClamped });
151 Возвращает Result
```

<a id="sym-691953"></a>

## Metasound::FLowFrequencyNoiseOperator::FValueFIFO::Num

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 68 · function

```
const int32 Metasound::FLowFrequencyNoiseOperator::FValueFIFO::Num() const
```

AST · строки 68–71

```
70 Возвращает NumValues
```

<a id="sym-691954"></a>

## Metasound::FLowFrequencyNoiseOperator::FValueFIFO::Push

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 72 · function

```
void Metasound::FLowFrequencyNoiseOperator::FValueFIFO::Push(const float InNewValue)
```

AST · строки 72–82

```
75 Цикл — for(int32 i=0; i < NumValues - 1; ++i)
77   Записывает в Values[i] значение Values[i+1]
81 Записывает в Values[NumValues - 1] значение InNewValue
```

<a id="sym-691955"></a>

## Metasound::FLowFrequencyNoiseOperator::FValueFIFO::GetValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 84 · function

```
float Metasound::FLowFrequencyNoiseOperator::FValueFIFO::GetValue(const int32 InOffsetFromCurrent=0) const
```

AST · строки 84–89

```
86 Объявляет — const int32 Index = CurrentIndex + InOffsetFromCurrent;
87 Вызывает check(Index >=0 && Index < NumValues)
88 Возвращает Values[Index]
```

<a id="sym-691956"></a>

## Metasound::FLowFrequencyNoiseOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 92 · function

```
const FVertexInterface & Metasound::FLowFrequencyNoiseOperator::GetVertexInterface()
```

Границы Ctags · строки 92–117

```
94 Объявляет — using namespace LowFrequencyNoiseVertexNames;
96 Объявляет — static const FVertexInterface Interface { FInputVertexInterface { TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(RatePin), 5.f), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(SeedPin), -1), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(ResetSeedPin)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(SyncPin)), TInputDataVertex<FEnumLowFrequencyNoiseInterpType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InterpTypePin), static_cast<int32>(ELowFrequencyNoiseInterpType::Cubic)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(RateJitterPin), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(StepLimitPin), 1.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MinOutputValuePin), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MaxOutputValuePin), 1.0f), }, FOutputVertexInterface { TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ScaledOutputPin)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(NormalizedOutputPin)) } };
116 Возвращает Interface
```

<a id="sym-691957"></a>

## Metasound::FLowFrequencyNoiseOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 119 · function

```
const FNodeClassMetadata & Metasound::FLowFrequencyNoiseOperator::GetNodeInfo()
```

Границы Ctags · строки 119–141

```
121 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Lfo Frequency Noise"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_LowFrequencyNoiseNodeDisplayName", "Low Frequency Noise"); Info.Description = METASOUND_LOCTEXT("Metasound_LowFrequencyNoiseNodeDescription", "Produces random values at a Rate and interpolates between them"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.CategoryHierarchy.Emplace(NodeCategories::RandomUtils); Info.Keywords.Emplace(METASOUND_LOCTEXT("Metasound_LowFrequencyNoiseNodeKeyword_Rand", "Rand")); return Info; };
139 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
140 Возвращает Info
```

<a id="sym-691958"></a>

## Metasound::FLowFrequencyNoiseOperator::GetNodeInfo::__anonb7f03bfe0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 122 · function

```
FNodeClassMetadata Metasound::FLowFrequencyNoiseOperator::GetNodeInfo::__anonb7f03bfe0202()
```

Лямбда AST · строки 122–138

```
121 Захват лямбды — []
123 Объявляет — FNodeClassMetadata Info;
124 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Lfo Frequency Noise"), StandardNodes::AudioVariant }
125 Записывает в Info.MajorVersion значение 1
126 Записывает в Info.MinorVersion значение 0
127 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_LowFrequencyNoiseNodeDisplayName", "Low Frequency Noise")
128 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_LowFrequencyNoiseNodeDescription", "Produces random values at a Rate and interpolates between them")
129 Записывает в Info.Author значение PluginAuthor
130 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
131 Записывает в Info.DefaultInterface значение GetVertexInterface()
132 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
133 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::RandomUtils)
135 Вызывает Info.Keywords.Emplace(METASOUND_LOCTEXT("Metasound_LowFrequencyNoiseNodeKeyword_Rand", "Rand"))
137 Возвращает Info
```

<a id="sym-691959"></a>

## Metasound::FLowFrequencyNoiseOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 156 · function

```
TUniquePtr<IOperator> Metasound::FLowFrequencyNoiseOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 156–177

```
158 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
159 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
161 Объявляет — using namespace LowFrequencyNoiseVertexNames;
163 Объявляет — FPinReadRefs Pins { InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(RatePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(RateJitterPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(StepLimitPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(SeedPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<FEnumLowFrequencyNoiseInterpType>(METASOUND_GET_PARAM_NAME(InterpTypePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(ResetSeedPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(SyncPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MinOutputValuePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MaxOutputValuePin), Settings) };
176 Возвращает MakeUnique<FLowFrequencyNoiseOperator>(InParams, MoveTemp(Pins))
```

<a id="sym-691960"></a>

## Metasound::FLowFrequencyNoiseOperator::FLowFrequencyNoiseOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 179 · function

```
Metasound::FLowFrequencyNoiseOperator::FLowFrequencyNoiseOperator(const FBuildOperatorParams & InParams,FPinReadRefs && InPins)
```

AST · строки 179–186

```
180 Инициализирует — : BlockRate{ InParams.OperatorSettings.GetActualBlockRate() } , Pins{ MoveTemp(InPins) } , ScaledOutput{ FFloatWriteRef::CreateNew(0.f) } , NormalizedOutput{ FFloatWriteRef::CreateNew(0.f) }
185 Вызывает Reset(InParams)
```

<a id="sym-691961"></a>

## Metasound::FLowFrequencyNoiseOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 188 · function

```
void Metasound::FLowFrequencyNoiseOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 188–195

```
190 Записывает в Phase значение 0.f
191 Записывает в *ScaledOutput значение 0.f
192 Записывает в *NormalizedOutput значение 0.f
194 Вызывает SetSeedAndFillValues()
```

<a id="sym-691962"></a>

## Metasound::FLowFrequencyNoiseOperator::SetSeedAndFillValues

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 197 · function

```
void Metasound::FLowFrequencyNoiseOperator::SetSeedAndFillValues()
```

AST · строки 197–211

```
199 Вызывает SetSeed(*Pins.Seed)
204 Цикл — for(int32 i = 0; i < Values.Num(); ++i)
206   Вызывает Values.Push(GenerateRandomValue())
210 Записывает в CurrentRandomRate значение GenerateRandomRate()
```

<a id="sym-691963"></a>

## Metasound::FLowFrequencyNoiseOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 213 · function

```
void Metasound::FLowFrequencyNoiseOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 213–226

```
215 Объявляет — using namespace LowFrequencyNoiseVertexNames;
217 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(RatePin), Pins.Rate)
218 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(RateJitterPin), Pins.RateJitter)
219 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(StepLimitPin), Pins.StepLimit)
220 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(SeedPin), Pins.Seed)
221 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ResetSeedPin), Pins.ResetSeed)
222 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(SyncPin), Pins.Sync)
223 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InterpTypePin), Pins.InterpType)
224 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MinOutputValuePin), Pins.MinOutput)
225 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MaxOutputValuePin), Pins.MaxOutput)
```

<a id="sym-691964"></a>

## Metasound::FLowFrequencyNoiseOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 228 · function

```
void Metasound::FLowFrequencyNoiseOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 228–234

```
230 Объявляет — using namespace LowFrequencyNoiseVertexNames;
232 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ScaledOutputPin), ScaledOutput)
233 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(NormalizedOutputPin), NormalizedOutput)
```

<a id="sym-691965"></a>

## Metasound::FLowFrequencyNoiseOperator::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 236 · function

```
void Metasound::FLowFrequencyNoiseOperator::SetSeed(int32 InSeedValue)
```

AST · строки 236–249

```
238 Если (InSeedValue != -1)
240   Вызывает RandomStream.Initialize(InSeedValue)
241   Вызывает RandomJitter.Initialize(InSeedValue)
243 Иначе
245   Вызывает RandomStream.GenerateNewSeed()
246   Вызывает RandomJitter.GenerateNewSeed()
248 Записывает в CurrentSeed значение InSeedValue
```

<a id="sym-691966"></a>

## Metasound::FLowFrequencyNoiseOperator::GenerateRandomValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 252 · function

```
float Metasound::FLowFrequencyNoiseOperator::GenerateRandomValue()
```

AST · строки 252–262

```
254 Объявляет — float RandomFraction = RandomStream.GetFraction();
255 Объявляет — float PreviousValue = Values.GetValue();
257 Объявляет — float LimitClamped = FMath::Clamp(*Pins.StepLimit, 0.f, 1.f);
258 Объявляет — float RangeMin = FMath::Max(PreviousValue - LimitClamped, 0.f);
259 Объявляет — float RangeMax = FMath::Min(PreviousValue + LimitClamped, 1.f);
260 Объявляет — float LimitedRandom = FMath::GetRangeValue(FVector2d(RangeMin, RangeMax), RandomFraction);
261 Возвращает LimitedRandom
```

<a id="sym-691967"></a>

## Metasound::FLowFrequencyNoiseOperator::GenerateRandomRate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 264 · function

```
float Metasound::FLowFrequencyNoiseOperator::GenerateRandomRate()
```

AST · строки 264–273

```
266 Объявляет — const float Nyquist = BlockRate / 2.f;
267 Объявляет — float RandomFraction = RandomJitter.GetFraction();
268 Объявляет — float ClampedJitter = FMath::Clamp(*Pins.RateJitter, 0.f, 1.f);
269 Объявляет — float RangeMin = FMath::Max(*Pins.Rate - (*Pins.Rate * ClampedJitter), 0.f);
270 Объявляет — float RangeMax = FMath::Min(*Pins.Rate + (*Pins.Rate * ClampedJitter), Nyquist);
271 Объявляет — float JitteredRate = FMath::GetRangeValue(FVector2d(RangeMin, RangeMax), RandomFraction);
272 Возвращает JitteredRate
```

<a id="sym-691968"></a>

## Metasound::FLowFrequencyNoiseOperator::CubicInterpolate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 277 · function

```
float Metasound::FLowFrequencyNoiseOperator::CubicInterpolate(float Y0,float Y1,float Y2,float Y3,float MU)
```

AST · строки 277–289

```
282 Объявляет — float MU2 = MU * MU;
283 Объявляет — float A0 = Y3 - Y2 - Y0 + Y1;
284 Объявляет — float A1 = Y0 - Y1 - A0;
285 Объявляет — float A2 = Y2 - Y0;
286 Объявляет — float A3 = Y1;
288 Возвращает (A0 * MU * MU2 + A1 * MU2 + A2 * MU + A3)
```

<a id="sym-691969"></a>

## Metasound::FLowFrequencyNoiseOperator::Interpolate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 291 · function

```
float Metasound::FLowFrequencyNoiseOperator::Interpolate() const
```

AST · строки 291–309

```
293 Выбор ветви — switch(*Pins.InterpType)
295   Ветка ELowFrequencyNoiseInterpType::None
297     Возвращает Values.GetValue(0)
299   Ветка ELowFrequencyNoiseInterpType::Linear
301     Возвращает FMath::Lerp(Values.GetValue(0), Values.GetValue(1), Phase)
303   Ветка default
304   Ветка ELowFrequencyNoiseInterpType::Cubic
306     Возвращает CubicInterpolate(Values.GetValue(-2), Values.GetValue(-1), Values.GetValue(0), Values.GetValue(1), Phase)
```

<a id="sym-691970"></a>

## Metasound::FLowFrequencyNoiseOperator::HandleSyncChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 311 · function

```
void Metasound::FLowFrequencyNoiseOperator::HandleSyncChanges()
```

AST · строки 311–317

```
313 Если (Pins.Sync->IsTriggeredInBlock())
315   Записывает в Phase значение 0.f
```

<a id="sym-691971"></a>

## Metasound::FLowFrequencyNoiseOperator::HandleSeedChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 319 · function

```
void Metasound::FLowFrequencyNoiseOperator::HandleSeedChanges()
```

AST · строки 319–325

```
321 Если (CurrentSeed != *Pins.Seed || Pins.ResetSeed->IsTriggeredInBlock())
323   Вызывает SetSeedAndFillValues()
```

<a id="sym-691972"></a>

## Metasound::FLowFrequencyNoiseOperator::HandleRateChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 327 · function

```
void Metasound::FLowFrequencyNoiseOperator::HandleRateChanges()
```

AST · строки 327–334

```
329 Если (!FMath::IsNearlyEqual(CurrentRate, *Pins.Rate))
331   Записывает в CurrentRate значение *Pins.Rate
332   Записывает в CurrentRandomRate значение GenerateRandomRate()
```

<a id="sym-691973"></a>

## Metasound::FLowFrequencyNoiseOperator::UpdateCurrentValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 336 · function

```
void Metasound::FLowFrequencyNoiseOperator::UpdateCurrentValue()
```

AST · строки 336–344

```
338 Если (Phase > 1.f)
340   Вызывает Values.Push(GenerateRandomValue())
341   Обновляет Phase операцией -= с 1.f
342   Записывает в CurrentRandomRate значение GenerateRandomRate()
```

<a id="sym-691974"></a>

## Metasound::FLowFrequencyNoiseOperator::UpdateOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 346 · function

```
void Metasound::FLowFrequencyNoiseOperator::UpdateOutputs()
```

AST · строки 346–361

```
349 Объявляет — float InterpolatedValue = Interpolate();
352 Записывает в *NormalizedOutput значение InterpolatedValue
355 Объявляет — float OutputValue = FMath::GetMappedRangeValueClamped( FVector2f{ 0.f, 1.0f }, FVector2f{ *Pins.MinOutput, *Pins.MaxOutput }, InterpolatedValue );
360 Записывает в *ScaledOutput значение OutputValue
```

<a id="sym-691975"></a>

## Metasound::FLowFrequencyNoiseOperator::UpdatePhase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 363 · function

```
void Metasound::FLowFrequencyNoiseOperator::UpdatePhase()
```

AST с фрагментами · строки 363–372

```
366 Вызывает check(BlockRate > 0.f)
367 Объявляет — const float Nyquist = BlockRate / 2.f;
368 Объявляет — const float ClampedFreq = FMath::Clamp(CurrentRandomRate, 0.f, Nyquist);
369 Объявляет — const float DeltaPhase = ClampedFreq * (1.f / BlockRate);
371 Обновляет Phase операцией += с DeltaPhase
```

<a id="sym-691976"></a>

## Metasound::FLowFrequencyNoiseOperator::HandlePinChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 374 · function

```
void Metasound::FLowFrequencyNoiseOperator::HandlePinChanges()
```

AST · строки 374–379

```
376 Вызывает HandleRateChanges()
377 Вызывает HandleSyncChanges()
378 Вызывает HandleSeedChanges()
```

<a id="sym-691977"></a>

## Metasound::FLowFrequencyNoiseOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 381 · function

```
void Metasound::FLowFrequencyNoiseOperator::Execute()
```

AST · строки 381–388

```
383 Вызывает HandlePinChanges()
385 Вызывает UpdateCurrentValue()
386 Вызывает UpdateOutputs()
387 Вызывает UpdatePhase()
```

<a id="sym-691978"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundLowFrequencyNoise.cpp, строка 406 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FRandomLowFrequencyNoiseNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-691979"></a>

## Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::GetFreqValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 34 · function

```
int32 Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::GetFreqValue(int32 InMidi)
```

AST · строки 34–37

```
36 Возвращает Audio::GetFrequencyFromMidi(FMath::Clamp(InMidi, 0, 127))
```

<a id="sym-691980"></a>

## Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::IsValueEqual

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 39 · function

```
bool Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::IsValueEqual(int32 InValueA,int32 InValueB)
```

Результат определяет оператор == для левого операнда InValueA и правого операнда InValueB.

AST · строки 39–42

```
41 Возвращает InValueA == InValueB
```

<a id="sym-691981"></a>

## Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::GetFreqValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 48 · function

```
float Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::GetFreqValue(float InMidi)
```

AST · строки 48–51

```
50 Возвращает Audio::GetFrequencyFromMidi(FMath::Clamp(InMidi, 0.0f, 127.0f))
```

<a id="sym-691982"></a>

## Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::IsValueEqual

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 53 · function

```
bool Metasound::MidiToFrequencyPrivate::TMidiToFreqNodeSpecialization::IsValueEqual(float InValueA,float InValueB)
```

Возвращает результат FMath::IsNearlyEqual с аргументами InValueA, InValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FMath::IsNearlyEqual(InValueA, InValueB)
```

<a id="sym-691983"></a>

## Metasound::TMidiToFreqOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 65 · prototype

```
const FNodeClassMetadata & Metasound::TMidiToFreqOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0692.md#sym-691997)

<a id="sym-691984"></a>

## Metasound::TMidiToFreqOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 66 · prototype

```
const FVertexInterface & Metasound::TMidiToFreqOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0692.md#sym-691996)

<a id="sym-691985"></a>

## Metasound::TMidiToFreqOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 67 · prototype

```
TUniquePtr<IOperator> Metasound::TMidiToFreqOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0692.md#sym-691999)

<a id="sym-691986"></a>

## Metasound::TMidiToFreqOperator::TMidiToFreqOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 69 · prototype

```
Metasound::TMidiToFreqOperator::TMidiToFreqOperator(const FBuildOperatorParams & InParams,const TDataReadReference<ValueType> & InMidiNote)
```

[Разбор связанной реализации](symbols-0692.md#sym-691991)

<a id="sym-691987"></a>

## Metasound::TMidiToFreqOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 71 · prototype

```
void Metasound::TMidiToFreqOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691992)

<a id="sym-691988"></a>

## Metasound::TMidiToFreqOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 72 · prototype

```
void Metasound::TMidiToFreqOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691993)

<a id="sym-691989"></a>

## Metasound::TMidiToFreqOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 73 · prototype

```
void Metasound::TMidiToFreqOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0692.md#sym-691994)

<a id="sym-691990"></a>

## Metasound::TMidiToFreqOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 74 · prototype

```
void Metasound::TMidiToFreqOperator::Execute()
```

[Разбор связанной реализации](symbols-0692.md#sym-691995)

<a id="sym-691991"></a>

## Metasound::TMidiToFreqOperator::TMidiToFreqOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 88 · function

```
Metasound::TMidiToFreqOperator::TMidiToFreqOperator(const FBuildOperatorParams & InParams,const TDataReadReference<ValueType> & InMidiNote)
```

AST · строки 88–94

```
89 Инициализирует — : MidiNote(InMidiNote) , FreqOutput(FFloatWriteRef::CreateNew(Audio::GetFrequencyFromMidi(*InMidiNote))) , PrevMidiNote(*InMidiNote)
93 Вызывает Reset(InParams)
```

<a id="sym-691992"></a>

## Metasound::TMidiToFreqOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 97 · function

```
void Metasound::TMidiToFreqOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 97–102

```
99 Объявляет — using namespace MidiToFrequencyVertexNames;
101 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMidi), MidiNote)
```

<a id="sym-691993"></a>

## Metasound::TMidiToFreqOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 105 · function

```
void Metasound::TMidiToFreqOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 105–110

```
107 Объявляет — using namespace MidiToFrequencyVertexNames;
109 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputFreq), FreqOutput)
```

<a id="sym-691994"></a>

## Metasound::TMidiToFreqOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 113 · function

```
void Metasound::TMidiToFreqOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 113–118

```
115 Объявляет — using namespace MidiToFrequencyPrivate;
116 Записывает в PrevMidiNote значение *MidiNote
117 Записывает в *FreqOutput значение TMidiToFreqNodeSpecialization<ValueType>::GetFreqValue(PrevMidiNote)
```

<a id="sym-691995"></a>

## Metasound::TMidiToFreqOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 121 · function

```
void Metasound::TMidiToFreqOperator::Execute()
```

AST · строки 121–132

```
123 Объявляет — using namespace MidiToFrequencyPrivate;
126 Если (!TMidiToFreqNodeSpecialization<ValueType>::IsValueEqual(*MidiNote, PrevMidiNote))
128   Записывает в PrevMidiNote значение *MidiNote
130   Записывает в *FreqOutput значение TMidiToFreqNodeSpecialization<ValueType>::GetFreqValue(PrevMidiNote)
```

<a id="sym-691996"></a>

## Metasound::TMidiToFreqOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 135 · function

```
const FVertexInterface & Metasound::TMidiToFreqOperator::GetVertexInterface()
```

Границы Ctags · строки 135–149

```
137 Объявляет — using namespace MidiToFrequencyVertexNames;
139 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMidi), (ValueType)60.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputFreq)) ) );
148 Возвращает Interface
```

<a id="sym-691997"></a>

## Metasound::TMidiToFreqOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 152 · function

```
const FNodeClassMetadata & Metasound::TMidiToFreqOperator::GetNodeInfo()
```

Границы Ctags · строки 152–179

```
154 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = TEXT("MIDI To Frequency"); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("RandomGetArrayOpDisplayNamePattern", "MIDI To Frequency ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_MidiToFreqNodeDescription", "Converts a Midi note value to a frequency (hz) value."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Music); Info.Keywords.Add(METASOUND_LOCTEXT("MIDIToFreqPitchKeyword", "Pitch")); return Info; };
176 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
178 Возвращает Info
```

<a id="sym-691998"></a>

## Metasound::TMidiToFreqOperator::GetNodeInfo::__anone99f9d760102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 155 · function

```
FNodeClassMetadata Metasound::TMidiToFreqOperator::GetNodeInfo::__anone99f9d760102()
```

Лямбда AST · строки 155–174

```
154 Захват лямбды — []
156 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
157 Объявляет — const FName OperatorName = TEXT("MIDI To Frequency");
158 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("RandomGetArrayOpDisplayNamePattern", "MIDI To Frequency ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
159 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_MidiToFreqNodeDescription", "Converts a Midi note value to a frequency (hz) value.");
161 Объявляет — FNodeClassMetadata Info;
162 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, DataTypeName }
163 Записывает в Info.MajorVersion значение 1
164 Записывает в Info.MinorVersion значение 0
165 Записывает в Info.DisplayName значение NodeDisplayName
166 Записывает в Info.Description значение NodeDescription
167 Записывает в Info.Author значение PluginAuthor
168 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
169 Записывает в Info.DefaultInterface значение GetVertexInterface()
170 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Music)
171 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("MIDIToFreqPitchKeyword", "Pitch"))
173 Возвращает Info
```

<a id="sym-691999"></a>

## Metasound::TMidiToFreqOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMIDIToFreqNode.cpp, строка 182 · function

```
TUniquePtr<IOperator> Metasound::TMidiToFreqOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 182–190

```
184 Объявляет — using namespace MidiToFrequencyVertexNames;
185 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
187 Объявляет — TDataReadReference<ValueType> InMidiNote = InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InputMidi), InParams.OperatorSettings);
189 Возвращает MakeUnique<TMidiToFreqOperator>(InParams, InMidiNote)
```

<a id="sym-692000"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 38 · function

```
FName Metasound::MetasoundMapRangeNodePrivate::FIntRange::GetDataTypeName()
```

Возвращает результат TEXT с аргументами "Int32". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TEXT("Int32")
```

