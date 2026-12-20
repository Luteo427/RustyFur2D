# Записи 1474001–1475000

[По модулям](README.md) · [Предыдущий том](symbols-1474.md) · [Следующий том](symbols-1476.md)

<a id="sym-1474001"></a>

## FMovieSceneEvaluationTrack::HasChildTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 113 · function

```
bool FMovieSceneEvaluationTrack::HasChildTemplate(int32 TemplateIndex) const
```

AST · строки 113–116

```
115 Возвращает ChildTemplates.IsValidIndex(TemplateIndex) && ChildTemplates[TemplateIndex].IsValid()
```

<a id="sym-1474002"></a>

## FMovieSceneEvaluationTrack::GetEvaluationGroup

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 125 · function

```
FName FMovieSceneEvaluationTrack::GetEvaluationGroup() const
```

AST · строки 125–128

```
127 Возвращает EvaluationGroup
```

<a id="sym-1474003"></a>

## FMovieSceneEvaluationTrack::SetEvaluationGroup

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 140 · function

```
void FMovieSceneEvaluationTrack::SetEvaluationGroup(FName InEvaluationGroup)
```

Выполняет присваивание EvaluationGroup из InEvaluationGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в EvaluationGroup значение InEvaluationGroup
```

<a id="sym-1474004"></a>

## FMovieSceneEvaluationTrack::GetEvaluationPriority

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 152 · function

```
uint16 FMovieSceneEvaluationTrack::GetEvaluationPriority() const
```

AST · строки 152–155

```
154 Возвращает EvaluationPriority
```

<a id="sym-1474005"></a>

## FMovieSceneEvaluationTrack::SetEvaluationPriority

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 162 · function

```
void FMovieSceneEvaluationTrack::SetEvaluationPriority(uint16 InEvaluationPriority=1000)
```

Выполняет присваивание EvaluationPriority из InEvaluationPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в EvaluationPriority значение InEvaluationPriority
```

<a id="sym-1474006"></a>

## FMovieSceneEvaluationTrack::GetEvaluationMethod

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 172 · function

```
EEvaluationMethod FMovieSceneEvaluationTrack::GetEvaluationMethod() const
```

AST · строки 172–175

```
174 Возвращает EvaluationMethod
```

<a id="sym-1474007"></a>

## FMovieSceneEvaluationTrack::SetEvaluationMethod

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 182 · function

```
void FMovieSceneEvaluationTrack::SetEvaluationMethod(EEvaluationMethod InMethod)
```

Выполняет присваивание EvaluationMethod из InMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в EvaluationMethod значение InMethod
```

<a id="sym-1474008"></a>

## FMovieSceneEvaluationTrack::SetPreAndPostrollConditions

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 193 · function

```
void FMovieSceneEvaluationTrack::SetPreAndPostrollConditions(bool bInEvaluateInPreroll,bool bInEvaluateInPostroll)
```

AST · строки 193–197

```
195 Записывает в bEvaluateInPreroll значение bInEvaluateInPreroll
196 Записывает в bEvaluateInPostroll значение bInEvaluateInPostroll
```

<a id="sym-1474009"></a>

## FMovieSceneEvaluationTrack::ShouldEvaluateInPreroll

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 202 · function

```
bool FMovieSceneEvaluationTrack::ShouldEvaluateInPreroll() const
```

AST · строки 202–205

```
204 Возвращает bEvaluateInPreroll
```

<a id="sym-1474010"></a>

## FMovieSceneEvaluationTrack::ShouldEvaluateInPostroll

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 210 · function

```
bool FMovieSceneEvaluationTrack::ShouldEvaluateInPostroll() const
```

AST · строки 210–213

```
212 Возвращает bEvaluateInPostroll
```

<a id="sym-1474011"></a>

## FMovieSceneEvaluationTrack::PrioritizeTearDown

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 218 · function

```
void FMovieSceneEvaluationTrack::PrioritizeTearDown()
```

Выполняет присваивание bTearDownPriority из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в bTearDownPriority значение true
```

<a id="sym-1474012"></a>

## FMovieSceneEvaluationTrack::HasTearDownPriority

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 226 · function

```
bool FMovieSceneEvaluationTrack::HasTearDownPriority() const
```

AST · строки 226–229

```
228 Возвращает bTearDownPriority
```

<a id="sym-1474013"></a>

## FMovieSceneEvaluationTrack::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 242 · prototype

```
void FMovieSceneEvaluationTrack::Initialize(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468825)

Комментарий исходника

```
Called to initialize the specified segment index

@param SegmentID				The segment we are evaluating
@param Operand				Operand that relates to the thing we will animate
@param Context				Current sequence context
@param PersistentData		Persistent data store
@param Player				The player that is responsible for playing back this template
```

<a id="sym-1474014"></a>

## FMovieSceneEvaluationTrack::Evaluate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 253 · prototype

```
void FMovieSceneEvaluationTrack::Evaluate(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468827)

Комментарий исходника

```
Called to evaluate the specified segment index

@param SegmentID				The segment we are evaluating
@param Operand				Operand that relates to the thing we will animate
@param Context				Current sequence context
@param PersistentData		Persistent data store
@param ExecutionTokens		Token stack on which to add tokens that will be executed later
```

<a id="sym-1474015"></a>

## FMovieSceneEvaluationTrack::DefaultInitialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 264 · prototype

```
void FMovieSceneEvaluationTrack::DefaultInitialize(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,FMovieSceneContext Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468826)

Комментарий исходника

```
Default implementation of initialization of child templates for the specified segment

@param SegmentID				The segment we are evaluating
@param Operand				Operand that relates to the thing we will animate
@param Context				Current sequence context
@param PersistentData		Persistent data store
@param Player				The player that is responsible for playing back this template
```

<a id="sym-1474016"></a>

## FMovieSceneEvaluationTrack::DefaultEvaluate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 275 · prototype

```
void FMovieSceneEvaluationTrack::DefaultEvaluate(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468828)

Комментарий исходника

```
Default implementation of evaluation of child templates for the specified segment

@param SegmentID				The segment we are evaluating
@param Operand				Operand that relates to the thing we will animate
@param Context				Current sequence context
@param PersistentData		Persistent data store
@param ExecutionTokens		Token stack on which to add tokens that will be executed later
```

<a id="sym-1474017"></a>

## FMovieSceneEvaluationTrack::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 284 · prototype

```
void FMovieSceneEvaluationTrack::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & Container,UObject * BindingOverride=nullptr) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468832)

Комментарий исходника

```
Interrogate this template for its output. Should not have any side effects.

@param Context				Evaluation context specifying the current evaluation time, sub sequence transform and other relevant information.
@param Container				Container to populate with the desired output from this track
@param BindingOverride		Optional binding to specify the object that is being animated by this track
```

<a id="sym-1474018"></a>

## FMovieSceneEvaluationTrack::EvaluateStatic

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 291 · prototype

```
void FMovieSceneEvaluationTrack::EvaluateStatic(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,FMovieSceneContext Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468829)

Комментарий исходника

```
Implementation function for static evaluation
```

<a id="sym-1474019"></a>

## FMovieSceneEvaluationTrack::EvaluateSwept

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 296 · prototype

```
void FMovieSceneEvaluationTrack::EvaluateSwept(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468830)

Комментарий исходника

```
Implementation function for swept evaluation
```

<a id="sym-1474020"></a>

## FMovieSceneEvaluationTrack::DefineAsSingleTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 305 · prototype

```
void FMovieSceneEvaluationTrack::DefineAsSingleTemplate(FMovieSceneEvalTemplatePtr && InTemplate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468822)

Комментарий исходника

```
Assign a single eval template to this track, spanning the entire sequence

@param InTemplate		The template to insert
```

<a id="sym-1474021"></a>

## FMovieSceneEvaluationTrack::AddChildTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 313 · prototype

```
int32 FMovieSceneEvaluationTrack::AddChildTemplate(FMovieSceneEvalTemplatePtr && InTemplate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468823)

Комментарий исходника

```
Add an evaluation template to this track with the given track index

@param InTemplate		The template to insert
@return The index of the new template
```

<a id="sym-1474022"></a>

## FMovieSceneEvaluationTrack::SetSourceTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 318 · function

```
void FMovieSceneEvaluationTrack::SetSourceTrack(UMovieSceneTrack * InSourceTrack)
```

Выполняет присваивание SourceTrack из InSourceTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–321

```
320 Записывает в SourceTrack значение InSourceTrack
```

<a id="sym-1474023"></a>

## FMovieSceneEvaluationTrack::GetSourceTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 326 · function

```
UMovieSceneTrack * FMovieSceneEvaluationTrack::GetSourceTrack() const
```

Возвращает результат SourceTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает SourceTrack.Get()
```

<a id="sym-1474024"></a>

## FMovieSceneEvaluationTrack::SetTrackImplementation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 339 · function

```
TEnableIf<TPointerIsConvertibleFromTo<T,FMovieSceneTrackImplementation>::Value>::Type FMovieSceneEvaluationTrack::SetTrackImplementation(T && InImpl)
```

AST · строки 339–343

```
341 Записывает в TrackTemplate значение FMovieSceneTrackImplementationPtr(MoveTemp(InImpl))
342 Вызывает TrackTemplate->SetupOverrides()
```

<a id="sym-1474025"></a>

## FMovieSceneEvaluationTrack::SetupOverrides

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 348 · prototype

```
void FMovieSceneEvaluationTrack::SetupOverrides()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468824)

Комментарий исходника

```
Setup overrides for any contained templates
```

<a id="sym-1474026"></a>

## FMovieSceneEvaluationTrack::PostSerialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 353 · prototype

```
void FMovieSceneEvaluationTrack::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468821)

Комментарий исходника

```
Post serialize function
```

<a id="sym-1474027"></a>

## FMovieSceneEvaluationTrack::HasCustomInitialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 355 · function

```
bool FMovieSceneEvaluationTrack::HasCustomInitialize() const
```

AST · строки 355–358

```
357 Возвращает TrackTemplate.IsValid() && TrackTemplate->HasCustomInitialize()
```

<a id="sym-1474028"></a>

## FMovieSceneEvaluationTrack::OnBeginEvaluation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 368 · function

```
void FMovieSceneEvaluationTrack::OnBeginEvaluation(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 368–375

```
370 Если (!TrackTemplate.IsValid())
372   Завершает вызов без значения
374 Вызывает TrackTemplate->OnBeginEvaluation(PersistentData, Player)
```

<a id="sym-1474029"></a>

## FMovieSceneEvaluationTrack::OnEndEvaluation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 383 · function

```
void FMovieSceneEvaluationTrack::OnEndEvaluation(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 383–390

```
385 Если (!TrackTemplate.IsValid())
387   Завершает вызов без значения
389 Вызывает TrackTemplate->OnEndEvaluation(PersistentData, Player)
```

<a id="sym-1474030"></a>

## FScopedOverrideTrackSegmentBlender::FScopedOverrideTrackSegmentBlender

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 441 · prototype

```
FScopedOverrideTrackSegmentBlender::FScopedOverrideTrackSegmentBlender(FMovieSceneTrackSegmentBlenderPtr && InTrackSegmentBlender)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468816)

<a id="sym-1474031"></a>

## FScopedOverrideTrackSegmentBlender::~FScopedOverrideTrackSegmentBlender

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 442 · prototype

```
FScopedOverrideTrackSegmentBlender::~FScopedOverrideTrackSegmentBlender()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468817)

<a id="sym-1474032"></a>

## FScopedOverrideTrackSegmentBlender::FScopedOverrideTrackSegmentBlender

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 444 · prototype

```
FScopedOverrideTrackSegmentBlender::FScopedOverrideTrackSegmentBlender(const FScopedOverrideTrackSegmentBlender &)
```

Явное объявление · строки 444–444

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474033"></a>

## FScopedOverrideTrackSegmentBlender::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 445 · prototype

```
FScopedOverrideTrackSegmentBlender & FScopedOverrideTrackSegmentBlender::operator =(const FScopedOverrideTrackSegmentBlender &)
```

Явное объявление · строки 445–445

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474034"></a>

## FEvaluationTreeEntryHandle::FEvaluationTreeEntryHandle

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 30 · function

```
FEvaluationTreeEntryHandle::FEvaluationTreeEntryHandle()
```

AST · строки 30–32

```
31 Инициализирует — : EntryIndex(INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-1474035"></a>

## FEvaluationTreeEntryHandle::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 37 · function

```
bool FEvaluationTreeEntryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда EntryIndex и правого операнда INDEX_NONE.

AST · строки 37–40

```
39 Возвращает EntryIndex != INDEX_NONE
```

<a id="sym-1474036"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 45 · function

```
bool operator ==(const FEvaluationTreeEntryHandle & A,const FEvaluationTreeEntryHandle & B)
```

Результат определяет оператор == для левого операнда A.EntryIndex и правого операнда B.EntryIndex.

AST · строки 45–45

```
45 Возвращает A.EntryIndex == B.EntryIndex
```

<a id="sym-1474037"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 50 · function

```
bool operator !=(const FEvaluationTreeEntryHandle & A,const FEvaluationTreeEntryHandle & B)
```

Результат определяет оператор != для левого операнда A.EntryIndex и правого операнда B.EntryIndex.

AST · строки 50–50

```
50 Возвращает A.EntryIndex != B.EntryIndex
```

<a id="sym-1474038"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 55 · function

```
FArchive & operator <<(FArchive & Ar,FEvaluationTreeEntryHandle & In)
```

Границы Ctags · строки 55–55

```
55 Возвращает Ar << In.EntryIndex
```

<a id="sym-1474039"></a>

## FEvaluationTreeEntryHandle::FEvaluationTreeEntryHandle

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 60 · function

```
FEvaluationTreeEntryHandle::FEvaluationTreeEntryHandle(int32 InEntryIndex)
```

AST · строки 60–60

```
60 Инициализирует — : EntryIndex(InEntryIndex)
60 Пустое тело функции.
```

<a id="sym-1474040"></a>

## TEvaluationTreeEntryContainer::AllocateEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 82 · prototype

```
FEvaluationTreeEntryHandle TEvaluationTreeEntryContainer::AllocateEntry(int32 InitialCapacity=2)
```

[Разбор связанной реализации](symbols-1475.md#sym-1474135)

Комментарий исходника

```
Allocate a new entry of the specified capacity. Will default-construct Capacity elements in the item array.

@param InitialCapacity        The initial capacity of the entry
@return The identifier to be used to access the entry
```

<a id="sym-1474041"></a>

## TEvaluationTreeEntryContainer::Get

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 88 · prototype

```
TArrayView<ElementType> TEvaluationTreeEntryContainer::Get(FEvaluationTreeEntryHandle ID)
```

[Разбор связанной реализации](symbols-1475.md#sym-1474136)

Комментарий исходника

```
Access the entry contents corresponding to the specified ID
@return An array view for the currently allocated elements, not including spare capacity
```

<a id="sym-1474042"></a>

## TEvaluationTreeEntryContainer::Get

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 94 · prototype

```
TArrayView<const ElementType> TEvaluationTreeEntryContainer::Get(FEvaluationTreeEntryHandle ID) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474137)

Комментарий исходника

```
Const access to the entry contents corresponding to the specified ID
@return A const array view for the currently allocated elements, not including spare capacity
```

<a id="sym-1474043"></a>

## TEvaluationTreeEntryContainer::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 102 · prototype

```
void TEvaluationTreeEntryContainer::Add(FEvaluationTreeEntryHandle ID,ElementType && Element)
```

[Разбор связанной реализации](symbols-1475.md#sym-1474138)

Комментарий исходника

```
Add a new element to the entry contents with the specified identifier

@param ID           The entry identifier, obtained through AllocateEntry
@param Element      The element to add
```

<a id="sym-1474044"></a>

## TEvaluationTreeEntryContainer::Insert

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 111 · prototype

```
void TEvaluationTreeEntryContainer::Insert(FEvaluationTreeEntryHandle ID,int32 Index,ElementType && Element)
```

[Разбор связанной реализации](symbols-1475.md#sym-1474139)

Комментарий исходника

```
Insert a new element to the entry with the specified identifier at a specific index within the entry

@param ID           The entry identifier, obtained through AllocateEntry
@param Index        The index within the entry at which to insert the new element
@param Element      The element to add
```

<a id="sym-1474045"></a>

## TEvaluationTreeEntryContainer::Compact

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 116 · prototype

```
void TEvaluationTreeEntryContainer::Compact()
```

[Разбор связанной реализации](symbols-1475.md#sym-1474140)

Комментарий исходника

```
Compress the item array to remove any unused capacity.
```

<a id="sym-1474046"></a>

## TEvaluationTreeEntryContainer::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 122 · function

```
void TEvaluationTreeEntryContainer::Reset()
```

AST · строки 122–126

```
124 Вызывает Entries.Reset()
125 Вызывает Items.Reset()
```

<a id="sym-1474047"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 131 · function

```
FArchive & operator <<(FArchive & Ar,TEvaluationTreeEntryContainer & In)
```

Границы Ctags · строки 131–140

```
133 Если (Ar.IsSaving())
135   Вызывает In.Compact()
138 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
139 Возвращает Ar << In.Entries << In.Items
```

<a id="sym-1474048"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 145 · function

```
bool operator ==(const TEvaluationTreeEntryContainer<ElementType> & A,const TEvaluationTreeEntryContainer<ElementType> & B)
```

AST · строки 145–148

```
147 Возвращает A.Entries == B.Entries && A.Items == B.Items
```

<a id="sym-1474049"></a>

## TEvaluationTreeEntryContainer::ReserveEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 158 · prototype

```
void TEvaluationTreeEntryContainer::ReserveEntry(FEvaluationTreeEntryHandle ID,int32 NewCapacity)
```

[Разбор связанной реализации](symbols-1475.md#sym-1474141)

Комментарий исходника

```
Reserves the entry with the specified identifier to a new capacity

@param ID           The entry identifier, obtained through AllocateEntry
@param NewCapacity  The new capacity to hold in the entry
```

<a id="sym-1474050"></a>

## TEvaluationTreeEntryContainer::operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 169 · function

```
FArchive & TEvaluationTreeEntryContainer::operator <<(FArchive & Ar,FEntry & In)
```

Границы Ctags · строки 169–173

```
171 Операция — Ar << In.StartIndex << In.Size << In.Capacity
172 Возвращает Ar
```

<a id="sym-1474051"></a>

## TEvaluationTreeEntryContainer::operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 178 · function

```
bool TEvaluationTreeEntryContainer::operator ==(const FEntry & A,const FEntry & B)
```

AST · строки 178–181

```
180 Возвращает A.StartIndex == B.StartIndex && A.Size == B.Size && A.Capacity == B.Capacity
```

<a id="sym-1474052"></a>

## IMovieSceneEvaluationTreeNodeOperator::~IMovieSceneEvaluationTreeNodeOperator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 198 · prototype

```
IMovieSceneEvaluationTreeNodeOperator::~IMovieSceneEvaluationTreeNodeOperator()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474053"></a>

## IMovieSceneEvaluationTreeNodeOperator::operator ()

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 205 · prototype

```
void IMovieSceneEvaluationTreeNodeOperator::operator ()(FMovieSceneEvaluationTreeNode & Node) const
```

Явное объявление · строки 205–205

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1474054"></a>

## FMovieSceneEvaluationTreeNodeHandle::FMovieSceneEvaluationTreeNodeHandle

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 214 · function

```
FMovieSceneEvaluationTreeNodeHandle::FMovieSceneEvaluationTreeNodeHandle(FEvaluationTreeEntryHandle InChildrenHandle,int32 InIndex)
```

AST · строки 214–216

```
215 Инициализирует — : ChildrenHandle(InChildrenHandle), Index(InIndex)
216 Пустое тело функции.
```

<a id="sym-1474055"></a>

## FMovieSceneEvaluationTreeNodeHandle::Root

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 219 · function

```
FMovieSceneEvaluationTreeNodeHandle FMovieSceneEvaluationTreeNodeHandle::Root()
```

AST · строки 219–222

```
221 Возвращает FMovieSceneEvaluationTreeNodeHandle(FEvaluationTreeEntryHandle(), 0)
```

<a id="sym-1474056"></a>

## FMovieSceneEvaluationTreeNodeHandle::Invalid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 225 · function

```
FMovieSceneEvaluationTreeNodeHandle FMovieSceneEvaluationTreeNodeHandle::Invalid()
```

AST · строки 225–228

```
227 Возвращает FMovieSceneEvaluationTreeNodeHandle(FEvaluationTreeEntryHandle(), INDEX_NONE)
```

<a id="sym-1474057"></a>

## FMovieSceneEvaluationTreeNodeHandle::IsRoot

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 231 · function

```
bool FMovieSceneEvaluationTreeNodeHandle::IsRoot() const
```

AST · строки 231–234

```
233 Возвращает *this == Root()
```

<a id="sym-1474058"></a>

## FMovieSceneEvaluationTreeNodeHandle::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 237 · function

```
bool FMovieSceneEvaluationTreeNodeHandle::IsValid() const
```

AST · строки 237–240

```
239 Возвращает ChildrenHandle.IsValid() || Index == 0
```

<a id="sym-1474059"></a>

## FMovieSceneEvaluationTreeNodeHandle::GetHandle

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 243 · function

```
FEvaluationTreeEntryHandle FMovieSceneEvaluationTreeNodeHandle::GetHandle() const
```

AST · строки 243–246

```
245 Возвращает ChildrenHandle
```

<a id="sym-1474060"></a>

## FMovieSceneEvaluationTreeNodeHandle::GetChildIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 249 · function

```
int32 FMovieSceneEvaluationTreeNodeHandle::GetChildIndex() const
```

AST · строки 249–252

```
251 Возвращает Index
```

<a id="sym-1474061"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 257 · function

```
bool operator ==(const FMovieSceneEvaluationTreeNodeHandle & A,const FMovieSceneEvaluationTreeNodeHandle & B)
```

AST · строки 257–257

```
257 Возвращает A.ChildrenHandle == B.ChildrenHandle && A.Index == B.Index
```

<a id="sym-1474062"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 259 · function

```
bool operator !=(const FMovieSceneEvaluationTreeNodeHandle & A,const FMovieSceneEvaluationTreeNodeHandle & B)
```

AST · строки 259–259

```
259 Возвращает A.ChildrenHandle != B.ChildrenHandle || A.Index != B.Index
```

<a id="sym-1474063"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 261 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneEvaluationTreeNodeHandle & In)
```

Границы Ctags · строки 261–261

```
261 Возвращает Ar << In.ChildrenHandle << In.Index
```

<a id="sym-1474064"></a>

## FMovieSceneEvaluationTreeNode::FMovieSceneEvaluationTreeNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 275 · function

```
FMovieSceneEvaluationTreeNode::FMovieSceneEvaluationTreeNode()
```

AST · строки 275–278

```
276 Инициализирует — : Range(TRange<FFrameNumber>::Empty()) , Parent(FMovieSceneEvaluationTreeNodeHandle::Invalid())
278 Пустое тело функции.
```

<a id="sym-1474065"></a>

## FMovieSceneEvaluationTreeNode::FMovieSceneEvaluationTreeNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 280 · function

```
FMovieSceneEvaluationTreeNode::FMovieSceneEvaluationTreeNode(TRange<FFrameNumber> InRange,FMovieSceneEvaluationTreeNodeHandle InParent)
```

AST · строки 280–283

```
281 Инициализирует — : Range(InRange) , Parent(InParent)
283 Пустое тело функции.
```

<a id="sym-1474066"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 286 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneEvaluationTreeNode & In)
```

Границы Ctags · строки 286–289

```
288 Возвращает Ar << In.Range << In.Parent << In.ChildrenID << In.DataID
```

<a id="sym-1474067"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 294 · function

```
bool operator ==(const FMovieSceneEvaluationTreeNode & A,const FMovieSceneEvaluationTreeNode & B)
```

AST · строки 294–297

```
296 Возвращает A.Range == B.Range && A.Parent == B.Parent && A.ChildrenID == B.ChildrenID && A.DataID == B.DataID
```

<a id="sym-1474068"></a>

## FMovieSceneEvaluationTree::FMovieSceneEvaluationTree

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 330 · function

```
FMovieSceneEvaluationTree::FMovieSceneEvaluationTree()
```

AST · строки 330–332

```
331 Инициализирует — : RootNode(FMovieSceneEvaluationTreeNode(TRange<FFrameNumber>::All(), FMovieSceneEvaluationTreeNodeHandle::Invalid()))
332 Пустое тело функции.
```

<a id="sym-1474069"></a>

## FMovieSceneEvaluationTree::FMovieSceneEvaluationTree

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 334 · prototype

```
FMovieSceneEvaluationTree::FMovieSceneEvaluationTree(const FMovieSceneEvaluationTree & RHS)
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474070"></a>

## FMovieSceneEvaluationTree::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 336 · prototype

```
FMovieSceneEvaluationTree & FMovieSceneEvaluationTree::operator =(const FMovieSceneEvaluationTree & RHS)
```

Явное объявление · строки 336–336

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1474071"></a>

## FMovieSceneEvaluationTree::FMovieSceneEvaluationTree

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 339 · function

```
FMovieSceneEvaluationTree::FMovieSceneEvaluationTree(FMovieSceneEvaluationTree && RHS)
```

AST · строки 339–344

```
340 Инициализирует — : RootNode(RHS.RootNode) , ChildNodes(MoveTemp(RHS.ChildNodes))
343 Записывает в RHS.RootNode значение FMovieSceneEvaluationTreeNode(TRange<FFrameNumber>::All(), FMovieSceneEvaluationTreeNodeHandle::Invalid())
```

<a id="sym-1474072"></a>

## FMovieSceneEvaluationTree::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 347 · function

```
FMovieSceneEvaluationTree & FMovieSceneEvaluationTree::operator =(FMovieSceneEvaluationTree && RHS)
```

Границы Ctags · строки 347–353

```
349 Записывает в RootNode значение RHS.RootNode
350 Записывает в ChildNodes значение MoveTemp(RHS.ChildNodes)
351 Записывает в RHS.RootNode значение FMovieSceneEvaluationTreeNode(TRange<FFrameNumber>::All(), FMovieSceneEvaluationTreeNodeHandle::Invalid())
352 Возвращает *this
```

<a id="sym-1474073"></a>

## FMovieSceneEvaluationTree::IterateFromTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 361 · prototype

```
FMovieSceneEvaluationTreeRangeIterator FMovieSceneEvaluationTree::IterateFromTime(FFrameNumber Time) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468843)

Комментарий исходника

```
Start iterating this tree from the specified time

@param Time The time at which we should start iterating
@return A bi-directional iterator that is set to the unique range that overlaps the current time
```

<a id="sym-1474074"></a>

## FMovieSceneEvaluationTree::IterateFromLowerBound

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 369 · prototype

```
FMovieSceneEvaluationTreeRangeIterator FMovieSceneEvaluationTree::IterateFromLowerBound(TRangeBound<FFrameNumber> InStartingLowerBound) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468844)

Комментарий исходника

```
Start iterating this tree from the specified lower boundary

@param InStartingLowerBound The lowerbound at which we should start iterating
@return A bi-directional iterator that is set to the unique range that overlaps the specified lowerbound
```

<a id="sym-1474075"></a>

## FMovieSceneEvaluationTree::GetRootNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 376 · function

```
const FMovieSceneEvaluationTreeNode & FMovieSceneEvaluationTree::GetRootNode() const
```

Границы Ctags · строки 376–379

```
378 Возвращает RootNode
```

<a id="sym-1474076"></a>

## FMovieSceneEvaluationTree::GetNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 385 · function

```
FMovieSceneEvaluationTreeNode & FMovieSceneEvaluationTree::GetNode(FMovieSceneEvaluationTreeNodeHandle Handle)
```

Границы Ctags · строки 385–389

```
387 Вызывает check(IsValid(Handle))
388 Возвращает GetNode(Handle.GetHandle(), Handle.GetChildIndex())
```

<a id="sym-1474077"></a>

## FMovieSceneEvaluationTree::GetNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 395 · function

```
const FMovieSceneEvaluationTreeNode & FMovieSceneEvaluationTree::GetNode(FMovieSceneEvaluationTreeNodeHandle Handle) const
```

Границы Ctags · строки 395–399

```
397 Вызывает check(IsValid(Handle))
398 Возвращает GetNode(Handle.GetHandle(), Handle.GetChildIndex())
```

<a id="sym-1474078"></a>

## FMovieSceneEvaluationTree::GetChildren

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 407 · prototype

```
TArrayView<const FMovieSceneEvaluationTreeNode> FMovieSceneEvaluationTree::GetChildren(const FMovieSceneEvaluationTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468841)

Комментарий исходника

```
Get the children associated with the specified node

@param InNode		The node to get children for
@return Array view of the node's children
```

<a id="sym-1474079"></a>

## FMovieSceneEvaluationTree::GetChildren

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 415 · prototype

```
TArrayView<FMovieSceneEvaluationTreeNode> FMovieSceneEvaluationTree::GetChildren(const FMovieSceneEvaluationTreeNode & InNode)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468842)

Комментарий исходника

```
Get the children associated with the specified node

@param InNode		The node to get children for
@return Array view of the node's children
```

<a id="sym-1474080"></a>

## FMovieSceneEvaluationTree::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 423 · function

```
bool FMovieSceneEvaluationTree::IsValid(FMovieSceneEvaluationTreeNodeHandle Handle) const
```

AST · строки 423–426

```
425 Возвращает Handle.GetHandle().IsValid() ? ChildNodes.Get(Handle.GetHandle()).IsValidIndex(Handle.GetChildIndex()) : Handle.GetChildIndex() == 0
```

<a id="sym-1474081"></a>

## FMovieSceneEvaluationTree::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 428 · function

```
void FMovieSceneEvaluationTree::Reset()
```

AST · строки 428–432

```
430 Записывает в RootNode.DataID значение RootNode.ChildrenID = FEvaluationTreeEntryHandle()
431 Вызывает ChildNodes.Reset()
```

<a id="sym-1474082"></a>

## FMovieSceneEvaluationTree::AddTimeRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 439 · prototype

```
void FMovieSceneEvaluationTree::AddTimeRange(TRange<FFrameNumber> InTimeRange)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468846)

Комментарий исходника

```
Insert the specified time range into this tree

@param InTimeRange 		The time range to add to the tree
```

<a id="sym-1474083"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 444 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneEvaluationTree & In)
```

Границы Ctags · строки 444–447

```
446 Возвращает Ar << In.RootNode << In.ChildNodes
```

<a id="sym-1474084"></a>

## FMovieSceneEvaluationTree::GetNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 455 · function

```
FMovieSceneEvaluationTreeNode & FMovieSceneEvaluationTree::GetNode(FEvaluationTreeEntryHandle ChildrenID,int32 Index)
```

Границы Ctags · строки 455–458

```
457 Возвращает ChildrenID.IsValid() ? ChildNodes.Get(ChildrenID)[Index] : RootNode
```

<a id="sym-1474085"></a>

## FMovieSceneEvaluationTree::GetNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 464 · function

```
const FMovieSceneEvaluationTreeNode & FMovieSceneEvaluationTree::GetNode(FEvaluationTreeEntryHandle ChildrenID,int32 Index) const
```

Границы Ctags · строки 464–467

```
466 Возвращает ChildrenID.IsValid() ? ChildNodes.Get(ChildrenID)[Index] : RootNode
```

<a id="sym-1474086"></a>

## FMovieSceneEvaluationTree::AddTimeRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 477 · prototype

```
void FMovieSceneEvaluationTree::AddTimeRange(TRange<FFrameNumber> InTimeRange,const IMovieSceneEvaluationTreeNodeOperator & InOperator,FMovieSceneEvaluationTreeNodeHandle InParent,const TFunctionRef<bool (FMovieSceneEvaluationTreeNodeHandle)> * Predicate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468848)

Комментарий исходника

```
Insert the specified time range into this tree

@param InTimeRange 		The time range to add to the tree
@param InOperator 		Operator implementation to call for each node that is relevant to the time range
@param InParent 			The current parent node
@param InPredicate 		(Optional) Predicate that determines whether the time should be added for a particular point
```

<a id="sym-1474087"></a>

## FMovieSceneEvaluationTree::InsertNewChild

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 487 · prototype

```
void FMovieSceneEvaluationTree::InsertNewChild(TRange<FFrameNumber> InEffectiveRange,const IMovieSceneEvaluationTreeNodeOperator & InOperator,int32 InsertIndex,FMovieSceneEvaluationTreeNodeHandle InParent)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468845)

Комментарий исходника

```
Helper function that creates a new child for the specified parent node

@param InEffectiveRange 	The time range that this child should represent. Must not overlap any other child's time range.
@param InOperator 		Operator implementation to call for the new child node
@param InsertIndex		The index at which to insert the new child (children must be sorted)
@param InParent 			The node to add the child to
```

<a id="sym-1474088"></a>

## FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 502 · prototype

```
FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator(const FMovieSceneEvaluationTree & InTree)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468834)

Комментарий исходника

```
Iterate the tree from -infinity
```

<a id="sym-1474089"></a>

## FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 505 · prototype

```
FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator(const FMovieSceneEvaluationTree & InTree,TRangeBound<FFrameNumber> StartingBound)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468835)

Комментарий исходника

```
Iterate the tree ranges starting at the range that overlaps the specified lower bound
```

<a id="sym-1474090"></a>

## FMovieSceneEvaluationTreeRangeIterator::operator ++

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 508 · function

```
FMovieSceneEvaluationTreeRangeIterator & FMovieSceneEvaluationTreeRangeIterator::operator ++()
```

Границы Ctags · строки 508–512

```
510 Вызывает Iter(true)
511 Возвращает *this
```

<a id="sym-1474091"></a>

## FMovieSceneEvaluationTreeRangeIterator::operator --

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 515 · function

```
FMovieSceneEvaluationTreeRangeIterator & FMovieSceneEvaluationTreeRangeIterator::operator --()
```

Границы Ctags · строки 515–519

```
517 Вызывает Iter(false)
518 Возвращает *this
```

<a id="sym-1474092"></a>

## FMovieSceneEvaluationTreeRangeIterator::Next

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 522 · function

```
FMovieSceneEvaluationTreeRangeIterator FMovieSceneEvaluationTreeRangeIterator::Next() const
```

AST · строки 522–526

```
524 Объявляет — FMovieSceneEvaluationTreeRangeIterator N = *this;
525 Возвращает ++N
```

<a id="sym-1474093"></a>

## FMovieSceneEvaluationTreeRangeIterator::Previous

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 529 · function

```
FMovieSceneEvaluationTreeRangeIterator FMovieSceneEvaluationTreeRangeIterator::Previous() const
```

AST · строки 529–533

```
531 Объявляет — FMovieSceneEvaluationTreeRangeIterator P = *this;
532 Возвращает --P
```

<a id="sym-1474094"></a>

## FMovieSceneEvaluationTreeRangeIterator::Range

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 536 · function

```
TRange<FFrameNumber> FMovieSceneEvaluationTreeRangeIterator::Range() const
```

AST · строки 536–539

```
538 Возвращает CurrentRange
```

<a id="sym-1474095"></a>

## FMovieSceneEvaluationTreeRangeIterator::Node

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 542 · function

```
FMovieSceneEvaluationTreeNodeHandle FMovieSceneEvaluationTreeRangeIterator::Node() const
```

AST · строки 542–545

```
544 Возвращает CurrentNodeHandle
```

<a id="sym-1474096"></a>

## FMovieSceneEvaluationTreeRangeIterator::operator bool

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 548 · function

```
FMovieSceneEvaluationTreeRangeIterator::operator bool() const
```

Возвращает результат CurrentNodeHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 548–551

```
550 Возвращает CurrentNodeHandle.IsValid()
```

<a id="sym-1474097"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 556 · function

```
bool operator ==(const FMovieSceneEvaluationTreeRangeIterator & Lhs,const FMovieSceneEvaluationTreeRangeIterator & Rhs)
```

AST · строки 556–559

```
558 Возвращает Lhs.Tree == Rhs.Tree && Lhs.CurrentNodeHandle == Rhs.CurrentNodeHandle && Lhs.CurrentRange == Rhs.CurrentRange
```

<a id="sym-1474098"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 560 · function

```
bool operator !=(const FMovieSceneEvaluationTreeRangeIterator & Lhs,const FMovieSceneEvaluationTreeRangeIterator & Rhs)
```

AST · строки 560–563

```
562 Возвращает Lhs.Tree != Rhs.Tree || Lhs.CurrentNodeHandle != Rhs.CurrentNodeHandle || Lhs.CurrentRange != Rhs.CurrentRange
```

<a id="sym-1474099"></a>

## FMovieSceneEvaluationTreeRangeIterator::CompareBound

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 566 · function

```
bool FMovieSceneEvaluationTreeRangeIterator::CompareBound(bool bForwards,TRange<FFrameNumber> Range,TRangeBound<FFrameNumber> Bound)
```

AST · строки 566–569

```
568 Возвращает bForwards ? Range.GetLowerBound() == Bound : Range.GetUpperBound() == Bound
```

<a id="sym-1474100"></a>

## FMovieSceneEvaluationTreeRangeIterator::GetLeadingBound

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 572 · function

```
TRangeBound<FFrameNumber> FMovieSceneEvaluationTreeRangeIterator::GetLeadingBound(bool bForwards,TRange<FFrameNumber> Range)
```

AST · строки 572–575

```
574 Возвращает bForwards ? Range.GetLowerBound() : Range.GetUpperBound()
```

<a id="sym-1474101"></a>

## FMovieSceneEvaluationTreeRangeIterator::GetTrailingBound

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 578 · function

```
TRangeBound<FFrameNumber> FMovieSceneEvaluationTreeRangeIterator::GetTrailingBound(bool bForwards,TRange<FFrameNumber> Range)
```

AST · строки 578–581

```
580 Возвращает bForwards ? Range.GetUpperBound() : Range.GetLowerBound()
```

<a id="sym-1474102"></a>

## FMovieSceneEvaluationTreeRangeIterator::Iter

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 584 · prototype

```
void FMovieSceneEvaluationTreeRangeIterator::Iter(bool bForwards)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468837)

Комментарий исходника

```
Iterate onto the next range based on whether we're going forwards or backwards
```

<a id="sym-1474103"></a>

## FMovieSceneEvaluationTreeRangeIterator::FindNextChild

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 587 · prototype

```
FMovieSceneEvaluationTreeNodeHandle FMovieSceneEvaluationTreeRangeIterator::FindNextChild(FMovieSceneEvaluationTreeNodeHandle ParentNodeHandle,TRangeBound<FFrameNumber> PredicateBound,bool bForwards)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468838)

Комментарий исходника

```
Find the next child within the given parent that is >= the specified bound based on whether we're going forwards or backwards
```

<a id="sym-1474104"></a>

## TMovieSceneEvaluationTree::IsEmpty

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 608 · function

```
bool TMovieSceneEvaluationTree::IsEmpty() const
```

AST · строки 608–611

```
610 Возвращает GetChildren(GetRootNode()).Num() == 0 && GetDataForSingleNode(GetRootNode()).Num() == 0
```

<a id="sym-1474105"></a>

## TMovieSceneEvaluationTree::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 618 · function

```
void TMovieSceneEvaluationTree::Add(TRange<FFrameNumber> InTimeRange)
```

AST · строки 618–627

```
620 Операция — struct FNullOperator : IMovieSceneEvaluationTreeNodeOperator { virtual void operator()(FMovieSceneEvaluationTreeNode& InNode) const override {} }
626 Вызывает AddTimeRange(InTimeRange, FNullOperator(), FMovieSceneEvaluationTreeNodeHandle::Root(), nullptr)
```

<a id="sym-1474106"></a>

## TMovieSceneEvaluationTree::Add::FNullOperator::operator ()

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 622 · function

```
void TMovieSceneEvaluationTree::Add::FNullOperator::operator ()(FMovieSceneEvaluationTreeNode & InNode) const
```

AST · строки 622–623

```
623 Пустое тело функции.
```

<a id="sym-1474107"></a>

## TMovieSceneEvaluationTree::AddUnique

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 635 · function

```
void TMovieSceneEvaluationTree::AddUnique(TRange<FFrameNumber> InTimeRange,DataType InData)
```

AST · строки 635–638

```
637 Вызывает AddTimeRange(InTimeRange, FAddUniqueOperator(*this, MoveTemp(InData)), FMovieSceneEvaluationTreeNodeHandle::Root(), nullptr)
```

<a id="sym-1474108"></a>

## TMovieSceneEvaluationTree::AddIfEmpty

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 646 · function

```
void TMovieSceneEvaluationTree::AddIfEmpty(TRange<FFrameNumber> InTimeRange,DataType InData)
```

AST · строки 646–651

```
648 Вызывает AddSelective(InTimeRange, MoveTemp(InData), [this](FMovieSceneEvaluationTreeNodeHandle InNodeHandle){ return this->GetAllData(InNodeHandle).IsValid() == false; })
```

<a id="sym-1474109"></a>

## TMovieSceneEvaluationTree::AddIfEmpty::__anonbe1e21960102

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 648 · function

```
TMovieSceneEvaluationTree::AddIfEmpty::__anonbe1e21960102(FMovieSceneEvaluationTreeNodeHandle InNodeHandle)
```

Лямбда AST · строки 648–650

```
648 Захват лямбды — [this]
649 Возвращает this->GetAllData(InNodeHandle).IsValid() == false
```

<a id="sym-1474110"></a>

## TMovieSceneEvaluationTree::AddIfEmptySelective

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 659 · function

```
void TMovieSceneEvaluationTree::AddIfEmptySelective(TRange<FFrameNumber> InTimeRange,DataType InData,TFunctionRef<bool (FMovieSceneEvaluationTreeNodeHandle)> Predicate)
```

AST · строки 659–664

```
661 Вызывает AddSelective(InTimeRange, MoveTemp(InData), [this, &Predicate](FMovieSceneEvaluationTreeNodeHandle InNodeHandle){ return this->GetAllData(InNodeHandle).IsValid() && Predicate(InNodeHandle); })
```

<a id="sym-1474111"></a>

## TMovieSceneEvaluationTree::AddIfEmptySelective::__anonbe1e21960202

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 661 · function

```
TMovieSceneEvaluationTree::AddIfEmptySelective::__anonbe1e21960202(FMovieSceneEvaluationTreeNodeHandle InNodeHandle)
```

Лямбда AST · строки 661–663

```
661 Захват лямбды — [this, &Predicate]
662 Возвращает this->GetAllData(InNodeHandle).IsValid() && Predicate(InNodeHandle)
```

<a id="sym-1474112"></a>

## TMovieSceneEvaluationTree::AddSelective

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 672 · function

```
void TMovieSceneEvaluationTree::AddSelective(TRange<FFrameNumber> InTimeRange,DataType InData,TFunctionRef<bool (FMovieSceneEvaluationTreeNodeHandle)> Predicate)
```

AST · строки 672–675

```
674 Вызывает AddTimeRange(InTimeRange, FAddOperator(*this, MoveTemp(InData)), FMovieSceneEvaluationTreeNodeHandle::Root(), &Predicate)
```

<a id="sym-1474113"></a>

## TMovieSceneEvaluationTree::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 683 · function

```
void TMovieSceneEvaluationTree::Add(TRange<FFrameNumber> InTimeRange,DataType InData)
```

AST · строки 683–686

```
685 Вызывает AddTimeRange(InTimeRange, FAddOperator(*this, MoveTemp(InData)), FMovieSceneEvaluationTreeNodeHandle::Root(), nullptr)
```

<a id="sym-1474114"></a>

## TMovieSceneEvaluationTree::Compact

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 691 · function

```
void TMovieSceneEvaluationTree::Compact()
```

AST · строки 691–695

```
693 Вызывает ChildNodes.Compact()
694 Вызывает Data.Compact()
```

<a id="sym-1474115"></a>

## TMovieSceneEvaluationTree::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 700 · function

```
void TMovieSceneEvaluationTree::Reset()
```

AST · строки 700–704

```
702 Вызывает FMovieSceneEvaluationTree::Reset()
703 Вызывает Data.Reset()
```

<a id="sym-1474116"></a>

## TMovieSceneEvaluationTree::GetDataForSingleNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 709 · function

```
TArrayView<const DataType> TMovieSceneEvaluationTree::GetDataForSingleNode(const FMovieSceneEvaluationTreeNode & InNode) const
```

AST · строки 709–712

```
711 Возвращает InNode.DataID.IsValid() ? Data.Get(InNode.DataID) : TArrayView<const DataType>()
```

<a id="sym-1474117"></a>

## TMovieSceneEvaluationTree::GetMutableDataForSingleNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 717 · function

```
TArrayView<DataType> TMovieSceneEvaluationTree::GetMutableDataForSingleNode(const FMovieSceneEvaluationTreeNode & InNode)
```

AST · строки 717–720

```
719 Возвращает InNode.DataID.IsValid() ? Data.Get(InNode.DataID) : TArrayView<DataType>()
```

<a id="sym-1474118"></a>

## TMovieSceneEvaluationTree::GetAllData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 727 · function

```
TMovieSceneEvaluationTreeDataIterator<DataType> TMovieSceneEvaluationTree::GetAllData(FMovieSceneEvaluationTreeNodeHandle NodeHandle) const
```

AST · строки 727–730

```
729 Возвращает TMovieSceneEvaluationTreeDataIterator<DataType>(*this, NodeHandle)
```

<a id="sym-1474119"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 735 · function

```
FArchive & operator <<(FArchive & Ar,TMovieSceneEvaluationTree<DataType> & In)
```

Границы Ctags · строки 735–739

```
737 Объявляет — auto& BaseTree = static_cast<FMovieSceneEvaluationTree&>(In);
738 Возвращает Ar << BaseTree << In.Data
```

<a id="sym-1474120"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 744 · function

```
bool operator ==(const TMovieSceneEvaluationTree<DataType> & A,const TMovieSceneEvaluationTree<DataType> & B)
```

AST · строки 744–747

```
746 Возвращает A.Data == B.Data && A.RootNode == B.RootNode && A.ChildNodes == B.ChildNodes
```

<a id="sym-1474121"></a>

## TMovieSceneEvaluationTree::FAddUniqueOperator::FAddUniqueOperator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 760 · function

```
TMovieSceneEvaluationTree::FAddUniqueOperator::FAddUniqueOperator(TMovieSceneEvaluationTree<DataType> & InTree,DataType && InDataToInsert)
```

AST · строки 760–760

```
760 Инициализирует — : Tree(InTree), DataToInsert(InDataToInsert)
760 Пустое тело функции.
```

<a id="sym-1474122"></a>

## TMovieSceneEvaluationTree::FAddUniqueOperator::operator ()

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 762 · function

```
void TMovieSceneEvaluationTree::FAddUniqueOperator::operator ()(FMovieSceneEvaluationTreeNode & InNode) const
```

AST · строки 762–775

```
765 Если (!InNode.DataID.IsValid())
767   Записывает в InNode.DataID значение Tree.Data.AllocateEntry(1)
770 Объявляет — TArrayView<const DataType> NodeData = Tree.Data.Get(InNode.DataID);
771 Если (!NodeData.Contains(DataToInsert))
773   Вызывает Tree.Data.Add(InNode.DataID, CopyTemp(DataToInsert))
```

<a id="sym-1474123"></a>

## TMovieSceneEvaluationTree::FAddOperator::FAddOperator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 783 · function

```
TMovieSceneEvaluationTree::FAddOperator::FAddOperator(TMovieSceneEvaluationTree<DataType> & InTree,DataType && InDataToInsert)
```

AST · строки 783–783

```
783 Инициализирует — : Tree(InTree), DataToInsert(InDataToInsert)
783 Пустое тело функции.
```

<a id="sym-1474124"></a>

## TMovieSceneEvaluationTree::FAddOperator::operator ()

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 785 · function

```
void TMovieSceneEvaluationTree::FAddOperator::operator ()(FMovieSceneEvaluationTreeNode & InNode) const
```

AST · строки 785–794

```
788 Если (!InNode.DataID.IsValid())
790   Записывает в InNode.DataID значение Tree.Data.AllocateEntry(1)
793 Вызывает Tree.Data.Add(InNode.DataID, CopyTemp(DataToInsert))
```

<a id="sym-1474125"></a>

## TMovieSceneEvaluationTreeDataIterator::TMovieSceneEvaluationTreeDataIterator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 807 · function

```
TMovieSceneEvaluationTreeDataIterator::TMovieSceneEvaluationTreeDataIterator(const TMovieSceneEvaluationTree<DataType> & InTree,FMovieSceneEvaluationTreeNodeHandle StartNode)
```

AST · строки 807–818

```
808 Инициализирует — : Tree(&InTree) , CurrentNode(StartNode.IsValid() ? &InTree.GetNode(StartNode) : nullptr) , DataIndex(0)
813 Цикл с условием — while (CurrentNode && !InTree.GetDataForSingleNode(*CurrentNode).IsValidIndex(DataIndex))
815   Записывает в CurrentNode значение CurrentNode->Parent.IsValid() ? &InTree.GetNode(CurrentNode->Parent) : nullptr
816   Записывает в DataIndex значение 0
```

<a id="sym-1474126"></a>

## TMovieSceneEvaluationTreeDataIterator::operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 821 · function

```
const DataType & TMovieSceneEvaluationTreeDataIterator::operator *() const
```

Границы Ctags · строки 821–824

```
823 Возвращает Tree->GetDataForSingleNode(*CurrentNode)[DataIndex]
```

<a id="sym-1474127"></a>

## TMovieSceneEvaluationTreeDataIterator::operator ->

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 827 · function

```
const DataType * TMovieSceneEvaluationTreeDataIterator::operator ->() const
```

AST · строки 827–830

```
829 Возвращает &Tree->GetDataForSingleNode(*CurrentNode)[DataIndex]
```

<a id="sym-1474128"></a>

## TMovieSceneEvaluationTreeDataIterator::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 833 · function

```
bool TMovieSceneEvaluationTreeDataIterator::IsValid() const
```

AST · строки 833–836

```
835 Возвращает CurrentNode && Tree->GetDataForSingleNode(*CurrentNode).IsValidIndex(DataIndex)
```

<a id="sym-1474129"></a>

## TMovieSceneEvaluationTreeDataIterator::operator bool

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 839 · function

```
TMovieSceneEvaluationTreeDataIterator::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 839–842

```
841 Возвращает IsValid()
```

<a id="sym-1474130"></a>

## TMovieSceneEvaluationTreeDataIterator::operator ++

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 845 · function

```
TMovieSceneEvaluationTreeDataIterator & TMovieSceneEvaluationTreeDataIterator::operator ++()
```

Границы Ctags · строки 845–856

```
847 Операция — ++DataIndex
850 Цикл с условием — while (CurrentNode && !Tree->GetDataForSingleNode(*CurrentNode).IsValidIndex(DataIndex))
852   Записывает в CurrentNode значение CurrentNode->Parent.IsValid() ? &Tree->GetNode(CurrentNode->Parent) : nullptr
853   Записывает в DataIndex значение 0
855 Возвращает *this
```

<a id="sym-1474131"></a>

## begin

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 859 · function

```
TMovieSceneEvaluationTreeDataIterator<DataType> begin(const TMovieSceneEvaluationTreeDataIterator<DataType> & In)
```

AST · строки 859–859

```
859 Возвращает In
```

<a id="sym-1474132"></a>

## end

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 860 · function

```
TMovieSceneEvaluationTreeDataIterator<DataType> end(const TMovieSceneEvaluationTreeDataIterator<DataType> & In)
```

AST · строки 860–860

```
860 Возвращает TMovieSceneEvaluationTreeDataIterator<DataType>(*In.Tree, FMovieSceneEvaluationTreeNodeHandle::Invalid())
```

<a id="sym-1474133"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 862 · function

```
bool operator ==(const TMovieSceneEvaluationTreeDataIterator<DataType> & A,const TMovieSceneEvaluationTreeDataIterator<DataType> & B)
```

AST · строки 862–862

```
862 Возвращает A.Tree == B.Tree && A.CurrentNode == B.CurrentNode && A.DataIndex == B.DataIndex
```

<a id="sym-1474134"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 863 · function

```
bool operator !=(const TMovieSceneEvaluationTreeDataIterator<DataType> & A,const TMovieSceneEvaluationTreeDataIterator<DataType> & B)
```

AST · строки 863–863

```
863 Возвращает A.Tree != B.Tree || A.CurrentNode != B.CurrentNode || A.DataIndex != B.DataIndex
```

<a id="sym-1474135"></a>

## TEvaluationTreeEntryContainer::AllocateEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 875 · function

```
FEvaluationTreeEntryHandle TEvaluationTreeEntryContainer::AllocateEntry(int32 InitialCapacity)
```

AST · строки 875–881

```
877 Объявляет — FEvaluationTreeEntryHandle ID{ Entries.Num() };
878 Вызывает Entries.Add(FEntry{Items.Num(), 0, InitialCapacity})
879 Вызывает Items.SetNum(Items.Num() + InitialCapacity)
880 Возвращает ID
```

<a id="sym-1474136"></a>

## TEvaluationTreeEntryContainer::Get

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 884 · function

```
TArrayView<ElementType> TEvaluationTreeEntryContainer::Get(FEvaluationTreeEntryHandle ID)
```

AST · строки 884–888

```
886 Объявляет — const FEntry& Entry = Entries[ID.EntryIndex];
887 Возвращает TArrayView<ElementType>(&Items[Entry.StartIndex], Entry.Size)
```

<a id="sym-1474137"></a>

## TEvaluationTreeEntryContainer::Get

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 891 · function

```
TArrayView<const ElementType> TEvaluationTreeEntryContainer::Get(FEvaluationTreeEntryHandle ID) const
```

AST · строки 891–895

```
893 Объявляет — const FEntry& Entry = Entries[ID.EntryIndex];
894 Возвращает TArrayView<const ElementType>(&Items[Entry.StartIndex], Entry.Size)
```

<a id="sym-1474138"></a>

## TEvaluationTreeEntryContainer::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 898 · function

```
void TEvaluationTreeEntryContainer::Add(FEvaluationTreeEntryHandle ID,ElementType && Element)
```

AST · строки 898–908

```
900 Объявляет — FEntry& Entry = Entries[ID.EntryIndex];
901 Если (Entry.Size+1 > Entry.Capacity)
903   Вызывает ReserveEntry(ID, FMath::Max<int32>(Entry.Capacity*2, 2))
906 Записывает в Items[Entry.StartIndex + Entry.Size] значение MoveTemp(Element)
907 Операция — ++Entry.Size
```

<a id="sym-1474139"></a>

## TEvaluationTreeEntryContainer::Insert

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 911 · function

```
void TEvaluationTreeEntryContainer::Insert(FEvaluationTreeEntryHandle ID,int32 Index,ElementType && Element)
```

AST · строки 911–934

```
913 Объявляет — FEntry& Entry = Entries[ID.EntryIndex];
914 Если (Entry.Size+1 > Entry.Capacity)
916   Вызывает ReserveEntry(ID, FMath::Max<int32>(Entry.Capacity*2, 2))
919 Записывает в Index значение FMath::Clamp(Index, 0, Entry.Capacity-1)
922 Если (Index <= Entry.Size-1)
924   Объявляет — ElementType* OldLocation = &Items[Entry.StartIndex + Index];
925   Объявляет — void* NewLocation = &Items[Entry.StartIndex + Index + 1];
927   Вызывает RelocateConstructItems<ElementType>(NewLocation, OldLocation, Entry.Size - Index)
928   Вызывает DefaultConstructItems<ElementType>((void*)OldLocation, 1)
932 Операция — ++Entry.Size
933 Записывает в Items[Entry.StartIndex + Index] значение MoveTemp(Element)
```

<a id="sym-1474140"></a>

## TEvaluationTreeEntryContainer::Compact

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 937 · function

```
void TEvaluationTreeEntryContainer::Compact()
```

AST · строки 937–959

```
939 Объявляет — TArray<ElementType> NewItems;
941 Перебор — for (FEntry& Entry : Entries)
943   Если (Entry.Size > 0)
945     Объявляет — const int32 OldIndex = Entry.StartIndex;
946     Записывает в Entry.StartIndex значение NewItems.Num()
948     Вызывает NewItems.Append(&Items[OldIndex], Entry.Size)
950   Иначе
952     Записывает в Entry.StartIndex значение INDEX_NONE
954   Записывает в Entry.Capacity значение Entry.Size
957 Вызывает NewItems.Shrink()
958 Записывает в Items значение MoveTemp(NewItems)
```

<a id="sym-1474141"></a>

## TEvaluationTreeEntryContainer::ReserveEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTree.h, строка 962 · function

```
void TEvaluationTreeEntryContainer::ReserveEntry(FEvaluationTreeEntryHandle ID,int32 NewCapacity)
```

AST · строки 962–981

```
964 Объявляет — FEntry& Entry = Entries[ID.EntryIndex];
967 Вызывает check(NewCapacity > Entry.Capacity)
968 Записывает в Entry.Capacity значение NewCapacity
970 Объявляет — int32 NewStartIndex = Items.Num();
973 Вызывает Items.SetNum(Items.Num() + Entry.Capacity)
975 Объявляет — ElementType* OldLocation = &Items[Entry.StartIndex];
976 Объявляет — void* NewLocation = &Items[NewStartIndex];
977 Вызывает RelocateConstructItems<ElementType>(NewLocation, OldLocation, Entry.Size)
978 Вызывает DefaultConstructItems<ElementType>((void*)OldLocation, Entry.Size)
980 Записывает в Entry.StartIndex значение NewStartIndex
```

<a id="sym-1474142"></a>

## FMovieSceneExecutionTokens::FMovieSceneExecutionTokens

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 36 · function

```
FMovieSceneExecutionTokens::FMovieSceneExecutionTokens()
```

AST · строки 36–39

```
37 Инициализирует — : Context(FMovieSceneEvaluationRange(FFrameTime(0), FFrameRate()), EMovieScenePlayerStatus::Stopped)
38 Пустое тело функции.
```

<a id="sym-1474143"></a>

## FMovieSceneExecutionTokens::FMovieSceneExecutionTokens

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 41 · prototype

```
FMovieSceneExecutionTokens::FMovieSceneExecutionTokens(const FMovieSceneExecutionTokens &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474144"></a>

## FMovieSceneExecutionTokens::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 42 · prototype

```
FMovieSceneExecutionTokens & FMovieSceneExecutionTokens::operator =(const FMovieSceneExecutionTokens &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474145"></a>

## FMovieSceneExecutionTokens::FMovieSceneExecutionTokens

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 44 · prototype

```
FMovieSceneExecutionTokens::FMovieSceneExecutionTokens(FMovieSceneExecutionTokens &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474146"></a>

## FMovieSceneExecutionTokens::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 45 · prototype

```
FMovieSceneExecutionTokens & FMovieSceneExecutionTokens::operator =(FMovieSceneExecutionTokens &&)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1474147"></a>

## FMovieSceneExecutionTokens::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 51 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TRemoveReference<T>::Type,const IMovieSceneExecutionToken>::Value>::Type FMovieSceneExecutionTokens::Add(T && InToken)
```

AST · строки 51–55

```
53 Вызывает check(Scope.Key.IsValid() && Operand.IsValid())
54 Вызывает OrderedTokens.Add(FEntry(Operand, Scope, Context, Forward<T>(InToken)))
```

<a id="sym-1474148"></a>

## FMovieSceneExecutionTokens::AddShared

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 61 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TRemoveReference<T>::Type,const IMovieSceneSharedExecutionToken>::Value>::Type FMovieSceneExecutionTokens::AddShared(FMovieSceneSharedDataId ID,T && InToken)
```

AST · строки 61–65

```
63 Вызывает checkf(!SharedTokens.Contains(ID), TEXT("Already added a shared token of this type"))
64 Вызывает SharedTokens.Add(ID, MoveTemp(InToken))
```

<a id="sym-1474149"></a>

## FMovieSceneExecutionTokens::FindShared

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 70 · function

```
IMovieSceneSharedExecutionToken * FMovieSceneExecutionTokens::FindShared(FMovieSceneSharedDataId ID)
```

AST · строки 70–74

```
72 Объявляет — auto* Existing = SharedTokens.Find(ID);
73 Возвращает Existing ? Existing->GetPtr() : nullptr
```

<a id="sym-1474150"></a>

## FMovieSceneExecutionTokens::GetBlendingAccumulator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 82 · function

```
FMovieSceneBlendingAccumulator & FMovieSceneExecutionTokens::GetBlendingAccumulator()
```

Границы Ctags · строки 82–85

```
84 Возвращает BlendingAccumulator
```

<a id="sym-1474151"></a>

## FMovieSceneExecutionTokens::GetBlendingAccumulator

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 91 · function

```
const FMovieSceneBlendingAccumulator & FMovieSceneExecutionTokens::GetBlendingAccumulator() const
```

Границы Ctags · строки 91–94

```
93 Возвращает BlendingAccumulator
```

<a id="sym-1474152"></a>

## FMovieSceneExecutionTokens::BlendToken

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 104 · function

```
void FMovieSceneExecutionTokens::BlendToken(FMovieSceneBlendingActuatorID InActuatorTypeID,TBlendableToken<ActuatorDataType> && InToken)
```

AST · строки 104–107

```
106 Вызывает BlendingAccumulator.BlendToken(Operand, InActuatorTypeID, Scope, Context, MoveTemp(InToken))
```

<a id="sym-1474153"></a>

## FMovieSceneExecutionTokens::Apply

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 112 · prototype

```
void FMovieSceneExecutionTokens::Apply(const FMovieSceneContext & RootContext,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468860)

Комментарий исходника

```
Apply all execution tokens in order, followed by blended tokens
```

<a id="sym-1474154"></a>

## FMovieSceneExecutionTokens::SetOperand

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 119 · function

```
void FMovieSceneExecutionTokens::SetOperand(const FMovieSceneEvaluationOperand & InOperand)
```

Выполняет присваивание Operand из InOperand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в Operand значение InOperand
```

<a id="sym-1474155"></a>

## FMovieSceneExecutionTokens::SetCurrentScope

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 127 · function

```
void FMovieSceneExecutionTokens::SetCurrentScope(const FMovieSceneEvaluationScope & InScope)
```

Выполняет присваивание Scope из InScope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в Scope значение InScope
```

<a id="sym-1474156"></a>

## FMovieSceneExecutionTokens::SetContext

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 135 · function

```
void FMovieSceneExecutionTokens::SetContext(const FMovieSceneContext & InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в Context значение InContext
```

<a id="sym-1474157"></a>

## FMovieSceneExecutionTokens::GetCurrentScope

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 143 · function

```
FMovieSceneEvaluationScope FMovieSceneExecutionTokens::GetCurrentScope() const
```

AST · строки 143–146

```
145 Возвращает Scope
```

<a id="sym-1474158"></a>

## FMovieSceneExecutionTokens::FEntry::FEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 152 · function

```
FMovieSceneExecutionTokens::FEntry::FEntry(const FMovieSceneEvaluationOperand & InOperand,const FMovieSceneEvaluationScope & InScope,const FMovieSceneContext & InContext,TInlineValue<IMovieSceneExecutionToken,64> && InToken)
```

AST · строки 152–158

```
153 Инициализирует — : Operand(InOperand) , Scope(InScope) , Context(InContext) , Token(MoveTemp(InToken))
157 Пустое тело функции.
```

<a id="sym-1474159"></a>

## FMovieSceneExecutionTokens::FEntry::FEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 160 · prototype

```
FMovieSceneExecutionTokens::FEntry::FEntry(FEntry &&)
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474160"></a>

## FMovieSceneExecutionTokens::FEntry::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneExecutionTokens.h, строка 161 · prototype

```
FEntry & FMovieSceneExecutionTokens::FEntry::operator =(FEntry &&)
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1474161"></a>

## FMovieSceneEvaluationRange::FMovieSceneEvaluationRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 37 · prototype

```
FMovieSceneEvaluationRange::FMovieSceneEvaluationRange(FFrameTime InTime,FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468862)

Комментарий исходника

```
Construct this range from a single fixed time
```

<a id="sym-1474162"></a>

## FMovieSceneEvaluationRange::FMovieSceneEvaluationRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 42 · prototype

```
FMovieSceneEvaluationRange::FMovieSceneEvaluationRange(TRange<FFrameTime> InRange,FFrameRate InFrameRate,EPlayDirection InDirection)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468863)

Комментарий исходника

```
Construct this range from a raw range and a direction
```

<a id="sym-1474163"></a>

## FMovieSceneEvaluationRange::FMovieSceneEvaluationRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 47 · prototype

```
FMovieSceneEvaluationRange::FMovieSceneEvaluationRange(FFrameTime InCurrentTime,FFrameTime InPreviousTime,FFrameRate InFrameRate,bool bInclusivePreviousTime=false,EPlayDirection PreferredDirection=EPlayDirection::Forwards)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468864)

Комментарий исходника

```
Construct this range from 2 times, and whether the range should include the previous time or not
```

<a id="sym-1474164"></a>

## FMovieSceneEvaluationRange::TimeRangeToNumberRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 52 · prototype

```
TRange<FFrameNumber> FMovieSceneEvaluationRange::TimeRangeToNumberRange(const TRange<FFrameTime> & InFrameTimeRange)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468867)

Комментарий исходника

```
Convert a frame time range to a frame number range comprising all the frame numbers traversed in the range
```

<a id="sym-1474165"></a>

## FMovieSceneEvaluationRange::NumberRangeToTimeRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 57 · prototype

```
TRange<FFrameTime> FMovieSceneEvaluationRange::NumberRangeToTimeRange(const TRange<FFrameNumber> & InFrameTimeRange)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468868)

Комментарий исходника

```
Convert a frame number range to a frame time range
```

<a id="sym-1474166"></a>

## FMovieSceneEvaluationRange::GetRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 62 · function

```
TRange<FFrameTime> FMovieSceneEvaluationRange::GetRange() const
```

AST · строки 62–65

```
64 Возвращает EvaluationRange
```

<a id="sym-1474167"></a>

## FMovieSceneEvaluationRange::GetFrameNumberRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 70 · function

```
TRange<FFrameNumber> FMovieSceneEvaluationRange::GetFrameNumberRange() const
```

Возвращает результат TimeRangeToNumberRange с аргументами EvaluationRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TimeRangeToNumberRange(EvaluationRange)
```

<a id="sym-1474168"></a>

## FMovieSceneEvaluationRange::GetTraversedFrameNumberRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 79 · prototype

```
TRange<FFrameNumber> FMovieSceneEvaluationRange::GetTraversedFrameNumberRange() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468866)

Комментарий исходника

```
Get the range of frame numbers traversed over this evaluation range by flooring the lower bound, and ceiling the upper bound.
For example: a time range of [1.5, 5.6] will yield the equivalent of [1, 6). A time range of (2.0, 2.9) will yield the equivalent of [2,3).
```

<a id="sym-1474169"></a>

## FMovieSceneEvaluationRange::GetDirection

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 84 · function

```
EPlayDirection FMovieSceneEvaluationRange::GetDirection() const
```

AST · строки 84–87

```
86 Возвращает Direction
```

<a id="sym-1474170"></a>

## FMovieSceneEvaluationRange::GetTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 92 · function

```
FFrameTime FMovieSceneEvaluationRange::GetTime() const
```

AST · строки 92–100

```
94 Если (TimeOverride != TNumericLimits<int32>::Lowest())
96   Возвращает TimeOverride
99 Возвращает Direction == EPlayDirection::Forwards ? EvaluationRange.GetUpperBoundValue() : EvaluationRange.GetLowerBoundValue()
```

<a id="sym-1474171"></a>

## FMovieSceneEvaluationRange::GetEvaluationFieldTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 106 · function

```
FFrameNumber FMovieSceneEvaluationRange::GetEvaluationFieldTime() const
```

AST · строки 106–118

```
108 Объявляет — TRange<FFrameNumber> Range = GetFrameNumberRange();
110 Если (Direction == EPlayDirection::Forwards)
112   Возвращает UE::MovieScene::DiscreteExclusiveUpper(Range)-1
114 Иначе
116   Возвращает UE::MovieScene::DiscreteInclusiveLower(Range)
```

<a id="sym-1474172"></a>

## FMovieSceneEvaluationRange::GetDelta

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 123 · function

```
FFrameTime FMovieSceneEvaluationRange::GetDelta() const
```

AST · строки 123–126

```
125 Возвращает EvaluationRange.Size<FFrameTime>()
```

<a id="sym-1474173"></a>

## FMovieSceneEvaluationRange::GetPreviousTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 131 · function

```
FFrameTime FMovieSceneEvaluationRange::GetPreviousTime() const
```

AST · строки 131–134

```
133 Возвращает Direction == EPlayDirection::Forwards ? EvaluationRange.GetLowerBoundValue() : EvaluationRange.GetUpperBoundValue()
```

<a id="sym-1474174"></a>

## FMovieSceneEvaluationRange::GetOffsetTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 139 · function

```
FFrameTime FMovieSceneEvaluationRange::GetOffsetTime(FFrameTime InOffset) const
```

AST · строки 139–143

```
141 Объявляет — FFrameTime Now = GetTime();
142 Возвращает Direction == EPlayDirection::Forwards ? Now + InOffset : Now - InOffset
```

<a id="sym-1474175"></a>

## FMovieSceneEvaluationRange::OverrideTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 148 · function

```
void FMovieSceneEvaluationRange::OverrideTime(FFrameNumber InTimeOverride)
```

Выполняет присваивание TimeOverride из InTimeOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в TimeOverride значение InTimeOverride
```

<a id="sym-1474176"></a>

## FMovieSceneEvaluationRange::GetFrameRate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 157 · function

```
FFrameRate FMovieSceneEvaluationRange::GetFrameRate() const
```

AST · строки 157–160

```
159 Возвращает CurrentFrameRate
```

<a id="sym-1474177"></a>

## FMovieSceneEvaluationRange::ResetRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 165 · prototype

```
void FMovieSceneEvaluationRange::ResetRange(const TRange<FFrameTime> & NewRange)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468865)

Комментарий исходника

```
Reset this range to a new range while retaining the current framerate and direction
```

<a id="sym-1474178"></a>

## FMovieSceneContext::FMovieSceneContext

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 188 · function

```
FMovieSceneContext::FMovieSceneContext()
```

AST · строки 188–200

```
189 Инициализирует — : FMovieSceneEvaluationRange(TRange<FFrameTime>::Empty(), FFrameRate(60, 1), EPlayDirection::Forwards) , Status(EMovieScenePlayerStatus::Stopped) , PrePostRollStartEndTime(TNumericLimits<int32>::Lowest()) , HierarchicalBias(0) , bHasJumped(false) , bHasLooped(false) , bSilent(false) , bSectionPreRoll(false) , bSectionPostRoll(false) , bHasPreRollEndTime(false) , bHasPostRollStartTime(false)
200 Пустое тело функции.
```

<a id="sym-1474179"></a>

## FMovieSceneContext::FMovieSceneContext

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 205 · function

```
FMovieSceneContext::FMovieSceneContext(FMovieSceneEvaluationRange InRange)
```

AST · строки 205–217

```
206 Инициализирует — : FMovieSceneEvaluationRange(InRange) , Status(EMovieScenePlayerStatus::Stopped) , PrePostRollStartEndTime(TNumericLimits<int32>::Lowest()) , HierarchicalBias(0) , bHasJumped(false) , bHasLooped(false) , bSilent(false) , bSectionPreRoll(false) , bSectionPostRoll(false) , bHasPreRollEndTime(false) , bHasPostRollStartTime(false)
217 Пустое тело функции.
```

<a id="sym-1474180"></a>

## FMovieSceneContext::FMovieSceneContext

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 222 · function

```
FMovieSceneContext::FMovieSceneContext(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type InStatus)
```

AST · строки 222–234

```
223 Инициализирует — : FMovieSceneEvaluationRange(InRange) , Status(InStatus) , PrePostRollStartEndTime(TNumericLimits<int32>::Lowest()) , HierarchicalBias(0) , bHasJumped(false) , bHasLooped(false) , bSilent(false) , bSectionPreRoll(false) , bSectionPostRoll(false) , bHasPreRollEndTime(false) , bHasPostRollStartTime(false)
234 Пустое тело функции.
```

<a id="sym-1474181"></a>

## FMovieSceneContext::GetStatus

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 239 · function

```
EMovieScenePlayerStatus::Type FMovieSceneContext::GetStatus() const
```

AST · строки 239–242

```
241 Возвращает Status
```

<a id="sym-1474182"></a>

## FMovieSceneContext::HasJumped

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 247 · function

```
bool FMovieSceneContext::HasJumped() const
```

AST · строки 247–250

```
249 Возвращает bHasJumped
```

<a id="sym-1474183"></a>

## FMovieSceneContext::HasLooped

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 256 · function

```
bool FMovieSceneContext::HasLooped() const
```

AST · строки 256–259

```
258 Возвращает bHasLooped
```

<a id="sym-1474184"></a>

## FMovieSceneContext::IsSilent

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 264 · function

```
bool FMovieSceneContext::IsSilent() const
```

AST · строки 264–267

```
266 Возвращает bSilent
```

<a id="sym-1474185"></a>

## FMovieSceneContext::GetRootToSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 272 · function

```
const FMovieSceneSequenceTransform & FMovieSceneContext::GetRootToSequenceTransform() const
```

Границы Ctags · строки 272–275

```
274 Возвращает RootToSequenceTransform
```

<a id="sym-1474186"></a>

## FMovieSceneContext::GetRootToSequenceWarpCounter

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 280 · function

```
const FMovieSceneWarpCounter & FMovieSceneContext::GetRootToSequenceWarpCounter() const
```

Границы Ctags · строки 280–283

```
282 Возвращает RootToSequenceWarpCounter
```

<a id="sym-1474187"></a>

## FMovieSceneContext::GetSequenceToRootTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 289 · prototype

```
FMovieSceneTimeTransform FMovieSceneContext::GetSequenceToRootTransform() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468870)

Комментарий исходника

```
Get the inverse transform of the current sub sequence, to transform local times back to root times.
```

<a id="sym-1474188"></a>

## FMovieSceneContext::GetSequenceToRootSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 294 · prototype

```
FMovieSceneInverseSequenceTransform FMovieSceneContext::GetSequenceToRootSequenceTransform() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468871)

Комментарий исходника

```
Get the inverse sequence transform of the current sub sequence, to transform local times back to root times.
```

<a id="sym-1474189"></a>

## FMovieSceneContext::ApplySectionPrePostRoll

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 302 · function

```
void FMovieSceneContext::ApplySectionPrePostRoll(bool bInLeadingRegion,bool bInTrailingRegion)
```

AST · строки 302–314

```
304 Если (Direction == EPlayDirection::Forwards)
306   Записывает в bSectionPreRoll значение bInLeadingRegion
307   Записывает в bSectionPostRoll значение bInTrailingRegion
309 Иначе
311   Записывает в bSectionPreRoll значение bInTrailingRegion
312   Записывает в bSectionPostRoll значение bInLeadingRegion
```

<a id="sym-1474190"></a>

## FMovieSceneContext::SetHasJumped

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 321 · function

```
FMovieSceneContext & FMovieSceneContext::SetHasJumped(bool bInHasJumped)
```

Границы Ctags · строки 321–325

```
323 Записывает в bHasJumped значение bInHasJumped
324 Возвращает *this
```

<a id="sym-1474191"></a>

## FMovieSceneContext::SetHasLooped

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 331 · function

```
FMovieSceneContext & FMovieSceneContext::SetHasLooped(bool bInHasLooped)
```

Границы Ctags · строки 331–335

```
333 Записывает в bHasLooped значение bInHasLooped
334 Возвращает *this
```

<a id="sym-1474192"></a>

## FMovieSceneContext::SetIsSilent

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 340 · function

```
FMovieSceneContext & FMovieSceneContext::SetIsSilent(bool bInIsSilent)
```

Границы Ctags · строки 340–344

```
342 Записывает в bSilent значение bInIsSilent
343 Возвращает *this
```

<a id="sym-1474193"></a>

## FMovieSceneContext::Clamp

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 349 · function

```
FMovieSceneContext FMovieSceneContext::Clamp(TRange<FFrameTime> NewRange) const
```

AST · строки 349–354

```
351 Объявляет — FMovieSceneContext NewContext = *this;
352 Записывает в NewContext.EvaluationRange значение TRange<FFrameTime>::Intersection(NewRange, NewContext.EvaluationRange)
353 Возвращает NewContext
```

<a id="sym-1474194"></a>

## FMovieSceneContext::Transform

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 359 · prototype

```
FMovieSceneContext FMovieSceneContext::Transform(const FMovieSceneSequenceTransform & InTransform,FFrameRate NewFrameRate) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468869)

Комментарий исходника

```
Transform this context to a different sub sequence space
```

<a id="sym-1474195"></a>

## FMovieSceneContext::SetHierarchicalBias

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 365 · function

```
void FMovieSceneContext::SetHierarchicalBias(int32 InHierarchicalBias)
```

Выполняет присваивание HierarchicalBias из InHierarchicalBias. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в HierarchicalBias значение InHierarchicalBias
```

<a id="sym-1474196"></a>

## FMovieSceneContext::GetHierarchicalBias

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 374 · function

```
int32 FMovieSceneContext::GetHierarchicalBias() const
```

AST · строки 374–377

```
376 Возвращает HierarchicalBias
```

<a id="sym-1474197"></a>

## FMovieSceneContext::IsPreRoll

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 385 · function

```
bool FMovieSceneContext::IsPreRoll() const
```

AST · строки 385–388

```
387 Возвращает bHasPreRollEndTime || bSectionPreRoll
```

<a id="sym-1474198"></a>

## FMovieSceneContext::IsPostRoll

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 394 · function

```
bool FMovieSceneContext::IsPostRoll() const
```

AST · строки 394–397

```
396 Возвращает bHasPostRollStartTime || bSectionPostRoll
```

<a id="sym-1474199"></a>

## FMovieSceneContext::HasPreRollEndTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 403 · function

```
bool FMovieSceneContext::HasPreRollEndTime() const
```

AST · строки 403–406

```
405 Возвращает bHasPreRollEndTime
```

<a id="sym-1474200"></a>

## FMovieSceneContext::HasPostRollStartTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 412 · function

```
bool FMovieSceneContext::HasPostRollStartTime() const
```

AST · строки 412–415

```
414 Возвращает bHasPostRollStartTime
```

<a id="sym-1474201"></a>

## FMovieSceneContext::GetPreRollEndFrame

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 421 · function

```
FFrameNumber FMovieSceneContext::GetPreRollEndFrame() const
```

AST · строки 421–425

```
423 Вызывает checkf(bHasPreRollEndTime, TEXT("It's invalid to call GetPreRollEndFrame() without first checking HasPreRollEndTime()"))
424 Возвращает PrePostRollStartEndTime
```

<a id="sym-1474202"></a>

## FMovieSceneContext::GetPostRollStartFrame

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 431 · function

```
FFrameNumber FMovieSceneContext::GetPostRollStartFrame() const
```

AST · строки 431–435

```
433 Вызывает checkf(bHasPostRollStartTime, TEXT("It's invalid to call GetPostRollStartFrame() without first checking HasPostRollStartTime()"))
434 Возвращает PrePostRollStartEndTime
```

<a id="sym-1474203"></a>

## FMovieSceneContext::ReportOuterSectionRanges

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 443 · function

```
void FMovieSceneContext::ReportOuterSectionRanges(TRange<FFrameNumber> InLeadingRange,TRange<FFrameNumber> InTrailingRange)
```

AST · строки 443–465

```
445 Объявляет — const FFrameNumber Now = GetTime().FrameNumber;
446 Если (InLeadingRange.Contains(Now) && InLeadingRange.HasUpperBound())
448   Записывает в PrePostRollStartEndTime значение InLeadingRange.GetUpperBoundValue()
450   Записывает в bHasPreRollEndTime значение Direction == EPlayDirection::Forwards
451   Записывает в bHasPostRollStartTime значение !bHasPreRollEndTime
453 Иначе
453   Если (InTrailingRange.Contains(Now) && InTrailingRange.HasLowerBound())
455     Записывает в PrePostRollStartEndTime значение InTrailingRange.GetLowerBoundValue()
457     Записывает в bHasPreRollEndTime значение Direction == EPlayDirection::Backwards
458     Записывает в bHasPostRollStartTime значение !bHasPreRollEndTime
460   Иначе
462     Записывает в bHasPreRollEndTime значение bHasPostRollStartTime = false
463     Записывает в PrePostRollStartEndTime значение FFrameNumber(TNumericLimits<int32>::Lowest())
```

<a id="sym-1474204"></a>

## FMovieScenePlaybackPosition::FMovieScenePlaybackPosition

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 511 · function

```
FMovieScenePlaybackPosition::FMovieScenePlaybackPosition()
```

AST · строки 511–513

```
512 Инициализирует — : InputRate(0,0), OutputRate(0,0), EvaluationType(EMovieSceneEvaluationType::WithSubFrames)
513 Пустое тело функции.
```

<a id="sym-1474205"></a>

## FMovieScenePlaybackPosition::GetEvaluationType

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 518 · function

```
EMovieSceneEvaluationType FMovieScenePlaybackPosition::GetEvaluationType() const
```

AST · строки 518–521

```
520 Возвращает EvaluationType
```

<a id="sym-1474206"></a>

## FMovieScenePlaybackPosition::GetInputRate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 526 · function

```
FFrameRate FMovieScenePlaybackPosition::GetInputRate() const
```

AST · строки 526–529

```
528 Возвращает InputRate
```

<a id="sym-1474207"></a>

## FMovieScenePlaybackPosition::GetOutputRate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 534 · function

```
FFrameRate FMovieScenePlaybackPosition::GetOutputRate() const
```

AST · строки 534–537

```
536 Возвращает OutputRate
```

<a id="sym-1474208"></a>

## FMovieScenePlaybackPosition::SetTimeBase

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 548 · prototype

```
void FMovieScenePlaybackPosition::SetTimeBase(FFrameRate InInputRate,FFrameRate InOutputRate,EMovieSceneEvaluationType InputEvaluationType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468873)

Комментарий исходника

```
Assign the input and output rates that frame times should be interpreted as.

@param InInputRate           The framerate to interpret any frame time provided to this class
@param InOutputRate          The framerate to use when returning any frame range from this class
@param InputEvaluationType   Whether we're using frame-locked or sub-frame evaluation
```

<a id="sym-1474209"></a>

## FMovieScenePlaybackPosition::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 554 · prototype

```
void FMovieScenePlaybackPosition::Reset(FFrameTime StartPos)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468874)

Комментарий исходника

```
Reset this position to the specified time.
@note Future calls to 'PlayTo' will include this time in its resulting evaluation range
```

<a id="sym-1474210"></a>

## FMovieScenePlaybackPosition::GetCurrentPosition

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 559 · function

```
FFrameTime FMovieScenePlaybackPosition::GetCurrentPosition() const
```

AST · строки 559–559

```
559 Возвращает CurrentPosition
```

<a id="sym-1474211"></a>

## FMovieScenePlaybackPosition::GetLastPlayEvalPostition

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 564 · function

```
TOptional<FFrameTime> FMovieScenePlaybackPosition::GetLastPlayEvalPostition() const
```

AST · строки 564–564

```
564 Возвращает PreviousPlayEvalPosition
```

<a id="sym-1474212"></a>

## FMovieScenePlaybackPosition::JumpTo

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 575 · prototype

```
FMovieSceneEvaluationRange FMovieScenePlaybackPosition::JumpTo(FFrameTime NewPosition,EPlayDirection PreferredDirection=EPlayDirection::Forwards)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468876)

Комментарий исходника

```
Jump to the specified input time.
@note Will reset previous play position. Any subsequent call to 'PlayTo' will include NewPosition.

@param NewPosition         The new frame time to set, in InputRate space
@return A range encompassing only the specified time, in OutputRate space.
```

<a id="sym-1474213"></a>

## FMovieScenePlaybackPosition::PlayTo

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 583 · prototype

```
FMovieSceneEvaluationRange FMovieScenePlaybackPosition::PlayTo(FFrameTime NewPosition,EPlayDirection PreferredDirection=EPlayDirection::Forwards)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468877)

Комментарий исходника

```
Play from the previously evaluated play time, to the specified time

@param NewPosition         The new frame time to set, in InputRate space
@return An evaluation range from the previously evaluated time to the specified time, in OutputRate space.
```

<a id="sym-1474214"></a>

## FMovieScenePlaybackPosition::GetLastRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 589 · prototype

```
TOptional<FMovieSceneEvaluationRange> FMovieScenePlaybackPosition::GetLastRange() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468878)

Комментарий исходника

```
Get a range that encompasses the last evaluated range in OutputRate space.
@return An optional evaluation range in OutputRate space.
```

<a id="sym-1474215"></a>

## FMovieScenePlaybackPosition::GetCurrentPositionAsRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 595 · prototype

```
FMovieSceneEvaluationRange FMovieScenePlaybackPosition::GetCurrentPositionAsRange() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468875)

Комментарий исходника

```
Get a range encompassing only the current time, if available (in OutputRate space)
@return An optional evaluation range in OutputRate space.
```

<a id="sym-1474216"></a>

## FMovieScenePlaybackPosition::CheckInvariants

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlayback.h, строка 602 · prototype

```
void FMovieScenePlaybackPosition::CheckInvariants() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468872)

Комментарий исходника

```
Check this class's invariants
```

<a id="sym-1474217"></a>

## UE::MovieScene::FPlaybackCapabilityPtr::ResolveOptional

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 35 · function

```
T * UE::MovieScene::FPlaybackCapabilityPtr::ResolveOptional() const
```

AST · строки 35–53

```
37 Если (Ptr)
39   Выбор ветви — switch (StorageMode)
41     Ветка EPlaybackCapabilityStorageMode::Inline
42       Возвращает static_cast<T*>(Ptr)
43     Ветка EPlaybackCapabilityStorageMode::RawPointer
44       Возвращает *static_cast<T**>(Ptr)
45     Ветка EPlaybackCapabilityStorageMode::SharedPointer
46       Возвращает static_cast<TSharedPtr<T>*>(Ptr)->Get()
47     Ветка default
48       Вызывает checkf(false, TEXT("Unexpected playback capability storage mode"))
49       Возвращает nullptr
52 Возвращает nullptr
```

<a id="sym-1474218"></a>

## UE::MovieScene::FPlaybackCapabilityPtr::ResolveChecked

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 56 · function

```
T & UE::MovieScene::FPlaybackCapabilityPtr::ResolveChecked() const
```

Границы Ctags · строки 56–72

```
58 Вызывает check(Ptr)
59 Выбор ветви — switch (StorageMode)
61   Ветка EPlaybackCapabilityStorageMode::Inline
62     Возвращает *static_cast<T*>(Ptr)
63   Ветка EPlaybackCapabilityStorageMode::RawPointer
64     Возвращает **static_cast<T**>(Ptr)
65   Ветка EPlaybackCapabilityStorageMode::SharedPointer
66     Возвращает *static_cast<TSharedPtr<T>*>(Ptr)->Get()
67   Ветка default
68     Вызывает checkf(false, TEXT("Unexpected playback capability storage mode"))
70     Возвращает *static_cast<T*>(Ptr)
```

<a id="sym-1474219"></a>

## UE::MovieScene::TPlaybackCapabilityInterfaceCast::InterfaceCast

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 83 · function

```
IPlaybackCapability * UE::MovieScene::TPlaybackCapabilityInterfaceCast::InterfaceCast(void * Ptr)
```

AST · строки 83–93

```
85 Если (TPointerIsConvertibleFromTo<StorageType, IPlaybackCapability>::Value)
87   Возвращает static_cast<IPlaybackCapability*>((StorageType*)Ptr)
89 Иначе
91   Возвращает nullptr
```

<a id="sym-1474220"></a>

## UE::MovieScene::TPlaybackCapabilityInterfaceCast::InterfaceCast

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 98 · function

```
IPlaybackCapability * UE::MovieScene::TPlaybackCapabilityInterfaceCast::InterfaceCast(void * Ptr)
```

AST · строки 98–109

```
100 Если (TPointerIsConvertibleFromTo<PointedType, IPlaybackCapability>::Value)
102   Объявляет — PointedType* TypedPtr = *(PointedType**)Ptr;
103   Возвращает static_cast<IPlaybackCapability*>(TypedPtr)
105 Иначе
107   Возвращает nullptr
```

<a id="sym-1474221"></a>

## UE::MovieScene::TPlaybackCapabilityInterfaceCast::InterfaceCast

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 114 · function

```
IPlaybackCapability * UE::MovieScene::TPlaybackCapabilityInterfaceCast::InterfaceCast(void * Ptr)
```

AST · строки 114–125

```
116 Если (TPointerIsConvertibleFromTo<PointedType, IPlaybackCapability>::Value)
118   Объявляет — TSharedPtr<PointedType>& TypedPtr = *(TSharedPtr<PointedType>*)Ptr;
119   Возвращает static_cast<IPlaybackCapability*>(TypedPtr.Get())
121 Иначе
123   Возвращает nullptr
```

<a id="sym-1474222"></a>

## UE::MovieScene::TPlaybackCapabilityDestructor::Destroy

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 133 · function

```
void UE::MovieScene::TPlaybackCapabilityDestructor::Destroy(void * Ptr)
```

AST · строки 133–137

```
135 Объявляет — StorageType* StoragePtr = (StorageType*)Ptr;
136 Вызывает StoragePtr->~StorageType()
```

<a id="sym-1474223"></a>

## UE::MovieScene::TPlaybackCapabilityHelpers::GetHelpers

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 150 · function

```
FPlaybackCapabilityHelpers UE::MovieScene::TPlaybackCapabilityHelpers::GetHelpers()
```

AST · строки 150–156

```
152 Объявляет — FPlaybackCapabilityHelpers Helpers;
153 Записывает в Helpers.InterfaceCast значение &TPlaybackCapabilityInterfaceCast<StorageType>::InterfaceCast
154 Записывает в Helpers.Destructor значение &TPlaybackCapabilityDestructor<StorageType>::Destroy
155 Возвращает Helpers
```

<a id="sym-1474224"></a>

## UE::MovieScene::TPlaybackCapabilityStorageTraits::GetStorageMode

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 166 · function

```
EPlaybackCapabilityStorageMode UE::MovieScene::TPlaybackCapabilityStorageTraits::GetStorageMode()
```

AST · строки 166–166

```
166 Возвращает EPlaybackCapabilityStorageMode::Inline
```

<a id="sym-1474225"></a>

## UE::MovieScene::TPlaybackCapabilityStorageTraits::ComputePointerOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 168 · function

```
uint8 UE::MovieScene::TPlaybackCapabilityStorageTraits::ComputePointerOffset(StorageType * StoragePtr)
```

AST · строки 168–176

```
170 Объявляет — const uint64 PointerOffset = reinterpret_cast<uint64>(static_cast<CapabilityType*>(StoragePtr)) - reinterpret_cast<uint64>(StoragePtr);
174 Вызывает check(PointerOffset <= TNumericLimits<uint8>::Max())
175 Возвращает static_cast<uint8>(PointerOffset)
```

<a id="sym-1474226"></a>

## UE::MovieScene::TPlaybackCapabilityStorageTraits::GetStorageMode

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 182 · function

```
EPlaybackCapabilityStorageMode UE::MovieScene::TPlaybackCapabilityStorageTraits::GetStorageMode()
```

AST · строки 182–182

```
182 Возвращает EPlaybackCapabilityStorageMode::RawPointer
```

<a id="sym-1474227"></a>

## UE::MovieScene::TPlaybackCapabilityStorageTraits::ComputePointerOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 184 · function

```
uint8 UE::MovieScene::TPlaybackCapabilityStorageTraits::ComputePointerOffset(CapabilityType ** StoragePtr)
```

AST · строки 184–184

```
184 Возвращает 0
```

<a id="sym-1474228"></a>

## UE::MovieScene::TPlaybackCapabilityStorageTraits::GetStorageMode

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 190 · function

```
EPlaybackCapabilityStorageMode UE::MovieScene::TPlaybackCapabilityStorageTraits::GetStorageMode()
```

AST · строки 190–190

```
190 Возвращает EPlaybackCapabilityStorageMode::SharedPointer
```

<a id="sym-1474229"></a>

## UE::MovieScene::TPlaybackCapabilityStorageTraits::ComputePointerOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 192 · function

```
uint8 UE::MovieScene::TPlaybackCapabilityStorageTraits::ComputePointerOffset(TSharedPtr<CapabilityType> * StoragePtr)
```

AST · строки 192–192

```
192 Возвращает 0
```

<a id="sym-1474230"></a>

## UE::MovieScene::FPlaybackCapabilityHeader::Resolve

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 221 · function

```
FPlaybackCapabilityPtr UE::MovieScene::FPlaybackCapabilityHeader::Resolve(void * InMemory) const
```

AST · строки 221–225

```
223 Объявляет — void* DerivedPointer = Capability.Resolve(InMemory);
224 Возвращает FPlaybackCapabilityPtr{ (void*)((uint8*)DerivedPointer + PointerOffset), StorageMode }
```

<a id="sym-1474231"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::FPlaybackCapabilitiesImpl

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 235 · prototype

```
UE::MovieScene::FPlaybackCapabilitiesImpl::FPlaybackCapabilitiesImpl()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474232"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::FPlaybackCapabilitiesImpl

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 237 · prototype

```
UE::MovieScene::FPlaybackCapabilitiesImpl::FPlaybackCapabilitiesImpl(const FPlaybackCapabilitiesImpl &)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474233"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 238 · prototype

```
FPlaybackCapabilitiesImpl & UE::MovieScene::FPlaybackCapabilitiesImpl::operator =(const FPlaybackCapabilitiesImpl &)
```

Явное объявление · строки 238–238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474234"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::FPlaybackCapabilitiesImpl

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 240 · prototype

```
UE::MovieScene::FPlaybackCapabilitiesImpl::FPlaybackCapabilitiesImpl(FPlaybackCapabilitiesImpl &&)
```

Явное объявление · строки 240–240

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474235"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 241 · prototype

```
FPlaybackCapabilitiesImpl & UE::MovieScene::FPlaybackCapabilitiesImpl::operator =(FPlaybackCapabilitiesImpl &&)
```

Явное объявление · строки 241–241

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474236"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::HasCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 243 · function

```
bool UE::MovieScene::FPlaybackCapabilitiesImpl::HasCapability(uint32 CapabilityBit) const
```

AST · строки 243–246

```
245 Возвращает (AllCapabilities & CapabilityBit) != 0
```

<a id="sym-1474237"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::FindCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 248 · function

```
FPlaybackCapabilityPtr UE::MovieScene::FPlaybackCapabilitiesImpl::FindCapability(uint32 CapabilityBit) const
```

AST · строки 248–258

```
250 Если (HasCapability(CapabilityBit))
252   Объявляет — const int32 Index = GetCapabilityIndex(CapabilityBit);
253   Вызывает check(Index >= 0 && Index < 255)
254   Возвращает GetHeader(static_cast<uint8>(Index)).Resolve(Memory)
257 Возвращает FPlaybackCapabilityPtr()
```

<a id="sym-1474238"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::GetCapabilityChecked

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 260 · function

```
FPlaybackCapabilityPtr UE::MovieScene::FPlaybackCapabilitiesImpl::GetCapabilityChecked(uint32 CapabilityBit) const
```

AST · строки 260–265

```
262 Объявляет — const int32 Index = GetCapabilityIndex(CapabilityBit);
263 Вызывает check(Index >= 0 && Index < 255)
264 Возвращает GetHeader(static_cast<uint8>(Index)).Resolve(Memory)
```

<a id="sym-1474239"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::AddCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 277 · function

```
FPlaybackCapabilityPtr UE::MovieScene::FPlaybackCapabilitiesImpl::AddCapability(uint32 CapabilityBit,ArgTypes &&...InArgs)
```

AST · строки 277–478

```
279 Вызывает checkf((AllCapabilities & CapabilityBit) == 0, TEXT("Capability already exists!"))
282 Обновляет AllCapabilities операцией |= с CapabilityBit
289 Объявляет — const int32 NewCapabilityIndex = static_cast<int32>(FMath::CountBits(AllCapabilities & (CapabilityBit-1u)));
291 Объявляет — const FPlaybackCapabilityHeader* ExistingHeaders = reinterpret_cast<const FPlaybackCapabilityHeader*>(Memory);
293 Объявляет — uint64 RequiredAlignment = FMath::Max(alignof(StorageType), alignof(FPlaybackCapabilityHeader));
295 Объявляет — const int32 ExistingNum = static_cast<int32>(Num);
299 Цикл — for (int32 Index = 0; Index < ExistingNum; ++Index)
301   Записывает в RequiredAlignment значение FMath::Max(RequiredAlignment, (uint64)ExistingHeaders[Index].Alignment)
306 Объявляет — TArray<uint16, TInlineAllocator<16>> NewCapabilityOffsets;
307 Вызывает NewCapabilityOffsets.SetNum(ExistingNum + 1)
310 Объявляет — uint64 RequiredSizeof = 0u;
314 Обновляет RequiredSizeof операцией += с (ExistingNum + 1) * sizeof(FPlaybackCapabilityHeader)
316 Объявляет — int32 Index = 0;
319 Цикл — for (; Index < NewCapabilityIndex; ++Index)
321   Записывает в RequiredSizeof значение Align(RequiredSizeof, (uint64)ExistingHeaders[Index].Alignment)
322   Записывает в NewCapabilityOffsets[Index] значение static_cast<uint16>(RequiredSizeof)
323   Обновляет RequiredSizeof операцией += с ExistingHeaders[Index].Sizeof
327 Записывает в RequiredSizeof значение Align(RequiredSizeof, alignof(StorageType))
328 Записывает в NewCapabilityOffsets[Index] значение static_cast<uint16>(RequiredSizeof)
329 Обновляет RequiredSizeof операцией += с sizeof(StorageType)
330 Операция — ++Index
333 Цикл — for (; Index < ExistingNum+1; ++Index)
335   Записывает в RequiredSizeof значение Align(RequiredSizeof, (uint64)ExistingHeaders[Index-1].Alignment)
336   Записывает в NewCapabilityOffsets[Index] значение static_cast<uint16>(RequiredSizeof)
337   Обновляет RequiredSizeof операцией += с ExistingHeaders[Index-1].Sizeof
341 Вызывает check( RequiredAlignment <= 0XFF )
345 Объявляет — uint8* OldMemory = Memory;
348 Объявляет — const bool bNeedsReallocation = RequiredAlignment > Alignment || RequiredSizeof > Capacity;
349 Если (bNeedsReallocation)
352   Записывает в Capacity значение static_cast<uint16>(FMath::Max(RequiredSizeof, uint64(Capacity)*2))
353   Записывает в Memory значение reinterpret_cast<uint8*>(FMemory::Malloc(Capacity, RequiredAlignment))
357 Операция — ++Num
373 Объявляет — const FPlaybackCapabilityHeader* OldHeaders = ExistingHeaders;
375 Объявляет — auto RelocateCapability = [this, OldMemory, OldHeaders, &NewCapabilityOffsets](int32 OldIndex, int32 NewIndex) { void* NewCapabilityPtr = this->Memory + NewCapabilityOffsets[NewIndex]; void* OldCapabilityPtr = OldHeaders[OldIndex].Capability.Resolve(OldMemory); FMemory::Memmove(NewCapabilityPtr, OldCapabilityPtr, OldHeaders[OldIndex].Sizeof); };
383 Объявляет — int32 Index = static_cast<int32>(Num) - 1;
384 Цикл — for (; Index > NewCapabilityIndex; --Index)
386   Вызывает RelocateCapability(Index - 1, Index)
391 Объявляет — void* NewCapabilityPtr = this->Memory + NewCapabilityOffsets[Index];
392 Объявляет — StorageType* NewCapabilityTypedPtr = reinterpret_cast<StorageType*>(NewCapabilityPtr);
393 Операция — new (NewCapabilityTypedPtr) StorageType (Forward<ArgTypes>(InArgs)...)
395 Операция — --Index
398 Цикл — for (; Index >= 0; --Index)
400   Вызывает RelocateCapability(Index, Index)
403 Объявляет — FPlaybackCapabilityHeader* NewHeaders = reinterpret_cast<FPlaybackCapabilityHeader*>(Memory);
405 Объявляет — auto RelocateHeader = [this, OldHeaders, NewHeaders, &NewCapabilityOffsets](int32 OldIndex, int32 NewIndex) { const FPlaybackCapabilityHeader& OldHeader(OldHeaders[OldIndex]); FPlaybackCapabilityHeader* NewHeaderPtr = &NewHeaders[NewIndex]; new (NewHeaderPtr) FPlaybackCapabilityHeader(OldHeader); // Re-create the relative capability pointer, since the offset has changed (it's one capability // further down), and the base pointer may have changed too (if we re-allocated the buffer) void* NewCapabilityPtr = this->Memory + NewCapabilityOffsets[NewIndex]; NewHeaderPtr->Capability = TRelativePtr<void, uint16>(this->Memory, NewCapabilityPtr); // The new header will share its debugging pointer with the old header at this point. But the old // header will be gone when we free the entire old memory buffer after step 6. };
421 Записывает в Index значение static_cast<int32>(Num) - 1
422 Цикл — for (; Index > NewCapabilityIndex; --Index)
424   Вызывает RelocateHeader(Index - 1, Index)
428 Объявляет — FPlaybackCapabilityHeader* NewHeaderPtr = &NewHeaders[Index];
430 Операция — using FStorageTraits = TPlaybackCapabilityStorageTraits<StorageType, CapabilityType>;
431 Операция — static_assert(alignof(StorageType) < 0x7F, "Required alignment of capability must fit in 7 bytes");
433 Объявляет — void* NewCapabilityPtr = Memory + NewCapabilityOffsets[Index];
434 Объявляет — StorageType* NewCapabilityTypedPtr = reinterpret_cast<StorageType*>(NewCapabilityPtr);
436 Операция — static_assert(sizeof(StorageType) <= MAX_uint16, "Can't store a playback capability with a size above 65535 bits. Store it as a raw or shared pointer.");
437 Операция — static_assert(alignof(StorageType) <= MAX_uint8, "Can't store a playback capability with an alignment above 255 bits. Store it as a raw or shared pointer.");
439 Операция — new (NewHeaderPtr) FPlaybackCapabilityHeader()
441 Вызывает NewHeaderPtr->Capability.Reset(Memory, NewCapabilityPtr)
442 Записывает в NewHeaderPtr->Sizeof значение static_cast<uint16>(sizeof(StorageType))
443 Записывает в NewHeaderPtr->Alignment значение static_cast<uint8>(alignof(StorageType))
444 Записывает в NewHeaderPtr->StorageMode значение FStorageTraits::GetStorageMode()
448 Записывает в NewHeaderPtr->PointerOffset значение FStorageTraits::ComputePointerOffset(NewCapabilityTypedPtr)
450 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
452   Записывает в NewHeaderPtr->DebugPtr значение new TPlaybackCapabilityDebuggingTypedPtr<StorageType>(NewCapabilityTypedPtr)
455 Операция — --Index
458 Цикл — for (; Index >= 0; --Index)
460   Вызывает RelocateHeader(Index, Index)
466 Если (bNeedsReallocation && OldMemory)
468   Вызывает FMemory::Free(OldMemory)
472 Вызывает Helpers.Insert(TPlaybackCapabilityHelpers<StorageType>::GetHelpers(), NewCapabilityIndex)
477 Возвращает NewHeaderPtr->Resolve(Memory)
```

<a id="sym-1474240"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::AddCapability::__anonec0453ff0102

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 376 · function

```
UE::MovieScene::FPlaybackCapabilitiesImpl::AddCapability::__anonec0453ff0102(int32 OldIndex, int32 NewIndex)
```

Лямбда AST · строки 376–380

```
375 Захват лямбды — [this, OldMemory, OldHeaders, &NewCapabilityOffsets]
377 Объявляет — void* NewCapabilityPtr = this->Memory + NewCapabilityOffsets[NewIndex];
378 Объявляет — void* OldCapabilityPtr = OldHeaders[OldIndex].Capability.Resolve(OldMemory);
379 Вызывает FMemory::Memmove(NewCapabilityPtr, OldCapabilityPtr, OldHeaders[OldIndex].Sizeof)
```

<a id="sym-1474241"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::AddCapability::__anonec0453ff0202

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 406 · function

```
UE::MovieScene::FPlaybackCapabilitiesImpl::AddCapability::__anonec0453ff0202(int32 OldIndex, int32 NewIndex)
```

Лямбда AST · строки 406–418

```
405 Захват лямбды — [this, OldHeaders, NewHeaders, &NewCapabilityOffsets]
407 Объявляет — const FPlaybackCapabilityHeader& OldHeader(OldHeaders[OldIndex]);
408 Объявляет — FPlaybackCapabilityHeader* NewHeaderPtr = &NewHeaders[NewIndex];
409 Операция — new (NewHeaderPtr) FPlaybackCapabilityHeader(OldHeader)
413 Объявляет — void* NewCapabilityPtr = this->Memory + NewCapabilityOffsets[NewIndex];
414 Записывает в NewHeaderPtr->Capability значение TRelativePtr<void, uint16>(this->Memory, NewCapabilityPtr)
```

<a id="sym-1474242"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::OverwriteCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 481 · function

```
bool UE::MovieScene::FPlaybackCapabilitiesImpl::OverwriteCapability(uint32 CapabilityBit,ArgTypes &&...InArgs)
```

AST · строки 481–535

```
483 Если (!ensureMsgf(HasCapability(CapabilityBit), TEXT("The given capability does not exist in this container")))
485   Возвращает false
489 Объявляет — const int32 Index = GetCapabilityIndex(CapabilityBit);
490 Объявляет — FPlaybackCapabilityHeader& Header = GetHeader(static_cast<uint8>(Index));
493 Операция — using FStorageTraits = TPlaybackCapabilityStorageTraits<StorageType, CapabilityType>;
494 Объявляет — EPlaybackCapabilityStorageMode GivenStorageMode = FStorageTraits::GetStorageMode();
495 Если (!ensureMsgf(GivenStorageMode == Header.StorageMode, TEXT("The given capability storage mode does not match the existing one")))
497   Возвращает false
501 Объявляет — size_t GivenSizeof = sizeof(StorageType);
502 Объявляет — uint16 GivenAlignment = alignof(StorageType);
503 Если (!ensureMsgf( (GivenSizeof == Header.Sizeof && GivenAlignment == Header.Alignment), TEXT("The given capability size and alignment do not match the existing one")))
507   Возвращает false
512 Объявляет — void* CapabilityPtr = Header.Capability.Resolve(Memory);
516 Вызывает Helpers[Index].Destructor(CapabilityPtr)
519 Объявляет — StorageType* TypedCapabilityPtr = reinterpret_cast<StorageType*>(CapabilityPtr);
520 Операция — new (TypedCapabilityPtr) StorageType(Forward<ArgTypes>(InArgs)...)
526 Записывает в Helpers[Index] значение TPlaybackCapabilityHelpers<StorageType>::GetHelpers()
528 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
530   Операция — delete Header.DebugPtr
531   Записывает в Header.DebugPtr значение new TPlaybackCapabilityDebuggingTypedPtr<StorageType>(TypedCapabilityPtr)
534 Возвращает true
```

<a id="sym-1474243"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::GetHeader

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 537 · function

```
const FPlaybackCapabilityHeader & UE::MovieScene::FPlaybackCapabilitiesImpl::GetHeader(uint8 Index) const
```

Границы Ctags · строки 537–541

```
539 Вызывает check(Index < Num)
540 Возвращает reinterpret_cast<FPlaybackCapabilityHeader*>(Memory)[Index]
```

<a id="sym-1474244"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::GetHeader

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 543 · function

```
FPlaybackCapabilityHeader & UE::MovieScene::FPlaybackCapabilitiesImpl::GetHeader(uint8 Index)
```

Границы Ctags · строки 543–547

```
545 Вызывает check(Index < Num)
546 Возвращает reinterpret_cast<FPlaybackCapabilityHeader*>(Memory)[Index]
```

<a id="sym-1474245"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::GetHeaders

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 549 · function

```
TArrayView<const FPlaybackCapabilityHeader> UE::MovieScene::FPlaybackCapabilitiesImpl::GetHeaders() const
```

AST · строки 549–552

```
551 Возвращает MakeArrayView(reinterpret_cast<FPlaybackCapabilityHeader*>(Memory), Num)
```

<a id="sym-1474246"></a>

## UE::MovieScene::FPlaybackCapabilitiesImpl::GetCapabilityIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 554 · function

```
int32 UE::MovieScene::FPlaybackCapabilitiesImpl::GetCapabilityIndex(uint32 CapabilityBit) const
```

AST · строки 554–561

```
556 Если ( (AllCapabilities & CapabilityBit) == 0)
558   Возвращает INDEX_NONE
560 Возвращает FMath::CountBits(AllCapabilities & (CapabilityBit-1u))
```

<a id="sym-1474247"></a>

## UE::MovieScene::Internal::TPlaybackCapabilityIDType::Get

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 592 · function

```
Type UE::MovieScene::Internal::TPlaybackCapabilityIDType::Get()
```

Возвращает результат T::GetPlaybackCapabilityID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает T::GetPlaybackCapabilityID()
```

<a id="sym-1474248"></a>

## UE::MovieScene::Internal::TPlaybackCapabilityIDType::Get

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 605 · function

```
Type UE::MovieScene::Internal::TPlaybackCapabilityIDType::Get()
```

AST · строки 605–605

```
605 Возвращает T::ID
```

<a id="sym-1474249"></a>

## UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 615 · prototype

```
UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities()
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474250"></a>

## UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 617 · prototype

```
UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities(const FPlaybackCapabilities &)
```

Явное объявление · строки 617–617

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474251"></a>

## UE::MovieScene::FPlaybackCapabilities::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 618 · prototype

```
FPlaybackCapabilities & UE::MovieScene::FPlaybackCapabilities::operator =(const FPlaybackCapabilities &)
```

Явное объявление · строки 618–618

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474252"></a>

## UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 620 · prototype

```
UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities(FPlaybackCapabilities &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468879)

<a id="sym-1474253"></a>

## UE::MovieScene::FPlaybackCapabilities::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 621 · prototype

```
FPlaybackCapabilities & UE::MovieScene::FPlaybackCapabilities::operator =(FPlaybackCapabilities &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468880)

<a id="sym-1474254"></a>

## UE::MovieScene::FPlaybackCapabilities::~FPlaybackCapabilities

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 623 · prototype

```
UE::MovieScene::FPlaybackCapabilities::~FPlaybackCapabilities()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468881)

<a id="sym-1474255"></a>

## UE::MovieScene::FPlaybackCapabilities::HasCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 627 · function

```
bool UE::MovieScene::FPlaybackCapabilities::HasCapability() const
```

AST · строки 627–631

```
629 Объявляет — uint32 CapabilityBit = 1 << Internal::TPlaybackCapabilityIDType<T>::Get().Index;
630 Возвращает FPlaybackCapabilitiesImpl::HasCapability(CapabilityBit)
```

<a id="sym-1474256"></a>

## UE::MovieScene::FPlaybackCapabilities::FindCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 635 · function

```
T * UE::MovieScene::FPlaybackCapabilities::FindCapability() const
```

AST · строки 635–646

```
639 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
640 Операция — static_assert(std::is_same<T, typename CapabilityIDType::CapabilityType>::value, "You must pass the actual playback capability type as a template parameter, not a sub-class.");
642 Объявляет — const TPlaybackCapabilityID<T> CapabilityID(Internal::TPlaybackCapabilityIDType<T>::Get());
643 Объявляет — uint32 CapabilityBit = 1 << CapabilityID.Index;
644 Объявляет — FPlaybackCapabilityPtr Ptr = FPlaybackCapabilitiesImpl::FindCapability(CapabilityBit);
645 Возвращает Ptr.ResolveOptional<T>()
```

<a id="sym-1474257"></a>

## UE::MovieScene::FPlaybackCapabilities::GetCapabilityChecked

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 650 · function

```
T & UE::MovieScene::FPlaybackCapabilities::GetCapabilityChecked() const
```

Границы Ctags · строки 650–661

```
654 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
655 Операция — static_assert(std::is_same<T, typename CapabilityIDType::CapabilityType>::value, "You must pass the actual playback capability type as a template parameter, not a sub-class.");
657 Объявляет — const TPlaybackCapabilityID<T> CapabilityID(Internal::TPlaybackCapabilityIDType<T>::Get());
658 Объявляет — uint32 CapabilityBit = 1 << CapabilityID.Index;
659 Объявляет — FPlaybackCapabilityPtr Ptr = FPlaybackCapabilitiesImpl::GetCapabilityChecked(CapabilityBit);
660 Возвращает Ptr.ResolveChecked<T>()
```

<a id="sym-1474258"></a>

## UE::MovieScene::FPlaybackCapabilities::AddCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 671 · function

```
T & UE::MovieScene::FPlaybackCapabilities::AddCapability(ArgTypes &&...InArgs)
```

Границы Ctags · строки 671–678

```
673 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
674 Операция — using CapabilityType = typename CapabilityIDType::CapabilityType;
676 Объявляет — CapabilityType& NewCapability = DoAddCapability<T>(Internal::TPlaybackCapabilityIDType<T>::Get(), Forward<ArgTypes>(InArgs)...);
677 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474259"></a>

## UE::MovieScene::FPlaybackCapabilities::AddCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 685 · function

```
T & UE::MovieScene::FPlaybackCapabilities::AddCapability(const TPlaybackCapabilityID<U> CapabilityID,ArgTypes &&...InArgs)
```

Границы Ctags · строки 685–689

```
687 Объявляет — U& NewCapability = DoAddCapability<T>(CapabilityID, Forward<ArgTypes>(InArgs)...);
688 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474260"></a>

## UE::MovieScene::FPlaybackCapabilities::AddCapabilityRaw

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 697 · function

```
T & UE::MovieScene::FPlaybackCapabilities::AddCapabilityRaw(T * InPointer)
```

Границы Ctags · строки 697–704

```
699 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
700 Операция — using CapabilityType = typename CapabilityIDType::CapabilityType;
702 Объявляет — CapabilityType& NewCapability = DoAddCapability<CapabilityType*>(Internal::TPlaybackCapabilityIDType<T>::Get(), static_cast<CapabilityType*>(InPointer));
703 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474261"></a>

## UE::MovieScene::FPlaybackCapabilities::AddCapabilityShared

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 712 · function

```
T & UE::MovieScene::FPlaybackCapabilities::AddCapabilityShared(TSharedRef<T> InSharedRef)
```

Границы Ctags · строки 712–719

```
714 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
715 Операция — using CapabilityType = typename CapabilityIDType::CapabilityType;
717 Объявляет — CapabilityType& NewCapability = DoAddCapability<TSharedPtr<CapabilityType>>(Internal::TPlaybackCapabilityIDType<T>::Get(), StaticCastSharedRef<CapabilityType>(InSharedRef));
718 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474262"></a>

## UE::MovieScene::FPlaybackCapabilities::OverwriteCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 729 · function

```
T & UE::MovieScene::FPlaybackCapabilities::OverwriteCapability(ArgTypes &&...InArgs)
```

Границы Ctags · строки 729–736

```
731 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
732 Операция — using CapabilityType = typename CapabilityIDType::CapabilityType;
734 Объявляет — CapabilityType& NewCapability = DoOverwriteCapability<T>(Internal::TPlaybackCapabilityIDType<T>::Get(), Forward<ArgTypes>(InArgs)...);
735 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474263"></a>

## UE::MovieScene::FPlaybackCapabilities::OverwriteCapabilityRaw

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 743 · function

```
T & UE::MovieScene::FPlaybackCapabilities::OverwriteCapabilityRaw(T * InPointer)
```

Границы Ctags · строки 743–750

```
745 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
746 Операция — using CapabilityType = typename CapabilityIDType::CapabilityType;
748 Объявляет — CapabilityType& NewCapability = DoOverwriteCapability<CapabilityType*>(Internal::TPlaybackCapabilityIDType<T>::Get(), static_cast<CapabilityType*>(InPointer));
749 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474264"></a>

## UE::MovieScene::FPlaybackCapabilities::OverwriteCapabilityShared

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 757 · function

```
T & UE::MovieScene::FPlaybackCapabilities::OverwriteCapabilityShared(TSharedRef<T> InSharedRef)
```

Границы Ctags · строки 757–764

```
759 Операция — using CapabilityIDType = typename Internal::TPlaybackCapabilityIDType<T>::Type;
760 Операция — using CapabilityType = typename CapabilityIDType::CapabilityType;
762 Объявляет — CapabilityType& NewCapability = DoOverwriteCapability<TSharedPtr<CapabilityType>>(Internal::TPlaybackCapabilityIDType<T>::Get(), StaticCastSharedRef<CapabilityType>(InSharedRef));
763 Возвращает static_cast<T&>(NewCapability)
```

<a id="sym-1474265"></a>

## UE::MovieScene::FPlaybackCapabilities::OnSubInstanceCreated

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 771 · prototype

```
void UE::MovieScene::FPlaybackCapabilities::OnSubInstanceCreated(TSharedRef<const FSharedPlaybackState> Owner,const FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468882)

Комментарий исходника

```
Calls OnSubInstanceCreated on any capability that implements the IPlaybackCapability interface.
```

<a id="sym-1474266"></a>

## UE::MovieScene::FPlaybackCapabilities::InvalidateCachedData

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 776 · prototype

```
void UE::MovieScene::FPlaybackCapabilities::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468884)

Комментарий исходника

```
Calls InvalidateCacheData on any capability that implements the IPlaybackCapability interface.
```

<a id="sym-1474267"></a>

## UE::MovieScene::FPlaybackCapabilities::ForEachCapabilityInterface

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 781 · function

```
void UE::MovieScene::FPlaybackCapabilities::ForEachCapabilityInterface(Callback && InCallback,ArgTypes &&...InArgs)
```

AST · строки 781–797

```
783 Объявляет — TArrayView<const FPlaybackCapabilityHeader> Headers = GetHeaders();
784 Цикл — for (int32 Index = 0; Index < Headers.Num(); ++Index)
786   Объявляет — const FPlaybackCapabilityHeader& Header = Headers[Index];
787   Объявляет — const FPlaybackCapabilityHelpers& ThisHelpers = Helpers[Index];
788   Вызывает check(ThisHelpers.InterfaceCast != nullptr)
790   Объявляет — void* Ptr = Header.Capability.Resolve(Memory);
791   Если (IPlaybackCapability* Interface = (*ThisHelpers.InterfaceCast)(Ptr))
793     Вызывает InCallback(*Interface, Forward<ArgTypes>(InArgs)...)
```

<a id="sym-1474268"></a>

## UE::MovieScene::FPlaybackCapabilities::DoAddCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 800 · function

```
T & UE::MovieScene::FPlaybackCapabilities::DoAddCapability(TPlaybackCapabilityID<T> CapabilityID,ArgTypes &&...InArgs)
```

Границы Ctags · строки 800–805

```
802 Объявляет — uint32 CapabilityBit = 1 << CapabilityID.Index;
803 Объявляет — FPlaybackCapabilityPtr Ptr = FPlaybackCapabilitiesImpl::AddCapability<Impl, T>(CapabilityBit, Forward<ArgTypes>(InArgs)...);
804 Возвращает Ptr.ResolveChecked<T>()
```

<a id="sym-1474269"></a>

## UE::MovieScene::FPlaybackCapabilities::DoOverwriteCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 808 · function

```
T & UE::MovieScene::FPlaybackCapabilities::DoOverwriteCapability(TPlaybackCapabilityID<T> CapabilityID,ArgTypes &&...InArgs)
```

Границы Ctags · строки 808–813

```
810 Объявляет — uint32 CapabilityBit = 1 << CapabilityID.Index;
811 Вызывает FPlaybackCapabilitiesImpl::OverwriteCapability<Impl, T>(CapabilityBit, Forward<ArgTypes>(InArgs)...)
812 Возвращает GetCapabilityChecked<T>()
```

<a id="sym-1474270"></a>

## UE::MovieScene::FPlaybackCapabilities::Destroy

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackCapabilities.h, строка 815 · prototype

```
void UE::MovieScene::FPlaybackCapabilities::Destroy()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468886)

<a id="sym-1474271"></a>

## FMovieScenePlaybackManager::FMovieScenePlaybackManager

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 61 · prototype

```
FMovieScenePlaybackManager::FMovieScenePlaybackManager()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468887)

Комментарий исходника

```
Creates a default playback manager.
```

<a id="sym-1474272"></a>

## FMovieScenePlaybackManager::FMovieScenePlaybackManager

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 64 · prototype

```
FMovieScenePlaybackManager::FMovieScenePlaybackManager(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468888)

Комментарий исходника

```
Creates a playback manager immediately initialized with the given sequence.
```

<a id="sym-1474273"></a>

## FMovieScenePlaybackManager::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 71 · prototype

```
void FMovieScenePlaybackManager::Initialize(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468889)

Комментарий исходника

```
Initializes the playback manager for the given sequence.
This resets all playback settings (play rate, start/end offsets, etc.) to their default
values.
```

<a id="sym-1474274"></a>

## FMovieScenePlaybackManager::Update

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 81 · prototype

```
void FMovieScenePlaybackManager::Update(float InDeltaSeconds,FContexts & OutContexts)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468891)

Комментарий исходника

```
Updates the playback state and returns the evaluation contexts to use for evaluating
the sequence. More than one context may be returned if the sequence loops once or more,
and "looping dissection" is enabled.

@param InDeltaSeconds  The delta-time to update with
@param OutContexts     One or more update contexts to evaluate the sequence
```

<a id="sym-1474275"></a>

## FMovieScenePlaybackManager::UpdateTo

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 86 · prototype

```
void FMovieScenePlaybackManager::UpdateTo(const FFrameTime NextTime,FContexts & OutContexts)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468892)

Комментарий исходника

```
As per the other Update method, but takes a time (in display rate) instead of seconds.
```

<a id="sym-1474276"></a>

## FMovieScenePlaybackManager::UpdateToNextTick

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 94 · prototype

```
FMovieSceneContext FMovieScenePlaybackManager::UpdateToNextTick()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468895)

Комментарий исходника

```
Updates the playback state over only the current tick. This generally does not advance the
current time by one tick, but by one *tick bound*. That is, if the current time is tick 0,
this will evaluate the [0, 0] range, advancing to an exclusive lower bound, so that the
next update will be (0, XYZ).
```

<a id="sym-1474277"></a>

## FMovieScenePlaybackManager::UpdateAtCurrentTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 100 · prototype

```
FMovieSceneContext FMovieScenePlaybackManager::UpdateAtCurrentTime() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468896)

Комментарий исходника

```
Returns an evaluation context for the current time, i.e. using a zero-width evaluation
range set around the current time.
```

<a id="sym-1474278"></a>

## FMovieScenePlaybackManager::GetCurrentTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 103 · prototype

```
FFrameTime FMovieScenePlaybackManager::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468897)

Комментарий исходника

```
Gets the current playback position, in display rate.
```

<a id="sym-1474279"></a>

## FMovieScenePlaybackManager::SetCurrentTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 106 · prototype

```
void FMovieScenePlaybackManager::SetCurrentTime(const FFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468898)

Комментарий исходника

```
Sets the current playback position, in display rate.
```

<a id="sym-1474280"></a>

## FMovieScenePlaybackManager::SetCurrentTimeOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 108 · prototype

```
void FMovieScenePlaybackManager::SetCurrentTimeOffset(const FFrameTime & InFrameTimeOffset)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468899)

Комментарий исходника

```
Sets the current playback position, in display rate, as an offset from the effective start time.
```

<a id="sym-1474281"></a>

## FMovieScenePlaybackManager::GetEffectivePlaybackRange

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 111 · prototype

```
TRange<FFrameTime> FMovieScenePlaybackManager::GetEffectivePlaybackRange() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468900)

Комментарий исходника

```
Get the effective playback range, in display rate, taking into account start/end offsets.
```

<a id="sym-1474282"></a>

## FMovieScenePlaybackManager::GetEffectiveStartTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 114 · prototype

```
FFrameTime FMovieScenePlaybackManager::GetEffectiveStartTime() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468901)

Комментарий исходника

```
Get the effective playback start time, in display rate, taking into account any start offset.
```

<a id="sym-1474283"></a>

## FMovieScenePlaybackManager::GetEffectiveEndTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 116 · prototype

```
FFrameTime FMovieScenePlaybackManager::GetEffectiveEndTime() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468902)

Комментарий исходника

```
Get the effective playback end time, in display rate, taking into account any end offset.
```

<a id="sym-1474284"></a>

## FMovieScenePlaybackManager::GetDisplayRate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 121 · function

```
FFrameRate FMovieScenePlaybackManager::GetDisplayRate() const
```

AST · строки 121–121

```
121 Возвращает DisplayRate
```

<a id="sym-1474285"></a>

## FMovieScenePlaybackManager::GetTickResolution

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 123 · function

```
FFrameRate FMovieScenePlaybackManager::GetTickResolution() const
```

Возвращает результат PlaybackPosition.GetOutputRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает PlaybackPosition.GetOutputRate()
```

<a id="sym-1474286"></a>

## FMovieScenePlaybackManager::GetDissectLooping

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 126 · function

```
EMovieSceneLoopDissection FMovieScenePlaybackManager::GetDissectLooping() const
```

AST · строки 126–126

```
126 Возвращает DissectLooping
```

<a id="sym-1474287"></a>

## FMovieScenePlaybackManager::SetDissectLooping

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 128 · function

```
void FMovieScenePlaybackManager::SetDissectLooping(EMovieSceneLoopDissection InDissectLooping)
```

Выполняет присваивание DissectLooping из InDissectLooping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в DissectLooping значение InDissectLooping
```

<a id="sym-1474288"></a>

## FMovieScenePlaybackManager::GetPlaybackStatus

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 131 · function

```
EMovieScenePlayerStatus::Type FMovieScenePlaybackManager::GetPlaybackStatus() const
```

AST · строки 131–131

```
131 Возвращает PlaybackStatus
```

<a id="sym-1474289"></a>

## FMovieScenePlaybackManager::SetPlaybackStatus

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 133 · function

```
void FMovieScenePlaybackManager::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

Выполняет присваивание PlaybackStatus из InPlaybackStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в PlaybackStatus значение InPlaybackStatus
```

<a id="sym-1474290"></a>

## FMovieScenePlaybackManager::GetNumLoopsToPlay

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 136 · function

```
int32 FMovieScenePlaybackManager::GetNumLoopsToPlay() const
```

AST · строки 136–136

```
136 Возвращает NumLoopsToPlay
```

<a id="sym-1474291"></a>

## FMovieScenePlaybackManager::SetNumLoopsToPlay

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 138 · prototype

```
void FMovieScenePlaybackManager::SetNumLoopsToPlay(int32 InNumLoopsToPlay)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468912)

Комментарий исходника

```
Sets the number of loops to play before ending playback.
```

<a id="sym-1474292"></a>

## FMovieScenePlaybackManager::GetNumLoopsCompleted

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 141 · function

```
int32 FMovieScenePlaybackManager::GetNumLoopsCompleted() const
```

AST · строки 141–141

```
141 Возвращает NumLoopsCompleted
```

<a id="sym-1474293"></a>

## FMovieScenePlaybackManager::ResetNumLoopsCompleted

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 143 · function

```
void FMovieScenePlaybackManager::ResetNumLoopsCompleted()
```

Выполняет присваивание NumLoopsCompleted из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в NumLoopsCompleted значение 0
```

<a id="sym-1474294"></a>

## FMovieScenePlaybackManager::GetPlayRate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 146 · function

```
double FMovieScenePlaybackManager::GetPlayRate() const
```

AST · строки 146–146

```
146 Возвращает PlayRate
```

<a id="sym-1474295"></a>

## FMovieScenePlaybackManager::SetPlayRate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 148 · function

```
void FMovieScenePlaybackManager::SetPlayRate(double InPlayRate)
```

Выполняет присваивание PlayRate из InPlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в PlayRate значение InPlayRate
```

<a id="sym-1474296"></a>

## FMovieScenePlaybackManager::IsPlayingForward

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 151 · function

```
bool FMovieScenePlaybackManager::IsPlayingForward() const
```

Результат определяет оператор == для левого операнда PlayDirection и правого операнда EPlayDirection::Forwards.

AST · строки 151–151

```
151 Возвращает PlayDirection == EPlayDirection::Forwards
```

<a id="sym-1474297"></a>

## FMovieScenePlaybackManager::IsPlayingBackward

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 153 · function

```
bool FMovieScenePlaybackManager::IsPlayingBackward() const
```

Результат определяет оператор == для левого операнда PlayDirection и правого операнда EPlayDirection::Backwards.

AST · строки 153–153

```
153 Возвращает PlayDirection == EPlayDirection::Backwards
```

<a id="sym-1474298"></a>

## FMovieScenePlaybackManager::GetPlayDirection

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 155 · function

```
EPlayDirection FMovieScenePlaybackManager::GetPlayDirection() const
```

AST · строки 155–155

```
155 Возвращает PlayDirection
```

<a id="sym-1474299"></a>

## FMovieScenePlaybackManager::SetPlayDirection

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 157 · function

```
void FMovieScenePlaybackManager::SetPlayDirection(EPlayDirection InPlayDirection)
```

Выполняет присваивание PlayDirection из InPlayDirection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в PlayDirection значение InPlayDirection
```

<a id="sym-1474300"></a>

## FMovieScenePlaybackManager::ReversePlayDirection

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 159 · prototype

```
void FMovieScenePlaybackManager::ReversePlayDirection()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468913)

Комментарий исходника

```
Reverses the playback direction.
```

<a id="sym-1474301"></a>

## FMovieScenePlaybackManager::IsPingPongPlayback

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 162 · function

```
bool FMovieScenePlaybackManager::IsPingPongPlayback() const
```

AST · строки 162–162

```
162 Возвращает bPingPongPlayback
```

<a id="sym-1474302"></a>

## FMovieScenePlaybackManager::SetPingPongPlayback

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 168 · prototype

```
void FMovieScenePlaybackManager::SetPingPongPlayback(bool bInPingPongPlayback)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468914)

Комментарий исходника

```
Sets whether the sequence should ping-pong between forwards and backwards playback.
Note that a "loop" is still one play through of the sequence, whether forwards or 
backwards, so odd numbers of loops corresponds to a "ping" without a "pong".
```

<a id="sym-1474303"></a>

## FMovieScenePlaybackManager::GetStartOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 171 · prototype

```
FFrameTime FMovieScenePlaybackManager::GetStartOffset() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468907)

Комментарий исходника

```
Gets the start offset of the playback in display rate.
```

<a id="sym-1474304"></a>

## FMovieScenePlaybackManager::GetEndOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 173 · prototype

```
FFrameTime FMovieScenePlaybackManager::GetEndOffset() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468908)

Комментарий исходника

```
Gets the end offset of the playback in display rate.
```

<a id="sym-1474305"></a>

## FMovieScenePlaybackManager::SetStartOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 175 · prototype

```
void FMovieScenePlaybackManager::SetStartOffset(const FFrameTime & InStartOffset)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468903)

Комментарий исходника

```
Sets the start offset of the playback in display rate.
```

<a id="sym-1474306"></a>

## FMovieScenePlaybackManager::SetEndOffset

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 177 · prototype

```
void FMovieScenePlaybackManager::SetEndOffset(const FFrameTime & InEndOffset)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468904)

Комментарий исходника

```
Sets the end offset of the playback in display rate.
```

<a id="sym-1474307"></a>

## FMovieScenePlaybackManager::SetEndOffsetAsTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 179 · prototype

```
void FMovieScenePlaybackManager::SetEndOffsetAsTime(const FFrameTime & InEndTime)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468905)

Комментарий исходника

```
Sets the end time of the playback in display rate.
```

<a id="sym-1474308"></a>

## FMovieScenePlaybackManager::GetPlaybackEndTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 182 · prototype

```
TOptional<FFrameTime> FMovieScenePlaybackManager::GetPlaybackEndTime() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468909)

Комментарий исходника

```
Gets the time to stop at on the last loop of playback.
```

<a id="sym-1474309"></a>

## FMovieScenePlaybackManager::SetPlaybackEndTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 184 · prototype

```
void FMovieScenePlaybackManager::SetPlaybackEndTime(const FFrameTime & InEndTime)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468910)

Комментарий исходника

```
Sets the time to stop at on the last loop of playback.
```

<a id="sym-1474310"></a>

## FMovieScenePlaybackManager::ClearPlaybackEndTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 186 · prototype

```
void FMovieScenePlaybackManager::ClearPlaybackEndTime()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468911)

Комментарий исходника

```
Removes any previously specified time to stop at.
```

<a id="sym-1474311"></a>

## FMovieScenePlaybackManager::ShouldTransformPlaybackTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 189 · function

```
bool FMovieScenePlaybackManager::ShouldTransformPlaybackTime() const
```

AST · строки 189–189

```
189 Возвращает bTransformPlaybackTime
```

<a id="sym-1474312"></a>

## FMovieScenePlaybackManager::SetTransformPlaybackTime

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 191 · function

```
void FMovieScenePlaybackManager::SetTransformPlaybackTime(bool bInTransformPlaybackTime)
```

Выполняет присваивание bTransformPlaybackTime из bInTransformPlaybackTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–191

```
191 Записывает в bTransformPlaybackTime значение bInTransformPlaybackTime
```

<a id="sym-1474313"></a>

## FMovieScenePlaybackManager::GetPlaybackTimeTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 197 · function

```
const FMovieSceneSequenceTransform & FMovieScenePlaybackManager::GetPlaybackTimeTransform() const
```

Границы Ctags · строки 197–197

```
197 Возвращает TimeTransform
```

<a id="sym-1474314"></a>

## FMovieScenePlaybackManager::SetPlaybackTimeTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 203 · function

```
void FMovieScenePlaybackManager::SetPlaybackTimeTransform(const FMovieSceneSequenceTransform & InTimeTransform)
```

Выполняет присваивание TimeTransform из InTimeTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в TimeTransform значение InTimeTransform
```

<a id="sym-1474315"></a>

## FMovieScenePlaybackManager::InternalUpdateToTick

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 207 · prototype

```
void FMovieScenePlaybackManager::InternalUpdateToTick(const FFrameNumber NextTick,FContexts & OutContexts)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468893)

<a id="sym-1474316"></a>

## FMovieScenePlaybackManager::ResetPlaybackSettings

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 209 · prototype

```
void FMovieScenePlaybackManager::ResetPlaybackSettings()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468890)

<a id="sym-1474317"></a>

## FMovieScenePlaybackManager::SetStartAndEndOffsetTicks

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 211 · prototype

```
void FMovieScenePlaybackManager::SetStartAndEndOffsetTicks(FFrameNumber InStartOffsetTicks,FFrameNumber InEndOffsetTicks)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468906)

<a id="sym-1474318"></a>

## FMovieScenePlaybackManager::GetLastValidTick

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePlaybackManager.h, строка 213 · prototype

```
FFrameNumber FMovieScenePlaybackManager::GetLastValidTick() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468894)

<a id="sym-1474319"></a>

## FMovieSceneInstancePreAnimatedState::FMovieSceneInstancePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 29 · prototype

```
FMovieSceneInstancePreAnimatedState::FMovieSceneInstancePreAnimatedState(UMovieSceneEntitySystemLinker * InLinker,UE::MovieScene::FRootInstanceHandle InInstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468915)

<a id="sym-1474320"></a>

## FMovieSceneInstancePreAnimatedState::FMovieSceneInstancePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 31 · prototype

```
FMovieSceneInstancePreAnimatedState::FMovieSceneInstancePreAnimatedState(const FMovieSceneInstancePreAnimatedState &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474321"></a>

## FMovieSceneInstancePreAnimatedState::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 32 · prototype

```
FMovieSceneInstancePreAnimatedState & FMovieSceneInstancePreAnimatedState::operator =(const FMovieSceneInstancePreAnimatedState &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474322"></a>

## FMovieSceneInstancePreAnimatedState::~FMovieSceneInstancePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 34 · prototype

```
FMovieSceneInstancePreAnimatedState::~FMovieSceneInstancePreAnimatedState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468916)

<a id="sym-1474323"></a>

## FMovieSceneInstancePreAnimatedState::IsCapturingGlobalPreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 39 · prototype

```
bool FMovieSceneInstancePreAnimatedState::IsCapturingGlobalPreAnimatedState() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468918)

Комментарий исходника

```
Check whether this sequence instance is capturing any and all changes of state so they can be restored later
```

<a id="sym-1474324"></a>

## FMovieSceneInstancePreAnimatedState::EnableGlobalPreAnimatedStateCapture

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 44 · prototype

```
void FMovieSceneInstancePreAnimatedState::EnableGlobalPreAnimatedStateCapture()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468919)

Комментарий исходника

```
Check whether this sequence instance is capturing any and all changes of state so they can be restored later
```

<a id="sym-1474325"></a>

## FMovieSceneInstancePreAnimatedState::GetLinker

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 49 · prototype

```
UMovieSceneEntitySystemLinker * FMovieSceneInstancePreAnimatedState::GetLinker() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468917)

Комментарий исходника

```
Retrieve the linker this container is bound to
```

<a id="sym-1474326"></a>

## FMovieSceneInstancePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 57 · prototype

```
void FMovieSceneInstancePreAnimatedState::SavePreAnimatedState(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468920)

Комментарий исходника

```
Save the current state of an object as defined by the specified token producer, identified by a specific anim type ID
This will use the currently evaluating track template, evaluation hook or track instance (and its 'When Finished' property) as the capture source
```

<a id="sym-1474327"></a>

## FMovieSceneInstancePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 63 · prototype

```
void FMovieSceneInstancePreAnimatedState::SavePreAnimatedState(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468921)

Комментарий исходника

```
Save the current state of the environment as defined by the specified token producer, identified by a specific anim type ID
This will use the currently evaluating track template, evaluation hook or track instance (and its 'When Finished' property) as the capture source
```

<a id="sym-1474328"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 67 · prototype

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468922)

<a id="sym-1474329"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 69 · prototype

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState(UObject & Object)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468924)

<a id="sym-1474330"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 71 · prototype

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState(UClass * GeneratedClass)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468925)

<a id="sym-1474331"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 73 · prototype

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState(UObject & Object,TFunctionRef<bool (FMovieSceneAnimTypeID)> InFilter)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468926)

<a id="sym-1474332"></a>

## FMovieSceneInstancePreAnimatedState::DiscardPreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 76 · prototype

```
void FMovieSceneInstancePreAnimatedState::DiscardPreAnimatedState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468923)

Комментарий исходника

```
Discards all pre-animated state without restoring it.
```

<a id="sym-1474333"></a>

## FMovieSceneInstancePreAnimatedState::DiscardEntityTokens

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 82 · prototype

```
void FMovieSceneInstancePreAnimatedState::DiscardEntityTokens()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468928)

Комментарий исходника

```
Discard any tokens that relate to entity animation (ie sections or tracks) without restoring the values.
Any global pre-animated state tokens (that reset the animation when saving a map, for instance) will remain.
```

<a id="sym-1474334"></a>

## FMovieSceneInstancePreAnimatedState::DiscardAndRemoveEntityTokensForObject

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 88 · prototype

```
void FMovieSceneInstancePreAnimatedState::DiscardAndRemoveEntityTokensForObject(UObject & Object)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468929)

Комментарий исходника

```
Discard any tokens that relate to the requested object (ie sections or tracks) without restoring the values.
Any global pre-animated state tokens for this object will be removed.
```

<a id="sym-1474335"></a>

## FMovieSceneInstancePreAnimatedState::ContainsAnyStateForSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 96 · prototype

```
bool FMovieSceneInstancePreAnimatedState::ContainsAnyStateForSequence() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468930)

Комментарий исходника

```
Search the global pre-animated state extension for any captured state that originated from this sequence
WARNING: This is a linear search across all state, and so is potentially very slow
```

<a id="sym-1474336"></a>

## FMovieSceneInstancePreAnimatedState::ConditionalInitializeEntityStorage

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 100 · prototype

```
void FMovieSceneInstancePreAnimatedState::ConditionalInitializeEntityStorage(bool bOverrideWantsRestoreState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1474337"></a>

## FMovieScenePreAnimatedState::FMovieScenePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 123 · prototype

```
FMovieScenePreAnimatedState::FMovieScenePreAnimatedState()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474338"></a>

## FMovieScenePreAnimatedState::FMovieScenePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 124 · prototype

```
FMovieScenePreAnimatedState::FMovieScenePreAnimatedState(const FMovieScenePreAnimatedState &)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474339"></a>

## FMovieScenePreAnimatedState::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 125 · prototype

```
FMovieScenePreAnimatedState & FMovieScenePreAnimatedState::operator =(const FMovieScenePreAnimatedState &)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474340"></a>

## FMovieScenePreAnimatedState::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 127 · prototype

```
void FMovieScenePreAnimatedState::Initialize(UMovieSceneEntitySystemLinker * Linker,UE::MovieScene::FRootInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468931)

<a id="sym-1474341"></a>

## FMovieScenePreAnimatedState::IsCapturingGlobalPreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 128 · prototype

```
bool FMovieScenePreAnimatedState::IsCapturingGlobalPreAnimatedState() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468932)

<a id="sym-1474342"></a>

## FMovieScenePreAnimatedState::EnableGlobalPreAnimatedStateCapture

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 129 · prototype

```
void FMovieScenePreAnimatedState::EnableGlobalPreAnimatedStateCapture()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468933)

<a id="sym-1474343"></a>

## FMovieScenePreAnimatedState::GetLinker

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 130 · prototype

```
UMovieSceneEntitySystemLinker * FMovieScenePreAnimatedState::GetLinker() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468934)

<a id="sym-1474344"></a>

## FMovieScenePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 131 · prototype

```
void FMovieScenePreAnimatedState::SavePreAnimatedState(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468935)

<a id="sym-1474345"></a>

## FMovieScenePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 132 · prototype

```
void FMovieScenePreAnimatedState::SavePreAnimatedState(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468936)

<a id="sym-1474346"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 133 · prototype

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468937)

<a id="sym-1474347"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 134 · prototype

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState(UObject & Object)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468938)

<a id="sym-1474348"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 135 · prototype

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState(UClass * GeneratedClass)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468939)

<a id="sym-1474349"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 136 · prototype

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState(UObject & Object,TFunctionRef<bool (FMovieSceneAnimTypeID)> InFilter)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468940)

<a id="sym-1474350"></a>

## FMovieScenePreAnimatedState::DiscardPreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 137 · prototype

```
void FMovieScenePreAnimatedState::DiscardPreAnimatedState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468941)

<a id="sym-1474351"></a>

## FMovieScenePreAnimatedState::DiscardEntityTokens

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 138 · prototype

```
void FMovieScenePreAnimatedState::DiscardEntityTokens()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468942)

<a id="sym-1474352"></a>

## FMovieScenePreAnimatedState::DiscardAndRemoveEntityTokensForObject

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 139 · prototype

```
void FMovieScenePreAnimatedState::DiscardAndRemoveEntityTokensForObject(UObject & Object)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468943)

<a id="sym-1474353"></a>

## FMovieScenePreAnimatedState::ContainsAnyStateForSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 140 · prototype

```
bool FMovieScenePreAnimatedState::ContainsAnyStateForSequence() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468944)

<a id="sym-1474354"></a>

## FMovieScenePreAnimatedState::GetState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePreAnimatedState.h, строка 144 · prototype

```
FMovieSceneInstancePreAnimatedState * FMovieScenePreAnimatedState::GetState() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468945)

<a id="sym-1474355"></a>

## PropertyTemplate::FSectionData::FSectionData

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 34 · prototype

```
PropertyTemplate::FSectionData::FSectionData()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468946)

<a id="sym-1474356"></a>

## PropertyTemplate::FSectionData::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 37 · prototype

```
void PropertyTemplate::FSectionData::Initialize(FName InPropertyName,FString InPropertyPath)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468947)

Комментарий исходника

```
Initialize track data with the specified property name, path, optional setter function, and optional notify function
```

<a id="sym-1474357"></a>

## PropertyTemplate::ConvertFromIntermediateType

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 52 · function

```
TTemporarySetterType<PropertyValueType,IntermediateType>::Type PropertyTemplate::ConvertFromIntermediateType(const IntermediateType & InIntermediateType,IMovieScenePlayer & Player)
```

AST · строки 52–55

```
54 Возвращает InIntermediateType
```

<a id="sym-1474358"></a>

## PropertyTemplate::ConvertFromIntermediateType

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 60 · function

```
TTemporarySetterType<PropertyValueType,IntermediateType>::Type PropertyTemplate::ConvertFromIntermediateType(const IntermediateType & InIntermediateType,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 60–63

```
62 Возвращает InIntermediateType
```

<a id="sym-1474359"></a>

## PropertyTemplate::ConvertToIntermediateType

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 66 · function

```
IntermediateType PropertyTemplate::ConvertToIntermediateType(PropertyValueType && NewValue)
```

AST · строки 66–69

```
68 Возвращает Forward<PropertyValueType>(NewValue)
```

<a id="sym-1474360"></a>

## PropertyTemplate::IsValueValid

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 72 · function

```
bool PropertyTemplate::IsValueValid(const T & InValue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–75

```
74 Возвращает true
```

<a id="sym-1474361"></a>

## PropertyTemplate::TCachedState::TCachedState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 81 · function

```
PropertyTemplate::TCachedState::TCachedState(typename TCallTraits<IntermediateType>::ParamType InValue,const FTrackInstancePropertyBindings & InBindings)
```

AST · строки 81–85

```
82 Инициализирует — : Value(MoveTempIfPossible(InValue)) , Bindings(InBindings)
84 Пустое тело функции.
```

<a id="sym-1474362"></a>

## PropertyTemplate::TCachedState::RestoreState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 87 · function

```
void PropertyTemplate::TCachedState::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 87–100

```
89 Объявляет — IMovieScenePlayer* Player = Params.GetTerminalPlayer();
90 Если (!ensure(Player))
92   Завершает вызов без значения
95 Объявляет — auto NewValue = PropertyTemplate::ConvertFromIntermediateType<PropertyValueType, IntermediateType>(Value, *Player);
96 Если (IsValueValid(NewValue))
98   Вызывает Bindings.CallFunction<PropertyValueType>(Object, NewValue)
```

<a id="sym-1474363"></a>

## PropertyTemplate::CacheExistingState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 107 · function

```
IMovieScenePreAnimatedTokenPtr PropertyTemplate::CacheExistingState(UObject & Object,FTrackInstancePropertyBindings & PropertyBindings)
```

AST · строки 107–110

```
109 Возвращает TCachedState<PropertyValueType, IntermediateType>(PropertyTemplate::ConvertToIntermediateType(PropertyBindings.GetCurrentValue<PropertyValueType>(Object)), PropertyBindings)
```

<a id="sym-1474364"></a>

## PropertyTemplate::FTokenProducer::FTokenProducer

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 116 · function

```
PropertyTemplate::FTokenProducer::FTokenProducer(FTrackInstancePropertyBindings & InPropertyBindings)
```

AST · строки 116–116

```
116 Инициализирует — : PropertyBindings(InPropertyBindings)
116 Пустое тело функции.
```

<a id="sym-1474365"></a>

## PropertyTemplate::FTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 118 · function

```
IMovieScenePreAnimatedTokenPtr PropertyTemplate::FTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 118–121

```
120 Возвращает PropertyTemplate::CacheExistingState<PropertyValueType>(Object, PropertyBindings)
```

<a id="sym-1474366"></a>

## TPropertyTrackExecutionToken::TPropertyTrackExecutionToken

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 132 · function

```
TPropertyTrackExecutionToken::TPropertyTrackExecutionToken(IntermediateType InValue)
```

AST · строки 132–134

```
133 Инициализирует — : Value(MoveTemp(InValue))
134 Пустое тело функции.
```

<a id="sym-1474367"></a>

## TPropertyTrackExecutionToken::Execute

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 137 · function

```
void TPropertyTrackExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 137–161

```
139 Объявляет — using namespace PropertyTemplate;
141 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PropertyTrack_TokenExecute)
143 Объявляет — FSectionData& PropertyTrackData = PersistentData.GetSectionData<FSectionData>();
144 Объявляет — FTrackInstancePropertyBindings* PropertyBindings = PropertyTrackData.PropertyBindings.Get();
146 Объявляет — auto NewValue = PropertyTemplate::ConvertFromIntermediateType<PropertyValueType, IntermediateType>(Value, Operand, PersistentData, Player);
147 Если (!IsValueValid(NewValue))
149   Завершает вызов без значения
152 Перебор — for (TWeakObjectPtr<> WeakObject : Player.FindBoundObjects(Operand))
154   Если (UObject* ObjectPtr = WeakObject.Get())
156     Вызывает Player.SavePreAnimatedState(*ObjectPtr, PropertyTrackData.PropertyID, FTokenProducer<PropertyValueType>(*PropertyBindings))
158     Вызывает PropertyBindings->CallFunction<PropertyValueType>(*ObjectPtr, NewValue)
```

<a id="sym-1474368"></a>

## TPropertyActuator::TPropertyActuator

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 171 · function

```
TPropertyActuator::TPropertyActuator(const PropertyTemplate::FSectionData & InPropertyData)
```

AST · строки 171–174

```
172 Инициализирует — : TMovieSceneBlendingActuator<PropertyType>(FMovieSceneBlendingActuatorID(InPropertyData.PropertyID)) , PropertyData(InPropertyData)
174 Пустое тело функции.
```

<a id="sym-1474369"></a>

## TPropertyActuator::RetrieveCurrentValue

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 176 · function

```
PropertyType TPropertyActuator::RetrieveCurrentValue(UObject * InObject,IMovieScenePlayer * Player) const
```

AST · строки 176–179

```
178 Возвращает PropertyData.PropertyBindings->GetCurrentValue<PropertyType>(*InObject)
```

<a id="sym-1474370"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 181 · function

```
void TPropertyActuator::Actuate(UObject * InObject,typename TCallTraits<PropertyType>::ParamType InFinalValue,const TBlendableTokenStack<PropertyType> & OriginalStack,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 181–190

```
183 Вызывает ensureMsgf(InObject, TEXT("Attempting to evaluate a Property track '%s' with a null object."), *PropertyData.PropertyBindings->GetPropertyName().ToString())
185 Если (InObject)
187   Вызывает OriginalStack.SavePreAnimatedState(Player, *InObject, PropertyData.PropertyID, PropertyTemplate::FTokenProducer<PropertyType>(*PropertyData.PropertyBindings))
188   Вызывает PropertyData.PropertyBindings->CallFunction<PropertyType>(*InObject, InFinalValue)
```

<a id="sym-1474371"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 192 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<PropertyType>::ParamType InValue,const TBlendableTokenStack<PropertyType> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-1474372"></a>

## FMovieScenePropertySectionData::FMovieScenePropertySectionData

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 209 · function

```
FMovieScenePropertySectionData::FMovieScenePropertySectionData()
```

AST · строки 209–210

```
210 Пустое тело функции.
```

<a id="sym-1474373"></a>

## FMovieScenePropertySectionData::FMovieScenePropertySectionData

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 212 · function

```
FMovieScenePropertySectionData::FMovieScenePropertySectionData(FName InPropertyName,FString InPropertyPath)
```

AST · строки 212–214

```
213 Инициализирует — : PropertyName(InPropertyName), PropertyPath(MoveTemp(InPropertyPath))
214 Пустое тело функции.
```

<a id="sym-1474374"></a>

## FMovieScenePropertySectionData::SetupTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 217 · function

```
void FMovieScenePropertySectionData::SetupTrack(FPersistentEvaluationData & PersistentData) const
```

AST · строки 217–220

```
219 Вызывает SetupTrack<PropertyTemplate::FSectionData>(PersistentData)
```

<a id="sym-1474375"></a>

## FMovieScenePropertySectionData::SetupTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 223 · function

```
void FMovieScenePropertySectionData::SetupTrack(FPersistentEvaluationData & PersistentData) const
```

AST · строки 223–226

```
225 Вызывает PersistentData.AddSectionData<T>().Initialize(PropertyName, PropertyPath)
```

<a id="sym-1474376"></a>

## FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 234 · prototype

```
FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468948)

<a id="sym-1474377"></a>

## FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 235 · prototype

```
FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate(FName PropertyName,const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468951)

<a id="sym-1474378"></a>

## FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 236 · prototype

```
FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate(const FMovieScenePropertySectionTemplate &)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468949)

<a id="sym-1474379"></a>

## FMovieScenePropertySectionTemplate::~FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 237 · prototype

```
FMovieScenePropertySectionTemplate::~FMovieScenePropertySectionTemplate()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468950)

<a id="sym-1474380"></a>

## FMovieScenePropertySectionTemplate::GetFloatInterrogationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 240 · prototype

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetFloatInterrogationKey()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468954)

Комментарий исходника

```
use thse keys for setting and iterating the correct types.
```

<a id="sym-1474381"></a>

## FMovieScenePropertySectionTemplate::GetInt32InterrogationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 241 · prototype

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetInt32InterrogationKey()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468955)

<a id="sym-1474382"></a>

## FMovieScenePropertySectionTemplate::GetVector4InterrogationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 242 · prototype

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetVector4InterrogationKey()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468956)

<a id="sym-1474383"></a>

## FMovieScenePropertySectionTemplate::GetVectorInterrogationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 243 · prototype

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetVectorInterrogationKey()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468957)

<a id="sym-1474384"></a>

## FMovieScenePropertySectionTemplate::GetVector2DInterrogationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 244 · prototype

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetVector2DInterrogationKey()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468958)

<a id="sym-1474385"></a>

## FMovieScenePropertySectionTemplate::GetColorInterrogationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 245 · prototype

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetColorInterrogationKey()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468959)

<a id="sym-1474386"></a>

## FMovieScenePropertySectionTemplate::GetScriptStructImpl

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 249 · function

```
UScriptStruct & FMovieScenePropertySectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 249–249

```
249 Возвращает *StaticStruct()
```

<a id="sym-1474387"></a>

## FMovieScenePropertySectionTemplate::Setup

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 251 · prototype

```
void FMovieScenePropertySectionTemplate::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468952)

Комментарий исходника

```
Setup is only called if derived classes enable RequiresSetupFlag
```

<a id="sym-1474388"></a>

## FMovieScenePropertySectionTemplate::GetPropertyTypeID

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 254 · prototype

```
FMovieSceneAnimTypeID FMovieScenePropertySectionTemplate::GetPropertyTypeID() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468953)

Комментарий исходника

```
Access an animation type identifier that uniquely represents the property this section animates
```

<a id="sym-1474389"></a>

## FMovieScenePropertySectionTemplate::EnsureActuator

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 257 · function

```
FMovieSceneBlendingActuatorID FMovieScenePropertySectionTemplate::EnsureActuator(FMovieSceneBlendingAccumulator & Accumulator) const
```

AST · строки 257–270

```
260 Объявляет — FMovieSceneAnimTypeID UniquePropertyID = GetPropertyTypeID();
261 Объявляет — FMovieSceneBlendingActuatorID ActuatorTypeID = FMovieSceneBlendingActuatorID(UniquePropertyID);
262 Если (!Accumulator.FindActuator<PropertyType>(ActuatorTypeID))
264   Объявляет — PropertyTemplate::FSectionData SectionData;
265   Вызывает SectionData.Initialize(PropertyData.PropertyName, PropertyData.PropertyPath)
267   Вызывает Accumulator.DefineActuator(ActuatorTypeID, MakeShared<TPropertyActuator<PropertyType>>(SectionData))
269 Возвращает ActuatorTypeID
```

<a id="sym-1474390"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 278 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<float>::ParamType InValue,const TBlendableTokenStack<float> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 278–282

```
280 Объявляет — float Value = InValue;
281 Вызывает InterrogationData.Add(Value, FMovieScenePropertySectionTemplate::GetFloatInterrogationKey())
```

<a id="sym-1474391"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 285 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<int32>::ParamType InValue,const TBlendableTokenStack<int32> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 285–289

```
287 Объявляет — int32 Value = InValue;
288 Вызывает InterrogationData.Add(Value, FMovieScenePropertySectionTemplate::GetInt32InterrogationKey())
```

<a id="sym-1474392"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 292 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<FVector2D>::ParamType InValue,const TBlendableTokenStack<FVector2D> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 292–296

```
294 Объявляет — FVector2D Value = InValue;
295 Вызывает InterrogationData.Add(Value, FMovieScenePropertySectionTemplate::GetVector2DInterrogationKey())
```

<a id="sym-1474393"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 299 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<FEulerTransform>::ParamType InValue,const TBlendableTokenStack<FEulerTransform> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 299–306

```
301 Объявляет — FTransformData Value;
302 Записывает в Value.Translation значение InValue.Location
303 Записывает в Value.Rotation значение InValue.Rotation
304 Записывает в Value.Scale значение InValue.Scale
305 Вызывает InterrogationData.Add(Value, FMovieSceneInterrogationKey::GetTransformInterrogationKey())
```

<a id="sym-1474394"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 309 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<FTransform>::ParamType InValue,const TBlendableTokenStack<FTransform> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 309–316

```
311 Объявляет — FTransformData Value;
312 Записывает в Value.Translation значение InValue.GetTranslation()
313 Записывает в Value.Rotation значение InValue.GetRotation().Rotator()
314 Записывает в Value.Scale значение InValue.GetScale3D()
315 Вызывает InterrogationData.Add(Value, FMovieSceneInterrogationKey::GetTransformInterrogationKey())
```

<a id="sym-1474395"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 319 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<FVector4>::ParamType InValue,const TBlendableTokenStack<FVector4> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 319–323

```
321 Объявляет — FVector4 Value = InValue;
322 Вызывает InterrogationData.Add(Value, FMovieScenePropertySectionTemplate::GetVector4InterrogationKey())
```

<a id="sym-1474396"></a>

## TPropertyActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/MovieScenePropertyTemplate.h, строка 326 · function

```
void TPropertyActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<FVector>::ParamType InValue,const TBlendableTokenStack<FVector> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 326–330

```
328 Объявляет — FVector Value = InValue;
329 Вызывает InterrogationData.Add(Value, FMovieScenePropertySectionTemplate::GetVectorInterrogationKey())
```

<a id="sym-1474397"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 29 · prototype

```
UE::MovieScene::FSubSequencePath::FSubSequencePath()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468960)

Комментарий исходника

```
Default construction to a root path
```

<a id="sym-1474398"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 37 · prototype

```
UE::MovieScene::FSubSequencePath::FSubSequencePath(FMovieSceneSequenceID LeafID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468961)

Комментарий исходника

```
Set up this path from a specific sequence ID that points to a particular sequence in the specified hierarchy

@param LeafID 			ID of the child-most sequence to include in this path
@param Player 			Player from which to retrieve the hierarchy
```

<a id="sym-1474399"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 40 · prototype

```
UE::MovieScene::FSubSequencePath::FSubSequencePath(FMovieSceneSequenceID LeafID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468962)

<a id="sym-1474400"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 48 · prototype

```
UE::MovieScene::FSubSequencePath::FSubSequencePath(FMovieSceneSequenceID LeafID,const FMovieSceneSequenceHierarchy * RootHierarchy)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468963)

Комментарий исходника

```
Set up this path from a specific sequence ID that points to a particular sequence in the specified hierarchy

@param LeafID 			ID of the child-most sequence to include in this path
@param RootHierarchy 	Hierarchy to get sequence IDs from
```

<a id="sym-1474401"></a>

## UE::MovieScene::FSubSequencePath::FindCommonParent

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 58 · prototype

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::FindCommonParent(const FSubSequencePath & A,const FSubSequencePath & B)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468964)

Комментарий исходника

```
Find the first parent sequence ID that is common to both A and B

@param A					The first sequence path
@param B					The second sequence path
@return The leaf-most parent common to both paths, or MovieSceneSequenceID::Root
```

<a id="sym-1474402"></a>

## UE::MovieScene::FSubSequencePath::ResolveChildSequenceID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 67 · function

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::ResolveChildSequenceID(FMovieSceneSequenceID SequenceID) const
```

AST · строки 67–79

```
69 Если (LIKELY(PathToRoot.Num() == 0))
71   Возвращает SequenceID
74 Перебор — for (FSequenceIDPair Parent : PathToRoot)
76   Записывает в SequenceID значение SequenceID.AccumulateParentID(Parent.Unaccumulated)
78 Возвращает SequenceID
```

<a id="sym-1474403"></a>

## UE::MovieScene::FSubSequencePath::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 84 · prototype

```
void UE::MovieScene::FSubSequencePath::Reset()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468965)

Комментарий исходника

```
Reset this path to its default state (pointing to the root sequence)
```

<a id="sym-1474404"></a>

## UE::MovieScene::FSubSequencePath::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 93 · prototype

```
void UE::MovieScene::FSubSequencePath::Reset(FMovieSceneSequenceID LeafID,const FMovieSceneSequenceHierarchy * RootHierarchy)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468966)

Комментарий исходника

```
Set up this path from a specific sequence ID that points to a particular sequence in the specified hierarchy

@param LeafID 			ID of the child-most sequence to include in this path
@param RootHierarchy 	Hierarchy to get sequence IDs from
```

<a id="sym-1474405"></a>

## UE::MovieScene::FSubSequencePath::Contains

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 102 · prototype

```
bool UE::MovieScene::FSubSequencePath::Contains(FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468967)

Комментарий исходника

```
Check whether this path contains the specified sequence ID

@param SequenceID		ID of the sequence to check for
@return true if this path contains the sequence ID (or SequenceID == MovieSceneSequenceID::Root), false otherwise
```

<a id="sym-1474406"></a>

## UE::MovieScene::FSubSequencePath::NumGenerationsFromLeaf

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 111 · prototype

```
int32 UE::MovieScene::FSubSequencePath::NumGenerationsFromLeaf(FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468968)

Комментарий исходника

```
Return the number of generations between this path's leaf node, and the specified sequence ID

@param SequenceID		ID of the parent sequence to count generations to
@return The number of generations between the two nodes. (ie, 0 where SequenceID == Leaf, 1 for Immediate parents, 2 for grandparents etc)
```

<a id="sym-1474407"></a>

## UE::MovieScene::FSubSequencePath::NumGenerationsFromRoot

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 120 · prototype

```
int32 UE::MovieScene::FSubSequencePath::NumGenerationsFromRoot(FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468969)

Комментарий исходника

```
Return the number of generations between the root and the specified sequence ID

@param SequenceID		ID of the child sequence to count generations to
@return The number of generations between the two nodes. (ie, 0 where SequenceID == Root, 1 for Immediate children, 2 for grandchildren)
```

<a id="sym-1474408"></a>

## UE::MovieScene::FSubSequencePath::MakeLocalSequenceID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 128 · prototype

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::MakeLocalSequenceID(FMovieSceneSequenceID ParentSequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468970)

Комментарий исходника

```
@param 
@return
```

<a id="sym-1474409"></a>

## UE::MovieScene::FSubSequencePath::MakeLocalSequenceID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 130 · prototype

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::MakeLocalSequenceID(FMovieSceneSequenceID ParentSequenceID,FMovieSceneSequenceID TargetSequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468971)

<a id="sym-1474410"></a>

## UE::MovieScene::FSubSequencePath::PushGeneration

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 132 · prototype

```
void UE::MovieScene::FSubSequencePath::PushGeneration(FMovieSceneSequenceID AccumulatedSequenceID,FMovieSceneSequenceID UnaccumulatedSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468972)

<a id="sym-1474411"></a>

## UE::MovieScene::FSubSequencePath::PopTo

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 134 · prototype

```
void UE::MovieScene::FSubSequencePath::PopTo(FMovieSceneSequenceID ParentSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468973)

<a id="sym-1474412"></a>

## UE::MovieScene::FSubSequencePath::PopGenerations

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneRootOverridePath.h, строка 136 · prototype

```
void UE::MovieScene::FSubSequencePath::PopGenerations(int32 NumGenerations)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468974)

<a id="sym-1474413"></a>

## UE::MovieScene::AccumulateChildSubSectionFlags

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSectionParameters.h, строка 40 · function

```
EMovieSceneSubSectionFlags UE::MovieScene::AccumulateChildSubSectionFlags(EMovieSceneSubSectionFlags ParentFlags,EMovieSceneSubSectionFlags ChildFlags)
```

AST · строки 40–51

```
42 Если (EnumHasAnyFlags(ParentFlags, EMovieSceneSubSectionFlags::AnyRestoreStateOverride))
45   Возвращает (ChildFlags & ~EMovieSceneSubSectionFlags::AnyRestoreStateOverride) | ParentFlags
47 Иначе
49   Возвращает ChildFlags | ParentFlags
```

<a id="sym-1474414"></a>

## FMovieSceneSectionParameters::FMovieSceneSectionParameters

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSectionParameters.h, строка 61 · function

```
FMovieSceneSectionParameters::FMovieSceneSectionParameters()
```

AST · строки 61–71

```
62 Инициализирует — : StartFrameOffset(0) , EndFrameOffset(0) , FirstLoopStartFrameOffset(0) , TimeScale(1.0f) , HierarchicalBias(100) , Flags(EMovieSceneSubSectionFlags::None) , StartOffset_DEPRECATED(0.f) , PrerollTime_DEPRECATED(0.0f) , PostrollTime_DEPRECATED(0.0f)
71 Пустое тело функции.
```

<a id="sym-1474415"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 30 · prototype

```
ENUM_CLASS_FLAGS(ESectionEvaluationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1474416"></a>

## FMovieSceneSegmentIdentifier::FMovieSceneSegmentIdentifier

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 38 · function

```
FMovieSceneSegmentIdentifier::FMovieSceneSegmentIdentifier()
```

AST · строки 38–38

```
38 Инициализирует — : IdentifierIndex(INDEX_NONE)
38 Пустое тело функции.
```

<a id="sym-1474417"></a>

## FMovieSceneSegmentIdentifier::FMovieSceneSegmentIdentifier

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 39 · function

```
FMovieSceneSegmentIdentifier::FMovieSceneSegmentIdentifier(int32 InIndex)
```

AST · строки 39–39

```
39 Инициализирует — : IdentifierIndex(InIndex)
39 Пустое тело функции.
```

<a id="sym-1474418"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 41 · function

```
bool operator ==(FMovieSceneSegmentIdentifier A,FMovieSceneSegmentIdentifier B)
```

Результат определяет оператор == для левого операнда A.IdentifierIndex и правого операнда B.IdentifierIndex.

AST · строки 41–41

```
41 Возвращает A.IdentifierIndex == B.IdentifierIndex
```

<a id="sym-1474419"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 42 · function

```
bool operator !=(FMovieSceneSegmentIdentifier A,FMovieSceneSegmentIdentifier B)
```

Результат определяет оператор != для левого операнда A.IdentifierIndex и правого операнда B.IdentifierIndex.

AST · строки 42–42

```
42 Возвращает A.IdentifierIndex != B.IdentifierIndex
```

<a id="sym-1474420"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 43 · function

```
uint32 GetTypeHash(FMovieSceneSegmentIdentifier LHS)
```

Возвращает результат GetTypeHash с аргументами LHS.IdentifierIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает GetTypeHash(LHS.IdentifierIndex)
```

<a id="sym-1474421"></a>

## FMovieSceneSegmentIdentifier::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 45 · function

```
bool FMovieSceneSegmentIdentifier::IsValid() const
```

Результат определяет оператор != для левого операнда IdentifierIndex и правого операнда INDEX_NONE.

AST · строки 45–48

```
47 Возвращает IdentifierIndex != INDEX_NONE
```

<a id="sym-1474422"></a>

## FMovieSceneSegmentIdentifier::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 51 · function

```
bool FMovieSceneSegmentIdentifier::Serialize(FArchive & Ar)
```

AST · строки 51–55

```
53 Операция — Ar << IdentifierIndex
54 Возвращает true
```

<a id="sym-1474423"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 57 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneSegmentIdentifier & ID)
```

Границы Ctags · строки 57–61

```
59 Вызывает ID.Serialize(Ar)
60 Возвращает Ar
```

<a id="sym-1474424"></a>

## FMovieSceneSegmentIdentifier::GetIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 63 · function

```
int32 FMovieSceneSegmentIdentifier::GetIndex() const
```

AST · строки 63–66

```
65 Возвращает IdentifierIndex
```

<a id="sym-1474425"></a>

## FSectionEvaluationData::FSectionEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 87 · function

```
FSectionEvaluationData::FSectionEvaluationData()
```

AST · строки 87–87

```
87 Инициализирует — : ImplIndex(-1), ForcedTime(TNumericLimits<int32>::Lowest()), Flags(ESectionEvaluationFlags::None)
87 Пустое тело функции.
```

<a id="sym-1474426"></a>

## FSectionEvaluationData::FSectionEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 90 · function

```
FSectionEvaluationData::FSectionEvaluationData(int32 InImplIndex)
```

AST · строки 90–92

```
91 Инициализирует — : ImplIndex(InImplIndex), ForcedTime(TNumericLimits<int32>::Lowest()), Flags(ESectionEvaluationFlags::None)
92 Пустое тело функции.
```

<a id="sym-1474427"></a>

## FSectionEvaluationData::FSectionEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 95 · function

```
FSectionEvaluationData::FSectionEvaluationData(int32 InImplIndex,FFrameNumber InForcedTime)
```

AST · строки 95–97

```
96 Инициализирует — : ImplIndex(InImplIndex), ForcedTime(InForcedTime), Flags(ESectionEvaluationFlags::None)
97 Пустое тело функции.
```

<a id="sym-1474428"></a>

## FSectionEvaluationData::FSectionEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 100 · function

```
FSectionEvaluationData::FSectionEvaluationData(int32 InImplIndex,ESectionEvaluationFlags InFlags)
```

AST · строки 100–102

```
101 Инициализирует — : ImplIndex(InImplIndex), ForcedTime(TNumericLimits<int32>::Lowest()), Flags(InFlags)
102 Пустое тело функции.
```

<a id="sym-1474429"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 104 · function

```
bool operator ==(FSectionEvaluationData A,FSectionEvaluationData B)
```

AST · строки 104–107

```
106 Возвращает A.ImplIndex == B.ImplIndex && A.ForcedTime == B.ForcedTime && A.Flags == B.Flags
```

<a id="sym-1474430"></a>

## FSectionEvaluationData::GetTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 109 · function

```
FFrameTime FSectionEvaluationData::GetTime(FFrameTime InActualTime)
```

AST · строки 109–112

```
111 Возвращает ForcedTime == TNumericLimits<int32>::Lowest() ? InActualTime : FFrameTime(ForcedTime)
```

<a id="sym-1474431"></a>

## FSectionEvaluationData::IsPreRoll

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 115 · function

```
bool FSectionEvaluationData::IsPreRoll() const
```

AST · строки 115–115

```
115 Возвращает (Flags & ESectionEvaluationFlags::PreRoll) != ESectionEvaluationFlags::None
```

<a id="sym-1474432"></a>

## FSectionEvaluationData::IsPostRoll

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 118 · function

```
bool FSectionEvaluationData::IsPostRoll() const
```

AST · строки 118–118

```
118 Возвращает (Flags & ESectionEvaluationFlags::PostRoll) != ESectionEvaluationFlags::None
```

<a id="sym-1474433"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 120 · function

```
FArchive & operator <<(FArchive & Ar,FSectionEvaluationData & Data)
```

Границы Ctags · строки 120–124

```
122 Вызывает FSectionEvaluationData::StaticStruct()->SerializeItem(Ar, &Data, nullptr)
123 Возвращает Ar
```

<a id="sym-1474434"></a>

## FMovieSceneSegment::FMovieSceneSegment

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 147 · function

```
FMovieSceneSegment::FMovieSceneSegment()
```

AST · строки 147–148

```
148 Пустое тело функции.
```

<a id="sym-1474435"></a>

## FMovieSceneSegment::FMovieSceneSegment

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 150 · function

```
FMovieSceneSegment::FMovieSceneSegment(const TRange<FFrameNumber> & InRange)
```

AST · строки 150–153

```
151 Инициализирует — : Range(InRange) , bAllowEmpty(false)
153 Пустое тело функции.
```

<a id="sym-1474436"></a>

## FMovieSceneSegment::FMovieSceneSegment

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 155 · function

```
FMovieSceneSegment::FMovieSceneSegment(const TRange<FFrameNumber> & InRange,TArrayView<const FSectionEvaluationData> InApplicationImpls)
```

AST · строки 155–164

```
156 Инициализирует — : Range(InRange) , bAllowEmpty(true)
159 Вызывает Impls.Reserve(InApplicationImpls.Num())
160 Перебор — for (const FSectionEvaluationData& Impl : InApplicationImpls)
162   Вызывает Impls.Add(Impl)
```

<a id="sym-1474437"></a>

## FMovieSceneSegment::FMovieSceneSegment

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 166 · function

```
FMovieSceneSegment::FMovieSceneSegment(const TRange<FFrameNumber> & InRange,std::initializer_list<FSectionEvaluationData> InApplicationImpls)
```

AST · строки 166–169

```
167 Инициализирует — : FMovieSceneSegment(InRange, MakeArrayView(InApplicationImpls))
168 Пустое тело функции.
```

<a id="sym-1474438"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 171 · function

```
bool operator ==(const FMovieSceneSegment & A,const FMovieSceneSegment & B)
```

AST · строки 171–174

```
173 Возвращает A.Range == B.Range && A.ID == B.ID && A.bAllowEmpty == B.bAllowEmpty && A.Impls == B.Impls
```

<a id="sym-1474439"></a>

## FMovieSceneSegment::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 176 · function

```
bool FMovieSceneSegment::IsValid() const
```

AST · строки 176–179

```
178 Возвращает bAllowEmpty || Impls.Num() != 0
```

<a id="sym-1474440"></a>

## FMovieSceneSegment::CombineWith

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 181 · function

```
bool FMovieSceneSegment::CombineWith(const FMovieSceneSegment & OtherSegment)
```

AST · строки 181–189

```
183 Если (Range.Adjoins(OtherSegment.Range) && Impls == OtherSegment.Impls && bAllowEmpty == OtherSegment.bAllowEmpty)
185   Записывает в Range значение TRange<FFrameNumber>::Hull(OtherSegment.Range, Range)
186   Возвращает true
188 Возвращает false
```

<a id="sym-1474441"></a>

## FMovieSceneSegment::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSegment.h, строка 192 · function

```
bool FMovieSceneSegment::Serialize(FArchive & Ar)
```

AST · строки 192–233

```
194 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
196 Если (Ar.IsLoading() && Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::FloatToIntConversion)
198   Объявляет — TRange<float> OldFloatRange;
199   Операция — Ar << OldFloatRange
200   Записывает в Range значение FMovieSceneFrameRange::FromFloatRange(OldFloatRange)
202 Иначе
204   Операция — Ar << Range
207 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) >= FSequencerObjectVersion::EvaluationTree)
209   Операция — Ar << ID
210   Операция — Ar << bAllowEmpty
213 Объявляет — int32 NumStructs = Impls.Num();
214 Операция — Ar << NumStructs
216 Если (Ar.IsLoading())
218   Цикл — for (int32 Index = 0; Index < NumStructs; ++Index)
220     Объявляет — FSectionEvaluationData Data;
221     Операция — Ar << Data
222     Вызывает Impls.Add(Data)
225 Иначе
225   Если (Ar.IsSaving())
227     Перебор — for (FSectionEvaluationData& Data : Impls)
229       Операция — Ar << Data
232 Возвращает true
```

<a id="sym-1474442"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 49 · prototype

```
FMovieSceneSubSequenceData::FMovieSceneSubSequenceData()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468986)

Комментарий исходника

```
Default constructor for serialization
```

<a id="sym-1474443"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 54 · prototype

```
FMovieSceneSubSequenceData::FMovieSceneSubSequenceData(const UMovieSceneSubSection & InSubSection)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468987)

Комментарий исходника

```
Construction from a movie scene sequence, and a sub section name, and its valid play range
```

<a id="sym-1474444"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 57 · prototype

```
FMovieSceneSubSequenceData::FMovieSceneSubSequenceData(const FMovieSceneSubSequenceData &)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468975)

Комментарий исходника

```
~ Defined constructors, operators and destructor to work around deprecation warnings on linux
```

<a id="sym-1474445"></a>

## FMovieSceneSubSequenceData::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 58 · prototype

```
FMovieSceneSubSequenceData & FMovieSceneSubSequenceData::operator =(const FMovieSceneSubSequenceData &)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468976)

<a id="sym-1474446"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 59 · prototype

```
FMovieSceneSubSequenceData::FMovieSceneSubSequenceData(FMovieSceneSubSequenceData &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468977)

<a id="sym-1474447"></a>

## FMovieSceneSubSequenceData::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 60 · prototype

```
FMovieSceneSubSequenceData & FMovieSceneSubSequenceData::operator =(FMovieSceneSubSequenceData &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468978)

<a id="sym-1474448"></a>

## FMovieSceneSubSequenceData::~FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 61 · prototype

```
FMovieSceneSubSequenceData::~FMovieSceneSubSequenceData()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468979)

<a id="sym-1474449"></a>

## FMovieSceneSubSequenceData::GetSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 66 · prototype

```
UMovieSceneSequence * FMovieSceneSubSequenceData::GetSequence() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468988)

Комментарий исходника

```
Get this sub sequence's sequence asset, potentially loading it through its soft object path
```

<a id="sym-1474450"></a>

## FMovieSceneSubSequenceData::GetLoadedSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 71 · prototype

```
UMovieSceneSequence * FMovieSceneSubSequenceData::GetLoadedSequence() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468989)

Комментарий исходника

```
Get this sub sequence's sequence asset if it is already loaded, will not attempt to load the sequence if not
```

<a id="sym-1474451"></a>

## FMovieSceneSubSequenceData::IsDirty

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 76 · prototype

```
bool FMovieSceneSubSequenceData::IsDirty(const UMovieSceneSubSection & InSubSection) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468990)

Комментарий исходника

```
Check whether this structure is dirty and should be reconstructed
```

<a id="sym-1474452"></a>

## FMovieSceneSubSequenceData::GetSubSectionSignature

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 81 · function

```
FGuid FMovieSceneSubSequenceData::GetSubSectionSignature() const
```

AST · строки 81–81

```
81 Возвращает SubSectionSignature
```

<a id="sym-1474453"></a>

## FMovieSceneSubSequenceData::ToSubSectionParameters

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 87 · prototype

```
FMovieSceneSectionParameters FMovieSceneSubSequenceData::ToSubSectionParameters() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468991)

Комментарий исходника

```
Re-creates a sub-section parameter struct.
```

<a id="sym-1474454"></a>

## FMovieSceneSequenceHierarchyNode::FMovieSceneSequenceHierarchyNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 205 · function

```
FMovieSceneSequenceHierarchyNode::FMovieSceneSequenceHierarchyNode()
```

AST · строки 205–206

```
206 Пустое тело функции.
```

<a id="sym-1474455"></a>

## FMovieSceneSequenceHierarchyNode::FMovieSceneSequenceHierarchyNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 211 · function

```
FMovieSceneSequenceHierarchyNode::FMovieSceneSequenceHierarchyNode(FMovieSceneSequenceIDRef InParentID)
```

AST · строки 211–213

```
212 Инициализирует — : ParentID(InParentID)
213 Пустое тело функции.
```

<a id="sym-1474456"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 229 · function

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry(FMovieSceneSequenceID InSequenceID,ESectionEvaluationFlags InFlags)
```

AST · строки 229–232

```
230 Инициализирует — : SequenceID(InSequenceID) , Flags(InFlags)
232 Пустое тело функции.
```

<a id="sym-1474457"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 234 · prototype

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468980)

<a id="sym-1474458"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 236 · prototype

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry(const FMovieSceneSubSequenceTreeEntry &)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468981)

<a id="sym-1474459"></a>

## FMovieSceneSubSequenceTreeEntry::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 237 · prototype

```
FMovieSceneSubSequenceTreeEntry & FMovieSceneSubSequenceTreeEntry::operator =(const FMovieSceneSubSequenceTreeEntry &)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468982)

<a id="sym-1474460"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 239 · prototype

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry(FMovieSceneSubSequenceTreeEntry &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468983)

<a id="sym-1474461"></a>

## FMovieSceneSubSequenceTreeEntry::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 240 · prototype

```
FMovieSceneSubSequenceTreeEntry & FMovieSceneSubSequenceTreeEntry::operator =(FMovieSceneSubSequenceTreeEntry &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468984)

<a id="sym-1474462"></a>

## FMovieSceneSubSequenceTreeEntry::~FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 242 · prototype

```
FMovieSceneSubSequenceTreeEntry::~FMovieSceneSubSequenceTreeEntry()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468985)

<a id="sym-1474463"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 259 · function

```
bool operator ==(const FMovieSceneSubSequenceTree & A,const FMovieSceneSubSequenceTree & B)
```

Результат определяет оператор == для левого операнда A.Data и правого операнда B.Data.

AST · строки 259–262

```
261 Возвращает A.Data == B.Data
```

<a id="sym-1474464"></a>

## FMovieSceneSubSequenceTree::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 264 · function

```
bool FMovieSceneSubSequenceTree::Serialize(FArchive & Ar)
```

AST · строки 264–268

```
266 Операция — Ar << Data
267 Возвращает true
```

<a id="sym-1474465"></a>

## FMovieSceneSequenceHierarchy::FMovieSceneSequenceHierarchy

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 282 · function

```
FMovieSceneSequenceHierarchy::FMovieSceneSequenceHierarchy()
```

AST · строки 282–284

```
283 Инициализирует — : RootNode(MovieSceneSequenceID::Invalid)
284 Пустое тело функции.
```

<a id="sym-1474466"></a>

## FMovieSceneSequenceHierarchy::FindNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 292 · function

```
const FMovieSceneSequenceHierarchyNode * FMovieSceneSequenceHierarchy::FindNode(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 292–295

```
294 Возвращает SequenceID == MovieSceneSequenceID::Root ? &RootNode : Hierarchy.Find(SequenceID)
```

<a id="sym-1474467"></a>

## FMovieSceneSequenceHierarchy::FindNode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 303 · function

```
FMovieSceneSequenceHierarchyNode * FMovieSceneSequenceHierarchy::FindNode(FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 303–306

```
305 Возвращает SequenceID == MovieSceneSequenceID::Root ? &RootNode : Hierarchy.Find(SequenceID)
```

<a id="sym-1474468"></a>

## FMovieSceneSequenceHierarchy::FindSubData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 314 · function

```
const FMovieSceneSubSequenceData * FMovieSceneSequenceHierarchy::FindSubData(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 314–317

```
316 Возвращает SequenceID == MovieSceneSequenceID::Root ? nullptr : SubSequences.Find(SequenceID)
```

<a id="sym-1474469"></a>

## FMovieSceneSequenceHierarchy::FindSubData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 325 · function

```
FMovieSceneSubSequenceData * FMovieSceneSequenceHierarchy::FindSubData(FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 325–328

```
327 Возвращает SequenceID == MovieSceneSequenceID::Root ? nullptr : SubSequences.Find(SequenceID)
```

<a id="sym-1474470"></a>

## FMovieSceneSequenceHierarchy::FindSubSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 335 · function

```
UMovieSceneSequence * FMovieSceneSequenceHierarchy::FindSubSequence(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 335–339

```
337 Объявляет — const FMovieSceneSubSequenceData* SubSequenceData = FindSubData(SequenceID);
338 Возвращает SubSequenceData ? SubSequenceData->GetSequence(): nullptr
```

<a id="sym-1474471"></a>

## FMovieSceneSequenceHierarchy::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 348 · prototype

```
void FMovieSceneSequenceHierarchy::Add(const FMovieSceneSubSequenceData & Data,FMovieSceneSequenceIDRef ThisSequenceID,FMovieSceneSequenceIDRef ParentID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468992)

Комментарий исходника

```
Add the specified sub sequence data to the hierarchy

@param Data 					The data to add
@param ThisSequenceID 		The sequence ID of the sequence the data relates to
@param ParentID 				The parent ID of this sequence data
```

<a id="sym-1474472"></a>

## FMovieSceneSequenceHierarchy::Remove

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 353 · prototype

```
void FMovieSceneSequenceHierarchy::Remove(TArrayView<const FMovieSceneSequenceID> SequenceIDs)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468993)

Комментарий исходника

```
Remove the specified sub sequence datas from the hierarchy.
```

<a id="sym-1474473"></a>

## FMovieSceneSequenceHierarchy::AddRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 358 · prototype

```
void FMovieSceneSequenceHierarchy::AddRange(const TRange<FFrameNumber> & RootSpaceRange,FMovieSceneSequenceIDRef InSequenceID,ESectionEvaluationFlags InFlags)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468995)

Комментарий исходника

```
Add an entry for the given sub sequence with the given root time range
```

<a id="sym-1474474"></a>

## FMovieSceneSequenceHierarchy::AddRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 361 · prototype

```
void FMovieSceneSequenceHierarchy::AddRange(const TRange<FFrameNumber> & RootSpaceRange,FMovieSceneSequenceIDRef InSequenceID,ESectionEvaluationFlags InFlags,FMovieSceneWarpCounter RootToSequenceWarpCounter)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468994)

<a id="sym-1474475"></a>

## FMovieSceneSequenceHierarchy::MutateSubData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 366 · function

```
FMovieSceneSubSequenceData * FMovieSceneSequenceHierarchy::MutateSubData(FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 366–369

```
368 Возвращает SequenceID == MovieSceneSequenceID::Root ? nullptr : SubSequences.Find(SequenceID)
```

<a id="sym-1474476"></a>

## FMovieSceneSequenceHierarchy::SetRootTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 371 · function

```
void FMovieSceneSequenceHierarchy::SetRootTransform(FMovieSceneSequenceTransform && InTransform)
```

AST · строки 371–374

```
373 Записывает в RootTransform значение MoveTemp(InTransform)
```

<a id="sym-1474477"></a>

## FMovieSceneSequenceHierarchy::AllSubSequenceIDs

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 377 · function

```
void FMovieSceneSequenceHierarchy::AllSubSequenceIDs(TArray<FMovieSceneSequenceID> & OutSequenceIDs) const
```

Передаёт управление Hierarchy.GetKeys с аргументами OutSequenceIDs. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает Hierarchy.GetKeys(OutSequenceIDs)
```

<a id="sym-1474478"></a>

## FMovieSceneSequenceHierarchy::AllSubSequenceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 383 · function

```
const TMap<FMovieSceneSequenceID,FMovieSceneSubSequenceData> & FMovieSceneSequenceHierarchy::AllSubSequenceData() const
```

Границы Ctags · строки 383–386

```
385 Возвращает SubSequences
```

<a id="sym-1474479"></a>

## FMovieSceneSequenceHierarchy::AllSubSequenceNodes

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 389 · function

```
const TMap<FMovieSceneSequenceID,FMovieSceneSequenceHierarchyNode> & FMovieSceneSequenceHierarchy::AllSubSequenceNodes() const
```

Границы Ctags · строки 389–392

```
391 Возвращает Hierarchy
```

<a id="sym-1474480"></a>

## FMovieSceneSequenceHierarchy::GetTree

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 394 · function

```
const TMovieSceneEvaluationTree<FMovieSceneSubSequenceTreeEntry> & FMovieSceneSequenceHierarchy::GetTree() const
```

Границы Ctags · строки 394–397

```
396 Возвращает Tree.Data
```

<a id="sym-1474481"></a>

## FMovieSceneSequenceHierarchy::GetAccumulatedNetworkMask

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 399 · function

```
EMovieSceneServerClientMask FMovieSceneSequenceHierarchy::GetAccumulatedNetworkMask() const
```

AST · строки 399–402

```
401 Возвращает AccumulatedNetworkMask
```

<a id="sym-1474482"></a>

## FMovieSceneSequenceHierarchy::AccumulateNetworkMask

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 404 · function

```
void FMovieSceneSequenceHierarchy::AccumulateNetworkMask(EMovieSceneServerClientMask Mask)
```

AST · строки 404–407

```
406 Обновляет AccumulatedNetworkMask операцией &= с Mask
```

<a id="sym-1474483"></a>

## FMovieSceneSequenceHierarchy::GetRootTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 409 · function

```
const FMovieSceneSequenceTransform & FMovieSceneSequenceHierarchy::GetRootTransform() const
```

Границы Ctags · строки 409–412

```
411 Возвращает RootTransform
```

<a id="sym-1474484"></a>

## FMovieSceneSequenceHierarchy::LogHierarchy

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 415 · prototype

```
void FMovieSceneSequenceHierarchy::LogHierarchy() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468998)

<a id="sym-1474485"></a>

## FMovieSceneSequenceHierarchy::LogSubSequenceTree

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceHierarchy.h, строка 416 · prototype

```
void FMovieSceneSequenceHierarchy::LogSubSequenceTree() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468999)

<a id="sym-1474486"></a>

## FMovieSceneSequenceInstanceData::~FMovieSceneSequenceInstanceData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 33 · prototype

```
FMovieSceneSequenceInstanceData::~FMovieSceneSequenceInstanceData()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474487"></a>

## FMovieSceneSequenceInstanceData::GetScriptStruct

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 38 · function

```
UScriptStruct & FMovieSceneSequenceInstanceData::GetScriptStruct() const
```

Возвращает результат GetScriptStructImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает GetScriptStructImpl()
```

<a id="sym-1474488"></a>

## FMovieSceneSequenceInstanceData::GetScriptStructImpl

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 48 · function

```
UScriptStruct & FMovieSceneSequenceInstanceData::GetScriptStructImpl() const
```

Границы Ctags · строки 48–52

```
50 Вызывает check(false)
51 Возвращает *StaticStruct()
```

<a id="sym-1474489"></a>

## FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 67 · function

```
FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr()
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1474490"></a>

## FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 77 · function

```
FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr(T && In)
```

AST · строки 77–88

```
78 Инициализирует — : TInlineValue(Forward<T>(In))
80 Операция — typedef typename TDecay<T>::Type ClientType;
82 Операция — static_assert(!std::is_same_v<ClientType, FMovieSceneSequenceInstanceData>, "Direct usage of FMovieSceneSequenceInstanceData is prohibited.");
84 Ветка препроцессора — #if WITH_EDITOR && DO_CHECK
85   Объявляет — const UStruct* ClientStruct = ClientType::StaticStruct();
86   Вызывает checkf(ClientStruct == &In.GetScriptStruct() && ClientStruct != FMovieSceneSequenceInstanceData::StaticStruct(), TEXT("%s type does not correctly override GetScriptStructImpl. Track will not serialize correctly."), *ClientStruct->GetName())
```

<a id="sym-1474491"></a>

## FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 91 · prototype

```
FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr(const FMovieSceneSequenceInstanceDataPtr & RHS)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469703)

Комментарий исходника

```
Copy construction/assignment
```

<a id="sym-1474492"></a>

## FMovieSceneSequenceInstanceDataPtr::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 92 · prototype

```
FMovieSceneSequenceInstanceDataPtr & FMovieSceneSequenceInstanceDataPtr::operator =(const FMovieSceneSequenceInstanceDataPtr & RHS)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469704)

<a id="sym-1474493"></a>

## FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 95 · prototype

```
FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr(FMovieSceneSequenceInstanceDataPtr &&)
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474494"></a>

## FMovieSceneSequenceInstanceDataPtr::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 96 · prototype

```
FMovieSceneSequenceInstanceDataPtr & FMovieSceneSequenceInstanceDataPtr::operator =(FMovieSceneSequenceInstanceDataPtr &&)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1474495"></a>

## FMovieSceneSequenceInstanceDataPtr::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceInstanceData.h, строка 99 · prototype

```
bool FMovieSceneSequenceInstanceDataPtr::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469705)

Комментарий исходника

```
Serialize the template
```

<a id="sym-1474496"></a>

## FMovieSceneTransformBreadcrumbs::FMovieSceneTransformBreadcrumbs

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 83 · function

```
FMovieSceneTransformBreadcrumbs::FMovieSceneTransformBreadcrumbs(EMovieSceneBreadcrumbMode InMode=EMovieSceneBreadcrumbMode::Sparse)
```

AST · строки 83–85

```
84 Инициализирует — : Mode(InMode)
85 Пустое тело функции.
```

<a id="sym-1474497"></a>

## FMovieSceneTransformBreadcrumbs::operator []

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 91 · function

```
FFrameTime FMovieSceneTransformBreadcrumbs::operator [](int32 Index) const
```

Возвращает результат индексирования Breadcrumbs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Breadcrumbs.

AST · строки 91–94

```
93 Возвращает Breadcrumbs[Index]
```

<a id="sym-1474498"></a>

## FMovieSceneTransformBreadcrumbs::Num

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 100 · function

```
int32 FMovieSceneTransformBreadcrumbs::Num() const
```

Возвращает результат Breadcrumbs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Breadcrumbs.Num()
```

<a id="sym-1474499"></a>

## FMovieSceneTransformBreadcrumbs::IsValidIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 109 · function

```
bool FMovieSceneTransformBreadcrumbs::IsValidIndex(int32 Index) const
```

Возвращает результат Breadcrumbs.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Breadcrumbs.IsValidIndex(Index)
```

<a id="sym-1474500"></a>

## FMovieSceneTransformBreadcrumbs::IsSparse

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 118 · function

```
bool FMovieSceneTransformBreadcrumbs::IsSparse() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда EMovieSceneBreadcrumbMode::Sparse.

AST · строки 118–121

```
120 Возвращает Mode == EMovieSceneBreadcrumbMode::Sparse
```

<a id="sym-1474501"></a>

## FMovieSceneTransformBreadcrumbs::GetMode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 127 · function

```
EMovieSceneBreadcrumbMode FMovieSceneTransformBreadcrumbs::GetMode() const
```

AST · строки 127–130

```
129 Возвращает Mode
```

<a id="sym-1474502"></a>

## FMovieSceneTransformBreadcrumbs::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 136 · function

```
void FMovieSceneTransformBreadcrumbs::Reset()
```

Передаёт управление Breadcrumbs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает Breadcrumbs.Reset()
```

<a id="sym-1474503"></a>

## FMovieSceneTransformBreadcrumbs::AddBreadcrumb

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 145 · function

```
void FMovieSceneTransformBreadcrumbs::AddBreadcrumb(const FFrameTime & Breadcrumb)
```

Передаёт управление Breadcrumbs.Add с аргументами Breadcrumb. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Breadcrumbs.Add(Breadcrumb)
```

<a id="sym-1474504"></a>

## FMovieSceneTransformBreadcrumbs::PopBreadcrumb

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 154 · function

```
FFrameTime FMovieSceneTransformBreadcrumbs::PopBreadcrumb()
```

Возвращает результат Breadcrumbs.Pop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Breadcrumbs.Pop()
```

<a id="sym-1474505"></a>

## FMovieSceneTransformBreadcrumbs::CombineWithOuterBreadcrumbs

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 163 · function

```
void FMovieSceneTransformBreadcrumbs::CombineWithOuterBreadcrumbs(const FMovieSceneTransformBreadcrumbs & OuterBreadcrumbs)
```

Передаёт управление Breadcrumbs.Insert с аргументами OuterBreadcrumbs.Breadcrumbs, 0. Сам вызов записан как отдельная инструкция.

AST · строки 163–167

```
166 Вызывает Breadcrumbs.Insert(OuterBreadcrumbs.Breadcrumbs, 0)
```

<a id="sym-1474506"></a>

## FMovieSceneTransformBreadcrumbs::OverwriteWith

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 173 · function

```
FMovieSceneTransformBreadcrumbs FMovieSceneTransformBreadcrumbs::OverwriteWith(FFrameTime InTime) const
```

AST · строки 173–182

```
175 Объявляет — FMovieSceneTransformBreadcrumbs Result;
176 Вызывает Result.Breadcrumbs.SetNum(Breadcrumbs.Num())
177 Перебор — for (FFrameTime& X : Result.Breadcrumbs)
179   Записывает в X значение InTime
181 Возвращает Result
```

<a id="sym-1474507"></a>

## FMovieSceneTransformBreadcrumbs::begin

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 186 · function

```
TArray<FFrameTime>::RangedForConstIteratorType FMovieSceneTransformBreadcrumbs::begin() const
```

Возвращает результат Breadcrumbs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает Breadcrumbs.begin()
```

<a id="sym-1474508"></a>

## FMovieSceneTransformBreadcrumbs::end

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 187 · function

```
TArray<FFrameTime>::RangedForConstIteratorType FMovieSceneTransformBreadcrumbs::end() const
```

Возвращает результат Breadcrumbs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает Breadcrumbs.end()
```

<a id="sym-1474509"></a>

## FMovieSceneTransformBreadcrumbs::operator TArrayView<const FFrameTime>

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 189 · prototype

```
FMovieSceneTransformBreadcrumbs::operator TArrayView<const FFrameTime>() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469010)

<a id="sym-1474510"></a>

## FMovieSceneWarpCounter::FMovieSceneWarpCounter

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 208 · prototype

```
FMovieSceneWarpCounter::FMovieSceneWarpCounter()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469011)

<a id="sym-1474511"></a>

## FMovieSceneWarpCounter::FMovieSceneWarpCounter

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 210 · prototype

```
FMovieSceneWarpCounter::FMovieSceneWarpCounter(const FMovieSceneWarpCounter &)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469012)

<a id="sym-1474512"></a>

## FMovieSceneWarpCounter::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 211 · prototype

```
FMovieSceneWarpCounter & FMovieSceneWarpCounter::operator =(const FMovieSceneWarpCounter &)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469013)

<a id="sym-1474513"></a>

## FMovieSceneWarpCounter::FMovieSceneWarpCounter

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 213 · prototype

```
FMovieSceneWarpCounter::FMovieSceneWarpCounter(FMovieSceneWarpCounter &&)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469014)

<a id="sym-1474514"></a>

## FMovieSceneWarpCounter::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 214 · prototype

```
FMovieSceneWarpCounter & FMovieSceneWarpCounter::operator =(FMovieSceneWarpCounter &&)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469015)

<a id="sym-1474515"></a>

## FMovieSceneWarpCounter::~FMovieSceneWarpCounter

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 216 · prototype

```
FMovieSceneWarpCounter::~FMovieSceneWarpCounter()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469016)

<a id="sym-1474516"></a>

## FMovieSceneWarpCounter::AddWarpingLevel

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 219 · function

```
void FMovieSceneWarpCounter::AddWarpingLevel(uint32 WarpCount)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-1474517"></a>

## FMovieSceneWarpCounter::AddNonWarpingLevel

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 224 · function

```
void FMovieSceneWarpCounter::AddNonWarpingLevel()
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-1474518"></a>

## FMovieSceneWarpCounter::NumWarpCounts

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 229 · function

```
int32 FMovieSceneWarpCounter::NumWarpCounts() const
```

AST · строки 229–232

```
231 Возвращает 0
```

<a id="sym-1474519"></a>

## FMovieSceneWarpCounter::LastWarpCount

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 235 · function

```
uint32 FMovieSceneWarpCounter::LastWarpCount() const
```

AST · строки 235–238

```
237 Возвращает (uint32)(-1)
```

<a id="sym-1474520"></a>

## FMovieSceneInverseNestedSequenceTransform::FMovieSceneInverseNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 258 · function

```
FMovieSceneInverseNestedSequenceTransform::FMovieSceneInverseNestedSequenceTransform()
```

AST · строки 258–259

```
259 Пустое тело функции.
```

<a id="sym-1474521"></a>

## FMovieSceneInverseNestedSequenceTransform::FMovieSceneInverseNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 265 · function

```
FMovieSceneInverseNestedSequenceTransform::FMovieSceneInverseNestedSequenceTransform(const FMovieSceneTimeTransform & InLinearTransform)
```

AST · строки 265–267

```
266 Инициализирует — : TimeScale(InLinearTransform.TimeScale), Offset(InLinearTransform.Offset)
267 Пустое тело функции.
```

<a id="sym-1474522"></a>

## FMovieSceneInverseNestedSequenceTransform::FMovieSceneInverseNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 274 · function

```
FMovieSceneInverseNestedSequenceTransform::FMovieSceneInverseNestedSequenceTransform(const FFrameTime & InOffset,double InTimeScale)
```

AST · строки 274–276

```
275 Инициализирует — : TimeScale(InTimeScale), Offset(InOffset)
276 Пустое тело функции.
```

<a id="sym-1474523"></a>

## FMovieSceneInverseNestedSequenceTransform::IsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 285 · function

```
bool FMovieSceneInverseNestedSequenceTransform::IsLinear() const
```

AST · строки 285–288

```
287 Возвращает TimeScale.GetType() == EMovieSceneTimeWarpType::FixedPlayRate
```

<a id="sym-1474524"></a>

## FMovieSceneInverseNestedSequenceTransform::NeedsBreadcrumb

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 295 · function

```
bool FMovieSceneInverseNestedSequenceTransform::NeedsBreadcrumb() const
```

AST · строки 295–298

```
297 Возвращает !IsLinear()
```

<a id="sym-1474525"></a>

## FMovieSceneInverseNestedSequenceTransform::AsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 305 · prototype

```
FMovieSceneTimeTransform FMovieSceneInverseNestedSequenceTransform::AsLinear() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469027)

Комментарий исходника

```
Convert this transform to its linear form.
@note This is only valid to call where IsLinear() is true
```

<a id="sym-1474526"></a>

## FMovieSceneInverseNestedSequenceTransform::Inverse

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 311 · prototype

```
FMovieSceneNestedSequenceTransform FMovieSceneInverseNestedSequenceTransform::Inverse() const
```

Комментарий исходника

```
Convert this transform to its inverse (ie a transform that converts from untransformed space to transformed space)
```

<a id="sym-1474527"></a>

## FMovieSceneInverseNestedSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 322 · prototype

```
TOptional<FFrameTime> FMovieSceneInverseNestedSequenceTransform::TryTransformTime(FFrameTime Time,FFrameTime Breadcrumb) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469030)

Комментарий исходника

```
Attempt to transform the specified time by this inverse transform. The operation can fail if the time does not map to the un-transformed time space (for example, when looping).

@param Time        The time to transform
@param Breadcrumb  A breadcrumb in the un-transformed space to assist in resolving ambiguous transformations (ie, to transform into the correct time based on the breadcrumb's loop)

@return The transformed time if successful, or an epty optional otherwise
```

<a id="sym-1474528"></a>

## FMovieSceneInverseNestedSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 334 · prototype

```
TOptional<FFrameTime> FMovieSceneInverseNestedSequenceTransform::TryTransformTime(FFrameTime Time,FFrameTime Breadcrumb,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469031)

Комментарий исходника

```
Attempt to transform the specified time by this inverse transform. The operation can fail if the time does not map to the un-transformed time space (for example, when looping).

@param Time        The time to transform
@param Breadcrumb  A breadcrumb in the un-transformed space to assist in resolving ambiguous transformations (ie, to transform into the correct time based on the breadcrumb's loop)
@param Params      Parameter structure that controls how to perform the inverse operation (ie to disallow cycling outside of the current loop; to ignore clamps etc)

@return The transformed time if successful, or an epty optional otherwise
```

<a id="sym-1474529"></a>

## FMovieSceneInverseNestedSequenceTransform::TransformTimeWithinRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 347 · prototype

```
bool FMovieSceneInverseNestedSequenceTransform::TransformTimeWithinRange(FFrameTime Time,const TFunctionRef<bool (FFrameTime)> & Visitor,FFrameTime UntransformedRangeStart,FFrameTime UntransformedRangeEnd) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469028)

Комментарий исходника

```
Attempt to transform the specified time by this inverse transform within a specified un-transformed range, calling a functor for every instance of the specified time in the un-transformed space.

@param Time        The time to transform
@param Visitor     A callback to invoke for every instance of Time in the untransformed range. The result of the functor determines whether to continue iteration (true) or not (false).
@param UntransformedRangeStart      The inclusive start time in untransformed space within which to allow Visitor to be invoked
@param UntransformedRangeEnd        The inclusive end time in untransformed space within which to allow Visitor to be invoked

@return True if every invocation of Visitor returned true, or there were no invocations; false if any invocation of Visitor returned false.
```

<a id="sym-1474530"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 378 · prototype

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469043)

Комментарий исходника

```
Default construction to an identity linear transform
```

<a id="sym-1474531"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 380 · prototype

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(const FMovieSceneNestedSequenceTransform &)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469044)

<a id="sym-1474532"></a>

## FMovieSceneNestedSequenceTransform::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 381 · prototype

```
FMovieSceneNestedSequenceTransform & FMovieSceneNestedSequenceTransform::operator =(const FMovieSceneNestedSequenceTransform &)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469045)

<a id="sym-1474533"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 383 · prototype

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(FMovieSceneNestedSequenceTransform &&)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469046)

<a id="sym-1474534"></a>

## FMovieSceneNestedSequenceTransform::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 384 · prototype

```
FMovieSceneNestedSequenceTransform & FMovieSceneNestedSequenceTransform::operator =(FMovieSceneNestedSequenceTransform &&)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469047)

<a id="sym-1474535"></a>

## FMovieSceneNestedSequenceTransform::~FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 386 · prototype

```
FMovieSceneNestedSequenceTransform::~FMovieSceneNestedSequenceTransform()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469048)

<a id="sym-1474536"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 391 · function

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(FMovieSceneTimeWarpVariant && InVariant)
```

AST · строки 391–395

```
392 Инициализирует — : TimeScale(MoveTemp(InVariant))
394 Вызывает TimeScale.MakeWeakUnsafe()
```

<a id="sym-1474537"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 401 · function

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(const FMovieSceneTimeTransform & InLinearTransform)
```

AST · строки 401–403

```
402 Инициализирует — : TimeScale(InLinearTransform.TimeScale), Offset(InLinearTransform.Offset)
403 Пустое тело функции.
```

<a id="sym-1474538"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 409 · function

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(FFrameTime InOffset,double InTimeScale)
```

AST · строки 409–411

```
410 Инициализирует — : TimeScale(InTimeScale), Offset(InOffset)
411 Пустое тело функции.
```

<a id="sym-1474539"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 417 · function

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(FFrameTime InOffset,FMovieSceneTimeWarpVariant && InTimeScale)
```

AST · строки 417–421

```
418 Инициализирует — : TimeScale(MoveTemp(InTimeScale)), Offset(InOffset)
420 Вызывает TimeScale.MakeWeakUnsafe()
```

<a id="sym-1474540"></a>

## FMovieSceneNestedSequenceTransform::IsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 430 · function

```
bool FMovieSceneNestedSequenceTransform::IsLinear() const
```

AST · строки 430–433

```
432 Возвращает TimeScale.GetType() == EMovieSceneTimeWarpType::FixedPlayRate
```

<a id="sym-1474541"></a>

## FMovieSceneNestedSequenceTransform::AsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 440 · function

```
FMovieSceneTimeTransform FMovieSceneNestedSequenceTransform::AsLinear() const
```

AST · строки 440–443

```
442 Возвращает FMovieSceneTimeTransform(Offset, TimeScale.AsFixedPlayRateFloat())
```

<a id="sym-1474542"></a>

## FMovieSceneNestedSequenceTransform::NeedsBreadcrumb

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 450 · function

```
bool FMovieSceneNestedSequenceTransform::NeedsBreadcrumb() const
```

AST · строки 450–453

```
452 Возвращает !IsLinear()
```

<a id="sym-1474543"></a>

## FMovieSceneNestedSequenceTransform::IsIdentity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 459 · function

```
bool FMovieSceneNestedSequenceTransform::IsIdentity() const
```

AST · строки 459–462

```
461 Возвращает Offset == 0 && TimeScale.GetType() == EMovieSceneTimeWarpType::FixedPlayRate && TimeScale.AsFixedPlayRate() == 1.0
```

<a id="sym-1474544"></a>

## FMovieSceneNestedSequenceTransform::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 472 · prototype

```
FFrameTime FMovieSceneNestedSequenceTransform::TransformTime(FFrameTime Time) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469019)

Комментарий исходника

```
Transform the specified time from untransformed to transformed space

@param Time    The untransformed time to transform

@return the transformed time
```

<a id="sym-1474545"></a>

## FMovieSceneNestedSequenceTransform::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 483 · prototype

```
FFrameTime FMovieSceneNestedSequenceTransform::TransformTime(FFrameTime Time,const UE::MovieScene::FTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469020)

Комментарий исходника

```
Transform the specified time from untransformed to transformed space

@param Time    The untransformed time to transform
@param Params  Transformation parameters, allowing control over the transformation, and gathering of breadcrumbs

@return the transformed time
```

<a id="sym-1474546"></a>

## FMovieSceneNestedSequenceTransform::Inverse

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 489 · prototype

```
FMovieSceneInverseNestedSequenceTransform FMovieSceneNestedSequenceTransform::Inverse() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469026)

Комментарий исходника

```
Generate the inverse of this transformation (ie a transform from transformed to untransformed space)
```

<a id="sym-1474547"></a>

## FMovieSceneNestedSequenceTransform::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 501 · prototype

```
TRange<FFrameTime> FMovieSceneNestedSequenceTransform::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469021)

Комментарий исходника

```
Given a range in untransformed space, compute the hull of times that this range encompass when transformed.
For instance, if this transform represents a loop of [0, 10) an input range of:
    - [15,19) would yield [5,9)
    - [5,25) would yield [0,10)

@note Disjoint ranges are not supported by this function. An input of [5, 19) under the previous example would yield
      [0, 9) because we can only return a single range.
```

<a id="sym-1474548"></a>

## FMovieSceneNestedSequenceTransform::SupportsBoundaries

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 508 · prototype

```
bool FMovieSceneNestedSequenceTransform::SupportsBoundaries() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469024)

Комментарий исходника

```
Check whether this transformation supports 'boundaries'. A boundary is implementation defined,
    but is generally a loop or cycle point.
```

<a id="sym-1474549"></a>

## FMovieSceneNestedSequenceTransform::GetWarpDomain

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 514 · prototype

```
TOptional<UE::MovieScene::ETimeWarpChannelDomain> FMovieSceneNestedSequenceTransform::GetWarpDomain() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469025)

Комментарий исходника

```
Retrieve this nested transform's time-warp domain, if it has one
```

<a id="sym-1474550"></a>

## FMovieSceneNestedSequenceTransform::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 527 · prototype

```
bool FMovieSceneNestedSequenceTransform::ExtractBoundariesWithinRange(const TRange<FFrameTime> & UntransformedRange,const TFunctionRef<bool (FFrameTime)> & Visitor) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469022)

Комментарий исходника

```
Extract all the boundaries for this transform within the specified untransformed start and end time,
invoking Visitor for every boundary that is present within the range. Iteration will continue until
Visitor returns false, at which point this function itself will return false.

@param UntransformedRange       The range within which Visitor can be invoked in untransformed space
@param Visitor                  A functor to invoke for every boundary that is found within the range. Return value signifies whether iteration continues (true) or not (false)

@return (true) if there were no boundaries, or Visitor returned true for all encountered boundaries; false otherwise
```

<a id="sym-1474551"></a>

## FMovieSceneNestedSequenceTransform::ToString

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 533 · prototype

```
void FMovieSceneNestedSequenceTransform::ToString(TStringBuilderBase<TCHAR> & OutBuilder) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469018)

Комментарий исходника

```
Convert this transformation to a string representation
```

<a id="sym-1474552"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 539 · function

```
bool operator ==(const FMovieSceneNestedSequenceTransform & A,const FMovieSceneNestedSequenceTransform & B)
```

AST · строки 539–542

```
541 Возвращает A.TimeScale == B.TimeScale && A.Offset == B.Offset
```

<a id="sym-1474553"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 548 · function

```
bool operator !=(const FMovieSceneNestedSequenceTransform & A,const FMovieSceneNestedSequenceTransform & B)
```

AST · строки 548–551

```
550 Возвращает A.TimeScale != B.TimeScale || A.Offset != B.Offset
```

<a id="sym-1474554"></a>

## FMovieSceneNestedSequenceTransform::PostSerialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 554 · prototype

```
void FMovieSceneNestedSequenceTransform::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469017)

Комментарий исходника

```
~ Begin StructOpsTypeTraits
```

<a id="sym-1474555"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 575 · function

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(const FMovieSceneTimeWarping & InWarping)
```

AST · строки 575–577

```
576 Пустое тело функции.
```

<a id="sym-1474556"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 580 · function

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(FMovieSceneTimeTransform InLinearTransform,const FMovieSceneTimeWarping & InWarping)
```

AST · строки 580–583

```
581 Инициализирует — : TimeScale(InLinearTransform.TimeScale), Offset(InLinearTransform.Offset)
582 Пустое тело функции.
```

<a id="sym-1474557"></a>

## FMovieSceneNestedSequenceTransform::IsLooping

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 586 · function

```
bool FMovieSceneNestedSequenceTransform::IsLooping() const
```

AST · строки 586–589

```
588 Возвращает TimeScale.GetType() == EMovieSceneTimeWarpType::Loop
```

<a id="sym-1474558"></a>

## FMovieSceneNestedSequenceTransform::InverseLinearOnly

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 592 · function

```
FMovieSceneNestedSequenceTransform FMovieSceneNestedSequenceTransform::InverseLinearOnly() const
```

AST · строки 592–595

```
594 Возвращает IsLinear() ? AsLinear().Inverse() : FMovieSceneNestedSequenceTransform()
```

<a id="sym-1474559"></a>

## FMovieSceneNestedSequenceTransform::InverseFromWarp

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 598 · function

```
FMovieSceneNestedSequenceTransform FMovieSceneNestedSequenceTransform::InverseFromWarp(uint32 WarpCount) const
```

AST · строки 598–601

```
600 Возвращает IsLinear() ? AsLinear().Inverse() : FMovieSceneNestedSequenceTransform()
```

<a id="sym-1474560"></a>

## FMovieSceneSequenceTransform::FMovieSceneSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 632 · function

```
FMovieSceneSequenceTransform::FMovieSceneSequenceTransform()
```

AST · строки 632–633

```
633 Пустое тело функции.
```

<a id="sym-1474561"></a>

## FMovieSceneSequenceTransform::FMovieSceneSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 641 · function

```
FMovieSceneSequenceTransform::FMovieSceneSequenceTransform(FFrameTime InOffset,float InTimeScale=1.f)
```

AST · строки 641–643

```
642 Инициализирует — : LinearTransform(InOffset, InTimeScale)
643 Пустое тело функции.
```

<a id="sym-1474562"></a>

## FMovieSceneSequenceTransform::FMovieSceneSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 651 · function

```
FMovieSceneSequenceTransform::FMovieSceneSequenceTransform(FMovieSceneTimeTransform InLinearTransform)
```

AST · строки 651–653

```
652 Инициализирует — : LinearTransform(InLinearTransform)
653 Пустое тело функции.
```

<a id="sym-1474563"></a>

## FMovieSceneSequenceTransform::FMovieSceneSequenceTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 661 · function

```
FMovieSceneSequenceTransform::FMovieSceneSequenceTransform(FMovieSceneNestedSequenceTransform && InNestedTransform)
```

AST · строки 661–671

```
663 Если (InNestedTransform.IsLinear())
665   Записывает в LinearTransform значение InNestedTransform.AsLinear()
667 Иначе
669   Вызывает NestedTransforms.Emplace(InNestedTransform)
```

<a id="sym-1474564"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 677 · function

```
bool operator ==(const FMovieSceneSequenceTransform & A,const FMovieSceneSequenceTransform & B)
```

AST · строки 677–680

```
679 Возвращает A.LinearTransform == B.LinearTransform && A.NestedTransforms == B.NestedTransforms
```

<a id="sym-1474565"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 686 · function

```
bool operator !=(const FMovieSceneSequenceTransform & A,const FMovieSceneSequenceTransform & B)
```

AST · строки 686–689

```
688 Возвращает A.LinearTransform != B.LinearTransform || A.NestedTransforms != B.NestedTransforms
```

<a id="sym-1474566"></a>

## FMovieSceneSequenceTransform::NeedsBreadcrumbs

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 695 · function

```
bool FMovieSceneSequenceTransform::NeedsBreadcrumbs() const
```

AST · строки 695–698

```
697 Возвращает !IsLinear()
```

<a id="sym-1474567"></a>

## FMovieSceneSequenceTransform::IsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 704 · function

```
bool FMovieSceneSequenceTransform::IsLinear() const
```

AST · строки 704–707

```
706 Возвращает NestedTransforms.Num() == 0
```

<a id="sym-1474568"></a>

## FMovieSceneSequenceTransform::AsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 714 · function

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::AsLinear() const
```

AST · строки 714–717

```
716 Возвращает LinearTransform
```

<a id="sym-1474569"></a>

## FMovieSceneSequenceTransform::IsIdentity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 723 · prototype

```
bool FMovieSceneSequenceTransform::IsIdentity() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469060)

Комментарий исходника

```
Returns whether this sequence transform is an identity transform (i.e. it doesn't change anything).
```

<a id="sym-1474570"></a>

## FMovieSceneSequenceTransform::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 733 · prototype

```
FFrameTime FMovieSceneSequenceTransform::TransformTime(FFrameTime Time) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469052)

Комментарий исходника

```
Transform the specified time into the inner-most (transformed) space

@param Time       The input time to transform

@return The resulting time in transformed space
```

<a id="sym-1474571"></a>

## FMovieSceneSequenceTransform::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 744 · prototype

```
FFrameTime FMovieSceneSequenceTransform::TransformTime(FFrameTime InTime,const UE::MovieScene::FTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469053)

Комментарий исходника

```
Transform the specified time into the inner-most (transformed) space

@param Time       The input time to transform
@param Params     Parameters for controlling the transform operation, and harvesting breadcrumbs

@return The resulting time in transformed space
```

<a id="sym-1474572"></a>

## FMovieSceneSequenceTransform::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 756 · prototype

```
TRange<FFrameTime> FMovieSceneSequenceTransform::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469054)

Комментарий исходника

```
Given a range in untransformed space, compute the hull of times that this range encompass when transformed.
For instance, if this transform represents a loop of [0, 10) an input range of:
    - [15,19) would yield [5,9)
    - [5,25) would yield [0,10)

@note Disjoint ranges are not supported by this function. An input of [5, 19) under the previous example would yield
      [0, 9) because we can only return a single range.
```

<a id="sym-1474573"></a>

## FMovieSceneSequenceTransform::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 763 · prototype

```
TRange<FFrameTime> FMovieSceneSequenceTransform::ComputeTraversedHull(const TRange<FFrameNumber> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469055)

Комментарий исходника

```
Given a range in untransformed space, compute the hull of times that this range encompass when transformed.
See above overload for additional details.
```

<a id="sym-1474574"></a>

## FMovieSceneSequenceTransform::FindFirstWarpDomain

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 769 · prototype

```
TOptional<UE::MovieScene::ETimeWarpChannelDomain> FMovieSceneSequenceTransform::FindFirstWarpDomain() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469058)

Комментарий исходника

```
Retrieve the first active timewarp domain that is present in this transform, if any is present at all
```

<a id="sym-1474575"></a>

## FMovieSceneSequenceTransform::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 778 · prototype

```
void FMovieSceneSequenceTransform::Add(FMovieSceneTimeTransform InTransform)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469049)

Комментарий исходника

```
Add the specified linear transform to the end of this transform stack (ie, applying it last)
```

<a id="sym-1474576"></a>

## FMovieSceneSequenceTransform::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 785 · prototype

```
void FMovieSceneSequenceTransform::Add(FMovieSceneNestedSequenceTransform InTransform)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469050)

Комментарий исходника

```
Add the specified nested transform to the end of this transform stack (ie, applying it last). Does nothing if the supplied transform is an identity.
```

<a id="sym-1474577"></a>

## FMovieSceneSequenceTransform::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 791 · prototype

```
void FMovieSceneSequenceTransform::Add(FFrameTime InOffset,FMovieSceneTimeWarpVariant && InTimeWarp)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469051)

Комментарий исходника

```
Add the specified warping transform to the end of this transform stack with an offset (ie, applying it last)
```

<a id="sym-1474578"></a>

## FMovieSceneSequenceTransform::AddLoop

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 801 · prototype

```
void FMovieSceneSequenceTransform::AddLoop(FFrameNumber Start,FFrameNumber End)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469059)

Комментарий исходника

```
Add an entry to this transform denoting it should loop between the specified start and end point
@note Start and End are interpreted in the transformed space of the current stack of transforms in this class.

@param Start     The start frame number of the loop
@param End       The ending frame number of the loop
```

<a id="sym-1474579"></a>

## FMovieSceneSequenceTransform::Append

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 809 · prototype

```
void FMovieSceneSequenceTransform::Append(const FMovieSceneSequenceTransform & Tail)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469062)

Комментарий исходника

```
Append another transform to this one, resulting in a transform that effectively goes from this -> Tail

@param Tail      The transform to append
```

<a id="sym-1474580"></a>

## FMovieSceneSequenceTransform::operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 816 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::operator *(const FMovieSceneSequenceTransform & RHS) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469063)

Комментарий исходника

```
Multiply this tranmsform with another transform, resulting in a single transform that gets from RHS parent to LHS space
@note Transforms apply from right to left
```

<a id="sym-1474581"></a>

## FMovieSceneSequenceTransform::Inverse

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 822 · prototype

```
FMovieSceneInverseSequenceTransform FMovieSceneSequenceTransform::Inverse() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469061)

Комментарий исходника

```
Compute the inverse of this transform, that is: the transform that goes from transformed to untransformed space.
```

<a id="sym-1474582"></a>

## FMovieSceneSequenceTransform::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 836 · prototype

```
bool FMovieSceneSequenceTransform::ExtractBoundariesWithinRange(FFrameTime UntransformedStart,FFrameTime UntransformedEnd,const TFunctionRef<bool (FFrameTime)> & Visitor) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469056)

Комментарий исходника

```
Extract all the boundaries for this transform within the specified untransformed start and end time,
invoking Visitor for every boundary that is present within the range. Iteration will continue until
Visitor returns false, at which point this function itself will return false.

@param UntransformedStart       The inclusive start of the range within which Visitor can be invoked
@param UntransformedEnd         The inclusive end of the range within which Visitor can be invoked
@param Visitor                  A functor to invoke for every boundary that is found within the range. Return value signifies whether iteration continues (true) or not (false)

@return (true) if there were no boundaries, or Visitor returned true for all encountered boundaries; false otherwise
```

<a id="sym-1474583"></a>

## FMovieSceneSequenceTransform::IsLooping

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 840 · prototype

```
bool FMovieSceneSequenceTransform::IsLooping() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469064)

Комментарий исходника

```
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ Begin API deprecation ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
```

<a id="sym-1474584"></a>

## FMovieSceneSequenceTransform::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 842 · prototype

```
void FMovieSceneSequenceTransform::TransformTime(FFrameTime InTime,FFrameTime & OutTime,FMovieSceneWarpCounter & OutWarpCounter) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469065)

<a id="sym-1474585"></a>

## FMovieSceneSequenceTransform::GetTimeScale

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 844 · prototype

```
float FMovieSceneSequenceTransform::GetTimeScale() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469066)

<a id="sym-1474586"></a>

## FMovieSceneSequenceTransform::TransformRangePure

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 846 · prototype

```
TRange<FFrameTime> FMovieSceneSequenceTransform::TransformRangePure(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469068)

<a id="sym-1474587"></a>

## FMovieSceneSequenceTransform::TransformRangeUnwarped

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 848 · prototype

```
TRange<FFrameTime> FMovieSceneSequenceTransform::TransformRangeUnwarped(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469069)

<a id="sym-1474588"></a>

## FMovieSceneSequenceTransform::TransformRangeConstrained

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 850 · prototype

```
TRange<FFrameTime> FMovieSceneSequenceTransform::TransformRangeConstrained(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469067)

<a id="sym-1474589"></a>

## FMovieSceneSequenceTransform::TransformRangePure

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 852 · prototype

```
TRange<FFrameNumber> FMovieSceneSequenceTransform::TransformRangePure(const TRange<FFrameNumber> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469070)

<a id="sym-1474590"></a>

## FMovieSceneSequenceTransform::TransformRangeUnwarped

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 854 · prototype

```
TRange<FFrameNumber> FMovieSceneSequenceTransform::TransformRangeUnwarped(const TRange<FFrameNumber> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469071)

<a id="sym-1474591"></a>

## FMovieSceneSequenceTransform::TransformRangeConstrained

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 856 · prototype

```
TRange<FFrameNumber> FMovieSceneSequenceTransform::TransformRangeConstrained(const TRange<FFrameNumber> & Range) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469072)

<a id="sym-1474592"></a>

## FMovieSceneSequenceTransform::InverseNoLooping

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 858 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseNoLooping() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469074)

<a id="sym-1474593"></a>

## FMovieSceneSequenceTransform::InverseLinearOnly

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 860 · prototype

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseLinearOnly() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469073)

<a id="sym-1474594"></a>

## FMovieSceneSequenceTransform::InverseFromAllFirstWarps

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 862 · prototype

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseFromAllFirstWarps() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469075)

<a id="sym-1474595"></a>

## FMovieSceneSequenceTransform::InverseFromWarp

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 864 · prototype

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseFromWarp(const FMovieSceneWarpCounter & WarpCounter) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469077)

<a id="sym-1474596"></a>

## FMovieSceneSequenceTransform::InverseFromWarp

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 866 · prototype

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseFromWarp(const TArrayView<const uint32> & WarpCounts) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469078)

<a id="sym-1474597"></a>

## FMovieSceneSequenceTransform::InverseFromAllFirstLoops

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 868 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromAllFirstLoops() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469076)

<a id="sym-1474598"></a>

## FMovieSceneSequenceTransform::InverseFromLoop

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 870 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromLoop(const FMovieSceneWarpCounter & LoopCounter) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469079)

<a id="sym-1474599"></a>

## FMovieSceneSequenceTransform::InverseFromLoop

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 872 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromLoop(const TArrayView<const FFrameTime> & Breadcrumbs) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469080)

<a id="sym-1474600"></a>

## FMovieSceneSequenceTransform::InverseFromLoop

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 874 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromLoop(const TArrayView<const uint32> & LoopCounts) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469081)

<a id="sym-1474601"></a>

## FMovieSceneInverseSequenceTransform::IsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 919 · function

```
bool FMovieSceneInverseSequenceTransform::IsLinear() const
```

AST · строки 919–922

```
921 Возвращает NestedTransforms.Num() == 0
```

<a id="sym-1474602"></a>

## FMovieSceneInverseSequenceTransform::AsLinear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 928 · function

```
FMovieSceneTimeTransform FMovieSceneInverseSequenceTransform::AsLinear() const
```

AST · строки 928–932

```
930 Вызывает check(IsLinear())
931 Возвращает LinearTransform
```

<a id="sym-1474603"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 945 · prototype

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime Time,const FMovieSceneTransformBreadcrumbs & Breadcrumbs) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469034)

Комментарий исходника

```
Attempt to transform the specified transformed time into its untransformed space.
This function can fail if the time does not map to any other times in the untransformed space.

@param Time         The transformed time to convert to untransformed space
@param Breadcrumbs  A trail of breadcrumbs that lead us from untransformed to transformed space.
                    The algorithm will attempt to find the closest solution to each breadcrumb as it goes.

@return The time in untransformed space if succesful, or an empty optional otherwise.
```

<a id="sym-1474604"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 959 · prototype

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime Time,const FMovieSceneTransformBreadcrumbs & Breadcrumbs,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469035)

Комментарий исходника

```
Attempt to transform the specified transformed time into its untransformed space.
This function can fail if the time does not map to any other times in the untransformed space.

@param Time         The transformed time to convert to untransformed space
@param Breadcrumbs  A trail of breadcrumbs that lead us from untransformed to transformed space.
                    The algorithm will attempt to find the closest solution to each breadcrumb as it goes.
@param Params       Additional parameters that control the algotihm, such as whether it can look forwards, backwards, or across cycles/loops.

@return The time in untransformed space if succesful, or an empty optional otherwise.
```

<a id="sym-1474605"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 974 · prototype

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime Time) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469032)

Комментарий исходника

```
Fallback overload that does not require a breadcrumb trail if one is not available.

Attempt to transform the specified transformed time into its untransformed space.
This function can fail if the time does not map to any other times in the untransformed space.

@note This overload may yield unexpected times due to the lack of breadcrumb context. Breadcrumbs should be used if possible.

@param Time         The transformed time to convert to untransformed space

@return The time in untransformed space if succesful, or an empty optional otherwise.
```

<a id="sym-1474606"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 990 · prototype

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime Time,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469033)

Комментарий исходника

```
Fallback overload that does not require a breadcrumb trail if one is not available.

Attempt to transform the specified transformed time into its untransformed space.
This function can fail if the time does not map to any other times in the untransformed space.

@note This overload may yield unexpected times due to the lack of breadcrumb context. Breadcrumbs should be used if possible.

@param Time         The transformed time to convert to untransformed space
@param Params       Additional parameters that control the algotihm, such as whether it can look forwards, backwards, or across cycles/loops.

@return The time in untransformed space if succesful, or an empty optional otherwise.
```

<a id="sym-1474607"></a>

## FMovieSceneInverseSequenceTransform::TransformTimeWithinRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1005 · prototype

```
bool FMovieSceneInverseSequenceTransform::TransformTimeWithinRange(FFrameTime Time,const TFunctionRef<bool (FFrameTime)> & Visitor,const FMovieSceneTransformBreadcrumbs & StartBreadcrumbs,const FMovieSceneTransformBreadcrumbs & EndBreadcrumbs) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469041)

Комментарий исходника

```
Transforms a time from transformed to untransformed space within a finite range specified by two breadcrumb trails.
For each solution that exists in the untransformed space, Visitor will be invoked and its result defines whether the
algorithm continues (true) or terminates early (false).

@param Time              The transformed time to convert to untransformed space
@param Visitor           A functor to invoke for every solution that exists within the range.
                         Returning true will allow the algorithm to continue, false will cause it to terminate early.
@param StartBreadCrumbs  A breadcrumb trail for the start of the allowable range to solve within.
@param EndBreadCrumbs    A breadcrumb trail for the end of the allowable range to solve within.

@return False if any invocation of Visitor returned false, true otherwise (if there were no solutions, or every invocation of Visitor returned true).
```

<a id="sym-1474608"></a>

## FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1021 · prototype

```
bool FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange(const TRange<FFrameTime> & Range,TFunctionRef<bool (TRange<FFrameTime>)> Visitor,const FMovieSceneTransformBreadcrumbs & StartBreadcrumbs,const FMovieSceneTransformBreadcrumbs & EndBreadcrumbs) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469038)

Комментарий исходника

```
Transforms a finite range in the transformed space, to non-empty ranges in untransformed space.
For each solution that exists in the untransformed space, Visitor will be invoked and its result defines whether the
algorithm continues (true) or terminates early (false).

@param Range             The range in transformed space to convert to untransformed space.
@param Visitor           A functor to invoke for every solution that exists within the range.
                         Returning true will allow the algorithm to continue, false will cause it to terminate early.
@param StartBreadCrumbs  A breadcrumb trail for the start of the allowable range to solve within.
@param EndBreadCrumbs    A breadcrumb trail for the end of the allowable range to solve within.

@return False if any invocation of Visitor returned false, true otherwise (if there were no solutions, or every invocation of Visitor returned true).
```

<a id="sym-1474609"></a>

## FMovieSceneInverseSequenceTransform::AsLegacyLinearTimeTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1028 · prototype

```
FMovieSceneTimeTransform FMovieSceneInverseSequenceTransform::AsLegacyLinearTimeTransform() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469042)

Комментарий исходника

```
Legacy function that folds all linear transforms together. Does not account for non-linear transforms and should not be used any more.
```

<a id="sym-1474610"></a>

## FMovieSceneInverseSequenceTransform::RecursiveTransformTimeWithinRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1036 · prototype

```
bool FMovieSceneInverseSequenceTransform::RecursiveTransformTimeWithinRange(int32 NestingIndex,FFrameTime Time,const TFunctionRef<bool (FFrameTime)> & FinalVisitor,TArrayView<const FFrameTime> StartBreadcrumbs,TArrayView<const FFrameTime> EndBreadcrumbs) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469036)

Комментарий исходника

```
Implementation function for TransformTimeWithinRange that recursively solves 1:many transformations
```

<a id="sym-1474611"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1064 · prototype

```
FFrameTime operator *(FFrameTime InTime,const FMovieSceneSequenceTransform & RHS)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469009)

Комментарий исходника

```
Transform a time by a sequence transform

@param InTime 			The time to transform
@param RHS 				The transform
```

<a id="sym-1474612"></a>

## operator *=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1072 · function

```
FFrameTime & operator *=(FFrameTime & InTime,const FMovieSceneSequenceTransform & RHS)
```

Границы Ctags · строки 1072–1076

```
1074 Записывает в InTime значение InTime * RHS
1075 Возвращает InTime
```

<a id="sym-1474613"></a>

## LexToString

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1079 · prototype

```
FString LexToString(const FMovieSceneSequenceTransform & InTransform)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469007)

Комментарий исходника

```
Convert a FMovieSceneSequenceTransform into a string
```

<a id="sym-1474614"></a>

## LexToString

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceTransform.h, строка 1082 · prototype

```
FString LexToString(const FMovieSceneWarpCounter & InCounter)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469008)

Комментарий исходника

```
Convert a FMovieSceneWarpCounter into a string
```

<a id="sym-1474615"></a>

## UE::MovieScene::FSequenceWeights::FSequenceWeights

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceWeights.h, строка 23 · prototype

```
UE::MovieScene::FSequenceWeights::FSequenceWeights(UMovieSceneEntitySystemLinker * InLinker,FRootInstanceHandle InRootInstanceHandle)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469082)

<a id="sym-1474616"></a>

## UE::MovieScene::FSequenceWeights::~FSequenceWeights

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceWeights.h, строка 24 · prototype

```
UE::MovieScene::FSequenceWeights::~FSequenceWeights()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469083)

<a id="sym-1474617"></a>

## UE::MovieScene::FSequenceWeights::SetWeight

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceWeights.h, строка 32 · prototype

```
void UE::MovieScene::FSequenceWeights::SetWeight(FMovieSceneSequenceID InSequenceID,double Weight=1.0)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469084)

Комментарий исходника

```
Set the weight of the specifieid sequence ID by creating a new HierarchicalEasingProvider entity and assigning its weight

@param InSequenceID    The sequence ID to assign a weight to
@param Weight          The weight to assign. This is multiplied with all other weights contributing to this sequence
```

<a id="sym-1474618"></a>

## UE::MovieScene::FSequenceWeights::SetWeights

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceWeights.h, строка 40 · prototype

```
void UE::MovieScene::FSequenceWeights::SetWeights(const TSortedMap<FMovieSceneSequenceID,double> & Weights)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469085)

Комментарий исходника

```
Set the weights of the specifieid sequence IDs by creating new HierarchicalEasingProvider entities and assigning their weights

@param Weights         Map containing all desired sequence weights organized by their sequence ID
```

<a id="sym-1474619"></a>

## UE::MovieScene::FSequenceWeights::RemoveWeight

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneSequenceWeights.h, строка 46 · prototype

```
void UE::MovieScene::FSequenceWeights::RemoveWeight(FMovieSceneSequenceID InSequenceID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469086)

Комментарий исходника

```
Remove a previously allocated weight for the specified sequence ID
```

<a id="sym-1474620"></a>

## TMovieSceneTimeArray::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeArray.h, строка 29 · function

```
void TMovieSceneTimeArray::Add(FFrameTime RootTime,const DataType & Datum)
```

Передаёт управление Entries.Emplace с аргументами FEntry{ RootTime, Datum }. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Entries.Emplace(FEntry{ RootTime, Datum })
```

<a id="sym-1474621"></a>

## TMovieSceneTimeArray::Clear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeArray.h, строка 35 · function

```
void TMovieSceneTimeArray::Clear()
```

Передаёт управление Entries.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Entries.Clear()
```

<a id="sym-1474622"></a>

## TMovieSceneTimeArray::GetEntries

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeArray.h, строка 41 · function

```
TArrayView<const TMovieSceneTimeArrayEntry<DataType>> TMovieSceneTimeArray::GetEntries() const
```

AST · строки 41–44

```
43 Возвращает TArrayView<const FEntry>(Entries)
```

<a id="sym-1474623"></a>

## FMovieSceneTimeTransform::FMovieSceneTimeTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 29 · function

```
FMovieSceneTimeTransform::FMovieSceneTimeTransform()
```

AST · строки 29–32

```
30 Инициализирует — : TimeScale(1.f) , Offset(0)
32 Пустое тело функции.
```

<a id="sym-1474624"></a>

## FMovieSceneTimeTransform::FMovieSceneTimeTransform

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 40 · function

```
FMovieSceneTimeTransform::FMovieSceneTimeTransform(FFrameTime InOffset,float InTimeScale=1.f)
```

AST с фрагментами · строки 40–45

```
41 Инициализирует — : TimeScale(InTimeScale) , Offset(InOffset)
44 Вызывает checkf(!FMath::IsNearlyZero(TimeScale), TEXT("It is invalid to create a linear transformation with a zero timescale. This case should be handled externally by FMovieSceneTimeWarpVariant and FLAG_Zero."))
```

<a id="sym-1474625"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 47 · function

```
bool operator ==(const FMovieSceneTimeTransform & A,const FMovieSceneTimeTransform & B)
```

AST · строки 47–50

```
49 Возвращает A.TimeScale == B.TimeScale && A.Offset == B.Offset
```

<a id="sym-1474626"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 52 · function

```
bool operator !=(const FMovieSceneTimeTransform & A,const FMovieSceneTimeTransform & B)
```

AST · строки 52–55

```
54 Возвращает A.TimeScale != B.TimeScale || A.Offset != B.Offset
```

<a id="sym-1474627"></a>

## FMovieSceneTimeTransform::IsIdentity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 60 · function

```
bool FMovieSceneTimeTransform::IsIdentity() const
```

AST · строки 60–63

```
62 Возвращает Offset.FrameNumber.Value == 0 && FMath::IsNearlyZero(Offset.GetSubFrame()) && FMath::IsNearlyEqual(TimeScale, 1.f)
```

<a id="sym-1474628"></a>

## FMovieSceneTimeTransform::Inverse

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 68 · function

```
FMovieSceneTimeTransform FMovieSceneTimeTransform::Inverse() const
```

AST · строки 68–72

```
70 Объявляет — const FFrameTime NewOffset = FMath::IsNearlyZero(TimeScale) ? -Offset : -Offset / TimeScale;
71 Возвращает FMovieSceneTimeTransform(NewOffset, FMath::IsNearlyZero(TimeScale) ? std::numeric_limits<float>::infinity() : 1.f / TimeScale)
```

<a id="sym-1474629"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 89 · function

```
FFrameTime operator *(FFrameTime InTime,const FMovieSceneTimeTransform & RHS)
```

AST · строки 89–103

```
92 Если (RHS.TimeScale == 1.f)
94   Возвращает InTime + RHS.Offset
96 Иначе
96   Если (!FMath::IsFinite(RHS.TimeScale))
99     Возвращает RHS.Offset
102 Возвращает InTime * RHS.TimeScale + RHS.Offset
```

<a id="sym-1474630"></a>

## operator *=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 111 · function

```
FFrameTime & operator *=(FFrameTime & InTime,const FMovieSceneTimeTransform & RHS)
```

Границы Ctags · строки 111–115

```
113 Записывает в InTime значение InTime * RHS
114 Возвращает InTime
```

<a id="sym-1474631"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 124 · function

```
TRange<T> operator *(const TRange<T> & LHS,const FMovieSceneTimeTransform & RHS)
```

AST · строки 124–138

```
126 Объявляет — TRange<T> Result = LHS;
128 Если (!Result.GetLowerBound().IsOpen())
130   Вызывает Result.SetLowerBoundValue(Result.GetLowerBoundValue() * RHS)
132 Если (!Result.GetUpperBound().IsOpen())
134   Вызывает Result.SetUpperBoundValue(Result.GetUpperBoundValue() * RHS)
137 Возвращает Result
```

<a id="sym-1474632"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 140 · function

```
TRange<FFrameNumber> operator *(const TRange<FFrameNumber> & LHS,const FMovieSceneTimeTransform & RHS)
```

AST · строки 140–154

```
142 Объявляет — TRange<FFrameNumber> Result = LHS;
144 Если (!Result.GetLowerBound().IsOpen())
146   Вызывает Result.SetLowerBoundValue((Result.GetLowerBoundValue() * RHS).FloorToFrame())
148 Если (!Result.GetUpperBound().IsOpen())
150   Вызывает Result.SetUpperBoundValue((Result.GetUpperBoundValue() * RHS).FloorToFrame())
153 Возвращает Result
```

<a id="sym-1474633"></a>

## operator *=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 163 · function

```
TRange<T> & operator *=(TRange<T> & LHS,const FMovieSceneTimeTransform & RHS)
```

Границы Ctags · строки 163–167

```
165 Записывает в LHS значение LHS * RHS
166 Возвращает LHS
```

<a id="sym-1474634"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 173 · function

```
FMovieSceneTimeTransform operator *(const FMovieSceneTimeTransform & LHS,const FMovieSceneTimeTransform & RHS)
```

AST · строки 173–185

```
180 Объявляет — const FFrameTime ScaledOffsetRHS = (LHS.TimeScale == 1.f || !FMath::IsFinite(LHS.TimeScale)) ? RHS.Offset : RHS.Offset * LHS.TimeScale;
181 Возвращает FMovieSceneTimeTransform( LHS.Offset + ScaledOffsetRHS, // New Offset RHS.TimeScale * LHS.TimeScale // New TimeScale )
```

<a id="sym-1474635"></a>

## LexToString

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeTransform.h, строка 188 · function

```
FString LexToString(const FMovieSceneTimeTransform & InTransform)
```

AST · строки 188–215

```
190 Если (InTransform.TimeScale == 1.f)
192   Если (InTransform.Offset.GetSubFrame() == 0.f)
194     Возвращает *FString::Printf(TEXT("[ %+i ]"), InTransform.Offset.FrameNumber.Value)
196   Иначе
198     Возвращает *FString::Printf(TEXT("[ %+i+%.3f ]"), InTransform.Offset.FrameNumber.Value, InTransform.Offset.GetSubFrame())
202 Иначе
204   Если (InTransform.Offset.GetSubFrame() == 0.f)
206     Возвращает *FString::Printf(TEXT("[ %+i x%.3f ]"), InTransform.Offset.FrameNumber.Value, InTransform.TimeScale)
209   Иначе
211     Возвращает *FString::Printf(TEXT("[ %+i+%.3f x%.3f ]"), InTransform.Offset.FrameNumber.Value, InTransform.Offset.GetSubFrame(), InTransform.TimeScale)
```

<a id="sym-1474636"></a>

## FMovieSceneTimeWarping::FMovieSceneTimeWarping

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 30 · function

```
FMovieSceneTimeWarping::FMovieSceneTimeWarping()
```

AST · строки 30–33

```
31 Инициализирует — : Start(0) , End(0)
33 Пустое тело функции.
```

<a id="sym-1474637"></a>

## FMovieSceneTimeWarping::FMovieSceneTimeWarping

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 35 · function

```
FMovieSceneTimeWarping::FMovieSceneTimeWarping(FFrameNumber InStart,FFrameNumber InEnd)
```

AST · строки 35–40

```
36 Инициализирует — : Start(InStart) , End(InEnd)
39 Вызывает check(Start <= End)
```

<a id="sym-1474638"></a>

## FMovieSceneTimeWarping::Length

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 46 · function

```
FFrameNumber FMovieSceneTimeWarping::Length() const
```

AST · строки 46–46

```
46 Возвращает End - Start
```

<a id="sym-1474639"></a>

## FMovieSceneTimeWarping::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 52 · function

```
bool FMovieSceneTimeWarping::IsValid() const
```

Результат определяет оператор > для левого операнда End и правого операнда Start.

AST · строки 52–52

```
52 Возвращает End > Start
```

<a id="sym-1474640"></a>

## FMovieSceneTimeWarping::GetRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 58 · function

```
TRange<FFrameTime> FMovieSceneTimeWarping::GetRange() const
```

AST · строки 58–63

```
60 Объявляет — const TRangeBound<FFrameTime> OutLower(TRangeBound<FFrameTime>::Inclusive(Start));
61 Объявляет — const TRangeBound<FFrameTime> OutUpper(TRangeBound<FFrameTime>::Exclusive(End));
62 Возвращает TRange<FFrameTime>(OutLower, OutUpper)
```

<a id="sym-1474641"></a>

## FMovieSceneTimeWarping::InverseFromWarp

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 69 · prototype

```
FMovieSceneTimeTransform FMovieSceneTimeWarping::InverseFromWarp(uint32 WarpCount) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474654)

Комментарий исходника

```
Returns a transformation that takes us from a local time into a given loop back to the root time.
```

<a id="sym-1474642"></a>

## FMovieSceneTimeWarping::TransformFrame

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 75 · prototype

```
void FMovieSceneTimeWarping::TransformFrame(FFrameNumber InFrame,FFrameNumber & OutFrame,uint32 & OutWarpIndex) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474655)

Комментарий исходника

```
Transforms the given frame and returns the warped frame time along with the warp index we ended up in.
```

<a id="sym-1474643"></a>

## FMovieSceneTimeWarping::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 81 · prototype

```
void FMovieSceneTimeWarping::TransformTime(FFrameTime InTime,FFrameTime & OutTime,uint32 & OutWarpIndex) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474656)

Комментарий исходника

```
Transforms the given time and returns the warped time along with the warp index we ended up in.
```

<a id="sym-1474644"></a>

## FMovieSceneTimeWarping::TransformTimeSpecific

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 88 · prototype

```
void FMovieSceneTimeWarping::TransformTimeSpecific(FFrameTime InTime,uint32 WarpCount,FFrameTime & OutTime) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474657)

Комментарий исходника

```
Transforms the given time by warping it by a specific warp count, regardless of how many warps are
needed in theory to stay in the warping range.
```

<a id="sym-1474645"></a>

## FMovieSceneTimeWarping::TransformRangePure

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 97 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarping::TransformRangePure(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474658)

Комментарий исходника

```
Transforms the given range in a "naive" way, i.e. its lower and upper bounds are transformed
independently by this time warping. This means that the output range could be "inside-out"... that is,
the output lower bound could be greater than the output upper bound, like, for instance, in the case
of the input range starting near the end of a loop, and ending near the beginning of another loop.
```

<a id="sym-1474646"></a>

## FMovieSceneTimeWarping::TransformRangeUnwarped

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 106 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarping::TransformRangeUnwarped(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474659)

Комментарий исходника

```
Transforms the given range by time-warping its lower bound, and computing an upper bound so that the
size of the input range is preserved. So if the input range starts in the middle of a loop and lasts
3 loops, the output range will start in the middle of the first loop, and last 3 times as long as
the Length of this time warp.
```

<a id="sym-1474647"></a>

## FMovieSceneTimeWarping::TransformRangeConstrained

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 116 · prototype

```
TRange<FFrameTime> FMovieSceneTimeWarping::TransformRangeConstrained(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1475.md#sym-1474660)

Комментарий исходника

```
Transforms the given range by time-warping it and figuring out if it "covered" a full loop or not.
If it covered a full loop, return a full-loop range, i.e. a range that goes from StartOffset to 
(Length - EndOffset).
If it didn't cover a full loop, return the transformed range, which should be a subset of the full
loop range mentioned above.
```

<a id="sym-1474648"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 119 · function

```
bool operator ==(const FMovieSceneTimeWarping & A,const FMovieSceneTimeWarping & B)
```

AST · строки 119–122

```
121 Возвращает A.Start == B.Start && A.End == B.End
```

<a id="sym-1474649"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 125 · function

```
bool operator !=(const FMovieSceneTimeWarping & A,const FMovieSceneTimeWarping & B)
```

AST · строки 125–128

```
127 Возвращает A.Start != B.Start || A.End != B.End
```

<a id="sym-1474650"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 139 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FFrameNumber operator *(FFrameNumber InFrame,const FMovieSceneTimeWarping & RHS)
```

AST · строки 139–144

```
141 Вызывает checkSlow(RHS.IsValid())
142 Объявляет — const FFrameNumber WarpLength = RHS.Length();
143 Возвращает (InFrame - RHS.Start) % WarpLength + RHS.Start
```

<a id="sym-1474651"></a>

## operator *

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 146 · function

```
FFrameTime operator *(FFrameTime InTime,const FMovieSceneTimeWarping & RHS)
```

AST · строки 146–151

```
148 Вызывает checkSlow(RHS.IsValid())
149 Объявляет — const FFrameNumber WarpLength = RHS.Length();
150 Возвращает (InTime - RHS.Start) % WarpLength + RHS.Start
```

<a id="sym-1474652"></a>

## operator *=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 153 · function

```
FFrameNumber & operator *=(FFrameNumber & InFrame,const FMovieSceneTimeWarping & RHS)
```

Границы Ctags · строки 153–157

```
155 Записывает в InFrame значение InFrame * RHS
156 Возвращает InFrame
```

<a id="sym-1474653"></a>

## operator *=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 159 · function

```
FFrameTime & operator *=(FFrameTime & InTime,const FMovieSceneTimeWarping & RHS)
```

Границы Ctags · строки 159–163

```
161 Записывает в InTime значение InTime * RHS
162 Возвращает InTime
```

<a id="sym-1474654"></a>

## FMovieSceneTimeWarping::InverseFromWarp

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 165 · function

```
FMovieSceneTimeTransform FMovieSceneTimeWarping::InverseFromWarp(uint32 WarpCount) const
```

AST · строки 165–179

```
167 Вызывает check(IsValid() || WarpCount == InvalidWarpCount)
169 Если (WarpCount == InvalidWarpCount || WarpCount == 0)
171   Возвращает FMovieSceneTimeTransform()
173 Иначе
175   Объявляет — const FFrameNumber WarpLength = Length();
176   Объявляет — const FFrameNumber WarpsOffset = WarpLength * (float)WarpCount;
177   Возвращает FMovieSceneTimeTransform(WarpsOffset)
```

<a id="sym-1474655"></a>

## FMovieSceneTimeWarping::TransformFrame

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 181 · function

```
void FMovieSceneTimeWarping::TransformFrame(FFrameNumber InFrame,FFrameNumber & OutFrame,uint32 & OutWarpIndex) const
```

AST · строки 181–193

```
183 Вызывает checkSlow(IsValid())
184 Объявляет — const FFrameNumber WarpLength = Length();
185 Записывает в OutWarpIndex значение 0
186 Объявляет — FFrameNumber TempFrame = InFrame - Start;
187 Цикл с условием — while (TempFrame >= WarpLength)
189   Обновляет TempFrame операцией -= с WarpLength
190   Операция — ++OutWarpIndex
192 Записывает в OutFrame значение TempFrame + Start
```

<a id="sym-1474656"></a>

## FMovieSceneTimeWarping::TransformTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 195 · function

```
void FMovieSceneTimeWarping::TransformTime(FFrameTime InTime,FFrameTime & OutTime,uint32 & OutWarpIndex) const
```

AST · строки 195–207

```
197 Вызывает checkSlow(IsValid())
198 Объявляет — const FFrameTime WarpLength = Length();
199 Записывает в OutWarpIndex значение 0
200 Объявляет — FFrameTime TempTime = InTime - Start;
201 Цикл с условием — while (TempTime >= WarpLength)
203   Записывает в TempTime значение TempTime - WarpLength
204   Операция — ++OutWarpIndex
206 Записывает в OutTime значение TempTime + Start
```

<a id="sym-1474657"></a>

## FMovieSceneTimeWarping::TransformTimeSpecific

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 209 · function

```
void FMovieSceneTimeWarping::TransformTimeSpecific(FFrameTime InTime,uint32 WarpCount,FFrameTime & OutTime) const
```

AST · строки 209–219

```
211 Вызывает checkSlow(IsValid())
212 Объявляет — const FFrameTime WarpLength = Length();
213 Объявляет — FFrameTime TempTime = InTime - Start;
214 Цикл — for (uint32 WarpIndex = 0; WarpIndex < WarpCount; ++WarpIndex)
216   Записывает в TempTime значение TempTime - WarpLength
218 Записывает в OutTime значение TempTime + Start
```

<a id="sym-1474658"></a>

## FMovieSceneTimeWarping::TransformRangePure

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 221 · function

```
TRange<FFrameTime> FMovieSceneTimeWarping::TransformRangePure(const TRange<FFrameTime> & Range) const
```

AST · строки 221–242

```
223 Вызывает checkSlow(IsValid())
225 Объявляет — const TRangeBound<FFrameTime> SourceLower = Range.GetLowerBound();
226 Объявляет — const TRangeBound<FFrameTime> TransformedLower = SourceLower.IsOpen() ? TRangeBound<FFrameTime>() : SourceLower.IsInclusive() ? TRangeBound<FFrameTime>::Inclusive(SourceLower.GetValue() * (*this)) : TRangeBound<FFrameTime>::Exclusive(SourceLower.GetValue() * (*this));
233 Объявляет — const TRangeBound<FFrameTime> SourceUpper = Range.GetUpperBound();
234 Объявляет — const TRangeBound<FFrameTime> TransformedUpper = SourceUpper.IsOpen() ? TRangeBound<FFrameTime>() : SourceUpper.IsInclusive() ? TRangeBound<FFrameTime>::Inclusive(SourceUpper.GetValue() * (*this)) : TRangeBound<FFrameTime>::Exclusive(SourceUpper.GetValue() * (*this));
241 Возвращает TRange<FFrameTime>(TransformedLower, TransformedUpper)
```

<a id="sym-1474659"></a>

## FMovieSceneTimeWarping::TransformRangeUnwarped

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 244 · function

```
TRange<FFrameTime> FMovieSceneTimeWarping::TransformRangeUnwarped(const TRange<FFrameTime> & Range) const
```

AST · строки 244–269

```
246 Вызывает checkSlow(IsValid())
248 Если (!Range.GetLowerBound().IsOpen() && !Range.GetUpperBound().IsOpen())
250   Объявляет — const TRangeBound<FFrameTime> SourceLower = Range.GetLowerBound();
251   Объявляет — const TRangeBound<FFrameTime> TransformedLower = SourceLower.IsInclusive() ? TRangeBound<FFrameTime>::Inclusive(SourceLower.GetValue() * (*this)) : TRangeBound<FFrameTime>::Exclusive(SourceLower.GetValue() * (*this));
256   Объявляет — const FFrameTime RangeSize = Range.Size<FFrameTime>();
257   Объявляет — const FFrameTime TransformedUpperValue = TransformedLower.GetValue() + RangeSize;
258   Объявляет — const TRangeBound<FFrameTime> TransformedUpper = Range.GetUpperBound().IsInclusive() ? TRangeBound<FFrameTime>::Inclusive(TransformedUpperValue) : TRangeBound<FFrameTime>::Exclusive(TransformedUpperValue);
263   Возвращает TRange<FFrameTime>(TransformedLower, TransformedUpper)
265 Иначе
267   Возвращает TransformRangePure(Range)
```

<a id="sym-1474660"></a>

## FMovieSceneTimeWarping::TransformRangeConstrained

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 271 · function

```
TRange<FFrameTime> FMovieSceneTimeWarping::TransformRangeConstrained(const TRange<FFrameTime> & Range) const
```

AST · строки 271–304

```
273 Вызывает checkSlow(IsValid())
275 Если (!Range.GetLowerBound().IsOpen() && !Range.GetUpperBound().IsOpen())
277   Объявляет — const FFrameNumber WarpLength = Length();
278   Объявляет — const FFrameTime RangeSize = Range.Size<FFrameTime>();
279   Если (RangeSize >= WarpLength)
285     Возвращает GetRange()
288   Объявляет — const TRange<FFrameTime> UnwarpedTransformedRange = TransformRangeUnwarped(Range);
289   Если (UnwarpedTransformedRange.GetUpperBoundValue() > End || UnwarpedTransformedRange.GetLowerBoundValue() < Start)
292     Возвращает GetRange()
296   Возвращает UnwarpedTransformedRange
298 Иначе
302   Возвращает GetRange()
```

<a id="sym-1474661"></a>

## LexToString

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTimeWarping.h, строка 307 · function

```
FString LexToString(const FMovieSceneTimeWarping & InWarping)
```

AST · строки 307–310

```
309 Возвращает *FString::Printf(TEXT("[ %+i ⟳ %+i ]"), InWarping.Start.Value, InWarping.End.Value)
```

<a id="sym-1474662"></a>

## FMovieSceneTrackIdentifier::FMovieSceneTrackIdentifier

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 15 · function

```
FMovieSceneTrackIdentifier::FMovieSceneTrackIdentifier()
```

AST · строки 15–17

```
16 Инициализирует — : Value(-1)
17 Пустое тело функции.
```

<a id="sym-1474663"></a>

## FMovieSceneTrackIdentifier::Invalid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 19 · function

```
FMovieSceneTrackIdentifier FMovieSceneTrackIdentifier::Invalid()
```

Возвращает результат FMovieSceneTrackIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FMovieSceneTrackIdentifier()
```

<a id="sym-1474664"></a>

## FMovieSceneTrackIdentifier::operator bool

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 21 · function

```
FMovieSceneTrackIdentifier::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда -1.

Границы Ctags · строки 21–24

```
23 Возвращает Value != -1
```

<a id="sym-1474665"></a>

## FMovieSceneTrackIdentifier::operator ++

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 26 · function

```
FMovieSceneTrackIdentifier & FMovieSceneTrackIdentifier::operator ++()
```

Границы Ctags · строки 26–30

```
28 Операция — ++Value
29 Возвращает *this
```

<a id="sym-1474666"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 32 · function

```
bool operator ==(FMovieSceneTrackIdentifier A,FMovieSceneTrackIdentifier B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 32–35

```
34 Возвращает A.Value == B.Value
```

<a id="sym-1474667"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 37 · function

```
bool operator !=(FMovieSceneTrackIdentifier A,FMovieSceneTrackIdentifier B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 37–40

```
39 Возвращает A.Value != B.Value
```

<a id="sym-1474668"></a>

## operator <

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 42 · function

```
bool operator <(FMovieSceneTrackIdentifier A,FMovieSceneTrackIdentifier B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 42–45

```
44 Возвращает A.Value < B.Value
```

<a id="sym-1474669"></a>

## operator >

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 47 · function

```
bool operator >(FMovieSceneTrackIdentifier A,FMovieSceneTrackIdentifier B)
```

Результат определяет оператор > для левого операнда A.Value и правого операнда B.Value.

AST · строки 47–50

```
49 Возвращает A.Value > B.Value
```

<a id="sym-1474670"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 52 · function

```
uint32 GetTypeHash(FMovieSceneTrackIdentifier In)
```

AST · строки 52–55

```
54 Возвращает In.Value
```

<a id="sym-1474671"></a>

## FMovieSceneTrackIdentifier::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 58 · function

```
bool FMovieSceneTrackIdentifier::Serialize(FArchive & Ar)
```

AST · строки 58–68

```
60 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
61 Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::MovieSceneMetaDataSerialization)
63   Возвращает false
66 Операция — Ar << Value
67 Возвращает true
```

<a id="sym-1474672"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackIdentifier.h, строка 70 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneTrackIdentifier & Identifier)
```

Границы Ctags · строки 70–74

```
72 Вызывает Identifier.Serialize(Ar)
73 Возвращает Ar
```

<a id="sym-1474673"></a>

## FMovieSceneTrackImplementation::FMovieSceneTrackImplementation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 45 · function

```
FMovieSceneTrackImplementation::FMovieSceneTrackImplementation()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1474674"></a>

## FMovieSceneTrackImplementation::HasCustomInitialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 52 · function

```
bool FMovieSceneTrackImplementation::HasCustomInitialize() const
```

AST · строки 52–55

```
54 Возвращает (OverrideMask & CustomInitializeFlag) != 0
```

<a id="sym-1474675"></a>

## FMovieSceneTrackImplementation::HasCustomEvaluate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 60 · function

```
bool FMovieSceneTrackImplementation::HasCustomEvaluate() const
```

AST · строки 60–63

```
62 Возвращает (OverrideMask & CustomEvaluateFlag) != 0
```

<a id="sym-1474676"></a>

## FMovieSceneTrackImplementation::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 77 · function

```
void FMovieSceneTrackImplementation::Initialize(const FMovieSceneEvaluationTrack & Track,TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 77–80

```
79 Вызывает ensureMsgf(false, TEXT("FMovieSceneTrackImplementation::Initialize has not been implemented. Did you erroneously call EnableOverrides(CustomInitializeFlag)?"))
```

<a id="sym-1474677"></a>

## FMovieSceneTrackImplementation::Evaluate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 95 · function

```
void FMovieSceneTrackImplementation::Evaluate(const FMovieSceneEvaluationTrack & Track,TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 95–98

```
97 Вызывает ensureMsgf(false, TEXT("FMovieSceneTrackImplementation::Evaluate has not been implemented. Did you erroneously call EnableOverrides(CustomEvaluateFlag)?"))
```

<a id="sym-1474678"></a>

## FMovieSceneTrackImplementation::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 107 · function

```
bool FMovieSceneTrackImplementation::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & Container,UObject * BindingOverride=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–110

```
109 Возвращает false
```

<a id="sym-1474679"></a>

## FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 134 · function

```
FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1474680"></a>

## FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 141 · function

```
FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr(T && In)
```

AST · строки 141–149

```
142 Инициализирует — : TInlineValue(Forward<T>(In))
144 Операция — static_assert(!std::is_same_v<typename TDecay<T>::Type, FMovieSceneTrackImplementation>, "Direct usage of FMovieSceneTrackImplementation is prohibited.");
146 Ветка препроцессора — #if WITH_EDITOR
147   Вызывает checkf(T::StaticStruct() == &In.GetScriptStruct() && T::StaticStruct() != FMovieSceneTrackImplementation::StaticStruct(), TEXT("%s type does not correctly override GetScriptStructImpl. Track will not serialize correctly."), *T::StaticStruct()->GetName())
```

<a id="sym-1474681"></a>

## FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 152 · function

```
FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr(const FMovieSceneTrackImplementationPtr & RHS)
```

AST · строки 152–155

```
154 Записывает в *this значение RHS
```

<a id="sym-1474682"></a>

## FMovieSceneTrackImplementationPtr::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 156 · function

```
FMovieSceneTrackImplementationPtr & FMovieSceneTrackImplementationPtr::operator =(const FMovieSceneTrackImplementationPtr & RHS)
```

Границы Ctags · строки 156–172

```
158 Если (RHS.IsValid())
160   Объявляет — UScriptStruct::ICppStructOps& StructOps = *RHS->GetScriptStruct().GetCppStructOps();
162   Объявляет — void* Allocation = Reserve(StructOps.GetSize(), StructOps.GetAlignment());
163   Вызывает StructOps.Construct(Allocation)
164   Вызывает StructOps.Copy(Allocation, &RHS.GetValue(), 1)
166 Иначе
168   Вызывает Reset()
171 Возвращает *this
```

<a id="sym-1474683"></a>

## FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 175 · prototype

```
FMovieSceneTrackImplementationPtr::FMovieSceneTrackImplementationPtr(FMovieSceneTrackImplementationPtr &&)
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474684"></a>

## FMovieSceneTrackImplementationPtr::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 176 · prototype

```
FMovieSceneTrackImplementationPtr & FMovieSceneTrackImplementationPtr::operator =(FMovieSceneTrackImplementationPtr &&)
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1474685"></a>

## FMovieSceneTrackImplementationPtr::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneTrackImplementation.h, строка 179 · prototype

```
bool FMovieSceneTrackImplementationPtr::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469087)

Комментарий исходника

```
Serialize the template
```

<a id="sym-1474686"></a>

## FMovieSceneSharedDataId::Allocate

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 27 · prototype

```
FMovieSceneSharedDataId FMovieSceneSharedDataId::Allocate()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468722)

Комментарий исходника

```
Allocate a new unique identifier
```

<a id="sym-1474687"></a>

## FMovieSceneSharedDataId::FMovieSceneSharedDataId

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 29 · prototype

```
FMovieSceneSharedDataId::FMovieSceneSharedDataId(const FMovieSceneSharedDataId &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474688"></a>

## FMovieSceneSharedDataId::operator =

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 30 · prototype

```
FMovieSceneSharedDataId & FMovieSceneSharedDataId::operator =(const FMovieSceneSharedDataId &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1474689"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 32 · function

```
bool operator ==(FMovieSceneSharedDataId A,FMovieSceneSharedDataId B)
```

Результат определяет оператор == для левого операнда A.UniqueId и правого операнда B.UniqueId.

AST · строки 32–32

```
32 Возвращает A.UniqueId == B.UniqueId
```

<a id="sym-1474690"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 34 · function

```
uint32 GetTypeHash(FMovieSceneSharedDataId In)
```

Возвращает результат GetTypeHash с аргументами In.UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetTypeHash(In.UniqueId)
```

<a id="sym-1474691"></a>

## FMovieSceneSharedDataId::FMovieSceneSharedDataId

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 37 · function

```
FMovieSceneSharedDataId::FMovieSceneSharedDataId()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1474692"></a>

## FSharedPersistentDataKey::FSharedPersistentDataKey

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 49 · function

```
FSharedPersistentDataKey::FSharedPersistentDataKey(FMovieSceneSharedDataId InUniqueId,const FMovieSceneEvaluationOperand & InOperand)
```

AST · строки 49–52

```
50 Инициализирует — : UniqueId(InUniqueId) , Operand(InOperand)
52 Пустое тело функции.
```

<a id="sym-1474693"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 54 · function

```
bool operator ==(const FSharedPersistentDataKey & A,const FSharedPersistentDataKey & B)
```

AST · строки 54–57

```
56 Возвращает A.UniqueId == B.UniqueId && A.Operand == B.Operand
```

<a id="sym-1474694"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 59 · function

```
uint32 GetTypeHash(const FSharedPersistentDataKey & In)
```

AST · строки 59–62

```
61 Возвращает HashCombine(GetTypeHash(In.Operand), GetTypeHash(In.UniqueId))
```

<a id="sym-1474695"></a>

## IPersistentEvaluationData::~IPersistentEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 77 · prototype

```
IPersistentEvaluationData::~IPersistentEvaluationData()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474696"></a>

## FPersistentEvaluationData::FPersistentEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 95 · prototype

```
FPersistentEvaluationData::FPersistentEvaluationData(IMovieScenePlayer & InPlayer)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469088)

Комментарий исходника

```
Proxy constructor from 2 externally owned maps for entity, and shared data
```

<a id="sym-1474697"></a>

## FPersistentEvaluationData::FPersistentEvaluationData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 97 · prototype

```
FPersistentEvaluationData::FPersistentEvaluationData(const FPersistentEvaluationData &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474698"></a>

## FPersistentEvaluationData::operator =

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 98 · prototype

```
FPersistentEvaluationData & FPersistentEvaluationData::operator =(const FPersistentEvaluationData &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474699"></a>

## FPersistentEvaluationData::GetOrAddTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 104 · function

```
T & FPersistentEvaluationData::GetOrAddTrackData()
```

Границы Ctags · строки 104–104

```
104 Возвращает GetOrAdd<T>(TrackKey)
```

<a id="sym-1474700"></a>

## FPersistentEvaluationData::AddTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 105 · function

```
T & FPersistentEvaluationData::AddTrackData()
```

Границы Ctags · строки 105–105

```
105 Возвращает Add<T>(TrackKey)
```

<a id="sym-1474701"></a>

## FPersistentEvaluationData::GetTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 106 · function

```
T & FPersistentEvaluationData::GetTrackData()
```

Границы Ctags · строки 106–106

```
106 Возвращает Get<T>(TrackKey)
```

<a id="sym-1474702"></a>

## FPersistentEvaluationData::FindTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 107 · function

```
T * FPersistentEvaluationData::FindTrackData()
```

AST · строки 107–107

```
107 Возвращает Find<T>(TrackKey)
```

<a id="sym-1474703"></a>

## FPersistentEvaluationData::GetTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 109 · function

```
T & FPersistentEvaluationData::GetTrackData() const
```

Границы Ctags · строки 109–109

```
109 Возвращает Get<T>(TrackKey)
```

<a id="sym-1474704"></a>

## FPersistentEvaluationData::FindTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 110 · function

```
T * FPersistentEvaluationData::FindTrackData() const
```

AST · строки 110–110

```
110 Возвращает Find<T>(TrackKey)
```

<a id="sym-1474705"></a>

## FPersistentEvaluationData::ResetTrackData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 111 · function

```
void FPersistentEvaluationData::ResetTrackData()
```

Передаёт управление Reset с аргументами TrackKey. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает Reset(TrackKey)
```

<a id="sym-1474706"></a>

## FPersistentEvaluationData::GetOrAddSectionData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 116 · function

```
T & FPersistentEvaluationData::GetOrAddSectionData()
```

Границы Ctags · строки 116–116

```
116 Возвращает GetOrAdd<T>(SectionKey)
```

<a id="sym-1474707"></a>

## FPersistentEvaluationData::AddSectionData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 117 · function

```
T & FPersistentEvaluationData::AddSectionData()
```

Границы Ctags · строки 117–117

```
117 Возвращает Add<T>(SectionKey)
```

<a id="sym-1474708"></a>

## FPersistentEvaluationData::GetSectionData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 119 · function

```
T & FPersistentEvaluationData::GetSectionData() const
```

Границы Ctags · строки 119–119

```
119 Возвращает Get<T>(SectionKey)
```

<a id="sym-1474709"></a>

## FPersistentEvaluationData::FindSectionData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 120 · function

```
T * FPersistentEvaluationData::FindSectionData() const
```

AST · строки 120–120

```
120 Возвращает Find<T>(SectionKey)
```

<a id="sym-1474710"></a>

## FPersistentEvaluationData::ResetSectionData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 121 · function

```
void FPersistentEvaluationData::ResetSectionData()
```

Передаёт управление Reset с аргументами SectionKey. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает Reset(SectionKey)
```

<a id="sym-1474711"></a>

## FPersistentEvaluationData::GetInstanceData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 126 · prototype

```
const FMovieSceneSequenceInstanceData * FPersistentEvaluationData::GetInstanceData() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469089)

Комментарий исходника

```
Get the raw instance data for the current sequence
```

<a id="sym-1474712"></a>

## FPersistentEvaluationData::GetMovieScenePlayer

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 131 · function

```
IMovieScenePlayer & FPersistentEvaluationData::GetMovieScenePlayer() const
```

Границы Ctags · строки 131–131

```
131 Возвращает Player
```

<a id="sym-1474713"></a>

## FPersistentEvaluationData::FindInstanceData

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 136 · function

```
const T * FPersistentEvaluationData::FindInstanceData() const
```

AST · строки 136–144

```
138 Объявляет — const FMovieSceneSequenceInstanceData* InstanceData = GetInstanceData();
139 Если (InstanceData && (&InstanceData->GetScriptStruct() == T::StaticStruct()))
141   Возвращает static_cast<const T*>(InstanceData)
143 Возвращает nullptr
```

<a id="sym-1474714"></a>

## FPersistentEvaluationData::GetTrackKey

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 151 · function

```
const FMovieSceneEvaluationKey & FPersistentEvaluationData::GetTrackKey() const
```

Границы Ctags · строки 151–154

```
153 Возвращает TrackKey
```

<a id="sym-1474715"></a>

## FPersistentEvaluationData::GetSectionKey

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 159 · function

```
const FMovieSceneEvaluationKey & FPersistentEvaluationData::GetSectionKey() const
```

Границы Ctags · строки 159–162

```
161 Возвращает SectionKey
```

<a id="sym-1474716"></a>

## FPersistentEvaluationData::SetTrackKey

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 167 · function

```
void FPersistentEvaluationData::SetTrackKey(const FMovieSceneEvaluationKey & Key) const
```

Выполняет присваивание TrackKey из Key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в TrackKey значение Key
```

<a id="sym-1474717"></a>

## FPersistentEvaluationData::SetSectionKey

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 175 · function

```
void FPersistentEvaluationData::SetSectionKey(const FMovieSceneEvaluationKey & Key) const
```

Выполняет присваивание SectionKey из Key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в SectionKey значение Key
```

<a id="sym-1474718"></a>

## FPersistentEvaluationData::DeriveSectionKey

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 183 · function

```
const FMovieSceneEvaluationKey & FPersistentEvaluationData::DeriveSectionKey(uint32 InSectionIdentifier) const
```

Границы Ctags · строки 183–187

```
185 Записывает в SectionKey значение TrackKey.AsSection(InSectionIdentifier)
186 Возвращает SectionKey
```

<a id="sym-1474719"></a>

## FPersistentEvaluationData::GetOrAdd

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 195 · function

```
T & FPersistentEvaluationData::GetOrAdd(const FSharedPersistentDataKey & InKey)
```

Границы Ctags с фрагментами · строки 195–207

```
197 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
199 Вызывает check(SharedData)
201 Если (TUniquePtr<IPersistentEvaluationData>* Existing = SharedData->Find(InKey))
203   Возвращает static_cast<T&>(*Existing->Get())
206 Возвращает Add<T>(InKey)
```

<a id="sym-1474720"></a>

## FPersistentEvaluationData::Add

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 210 · function

```
T & FPersistentEvaluationData::Add(const FSharedPersistentDataKey & InKey)
```

Границы Ctags с фрагментами · строки 210–219

```
212 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
214 Вызывает check(SharedData)
216 Объявляет — T* Ptr = new T;
217 Вызывает SharedData->Add(InKey, TUniquePtr<IPersistentEvaluationData>(Ptr))
218 Возвращает *Ptr
```

<a id="sym-1474721"></a>

## FPersistentEvaluationData::Find

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 222 · function

```
T * FPersistentEvaluationData::Find(const FSharedPersistentDataKey & InKey)
```

AST с фрагментами · строки 222–232

```
224 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
226 Если (ensure(SharedData))
228   Объявляет — TUniquePtr<IPersistentEvaluationData>* Existing = SharedData->Find(InKey);
229   Возвращает Existing ? static_cast<T*>(Existing->Get()) : nullptr
231 Возвращает nullptr
```

<a id="sym-1474722"></a>

## FPersistentEvaluationData::Find

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 235 · function

```
const T * FPersistentEvaluationData::Find(const FSharedPersistentDataKey & InKey) const
```

AST с фрагментами · строки 235–245

```
237 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
239 Если (ensure(SharedData))
241   Объявляет — const TUniquePtr<IPersistentEvaluationData>* Existing = SharedData->Find(InKey);
242   Возвращает Existing ? static_cast<const T*>(Existing->Get()) : nullptr
244 Возвращает nullptr
```

<a id="sym-1474723"></a>

## FPersistentEvaluationData::Get

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 248 · function

```
T & FPersistentEvaluationData::Get(const FSharedPersistentDataKey & InKey)
```

Границы Ctags с фрагментами · строки 248–255

```
250 Операция — MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access) T* Ptr = Find<T>(InKey)
253 Вызывает check(Ptr)
254 Возвращает *Ptr
```

<a id="sym-1474724"></a>

## FPersistentEvaluationData::Get

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 258 · function

```
const T & FPersistentEvaluationData::Get(const FSharedPersistentDataKey & InKey) const
```

Границы Ctags с фрагментами · строки 258–265

```
260 Фрагмент с неоднозначным синтаксисом — MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access) const
262 Объявляет — T* Ptr = Find<T>(InKey);
263 Вызывает check(Ptr)
264 Возвращает *Ptr
```

<a id="sym-1474725"></a>

## FPersistentEvaluationData::Reset

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 267 · function

```
void FPersistentEvaluationData::Reset(const FSharedPersistentDataKey & InKey)
```

AST с фрагментами · строки 267–275

```
269 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
271 Если (ensure(SharedData))
273   Вызывает SharedData->Remove(InKey)
```

<a id="sym-1474726"></a>

## FPersistentEvaluationData::GetOrAdd

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 281 · function

```
T & FPersistentEvaluationData::GetOrAdd(const FMovieSceneEvaluationKey & InKey)
```

Границы Ctags с фрагментами · строки 281–293

```
283 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
285 Вызывает check(EntityData)
287 Если (TUniquePtr<IPersistentEvaluationData>* Existing = EntityData->Find(InKey))
289   Возвращает static_cast<T&>(*Existing->Get())
292 Возвращает Add<T>(InKey)
```

<a id="sym-1474727"></a>

## FPersistentEvaluationData::Add

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 296 · function

```
T & FPersistentEvaluationData::Add(const FMovieSceneEvaluationKey & InKey)
```

Границы Ctags с фрагментами · строки 296–305

```
298 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
300 Вызывает check(EntityData)
302 Объявляет — T* Ptr = new T;
303 Вызывает EntityData->Add(InKey, TUniquePtr<IPersistentEvaluationData>(Ptr))
304 Возвращает *Ptr
```

<a id="sym-1474728"></a>

## FPersistentEvaluationData::Find

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 308 · function

```
T * FPersistentEvaluationData::Find(const FMovieSceneEvaluationKey & InKey) const
```

AST с фрагментами · строки 308–318

```
310 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
312 Если (ensure(EntityData))
314   Объявляет — const TUniquePtr<IPersistentEvaluationData>* Existing = EntityData->Find(InKey);
315   Возвращает Existing ? static_cast<T*>(Existing->Get()) : nullptr
317 Возвращает nullptr
```

<a id="sym-1474729"></a>

## FPersistentEvaluationData::Get

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 321 · function

```
T & FPersistentEvaluationData::Get(const FMovieSceneEvaluationKey & InKey) const
```

Границы Ctags с фрагментами · строки 321–328

```
323 Операция — MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access) T* Ptr = Find<T>(InKey)
326 Вызывает check(Ptr)
327 Возвращает *Ptr
```

<a id="sym-1474730"></a>

## FPersistentEvaluationData::Reset

Source/Runtime/MovieScene/Public/Evaluation/PersistentEvaluationData.h, строка 330 · function

```
void FPersistentEvaluationData::Reset(const FMovieSceneEvaluationKey & InKey)
```

AST с фрагментами · строки 330–338

```
332 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PersistentData_Access)
334 Если (ensure(EntityData))
336   Вызывает EntityData->Remove(InKey)
```

<a id="sym-1474731"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::~IPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 23 · prototype

```
UE::MovieScene::IPreAnimatedCaptureSource::~IPreAnimatedCaptureSource()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474732"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::Reset

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 25 · prototype

```
void UE::MovieScene::IPreAnimatedCaptureSource::Reset()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474733"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::ContainsInstanceHandle

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 26 · prototype

```
bool UE::MovieScene::IPreAnimatedCaptureSource::ContainsInstanceHandle(FRootInstanceHandle RootInstanceHandle) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474734"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveExpiredMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 27 · prototype

```
void UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveExpiredMetaData(const FRestoreStateParams & Params,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474735"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveMetaDataForGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 28 · prototype

```
void UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveMetaDataForGroup(FPreAnimatedStorageGroupHandle Group,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474736"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveMetaDataForStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 29 · prototype

```
void UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveMetaDataForStorage(FPreAnimatedStorageID StorageID,FPreAnimatedStorageIndex StorageIndex,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474737"></a>

## UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveMetaDataForRootInstance

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedCaptureSource.h, строка 30 · prototype

```
void UE::MovieScene::IPreAnimatedCaptureSource::GatherAndRemoveMetaDataForRootInstance(FRootInstanceHandle InstanceHandle,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474738"></a>

## UE::MovieScene::IPreAnimatedStorage::~IPreAnimatedStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 33 · prototype

```
UE::MovieScene::IPreAnimatedStorage::~IPreAnimatedStorage()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474739"></a>

## UE::MovieScene::IPreAnimatedStorage::GetStorageType

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 35 · prototype

```
FPreAnimatedStorageID UE::MovieScene::IPreAnimatedStorage::GetStorageType() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474740"></a>

## UE::MovieScene::IPreAnimatedStorage::Initialize

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 37 · function

```
void UE::MovieScene::IPreAnimatedStorage::Initialize(FPreAnimatedStorageID StorageID,FPreAnimatedStateExtension * ParentExtension)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1474741"></a>

## UE::MovieScene::IPreAnimatedStorage::OnObjectReplaced

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 38 · function

```
void UE::MovieScene::IPreAnimatedStorage::OnObjectReplaced(FPreAnimatedStorageIndex StorageIndex,const FObjectKey & OldObject,const FObjectKey & NewObject)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1474742"></a>

## UE::MovieScene::IPreAnimatedStorage::RestorePreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 40 · prototype

```
EPreAnimatedStorageRequirement UE::MovieScene::IPreAnimatedStorage::RestorePreAnimatedStateStorage(FPreAnimatedStorageIndex StorageIndex,EPreAnimatedStorageRequirement SourceRequirement,EPreAnimatedStorageRequirement TargetRequirement,const FRestoreStateParams & Params)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474743"></a>

## UE::MovieScene::IPreAnimatedStorage::DiscardPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 41 · prototype

```
EPreAnimatedStorageRequirement UE::MovieScene::IPreAnimatedStorage::DiscardPreAnimatedStateStorage(FPreAnimatedStorageIndex StorageIndex,EPreAnimatedStorageRequirement SourceRequirement)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474744"></a>

## UE::MovieScene::IPreAnimatedStorage::AsPropertyStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 43 · function

```
IPreAnimatedObjectPropertyStorage * UE::MovieScene::IPreAnimatedStorage::AsPropertyStorage()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 43–43

```
43 Возвращает nullptr
```

<a id="sym-1474745"></a>

## UE::MovieScene::IPreAnimatedStorage::AsObjectStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 44 · function

```
IPreAnimatedObjectEntityStorage * UE::MovieScene::IPreAnimatedStorage::AsObjectStorage()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1474746"></a>

## UE::MovieScene::IPreAnimatedStorage::AddReferencedObjects

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 46 · function

```
void UE::MovieScene::IPreAnimatedStorage::AddReferencedObjects(FReferenceCollector & ReferenceCollector)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1474747"></a>

## UE::MovieScene::IPreAnimatedObjectEntityStorage::BeginTrackingEntities

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 53 · prototype

```
void UE::MovieScene::IPreAnimatedObjectEntityStorage::BeginTrackingEntities(const FPreAnimatedTrackerParams & Params,TRead<FMovieSceneEntityID> EntityIDs,TRead<FRootInstanceHandle> InstanceHandles,TRead<UObject * > BoundObjects)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474748"></a>

## UE::MovieScene::IPreAnimatedObjectEntityStorage::BeginTrackingEntity

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 54 · prototype

```
void UE::MovieScene::IPreAnimatedObjectEntityStorage::BeginTrackingEntity(FMovieSceneEntityID EntityID,bool bWantsRestoreState,FRootInstanceHandle InstanceHandle,UObject * BoundObject)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474749"></a>

## UE::MovieScene::IPreAnimatedObjectEntityStorage::CachePreAnimatedValues

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 55 · prototype

```
void UE::MovieScene::IPreAnimatedObjectEntityStorage::CachePreAnimatedValues(const FCachePreAnimatedValueParams & Params,TArrayView<UObject * const> BoundObjects)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474750"></a>

## UE::MovieScene::IPreAnimatedStateTokenStorage::RestoreState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 62 · prototype

```
void UE::MovieScene::IPreAnimatedStateTokenStorage::RestoreState(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneEvaluationKey & Key,FRootInstanceHandle InstanceHandle)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474751"></a>

## UE::MovieScene::IPreAnimatedObjectPropertyStorage::BeginTrackingEntities

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 71 · prototype

```
void UE::MovieScene::IPreAnimatedObjectPropertyStorage::BeginTrackingEntities(const FPreAnimatedTrackerParams & Params,TRead<FMovieSceneEntityID> EntityIDs,TRead<FRootInstanceHandle> InstanceHandles,TRead<UObject * > BoundObjects,TRead<FMovieScenePropertyBinding> PropertyBindings)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474752"></a>

## UE::MovieScene::IPreAnimatedObjectPropertyStorage::CachePreAnimatedValues

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/IMovieScenePreAnimatedStorage.h, строка 72 · prototype

```
void UE::MovieScene::IPreAnimatedObjectPropertyStorage::CachePreAnimatedValues(const FCachePreAnimatedValueParams & Params,FEntityAllocationProxy Item,TRead<UObject * > Objects,TRead<FMovieScenePropertyBinding> PropertyBindings,FThreeWayAccessor Properties)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474753"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 47 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneEvaluationKey & InEvalKey,bool bInWantsRestoreState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469090)

Комментарий исходника

```
Construct this capture source from a template (FMovieSceneEvalTemplate) evaluation key, and whether this should restore state when the template is finished
```

<a id="sym-1474754"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 52 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(FMovieScenePreAnimatedState * InPreAnimatedState,const FMovieSceneEvaluationKey & InEvalKey,bool bInWantsRestoreState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469091)

Комментарий исходника

```
Construct this capture source from a template (FMovieSceneEvalTemplate) evaluation key, and whether this should restore state when the template is finished
```

<a id="sym-1474755"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 57 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const UObject * InEvalHook,FMovieSceneSequenceID InSequenceID,bool bInWantsRestoreState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469092)

Комментарий исходника

```
Construct this capture source from an evaluation hook (UMovieSceneEvaluationHookSection), its instance handle, and whether this should restore state when the template is finished
```

<a id="sym-1474756"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 62 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(FMovieScenePreAnimatedState * InPreAnimatedState,const UObject * InEvalHook,FMovieSceneSequenceID InSequenceID,bool bInWantsRestoreState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469093)

Комментарий исходника

```
Construct this capture source from an evaluation hook (UMovieSceneEvaluationHookSection), its instance handle, and whether this should restore state when the template is finished
```

<a id="sym-1474757"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 67 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(UMovieSceneEntitySystemLinker * InLinker,UMovieSceneTrackInstance * InTrackInstance,bool bInWantsRestoreState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469094)

Комментарий исходника

```
Construct this capture source from a track instance (UMovieSceneTrackInstance) and whether this should restore state when the template is finished
```

<a id="sym-1474758"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 72 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(UMovieSceneEntitySystemLinker * InLinker,const FMovieSceneTrackInstanceInput & TrackInstanceInput)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469095)

Комментарий исходника

```
Construct this capture source from a track instance input (UMovieSceneTrackInstance + FMovieSceneTrackInstanceInput) and whether this should restore state when the template is finished
```

<a id="sym-1474759"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 74 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(const FScopedPreAnimatedCaptureSource &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474760"></a>

## FScopedPreAnimatedCaptureSource::operator =

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 75 · prototype

```
void FScopedPreAnimatedCaptureSource::operator =(const FScopedPreAnimatedCaptureSource &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474761"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 77 · prototype

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(FScopedPreAnimatedCaptureSource &&)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474762"></a>

## FScopedPreAnimatedCaptureSource::operator =

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 78 · prototype

```
void FScopedPreAnimatedCaptureSource::operator =(FScopedPreAnimatedCaptureSource &&)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474763"></a>

## FScopedPreAnimatedCaptureSource::~FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 80 · prototype

```
FScopedPreAnimatedCaptureSource::~FScopedPreAnimatedCaptureSource()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469096)

<a id="sym-1474764"></a>

## FScopedPreAnimatedCaptureSource::WantsRestoreState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 82 · function

```
bool FScopedPreAnimatedCaptureSource::WantsRestoreState() const
```

AST · строки 82–85

```
84 Возвращает bWantsRestoreState
```

<a id="sym-1474765"></a>

## FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 92 · prototype

```
FScopedPreAnimatedCaptureSource * & FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469097)

<a id="sym-1474766"></a>

## FScopedPreAnimatedCaptureSource::BeginTracking

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 94 · prototype

```
void FScopedPreAnimatedCaptureSource::BeginTracking(const UE::MovieScene::FPreAnimatedStateMetaData & MetaData,UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469099)

<a id="sym-1474767"></a>

## FScopedPreAnimatedCaptureSource::GetRootInstanceHandle

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.h, строка 95 · prototype

```
FRootInstanceHandle FScopedPreAnimatedCaptureSource::GetRootInstanceHandle(UMovieSceneEntitySystemLinker * Linker) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469098)

<a id="sym-1474768"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 45 · function

```
uint32 UE::MovieScene::GetTypeHash(const FPreAnimatedEvalHookKeyType & In)
```

AST · строки 45–48

```
47 Возвращает GetTypeHash(In.Hook) ^ GetTypeHash(In.RootInstanceHandle) ^ GetTypeHash(In.SequenceID)
```

<a id="sym-1474769"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 49 · function

```
bool UE::MovieScene::operator ==(const FPreAnimatedEvalHookKeyType & A,const FPreAnimatedEvalHookKeyType & B)
```

AST · строки 49–52

```
51 Возвращает A.Hook == B.Hook && A.RootInstanceHandle == B.RootInstanceHandle && A.SequenceID == B.SequenceID
```

<a id="sym-1474770"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 61 · function

```
uint32 UE::MovieScene::GetTypeHash(const FPreAnimatedEvaluationKeyType & In)
```

AST · строки 61–64

```
63 Возвращает GetTypeHash(In.EvaluationKey) ^ GetTypeHash(In.RootInstanceHandle)
```

<a id="sym-1474771"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 65 · function

```
bool UE::MovieScene::operator ==(const FPreAnimatedEvaluationKeyType & A,const FPreAnimatedEvaluationKeyType & B)
```

AST · строки 65–68

```
67 Возвращает A.EvaluationKey == B.EvaluationKey && A.RootInstanceHandle == B.RootInstanceHandle
```

<a id="sym-1474772"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::TPreAnimatedCaptureSources

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 77 · prototype

```
UE::MovieScene::TPreAnimatedCaptureSources::TPreAnimatedCaptureSources(FPreAnimatedStateExtension * InOwner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469112)

<a id="sym-1474773"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 83 · prototype

```
EPreAnimatedCaptureSourceState UE::MovieScene::TPreAnimatedCaptureSources::BeginTrackingCaptureSource(const KeyType & InKey,const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469113)

Комментарий исходника

```
Make an association for the specified evaluation key to the value specified by Entry,
along with an indication of whether it should be restored on completion
```

<a id="sym-1474774"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 89 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource(const KeyType & InKey,FPreAnimatedStorageID InStorageID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469114)

Комментарий исходника

```
Stop tracking the evaluation key in question, where associated with the given storage value ID
This restores the value if it was captured with bWantsRestoreState
```

<a id="sym-1474775"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 94 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource(const KeyType & InKey)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469115)

Комментарий исходника

```
Stop tracking the evaluation key in question, restoring the value if it was captured with bWantsRestoreState
```

<a id="sym-1474776"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::Reset

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 97 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::Reset()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469116)

Комментарий исходника

```
IPreAnimatedCaptureSource members
```

<a id="sym-1474777"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::ContainsInstanceHandle

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 98 · prototype

```
bool UE::MovieScene::TPreAnimatedCaptureSources::ContainsInstanceHandle(FRootInstanceHandle RootInstanceHandle) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469121)

<a id="sym-1474778"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveExpiredMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 99 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveExpiredMetaData(const FRestoreStateParams & Params,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469117)

<a id="sym-1474779"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 100 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForGroup(FPreAnimatedStorageGroupHandle Group,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469118)

<a id="sym-1474780"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 101 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForStorage(FPreAnimatedStorageID StorageID,FPreAnimatedStorageIndex StorageIndex,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469119)

<a id="sym-1474781"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForRootInstance

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 102 · prototype

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForRootInstance(FRootInstanceHandle InstanceHandle,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469120)

<a id="sym-1474782"></a>

## UE::MovieScene::FPreAnimatedEntityCaptureSource::FPreAnimatedEntityCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 116 · prototype

```
UE::MovieScene::FPreAnimatedEntityCaptureSource::FPreAnimatedEntityCaptureSource(FPreAnimatedStateExtension * InOwner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469100)

<a id="sym-1474783"></a>

## UE::MovieScene::FPreAnimatedEntityCaptureSource::BeginTrackingEntity

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 118 · prototype

```
void UE::MovieScene::FPreAnimatedEntityCaptureSource::BeginTrackingEntity(const FPreAnimatedStateEntry & Entry,FMovieSceneEntityID EntityID,FRootInstanceHandle RootInstanceHandle,bool bWantsRestoreState)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469101)

<a id="sym-1474784"></a>

## UE::MovieScene::FPreAnimatedEntityCaptureSource::StopTrackingEntity

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 120 · function

```
void UE::MovieScene::FPreAnimatedEntityCaptureSource::StopTrackingEntity(FMovieSceneEntityID EntityID,FPreAnimatedStorageID StorageID)
```

Передаёт управление StopTrackingCaptureSource с аргументами EntityID, StorageID. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает StopTrackingCaptureSource(EntityID, StorageID)
```

<a id="sym-1474785"></a>

## UE::MovieScene::FPreAnimatedEntityCaptureSource::StopTrackingEntity

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 125 · function

```
void UE::MovieScene::FPreAnimatedEntityCaptureSource::StopTrackingEntity(FMovieSceneEntityID EntityID)
```

Передаёт управление StopTrackingCaptureSource с аргументами EntityID. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает StopTrackingCaptureSource(EntityID)
```

<a id="sym-1474786"></a>

## UE::MovieScene::FPreAnimatedTemplateCaptureSources::FPreAnimatedTemplateCaptureSources

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 136 · prototype

```
UE::MovieScene::FPreAnimatedTemplateCaptureSources::FPreAnimatedTemplateCaptureSources(FPreAnimatedStateExtension * InOwner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469102)

<a id="sym-1474787"></a>

## UE::MovieScene::FPreAnimatedTemplateCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 142 · prototype

```
EPreAnimatedCaptureSourceState UE::MovieScene::FPreAnimatedTemplateCaptureSources::BeginTrackingCaptureSource(const FMovieSceneEvaluationKey & EvaluationKey,const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469103)

Комментарий исходника

```
Make an association for the specified evaluation key to the value specified by Entry,
along with an indication of whether it should be restored on completion
```

<a id="sym-1474788"></a>

## UE::MovieScene::FPreAnimatedTemplateCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 147 · prototype

```
void UE::MovieScene::FPreAnimatedTemplateCaptureSources::StopTrackingCaptureSource(const FMovieSceneEvaluationKey & EvaluationKey,FRootInstanceHandle RootInstanceHandle)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469104)

Комментарий исходника

```
Stop tracking the evaluation key in question, restoring the value if it was captured with bWantsRestoreState
```

<a id="sym-1474789"></a>

## UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::FPreAnimatedEvaluationHookCaptureSources

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 159 · prototype

```
UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::FPreAnimatedEvaluationHookCaptureSources(FPreAnimatedStateExtension * InOwner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469105)

<a id="sym-1474790"></a>

## UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 165 · prototype

```
EPreAnimatedCaptureSourceState UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::BeginTrackingCaptureSource(const UObject * Hook,FMovieSceneSequenceID SequenceID,const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469106)

Комментарий исходника

```
Make an association for the specified evaluation key to the value specified by Entry,
along with an indication of whether it should be restored on completion
```

<a id="sym-1474791"></a>

## UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 170 · prototype

```
void UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::StopTrackingCaptureSource(const UObject * Hook,FRootInstanceHandle RootInstanceHandle,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469107)

Комментарий исходника

```
Stop tracking the evaluation key in question, restoring the value if it was captured with bWantsRestoreState
```

<a id="sym-1474792"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::FPreAnimatedTrackInstanceCaptureSources

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 183 · prototype

```
UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::FPreAnimatedTrackInstanceCaptureSources(FPreAnimatedStateExtension * InOwner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469108)

<a id="sym-1474793"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 189 · prototype

```
EPreAnimatedCaptureSourceState UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::BeginTrackingCaptureSource(UMovieSceneTrackInstance * TrackInstance,const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469109)

Комментарий исходника

```
Make an association for the specified evaluation key to the value specified by Entry,
along with an indication of whether it should be restored on completion
```

<a id="sym-1474794"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 194 · prototype

```
void UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::StopTrackingCaptureSource(UMovieSceneTrackInstance * TrackInstance)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469110)

Комментарий исходника

```
Stop tracking the evaluation key in question, restoring the value if it was captured with bWantsRestoreState
```

<a id="sym-1474795"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceInputCaptureSources::FPreAnimatedTrackInstanceInputCaptureSources

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.h, строка 203 · prototype

```
UE::MovieScene::FPreAnimatedTrackInstanceInputCaptureSources::FPreAnimatedTrackInstanceInputCaptureSources(FPreAnimatedStateExtension * InOwner)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469111)

<a id="sym-1474796"></a>

## UE::MovieScene::FPreAnimatedObjectGroupManager::OnObjectsReplaced

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectGroupManager.h, строка 26 · prototype

```
void UE::MovieScene::FPreAnimatedObjectGroupManager::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469122)

<a id="sym-1474797"></a>

## UE::MovieScene::FPreAnimatedObjectGroupManager::GetGroupsByClass

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectGroupManager.h, строка 28 · prototype

```
void UE::MovieScene::FPreAnimatedObjectGroupManager::GetGroupsByClass(UClass * GeneratedClass,TArray<FPreAnimatedStorageGroupHandle> & OutGroupHandles)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469123)

<a id="sym-1474798"></a>

## UE::MovieScene::FPreAnimatedObjectGroupManager::GatherStaleStorageGroups

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectGroupManager.h, строка 30 · prototype

```
void UE::MovieScene::FPreAnimatedObjectGroupManager::GatherStaleStorageGroups(TArray<FPreAnimatedStorageGroupHandle> & StaleGroupStorage) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469124)

<a id="sym-1474799"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::Initialize

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 33 · prototype

```
void UE::MovieScene::FBoundObjectPreAnimatedStateTraits::Initialize(FPreAnimatedStorageID InStorageID,FPreAnimatedStateExtension * InParentExtension)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469125)

<a id="sym-1474800"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ResolveComponent

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 36 · function

```
T UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ResolveComponent(T && In)
```

AST · строки 36–39

```
38 Возвращает Forward<T>(In)
```

<a id="sym-1474801"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 43 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroup(UObject * BoundObject,T &&...Unused)
```

Возвращает результат FindGroupImpl с аргументами BoundObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FindGroupImpl(BoundObject)
```

<a id="sym-1474802"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 48 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroup(const FObjectComponent & BoundObject,T &&...Unused)
```

Возвращает результат FindGroupImpl с аргументами BoundObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FindGroupImpl(BoundObject)
```

<a id="sym-1474803"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 55 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroup(UObject * BoundObject,T &&...Unused)
```

Возвращает результат MakeGroupImpl с аргументами BoundObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает MakeGroupImpl(BoundObject)
```

<a id="sym-1474804"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 60 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroup(const FObjectComponent & BoundObject,T &&...Unused)
```

Возвращает результат MakeGroupImpl с аргументами BoundObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает MakeGroupImpl(BoundObject)
```

<a id="sym-1474805"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 65 · prototype

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl(UObject * BoundObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469126)

<a id="sym-1474806"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 66 · prototype

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl(const FObjectComponent & BoundObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469127)

<a id="sym-1474807"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 68 · prototype

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl(UObject * BoundObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469128)

<a id="sym-1474808"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 69 · prototype

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl(const FObjectComponent & BoundObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469129)

<a id="sym-1474809"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 72 · function

```
void UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject(TTuple<FObjectKey,T...> & InOutKey,const FObjectKey & NewObject)
```

AST · строки 72–75

```
74 Записывает в InOutKey.template Get<0>() значение NewObject
```

<a id="sym-1474810"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 77 · function

```
void UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject(KeyType & InOutKey,const FObjectKey & NewObject)
```

Выполняет присваивание InOutKey.Object из NewObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в InOutKey.Object значение NewObject
```

<a id="sym-1474811"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 82 · function

```
void UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject(TObjectKey<ObjectType> & InOutKey,const FObjectKey & NewObject)
```

AST · строки 82–88

```
84 Если (ObjectType* CastResult = Cast<ObjectType>(NewObject.ResolveObjectPtr()))
86   Записывает в InOutKey значение CastResult
```

<a id="sym-1474812"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 89 · function

```
void UE::MovieScene::FBoundObjectPreAnimatedStateTraits::ReplaceObject(FObjectKey & InOutKey,const FObjectKey & NewObject)
```

Выполняет присваивание InOutKey из NewObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в InOutKey значение NewObject
```

<a id="sym-1474813"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::TPreAnimatedStateStorage_ObjectTraits

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 106 · function

```
UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::TPreAnimatedStateStorage_ObjectTraits()
```

AST · строки 106–107

```
107 Пустое тело функции.
```

<a id="sym-1474814"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::AsObjectStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 111 · function

```
IPreAnimatedObjectEntityStorage * UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::AsObjectStorage()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 111–114

```
113 Возвращает this
```

<a id="sym-1474815"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::BeginTrackingEntities

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 116 · function

```
void UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::BeginTrackingEntities(const FPreAnimatedTrackerParams & Params,TRead<FMovieSceneEntityID> EntityIDs,TRead<FRootInstanceHandle> InstanceHandles,TRead<UObject * > BoundObjects)
```

AST · строки 116–138

```
118 Объявляет — const int32 Num = Params.Num;
119 Объявляет — const bool bWantsRestore = Params.bWantsRestoreState;
121 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestore)
123   Завершает вызов без значения
126 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
127 Цикл — for (int32 Index = 0; Index < Num; ++Index)
129   Объявляет — UObject* BoundObject = BoundObjects[Index];
130   Объявляет — KeyType Key{ BoundObject };
132   Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = this->Traits.MakeGroup(BoundObject);
133   Объявляет — FPreAnimatedStorageIndex StorageIndex = this->GetOrCreateStorageIndex(Key);
135   Объявляет — FPreAnimatedStateEntry Entry{ GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } };
136   Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], InstanceHandles[Index], bWantsRestore)
```

<a id="sym-1474816"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::MakeEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 140 · function

```
FPreAnimatedStateEntry UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::MakeEntry(UObject * BoundObject)
```

AST · строки 140–147

```
142 Объявляет — KeyType Key{ BoundObject };
144 Объявляет — FPreAnimatedStorageIndex StorageIndex = this->GetOrCreateStorageIndex(Key);
145 Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = this->Traits.MakeGroup(BoundObject);
146 Возвращает FPreAnimatedStateEntry{ GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } }
```

<a id="sym-1474817"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::BeginTrackingEntity

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 149 · function

```
void UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::BeginTrackingEntity(FMovieSceneEntityID EntityID,bool bWantsRestoreState,FRootInstanceHandle RootInstanceHandle,UObject * BoundObject)
```

AST · строки 149–160

```
151 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestoreState)
153   Завершает вызов без значения
156 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
158 Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(BoundObject);
159 Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityID, RootInstanceHandle, bWantsRestoreState)
```

<a id="sym-1474818"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValues

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 162 · function

```
void UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValues(const FCachePreAnimatedValueParams & Params,TArrayView<UObject * const> BoundObjects)
```

AST · строки 162–171

```
164 Перебор — for (UObject* BoundObject : BoundObjects)
166   Если (BoundObject)
168     Вызывает CachePreAnimatedValue(Params, BoundObject)
```

<a id="sym-1474819"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 173 · function

```
void UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValue(const FCachePreAnimatedValueParams & Params,UObject * BoundObject,EPreAnimatedCaptureSourceTracking TrackingMode=EPreAnimatedCaptureSourceTracking::CacheIfTracked)
```

AST · строки 173–183

```
175 Если (this->ShouldTrackCaptureSource(TrackingMode, BoundObject))
177   Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(BoundObject);
179   Вызывает this->TrackCaptureSource(Entry, TrackingMode)
181   Вызывает CachePreAnimatedValue(Params, Entry, BoundObject)
```

<a id="sym-1474820"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 185 · function

```
void UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValue(const FCachePreAnimatedValueParams & Params,const FPreAnimatedStateEntry & Entry,UObject * BoundObject)
```

AST · строки 185–200

```
187 Объявляет — const FPreAnimatedStorageIndex StorageIndex = Entry.ValueHandle.StorageIndex;
189 Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
190 Если (!this->IsStorageRequirementSatisfied(StorageIndex, StorageRequirement))
192   Объявляет — StorageType NewValue = this->Traits.CachePreAnimatedValue(BoundObject);
193   Вызывает this->AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(NewValue))
196 Если (Params.bForcePersist)
198   Вызывает this->ForciblyPersistStorage(StorageIndex)
```

<a id="sym-1474821"></a>

## UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.h, строка 203 · function

```
void UE::MovieScene::TPreAnimatedStateStorage_ObjectTraits::CachePreAnimatedValue(const FCachePreAnimatedValueParams & Params,UObject * BoundObject,OnCacheValue && CacheCallback,EPreAnimatedCaptureSourceTracking TrackingMode=EPreAnimatedCaptureSourceTracking::CacheIfTracked)
```

AST · строки 203–225

```
205 Если (this->ShouldTrackCaptureSource(TrackingMode, BoundObject))
207   Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(BoundObject);
209   Вызывает this->TrackCaptureSource(Entry, TrackingMode)
210   Объявляет — const FPreAnimatedStorageIndex StorageIndex = Entry.ValueHandle.StorageIndex;
212   Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
213   Если (!this->IsStorageRequirementSatisfied(StorageIndex, StorageRequirement))
215     Объявляет — KeyType Key{ BoundObject };
216     Объявляет — StorageType NewValue = CacheCallback(Key);
217     Вызывает this->AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(NewValue))
220   Если (Params.bForcePersist)
222     Вызывает this->ForciblyPersistStorage(StorageIndex)
```

<a id="sym-1474822"></a>

## UE::MovieScene::FPreAnimatedObjectTokenTraits::RestorePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectTokenStorage.h, строка 35 · function

```
void UE::MovieScene::FPreAnimatedObjectTokenTraits::RestorePreAnimatedValue(const KeyType & InKey,IMovieScenePreAnimatedTokenPtr & Token,const FRestoreStateParams & Params)
```

AST · строки 35–41

```
37 Если (UObject* Object = InKey.Get<0>().ResolveObjectPtr())
39   Вызывает Token->RestoreState(*Object, Params)
```

<a id="sym-1474823"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::FindEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectTokenStorage.h, строка 49 · prototype

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::FindEntry(UObject * Object,FMovieSceneAnimTypeID AnimTypeID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469130)

<a id="sym-1474824"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::MakeEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectTokenStorage.h, строка 50 · prototype

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::MakeEntry(UObject * Object,FMovieSceneAnimTypeID AnimTypeID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469131)

<a id="sym-1474825"></a>

## UE::MovieScene::TPreAnimatedPropertyValue::TPreAnimatedPropertyValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 33 · function

```
UE::MovieScene::TPreAnimatedPropertyValue::TPreAnimatedPropertyValue()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-1474826"></a>

## UE::MovieScene::TPreAnimatedPropertyValue::TPreAnimatedPropertyValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 36 · function

```
UE::MovieScene::TPreAnimatedPropertyValue::TPreAnimatedPropertyValue(typename TCallTraits<MetaDataTypes>::ParamType...InMetaData)
```

AST · строки 36–38

```
37 Инициализирует — : MetaData(InMetaData...)
38 Пустое тело функции.
```

<a id="sym-1474827"></a>

## UE::MovieScene::TPreAnimatedPropertyTraits::TPreAnimatedPropertyTraits

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 71 · function

```
UE::MovieScene::TPreAnimatedPropertyTraits::TPreAnimatedPropertyTraits(const PropertyTraits * InPropertyTraitsInstance)
```

AST · строки 71–73

```
72 Инициализирует — : PropertyTraitsInstance(InPropertyTraitsInstance)
73 Пустое тело функции.
```

<a id="sym-1474828"></a>

## UE::MovieScene::TPreAnimatedPropertyTraits::RestorePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 75 · function

```
void UE::MovieScene::TPreAnimatedPropertyTraits::RestorePreAnimatedValue(const KeyType & InKey,StorageType & CachedValue,const FRestoreStateParams & Params)
```

AST · строки 75–95

```
77 Объявляет — UObject* Object = InKey.Get<0>().ResolveObjectPtr();
78 Если (!Object)
80   Завершает вызов без значения
83 Если (const uint16* FastOffset = CachedValue.Binding.template TryGet<uint16>())
85   Вызывает PropertyTraitsInstance->SetObjectPropertyValue(Object, CachedValue.MetaData.template Get<MetaDataIndices>()..., *FastOffset, CachedValue.Data)
87 Иначе
87   Если (const TSharedPtr<FTrackInstancePropertyBindings>* Bindings = CachedValue.Binding.template TryGet<TSharedPtr<FTrackInstancePropertyBindings>>())
89     Вызывает PropertyTraitsInstance->SetObjectPropertyValue(Object, CachedValue.MetaData.template Get<MetaDataIndices>()..., Bindings->Get(), CachedValue.Data)
91   Иначе
91     Если (const FCustomPropertyAccessor* CustomAccessor = CachedValue.Binding.template Get<const FCustomPropertyAccessor*>())
93       Вызывает PropertyTraitsInstance->SetObjectPropertyValue(Object, CachedValue.MetaData.template Get<MetaDataIndices>()..., *CustomAccessor, CachedValue.Data)
```

<a id="sym-1474829"></a>

## UE::MovieScene::TPreAnimatedPropertyStorageImpl::TPreAnimatedPropertyStorageImpl

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 152 · function

```
UE::MovieScene::TPreAnimatedPropertyStorageImpl::TPreAnimatedPropertyStorageImpl(const FPropertyDefinition & InPropertyDefinition)
```

AST · строки 152–163

```
153 Инициализирует — : TPreAnimatedStateStorage<StorageTraits>(static_cast<const PropertyTraits*>(InPropertyDefinition.TraitsInstance)) , PropertyTraitsInstance(static_cast<const PropertyTraits*>(InPropertyDefinition.TraitsInstance)) , MetaDataComponents(InPropertyDefinition.MetaDataTypes)
157 Вызывает check(MetaDataComponents.Num() == sizeof...(MetaDataIndices))
159 Если (InPropertyDefinition.CustomPropertyRegistration)
161   Записывает в CustomAccessors значение InPropertyDefinition.CustomPropertyRegistration->GetAccessors()
```

<a id="sym-1474830"></a>

## UE::MovieScene::TPreAnimatedPropertyStorageImpl::AsPropertyStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 165 · function

```
IPreAnimatedObjectPropertyStorage * UE::MovieScene::TPreAnimatedPropertyStorageImpl::AsPropertyStorage()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 165–168

```
167 Возвращает this
```

<a id="sym-1474831"></a>

## UE::MovieScene::TPreAnimatedPropertyStorageImpl::BeginTrackingEntities

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 170 · function

```
void UE::MovieScene::TPreAnimatedPropertyStorageImpl::BeginTrackingEntities(const FPreAnimatedTrackerParams & Params,TRead<FMovieSceneEntityID> EntityIDs,TRead<FRootInstanceHandle> InstanceHandles,TRead<UObject * > BoundObjects,TRead<FMovieScenePropertyBinding> PropertyBindings)
```

AST · строки 170–192

```
172 Объявляет — const int32 Num = Params.Num;
173 Объявляет — const bool bWantsRestore = Params.bWantsRestoreState;
175 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestore)
177   Завершает вызов без значения
180 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
181 Цикл — for (int32 Index = 0; Index < Num; ++Index)
183   Объявляет — UObject* BoundObject = BoundObjects[Index];
184   Если (!BoundObject)
186     Переходит к следующей итерации — continue;
189   Объявляет — FPreAnimatedStateEntry Entry = this->MakeEntry(BoundObject, PropertyBindings[Index].PropertyPath);
190   Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], InstanceHandles[Index], bWantsRestore)
```

<a id="sym-1474832"></a>

## UE::MovieScene::TPreAnimatedPropertyStorageImpl::CachePreAnimatedValues

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedPropertyStorage.h, строка 194 · function

```
void UE::MovieScene::TPreAnimatedPropertyStorageImpl::CachePreAnimatedValues(const FCachePreAnimatedValueParams & Params,FEntityAllocationProxy Item,TRead<UObject * > BoundObjects,TRead<FMovieScenePropertyBinding> PropertyBindings,FThreeWayAccessor Properties)
```

AST · строки 194–257

```
196 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
198 Объявляет — TTuple< TComponentReader<MetaDataTypes>... > MetaData( Allocation->ReadComponents(MetaDataComponents[MetaDataIndices].template ReinterpretCast<MetaDataTypes>())... );
202 Объявляет — const uint16* Fast = Properties.Get<1>();
203 Объявляет — const FCustomPropertyIndex* Custom = Properties.Get<0>();
204 Объявляет — const TSharedPtr<FTrackInstancePropertyBindings>* Slow = Properties.Get<2>();
206 Объявляет — const int32 Num = Allocation->Num();
207 Цикл — for (int32 Index = 0; Index < Num; ++Index)
209   Объявляет — UObject* BoundObject = BoundObjects[Index];
210   Если (!BoundObject)
212     Переходит к следующей итерации — continue;
215   Если (!this->ShouldTrackCaptureSource(EPreAnimatedCaptureSourceTracking::CacheIfTracked, BoundObject, PropertyBindings[Index].PropertyPath))
217     Переходит к следующей итерации — continue;
220   Объявляет — FPreAnimatedStateEntry Entry = this->MakeEntry(BoundObject, PropertyBindings[Index].PropertyPath);
222   Вызывает this->TrackCaptureSource(Entry, EPreAnimatedCaptureSourceTracking::CacheIfTracked)
224   Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
225   Если (!this->IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement))
227     Объявляет — StorageType NewValue(MetaData.template Get<MetaDataIndices>()[Index]...);
229     Если (Fast)
231       Вызывает NewValue.Binding.template Set<uint16>(Fast[Index])
232       Вызывает PropertyTraitsInstance->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., Fast[Index], NewValue.Data)
234     Иначе
234       Если (Custom)
236         Объявляет — const FCustomPropertyAccessor& Accessor = this->CustomAccessors[Custom[Index].Value];
238         Вызывает NewValue.Binding.template Set<const FCustomPropertyAccessor*>(&Accessor)
239         Вызывает PropertyTraitsInstance->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., Accessor, NewValue.Data)
241       Иначе
241         Если (Slow)
243           Объявляет — const TSharedPtr<FTrackInstancePropertyBindings>& Bindings = Slow[Index];
245           Вызывает NewValue.Binding.template Set<TSharedPtr<FTrackInstancePropertyBindings>>(Bindings)
246           Вызывает PropertyTraitsInstance->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., Bindings.Get(), NewValue.Data)
249     Вызывает this->AssignPreAnimatedValue(Entry.ValueHandle.StorageIndex, StorageRequirement, MoveTemp(NewValue))
252   Если (Params.bForcePersist)
254     Вызывает this->ForciblyPersistStorage(Entry.ValueHandle.StorageIndex)
```

<a id="sym-1474833"></a>

## UE::MovieScene::FPreAnimatedRootTokenTraits::RestorePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.h, строка 29 · function

```
void UE::MovieScene::FPreAnimatedRootTokenTraits::RestorePreAnimatedValue(FMovieSceneAnimTypeID,IMovieScenePreAnimatedGlobalTokenPtr & Token,const FRestoreStateParams & Params)
```

Передаёт управление Token->RestoreState с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Token->RestoreState(Params)
```

<a id="sym-1474834"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::FindEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.h, строка 39 · prototype

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::FindEntry(FMovieSceneAnimTypeID AnimTypeID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469133)

<a id="sym-1474835"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::MakeEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.h, строка 40 · prototype

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::MakeEntry(FMovieSceneAnimTypeID AnimTypeID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469134)

<a id="sym-1474836"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::GetStorageType

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.h, строка 44 · function

```
FPreAnimatedStorageID UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::GetStorageType() const
```

AST · строки 44–44

```
44 Возвращает StorageID
```

<a id="sym-1474837"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::Initialize

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.h, строка 45 · prototype

```
void UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::Initialize(FPreAnimatedStorageID InStorageID,FPreAnimatedStateExtension * ParentExtension)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469132)

<a id="sym-1474838"></a>

## UE::MovieScene::IPreAnimatedStateGroupManager::~IPreAnimatedStateGroupManager

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 55 · prototype

```
UE::MovieScene::IPreAnimatedStateGroupManager::~IPreAnimatedStateGroupManager()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474839"></a>

## UE::MovieScene::IPreAnimatedStateGroupManager::InitializeGroupManager

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 56 · prototype

```
void UE::MovieScene::IPreAnimatedStateGroupManager::InitializeGroupManager(FPreAnimatedStateExtension * Extension)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474840"></a>

## UE::MovieScene::IPreAnimatedStateGroupManager::OnGroupDestroyed

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 57 · prototype

```
void UE::MovieScene::IPreAnimatedStateGroupManager::OnGroupDestroyed(FPreAnimatedStorageGroupHandle Group)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474841"></a>

## UE::MovieScene::IPreAnimatedStateGroupManager::GatherStaleStorageGroups

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 58 · prototype

```
void UE::MovieScene::IPreAnimatedStateGroupManager::GatherStaleStorageGroups(TArray<FPreAnimatedStorageGroupHandle> & StaleGroupStorage) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474842"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FPreAnimatedStateExtension

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 76 · prototype

```
UE::MovieScene::FPreAnimatedStateExtension::FPreAnimatedStateExtension()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469135)

<a id="sym-1474843"></a>

## UE::MovieScene::FPreAnimatedStateExtension::~FPreAnimatedStateExtension

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 77 · prototype

```
UE::MovieScene::FPreAnimatedStateExtension::~FPreAnimatedStateExtension()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469137)

<a id="sym-1474844"></a>

## UE::MovieScene::FPreAnimatedStateExtension::Initialize

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 81 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::Initialize(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469136)

<a id="sym-1474845"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RegisterStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 87 · function

```
TPreAnimatedStorageID<StorageType> UE::MovieScene::FPreAnimatedStateExtension::RegisterStorage()
```

AST · строки 87–91

```
89 Объявляет — FPreAnimatedStorageID StorageID = RegisterStorageInternal();
90 Возвращает static_cast<const TPreAnimatedStorageID<StorageType>&>(StorageID)
```

<a id="sym-1474846"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FindStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 100 · function

```
TSharedPtr<StorageType> UE::MovieScene::FPreAnimatedStateExtension::FindStorage(TPreAnimatedStorageID<StorageType> InStorageID) const
```

AST · строки 100–104

```
102 Объявляет — TSharedPtr<IPreAnimatedStorage> TypedStorage = StorageImplementations.FindRef(InStorageID);
103 Возвращает StaticCastSharedPtr<StorageType>(TypedStorage)
```

<a id="sym-1474847"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 111 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::AddStorage(TPreAnimatedStorageID<StorageType> InStorageID,TSharedPtr<StorageType> InStorage)
```

AST · строки 111–115

```
113 Вызывает check(!StorageImplementations.Contains(InStorageID))
114 Вызывает StorageImplementations.Add(InStorageID, InStorage)
```

<a id="sym-1474848"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 123 · function

```
TSharedPtr<StorageType> UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateStorage()
```

Возвращает результат GetOrCreateStorage с аргументами StorageType::StorageID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает GetOrCreateStorage(StorageType::StorageID)
```

<a id="sym-1474849"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 133 · function

```
TSharedPtr<StorageType> UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateStorage(TPreAnimatedStorageID<StorageType> InStorageID)
```

AST · строки 133–144

```
135 Объявляет — TSharedPtr<StorageType> Existing = FindStorage(InStorageID);
136 Если (!Existing)
138   Записывает в Existing значение MakeShared<StorageType>()
139   Вызывает Existing->Initialize(InStorageID, this)
140   Вызывает AddStorage(InStorageID, Existing)
143 Возвращает Existing
```

<a id="sym-1474850"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetStorageChecked

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 150 · function

```
TSharedPtr<IPreAnimatedStorage> UE::MovieScene::FPreAnimatedStateExtension::GetStorageChecked(FPreAnimatedStorageID InStorageID) const
```

Возвращает результат StorageImplementations.FindChecked с аргументами InStorageID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает StorageImplementations.FindChecked(InStorageID)
```

<a id="sym-1474851"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FindGroupManager

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 164 · function

```
TSharedPtr<GroupManagerType> UE::MovieScene::FPreAnimatedStateExtension::FindGroupManager() const
```

AST · строки 164–167

```
166 Возвращает StaticCastSharedPtr<GroupManagerType>(GroupManagers.FindRef(GroupManagerType::GroupManagerID).Pin())
```

<a id="sym-1474852"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateGroupManager

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 176 · function

```
TSharedPtr<GroupManagerType> UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateGroupManager()
```

AST · строки 176–188

```
178 Объявляет — TSharedPtr<IPreAnimatedStateGroupManager> Existing = GroupManagers.FindRef(GroupManagerType::GroupManagerID).Pin();
180 Если (!Existing)
182   Записывает в Existing значение MakeShared<GroupManagerType>()
183   Вызывает Existing->InitializeGroupManager(this)
184   Вызывает GroupManagers.Add(GroupManagerType::GroupManagerID, Existing)
187 Возвращает StaticCastSharedPtr<GroupManagerType>(Existing)
```

<a id="sym-1474853"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AllocateGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 193 · prototype

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FPreAnimatedStateExtension::AllocateGroup(TSharedPtr<IPreAnimatedStateGroupManager> GroupManager)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469139)

Комментарий исходника

```
Called by group managers to allocate a new group
```

<a id="sym-1474854"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FreeGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 198 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::FreeGroup(FPreAnimatedStorageGroupHandle Index)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469140)

Комментарий исходника

```
Called by group managers to free an existing group
```

<a id="sym-1474855"></a>

## UE::MovieScene::FPreAnimatedStateExtension::IsCapturingGlobalState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 205 · function

```
bool UE::MovieScene::FPreAnimatedStateExtension::IsCapturingGlobalState() const
```

Результат определяет оператор > для левого операнда NumRequestsForGlobalState и правого операнда 0.

AST · строки 205–208

```
207 Возвращает NumRequestsForGlobalState > 0
```

<a id="sym-1474856"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AreEntriesInvalidated

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 214 · function

```
bool UE::MovieScene::FPreAnimatedStateExtension::AreEntriesInvalidated() const
```

AST · строки 214–217

```
216 Возвращает bEntriesInvalidated
```

<a id="sym-1474857"></a>

## UE::MovieScene::FPreAnimatedStateExtension::ResetEntryInvalidation

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 222 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::ResetEntryInvalidation()
```

Выполняет присваивание bEntriesInvalidated из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в bEntriesInvalidated значение false
```

<a id="sym-1474858"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RestoreGlobalState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 234 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::RestoreGlobalState(const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469165)

Комментарий исходника

```
Restore any state for any persistent tokens captured during the course of evaluation

@param Params    Parameters for restoration - if TerminalInstanceHandle is invalid then _all_ state will be restored, regardless of the instance it was cached from
```

<a id="sym-1474859"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardGlobalState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 241 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardGlobalState(const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469168)

Комментарий исходника

```
Discards any state for any persistent tokens captured during the course of evaluation without restoring it.

@param Params    Parameters for restoration - if TerminalInstanceHandle is invalid then _all_ state will be discarded, regardless of the instance it was cached from
```

<a id="sym-1474860"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RestoreStateForGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 249 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::RestoreStateForGroup(FPreAnimatedStorageGroupHandle GroupHandle,const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469164)

Комментарий исходника

```
Restore any state cached for the specified group

@params GroupHandle  Handle to the group to restore
@param  Params       Parameters for restoration
```

<a id="sym-1474861"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardStaleObjectState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 254 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardStaleObjectState()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469167)

Комментарий исходника

```
Called during Garbage Collection to clean up preanimated state on invalid bound objects. Does not restore state.
```

<a id="sym-1474862"></a>

## UE::MovieScene::FPreAnimatedStateExtension::ReplaceObjectForGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 259 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::ReplaceObjectForGroup(FPreAnimatedStorageGroupHandle GroupHandle,const FObjectKey & OldObject,const FObjectKey & NewObject)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469142)

Комментарий исходника

```
Called during blueprint re-instancing to replace the object bound to a specific group handle with another.
```

<a id="sym-1474863"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardTransientState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 267 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardTransientState()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469170)

Комментарий исходника

```
Discard any transient state and all meta-data for any currently animating objects, whilst preserving the cached values internally.
Calling this function will cause any currently animating 'RestoreState' sections to re-cache their values if they are re-evaluated
Any 'RestoreState' sections which are deleted or subsequently not-evaluated will not cause their values to be restored
```

<a id="sym-1474864"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForGroup

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 273 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForGroup(FPreAnimatedStorageGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469171)

Комментарий исходника

```
Discard any and all cached values for the specified group without restoring them.
@note This function should only be used to forcibly serialize animated values into a level
```

<a id="sym-1474865"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 278 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForStorage(FPreAnimatedStorageID StorageID,FPreAnimatedStorageIndex StorageIndex)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469172)

Комментарий исходника

```
Discard the specified cached value and any and all capture source tracking related to it.
```

<a id="sym-1474866"></a>

## UE::MovieScene::FPreAnimatedStateExtension::ContainsAnyStateForInstanceHandle

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 284 · prototype

```
bool UE::MovieScene::FPreAnimatedStateExtension::ContainsAnyStateForInstanceHandle(FRootInstanceHandle RootInstanceHandle) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469173)

Комментарий исходника

```
Search for any captured state that originated from the specified root instance handle
WARNING: This is a linear search across all state, and so is potentially very slow
```

<a id="sym-1474867"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 295 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469179)

Комментарий исходника

```
These methods for globally saving pre-animated state shouldn't be used directly:

- use FScopedPreAnimatedCaptureSource to capture from a specific source.

- use the similar methods on SharedPlaybackState->GetPreAnimatedState() to save only when it's
needed for that given sequence instance.
```

<a id="sym-1474868"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 296 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469177)

<a id="sym-1474869"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 298 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469180)

<a id="sym-1474870"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 299 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469178)

<a id="sym-1474871"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetEntityMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 303 · prototype

```
FPreAnimatedEntityCaptureSource * UE::MovieScene::FPreAnimatedStateExtension::GetEntityMetaData() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469152)

<a id="sym-1474872"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEntityMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 304 · prototype

```
FPreAnimatedEntityCaptureSource * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEntityMetaData()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469153)

<a id="sym-1474873"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 306 · prototype

```
FPreAnimatedTrackInstanceCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceMetaData() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469154)

<a id="sym-1474874"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 307 · prototype

```
FPreAnimatedTrackInstanceCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceMetaData()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469155)

<a id="sym-1474875"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceInputMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 309 · prototype

```
FPreAnimatedTrackInstanceInputCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceInputMetaData() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469156)

<a id="sym-1474876"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceInputMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 310 · prototype

```
FPreAnimatedTrackInstanceInputCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceInputMetaData()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469157)

<a id="sym-1474877"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetTemplateMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 312 · prototype

```
FPreAnimatedTemplateCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetTemplateMetaData() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469158)

<a id="sym-1474878"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTemplateMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 313 · prototype

```
FPreAnimatedTemplateCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTemplateMetaData()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469159)

<a id="sym-1474879"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetEvaluationHookMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 315 · prototype

```
FPreAnimatedEvaluationHookCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetEvaluationHookMetaData() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469160)

<a id="sym-1474880"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEvaluationHookMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 316 · prototype

```
FPreAnimatedEvaluationHookCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEvaluationHookMetaData()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469161)

<a id="sym-1474881"></a>

## UE::MovieScene::FPreAnimatedStateExtension::HasActiveCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 318 · prototype

```
bool UE::MovieScene::FPreAnimatedStateExtension::HasActiveCaptureSource() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469175)

<a id="sym-1474882"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddWeakCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 320 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::AddWeakCaptureSource(TWeakPtr<IPreAnimatedCaptureSource> InWeakMetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469162)

<a id="sym-1474883"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RemoveWeakCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 321 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::RemoveWeakCaptureSource(TWeakPtr<IPreAnimatedCaptureSource> InWeakMetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469163)

<a id="sym-1474884"></a>

## UE::MovieScene::FPreAnimatedStateExtension::EnsureMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 323 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::EnsureMetaData(const FPreAnimatedStateEntry & Entry)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469147)

<a id="sym-1474885"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddSourceMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 324 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::AddSourceMetaData(const FPreAnimatedStateEntry & Entry)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 880](symbols-1470.md#sym-1469178) · [строка 921](symbols-1470.md#sym-1469180)

<a id="sym-1474886"></a>

## UE::MovieScene::FPreAnimatedStateExtension::MetaDataExists

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 325 · prototype

```
bool UE::MovieScene::FPreAnimatedStateExtension::MetaDataExists(const FPreAnimatedStateEntry & Entry) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469148)

<a id="sym-1474887"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 327 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::AddMetaData(const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469149)

<a id="sym-1474888"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RemoveMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 328 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::RemoveMetaData(const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469150)

<a id="sym-1474889"></a>

## UE::MovieScene::FPreAnimatedStateExtension::UpdateMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 329 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::UpdateMetaData(const FPreAnimatedStateMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469151)

<a id="sym-1474890"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetStorageRequirement

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 331 · prototype

```
EPreAnimatedStorageRequirement UE::MovieScene::FPreAnimatedStateExtension::GetStorageRequirement(const FPreAnimatedStateEntry & Entry) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469146)

<a id="sym-1474891"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FreeGroupInternal

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 335 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::FreeGroupInternal(FPreAnimatedStorageGroupHandle Handle)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469141)

<a id="sym-1474892"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddReferencedObjects

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 337 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::AddReferencedObjects(UMovieSceneEntitySystemLinker *,FReferenceCollector & ReferenceCollector)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469181)

<a id="sym-1474893"></a>

## UE::MovieScene::FPreAnimatedStateExtension::HandleMetaDataToRemove

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 340 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::HandleMetaDataToRemove(const FRestoreStateParams & Params,TArrayView<FPreAnimatedStateMetaData> MetaDataToRemove,FContributionRemover RemoveFunc)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469174)

<a id="sym-1474894"></a>

## UE::MovieScene::FPreAnimatedStateExtension::OnObjectsReplaced

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 348 · prototype

```
void UE::MovieScene::FPreAnimatedStateExtension::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469182)

Комментарий исходника

```
Called to handle replaced objects
```

<a id="sym-1474895"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FAggregatePreAnimatedStateMetaData::FAggregatePreAnimatedStateMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 384 · function

```
UE::MovieScene::FPreAnimatedStateExtension::FAggregatePreAnimatedStateMetaData::FAggregatePreAnimatedStateMetaData(FPreAnimatedStateCachedValueHandle InValueHandle)
```

AST · строки 384–386

```
385 Инициализирует — : ValueHandle(InValueHandle)
386 Пустое тело функции.
```

<a id="sym-1474896"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FindMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 397 · prototype

```
FAggregatePreAnimatedStateMetaData * UE::MovieScene::FPreAnimatedStateExtension::FindMetaData(const FPreAnimatedStateEntry & Entry)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469143)

<a id="sym-1474897"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FindMetaData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 398 · prototype

```
const FAggregatePreAnimatedStateMetaData * UE::MovieScene::FPreAnimatedStateExtension::FindMetaData(const FPreAnimatedStateEntry & Entry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 149](symbols-1470.md#sym-1469148)

<a id="sym-1474898"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrAddMetaDataInternal

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 400 · prototype

```
FAggregatePreAnimatedStateMetaData * UE::MovieScene::FPreAnimatedStateExtension::GetOrAddMetaDataInternal(const FPreAnimatedStateEntry & Entry)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469145)

<a id="sym-1474899"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RegisterStorageInternal

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 422 · prototype

```
FPreAnimatedStorageID UE::MovieScene::FPreAnimatedStateExtension::RegisterStorageInternal()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469138)

<a id="sym-1474900"></a>

## UE::MovieScene::TPreAnimatedStateGroupManager::InitializeGroupManager

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 429 · function

```
void UE::MovieScene::TPreAnimatedStateGroupManager::InitializeGroupManager(FPreAnimatedStateExtension * InExtension)
```

Выполняет присваивание Extension из InExtension. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–432

```
431 Записывает в Extension значение InExtension
```

<a id="sym-1474901"></a>

## UE::MovieScene::TPreAnimatedStateGroupManager::OnGroupDestroyed

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 434 · function

```
void UE::MovieScene::TPreAnimatedStateGroupManager::OnGroupDestroyed(FPreAnimatedStorageGroupHandle Group)
```

AST · строки 434–440

```
436 Объявляет — KeyType Temp = StorageGroupsToKey.FindChecked(Group);
438 Вызывает StorageGroupsByKey.Remove(Temp)
439 Вызывает StorageGroupsToKey.Remove(Group)
```

<a id="sym-1474902"></a>

## UE::MovieScene::TPreAnimatedStateGroupManager::GatherStaleStorageGroups

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 443 · function

```
void UE::MovieScene::TPreAnimatedStateGroupManager::GatherStaleStorageGroups(TArray<FPreAnimatedStorageGroupHandle> & StaleGroupStorage) const
```

AST · строки 443–446

```
444 Пустое тело функции.
```

<a id="sym-1474903"></a>

## UE::MovieScene::TPreAnimatedStateGroupManager::FindGroupForKey

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 448 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::TPreAnimatedStateGroupManager::FindGroupForKey(const KeyType & InKey) const
```

Возвращает результат StorageGroupsByKey.FindRef с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает StorageGroupsByKey.FindRef(InKey)
```

<a id="sym-1474904"></a>

## UE::MovieScene::TPreAnimatedStateGroupManager::MakeGroupForKey

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.h, строка 453 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::TPreAnimatedStateGroupManager::MakeGroupForKey(const KeyType & InKey)
```

AST · строки 453–465

```
455 Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = StorageGroupsByKey.FindRef(InKey);
456 Если (GroupHandle)
458   Возвращает GroupHandle
461 Записывает в GroupHandle значение Extension->AllocateGroup(this->AsShared())
462 Вызывает StorageGroupsByKey.Add(InKey, GroupHandle)
463 Вызывает StorageGroupsToKey.Add(GroupHandle, InKey)
464 Возвращает GroupHandle
```

<a id="sym-1474905"></a>

## UE::MovieScene::TPreAnimatedStateTaskParams::TPreAnimatedStateTaskParams

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 63 · function

```
UE::MovieScene::TPreAnimatedStateTaskParams::TPreAnimatedStateTaskParams()
```

AST · строки 63–67

```
65 Записывает в TrackingMode значение EPreAnimatedCaptureSourceTracking::CacheIfTracked
66 Вызывает AdditionalFilter.All({ FBuiltInComponentTypes::Get()->Tags.NeedsLink })
```

<a id="sym-1474906"></a>

## UE::MovieScene::TPreAnimatedStateStorage::IRestoreMask::~IRestoreMask

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 152 · prototype

```
UE::MovieScene::TPreAnimatedStateStorage::IRestoreMask::~IRestoreMask()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474907"></a>

## UE::MovieScene::TPreAnimatedStateStorage::IRestoreMask::CanRestore

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 154 · prototype

```
bool UE::MovieScene::TPreAnimatedStateStorage::IRestoreMask::CanRestore(const KeyType & InKey) const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1474908"></a>

## UE::MovieScene::TPreAnimatedStateStorage::TPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 157 · function

```
UE::MovieScene::TPreAnimatedStateStorage::TPreAnimatedStateStorage()
```

AST · строки 157–158

```
158 Пустое тело функции.
```

<a id="sym-1474909"></a>

## UE::MovieScene::TPreAnimatedStateStorage::TPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 160 · function

```
UE::MovieScene::TPreAnimatedStateStorage::TPreAnimatedStateStorage(StorageTraits && InTraits)
```

AST · строки 160–162

```
161 Инициализирует — : Traits(MoveTemp(InTraits))
162 Пустое тело функции.
```

<a id="sym-1474910"></a>

## UE::MovieScene::TPreAnimatedStateStorage::TPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 165 · prototype

```
UE::MovieScene::TPreAnimatedStateStorage::TPreAnimatedStateStorage(const TPreAnimatedStateStorage &)
```

Явное объявление · строки 165–165

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1474911"></a>

## UE::MovieScene::TPreAnimatedStateStorage::operator =

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 166 · prototype

```
TPreAnimatedStateStorage & UE::MovieScene::TPreAnimatedStateStorage::operator =(const TPreAnimatedStateStorage &)
```

Явное объявление · строки 166–166

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1474912"></a>

## UE::MovieScene::TPreAnimatedStateStorage::Initialize

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 171 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::Initialize(FPreAnimatedStorageID InStorageID,FPreAnimatedStateExtension * InParentExtension)
```

AST · строки 171–180

```
173 Записывает в ParentExtension значение InParentExtension
174 Записывает в StorageID значение InStorageID
176 Если (StorageTraits::NeedsInitialize)
178   Вызывает this->Traits.Initialize(InStorageID, InParentExtension)
```

<a id="sym-1474913"></a>

## UE::MovieScene::TPreAnimatedStateStorage::GetStorageType

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 183 · function

```
FPreAnimatedStorageID UE::MovieScene::TPreAnimatedStateStorage::GetStorageType() const
```

AST · строки 183–186

```
185 Возвращает StorageID
```

<a id="sym-1474914"></a>

## UE::MovieScene::TPreAnimatedStateStorage::RestorePreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 201 · function

```
EPreAnimatedStorageRequirement UE::MovieScene::TPreAnimatedStateStorage::RestorePreAnimatedStateStorage(FPreAnimatedStorageIndex StorageIndex,EPreAnimatedStorageRequirement SourceRequirement,EPreAnimatedStorageRequirement TargetRequirement,const FRestoreStateParams & Params)
```

AST · строки 201–297

```
203 Если (RestoreMask)
205   Если (!RestoreMask->CanRestore(PreAnimatedStorage[StorageIndex].Key))
207     Возвращает EPreAnimatedStorageRequirement::NoChange
211 Если (SourceRequirement == EPreAnimatedStorageRequirement::Persistent)
214   Если (TargetRequirement == EPreAnimatedStorageRequirement::None)
216     Объявляет — FCachedData CachedData = MoveTemp(PreAnimatedStorage[StorageIndex]);
218     Вызывает KeyToStorageIndex.Remove(CachedData.Key)
219     Вызывает PreAnimatedStorage.RemoveAt(StorageIndex, 1)
220     Вызывает TransientPreAnimatedStorage.Remove(StorageIndex)
222     Если (CachedData.bInitialized)
224       Вызывает Traits.RestorePreAnimatedValue(CachedData.Key, CachedData.Value, Params)
226     Возвращает EPreAnimatedStorageRequirement::None
228   Иначе
230     Вызывает ensure(TargetRequirement == EPreAnimatedStorageRequirement::NoChange)
232     Объявляет — FCachedData& CachedData = PreAnimatedStorage[StorageIndex];
233     Если (CachedData.bInitialized)
235       Вызывает Traits.RestorePreAnimatedValue(CachedData.Key, CachedData.Value, Params)
238     Возвращает EPreAnimatedStorageRequirement::NoChange
242 Вызывает ensure(SourceRequirement == EPreAnimatedStorageRequirement::Transient)
245 Если (StorageType* CachedData = TransientPreAnimatedStorage.Find(StorageIndex))
247   Вызывает Traits.RestorePreAnimatedValue(PreAnimatedStorage[StorageIndex].Key, *CachedData, Params)
249   Вызывает TransientPreAnimatedStorage.Remove(StorageIndex)
251   Возвращает EPreAnimatedStorageRequirement::Persistent
254 Если (TargetRequirement == EPreAnimatedStorageRequirement::None)
256   Объявляет — FCachedData& ActualValue = PreAnimatedStorage[StorageIndex];
257   Если (ActualValue.bPersistent)
259     Если (ActualValue.bInitialized)
261       Вызывает Traits.RestorePreAnimatedValue(ActualValue.Key, ActualValue.Value, Params)
263     Возвращает EPreAnimatedStorageRequirement::Persistent
266   Объявляет — FCachedData Tmp = MoveTemp(PreAnimatedStorage[StorageIndex]);
268   Вызывает KeyToStorageIndex.Remove(Tmp.Key)
269   Вызывает PreAnimatedStorage.RemoveAt(StorageIndex, 1)
270   Вызывает TransientPreAnimatedStorage.Remove(StorageIndex)
272   Если (Tmp.bInitialized)
274     Вызывает Traits.RestorePreAnimatedValue(Tmp.Key, Tmp.Value, Params)
277   Возвращает EPreAnimatedStorageRequirement::None
280 Если (TargetRequirement == EPreAnimatedStorageRequirement::Persistent)
282   Вызывает ensureMsgf( this->ParentExtension->IsCapturingGlobalState(), TEXT("We shouldn't move cached values to the persistent storage if we are not capturing global state!"))
287   Объявляет — FCachedData& PersistentData = PreAnimatedStorage[StorageIndex];
289   Если (PersistentData.bInitialized)
291     Записывает в PersistentData.bPersistent значение true
292     Вызывает Traits.RestorePreAnimatedValue(PersistentData.Key, PersistentData.Value, Params)
296 Возвращает EPreAnimatedStorageRequirement::Persistent
```

<a id="sym-1474915"></a>

## UE::MovieScene::TPreAnimatedStateStorage::DiscardPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 307 · function

```
EPreAnimatedStorageRequirement UE::MovieScene::TPreAnimatedStateStorage::DiscardPreAnimatedStateStorage(FPreAnimatedStorageIndex StorageIndex,EPreAnimatedStorageRequirement SourceRequirement)
```

AST · строки 307–337

```
309 Если (RestoreMask)
311   Если (!RestoreMask->CanRestore(PreAnimatedStorage[StorageIndex].Key))
313     Возвращает EPreAnimatedStorageRequirement::NoChange
317 Если (SourceRequirement == EPreAnimatedStorageRequirement::Persistent)
319   Объявляет — KeyType Key = PreAnimatedStorage[StorageIndex].Key;
321   Вызывает KeyToStorageIndex.Remove(Key)
322   Вызывает PreAnimatedStorage.RemoveAt(StorageIndex, 1)
323   Вызывает TransientPreAnimatedStorage.Remove(StorageIndex)
325   Возвращает EPreAnimatedStorageRequirement::None
327 Иначе
329   Вызывает ensure(SourceRequirement == EPreAnimatedStorageRequirement::Transient)
330   Объявляет — const int32 NumTransients = TransientPreAnimatedStorage.Remove(StorageIndex);
331   Если (NumTransients == 0)
333     Записывает в PreAnimatedStorage[StorageIndex].bPersistent значение true
335   Возвращает EPreAnimatedStorageRequirement::Persistent
```

<a id="sym-1474916"></a>

## UE::MovieScene::TPreAnimatedStateStorage::SetRestoreMask

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 342 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::SetRestoreMask(const IRestoreMask * InRestoreMask)
```

Выполняет присваивание RestoreMask из InRestoreMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в RestoreMask значение InRestoreMask
```

<a id="sym-1474917"></a>

## UE::MovieScene::TPreAnimatedStateStorage::AddReferencedObjects

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 350 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::AddReferencedObjects(FReferenceCollector & ReferenceCollector)
```

AST · строки 350–375

```
352 Если (THasAddReferencedObjectForComponent<KeyType>::Value)
354   Цикл — for (auto It = KeyToStorageIndex.CreateIterator(); It; ++It)
356     Вызывает AddReferencedObjectForComponent(&ReferenceCollector, &It.Key())
360 Если (THasAddReferencedObjectForComponent<KeyType>::Value || THasAddReferencedObjectForComponent<StorageType>::Value)
362   Перебор — for (FCachedData& CachedData : PreAnimatedStorage)
364     Вызывает AddReferencedObjectForComponent(&ReferenceCollector, &CachedData.Key)
365     Вызывает AddReferencedObjectForComponent(&ReferenceCollector, &CachedData.Value)
368 Если (THasAddReferencedObjectForComponent<StorageType>::Value)
370   Цикл — for (auto It = TransientPreAnimatedStorage.CreateIterator(); It; ++It)
372     Вызывает AddReferencedObjectForComponent(&ReferenceCollector, &It.Value())
```

<a id="sym-1474918"></a>

## UE::MovieScene::TPreAnimatedStateStorage::GetOrCreateStorageIndex

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 380 · function

```
FPreAnimatedStorageIndex UE::MovieScene::TPreAnimatedStateStorage::GetOrCreateStorageIndex(const KeyType & InKey)
```

AST · строки 380–390

```
382 Объявляет — FPreAnimatedStorageIndex Index = KeyToStorageIndex.FindRef(InKey);
383 Если (!Index)
385   Записывает в Index значение PreAnimatedStorage.Add(FCachedData{InKey})
386   Вызывает KeyToStorageIndex.Add(InKey, Index)
389 Возвращает Index
```

<a id="sym-1474919"></a>

## UE::MovieScene::TPreAnimatedStateStorage::FindStorageIndex

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 395 · function

```
FPreAnimatedStorageIndex UE::MovieScene::TPreAnimatedStateStorage::FindStorageIndex(const KeyType & InKey) const
```

Возвращает результат KeyToStorageIndex.FindRef с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает KeyToStorageIndex.FindRef(InKey)
```

<a id="sym-1474920"></a>

## UE::MovieScene::TPreAnimatedStateStorage::AssignPreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 407 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::AssignPreAnimatedValue(FPreAnimatedStorageIndex StorageIndex,EPreAnimatedStorageRequirement StorageRequirement,StorageType && InNewValue)
```

AST · строки 407–435

```
409 Вызывает check(StorageIndex)
411 Объявляет — FCachedData& CachedData = PreAnimatedStorage[StorageIndex.Value];
413 Если (StorageRequirement == EPreAnimatedStorageRequirement::Persistent)
415   Вызывает ensure(!CachedData.bInitialized)
416   Записывает в CachedData.Value значение MoveTemp(InNewValue)
417   Записывает в CachedData.bPersistent значение true
418   Записывает в CachedData.bInitialized значение true
420 Иначе
420   Если (StorageRequirement == EPreAnimatedStorageRequirement::Transient)
422     Вызывает ensure(!CachedData.bInitialized || !TransientPreAnimatedStorage.Contains(StorageIndex))
425     Если (!CachedData.bInitialized)
427       Записывает в CachedData.Value значение MoveTemp(InNewValue)
428       Записывает в CachedData.bInitialized значение true
430     Иначе
432       Вызывает TransientPreAnimatedStorage.Add(StorageIndex, MoveTemp(InNewValue))
```

<a id="sym-1474921"></a>

## UE::MovieScene::TPreAnimatedStateStorage::IsStorageRequirementSatisfied

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 440 · function

```
bool UE::MovieScene::TPreAnimatedStateStorage::IsStorageRequirementSatisfied(FPreAnimatedStorageIndex StorageIndex,EPreAnimatedStorageRequirement StorageRequirement) const
```

AST · строки 440–457

```
442 Вызывает check(StorageIndex)
444 Объявляет — const FCachedData& CachedData = PreAnimatedStorage[StorageIndex.Value];
446 Если (StorageRequirement == EPreAnimatedStorageRequirement::Persistent)
448   Возвращает CachedData.bInitialized
450 Иначе
450   Если (StorageRequirement == EPreAnimatedStorageRequirement::Transient)
452     Возвращает (CachedData.bInitialized && CachedData.bPersistent == false) || TransientPreAnimatedStorage.Contains(StorageIndex)
456 Возвращает true
```

<a id="sym-1474922"></a>

## UE::MovieScene::TPreAnimatedStateStorage::FindEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 467 · function

```
FPreAnimatedStateEntry UE::MovieScene::TPreAnimatedStateStorage::FindEntry(KeyArgs &&...InKeyArgs)
```

AST · строки 467–480

```
469 Объявляет — KeyType Key{ Forward<KeyArgs>(InKeyArgs)... };
471 Объявляет — FPreAnimatedStorageGroupHandle GroupHandle;
472 Если (StorageTraits::SupportsGrouping)
474   Записывает в GroupHandle значение this->Traits.FindGroup(this->Traits.ResolveComponent(InKeyArgs)...)
477 Объявляет — FPreAnimatedStorageIndex StorageIndex = this->FindStorageIndex(Key);
479 Возвращает FPreAnimatedStateEntry{ GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } }
```

<a id="sym-1474923"></a>

## UE::MovieScene::TPreAnimatedStateStorage::MakeEntry

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 488 · function

```
FPreAnimatedStateEntry UE::MovieScene::TPreAnimatedStateStorage::MakeEntry(KeyArgs &&...InKeyArgs)
```

AST · строки 488–501

```
490 Объявляет — KeyType Key{ Forward<KeyArgs>(InKeyArgs)... };
492 Объявляет — FPreAnimatedStorageGroupHandle GroupHandle;
493 Если (StorageTraits::SupportsGrouping)
495   Записывает в GroupHandle значение this->Traits.MakeGroup(this->Traits.ResolveComponent(InKeyArgs)...)
498 Объявляет — FPreAnimatedStorageIndex StorageIndex = this->GetOrCreateStorageIndex(Key);
500 Возвращает FPreAnimatedStateEntry{ GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } }
```

<a id="sym-1474924"></a>

## UE::MovieScene::TPreAnimatedStateStorage::IsCapturingGlobalState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 503 · function

```
bool UE::MovieScene::TPreAnimatedStateStorage::IsCapturingGlobalState() const
```

Возвращает результат this->ParentExtension->IsCapturingGlobalState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает this->ParentExtension->IsCapturingGlobalState()
```

<a id="sym-1474925"></a>

## UE::MovieScene::TPreAnimatedStateStorage::ForciblyPersistStorage

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 514 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::ForciblyPersistStorage(FPreAnimatedStorageIndex StorageIndex)
```

AST · строки 514–518

```
516 Вызывает check(StorageIndex)
517 Записывает в PreAnimatedStorage[StorageIndex.Value].bPersistent значение true
```

<a id="sym-1474926"></a>

## UE::MovieScene::TPreAnimatedStateStorage::IsStorageInitialized

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 525 · function

```
bool UE::MovieScene::TPreAnimatedStateStorage::IsStorageInitialized(FPreAnimatedStorageIndex StorageIndex) const
```

AST · строки 525–528

```
527 Возвращает StorageIndex && (PreAnimatedStorage[StorageIndex.Value].bInitialized || TransientPreAnimatedStorage.Contains(StorageIndex))
```

<a id="sym-1474927"></a>

## UE::MovieScene::TPreAnimatedStateStorage::HasEverAnimated

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 533 · function

```
bool UE::MovieScene::TPreAnimatedStateStorage::HasEverAnimated(FPreAnimatedStorageIndex StorageIndex) const
```

AST · строки 533–536

```
535 Возвращает StorageIndex && PreAnimatedStorage[StorageIndex.Value].bInitialized
```

<a id="sym-1474928"></a>

## UE::MovieScene::TPreAnimatedStateStorage::GetKey

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 541 · function

```
const KeyType & UE::MovieScene::TPreAnimatedStateStorage::GetKey(FPreAnimatedStorageIndex StorageIndex) const
```

Границы Ctags · строки 541–544

```
543 Возвращает PreAnimatedStorage[StorageIndex].Key
```

<a id="sym-1474929"></a>

## UE::MovieScene::TPreAnimatedStateStorage::ReplaceKey

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 549 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::ReplaceKey(FPreAnimatedStorageIndex StorageIndex,const KeyType & NewKey)
```

AST · строки 549–556

```
551 Объявляет — KeyType OldKey = PreAnimatedStorage[StorageIndex].Key;
552 Записывает в PreAnimatedStorage[StorageIndex].Key значение NewKey
554 Вызывает KeyToStorageIndex.Remove(OldKey)
555 Вызывает KeyToStorageIndex.Add(NewKey, StorageIndex)
```

<a id="sym-1474930"></a>

## UE::MovieScene::TPreAnimatedStateStorage::GetCachedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 561 · function

```
const StorageType & UE::MovieScene::TPreAnimatedStateStorage::GetCachedValue(FPreAnimatedStorageIndex StorageIndex) const
```

Границы Ctags · строки 561–574

```
563 Объявляет — static const StorageType DefaultValue = StorageType();
565 Если (ensure(PreAnimatedStorage.IsValidIndex(StorageIndex.Value)))
567   Объявляет — const FCachedData& CachedData = PreAnimatedStorage[StorageIndex.Value];
568   Если (CachedData.bInitialized)
570     Возвращает CachedData.Value
573 Возвращает DefaultValue
```

<a id="sym-1474931"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntities

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 582 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntities(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<ContributorTypes>...InComponentTypes)
```

AST · строки 582–585

```
584 Вызывает BeginTrackingEntitiesTask(Linker, TPreAnimatedStateTaskParams<ContributorTypes...>(), InComponentTypes...)
```

<a id="sym-1474932"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntitiesTask

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 593 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntitiesTask(UMovieSceneEntitySystemLinker * Linker,const TaskType & InParams,TComponentTypeID<ContributorTypes>...InComponentTypes)
```

AST · строки 593–626

```
595 Объявляет — auto VisitAllocation = [this, InParams](FEntityAllocationIteratorItem Item, TRead<FMovieSceneEntityID> EntityIDs, TRead<FRootInstanceHandle> RootInstanceHandles, TRead<ContributorTypes>... Inputs) { FPreAnimatedTrackerParams Params(Item); const int32 Num = Params.Num; const bool bWantsRestore = Params.bWantsRestoreState; if (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestore) { return; } FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData(); for (int32 Index = 0; Index < Num; ++Index) { FPreAnimatedStateEntry Entry = MakeEntry(Inputs[Index]...); EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], RootInstanceHandles[Index], bWantsRestore); } };
615 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
617 Объявляет — FComponentMask ExcludeMask({ BuiltInComponents->Tags.NeedsUnlink, BuiltInComponents->Tags.Finished, BuiltInComponents->Tags.Ignored });
619 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .ReadAllOf(InComponentTypes...) .FilterNone(ExcludeMask) .CombineFilter(InParams.AdditionalFilter) .Iterate_PerAllocation(&Linker->EntityManager, VisitAllocation)
```

<a id="sym-1474933"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntitiesTask::__anon63ff46c80202

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 596 · function

```
UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntitiesTask::__anon63ff46c80202(FEntityAllocationIteratorItem Item, TRead<FMovieSceneEntityID> EntityIDs, TRead<FRootInstanceHandle> RootInstanceHandles, TRead<ContributorTypes>... Inputs)
```

Лямбда AST · строки 596–613

```
595 Захват лямбды — [this, InParams]
597 Объявляет — FPreAnimatedTrackerParams Params(Item);
599 Объявляет — const int32 Num = Params.Num;
600 Объявляет — const bool bWantsRestore = Params.bWantsRestoreState;
602 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestore)
604   Завершает вызов без значения
607 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
608 Цикл — for (int32 Index = 0; Index < Num; ++Index)
610   Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(Inputs[Index]...);
611   Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], RootInstanceHandles[Index], bWantsRestore)
```

<a id="sym-1474934"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntity

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 634 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingEntity(FMovieSceneEntityID EntityID,const bool bWantsRestoreState,FRootInstanceHandle RootInstanceHandle,ContributorTypes...InComponents)
```

AST · строки 634–646

```
636 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestoreState)
638   Завершает вызов без значения
641 Объявляет — TPreAnimatedStateTaskParams<ContributorTypes...> Params;
643 Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(InComponents...);
644 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
645 Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityID, RootInstanceHandle, bWantsRestoreState)
```

<a id="sym-1474935"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValues

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 652 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValues(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<ContributorTypes>...InComponentTypes)
```

AST · строки 652–655

```
654 Вызывает CachePreAnimatedValuesTask(Linker, TPreAnimatedStateTaskParams<ContributorTypes...>(), InComponentTypes...)
```

<a id="sym-1474936"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValuesTask

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 661 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValuesTask(UMovieSceneEntitySystemLinker * Linker,const TaskType & InParams,TComponentTypeID<ContributorTypes>...InComponentTypes)
```

AST · строки 661–689

```
663 Объявляет — auto VisitAllocation = [this, &InParams](FEntityAllocationIteratorItem Item, TRead<ContributorTypes>... Values) { const int32 Num = Item.GetAllocation()->Num(); for (int32 Index = 0; Index < Num; ++Index) { if (!ShouldTrackCaptureSource(InParams.TrackingMode, Values[Index]...)) { continue; } FPreAnimatedStateEntry Entry = MakeEntry(Values[Index]...); TrackCaptureSource(Entry, InParams.TrackingMode); EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry); if (!this->IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement)) { StorageType NewValue = this->Traits.CachePreAnimatedValue(this->Traits.ResolveComponent(Values[Index])...); this->AssignPreAnimatedValue(Entry.ValueHandle.StorageIndex, StorageRequirement, MoveTemp(NewValue)); } } };
685 Вызывает FEntityTaskBuilder() .ReadAllOf(InComponentTypes...) .CombineFilter(InParams.AdditionalFilter) .Iterate_PerAllocation(&Linker->EntityManager, VisitAllocation)
```

<a id="sym-1474937"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValuesTask::__anon63ff46c80302

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 664 · function

```
UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValuesTask::__anon63ff46c80302(FEntityAllocationIteratorItem Item, TRead<ContributorTypes>... Values)
```

Лямбда AST · строки 664–683

```
663 Захват лямбды — [this, &InParams]
665 Объявляет — const int32 Num = Item.GetAllocation()->Num();
666 Цикл — for (int32 Index = 0; Index < Num; ++Index)
668   Если (!ShouldTrackCaptureSource(InParams.TrackingMode, Values[Index]...))
670     Переходит к следующей итерации — continue;
673   Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(Values[Index]...);
674   Вызывает TrackCaptureSource(Entry, InParams.TrackingMode)
676   Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
677   Если (!this->IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement))
679     Объявляет — StorageType NewValue = this->Traits.CachePreAnimatedValue(this->Traits.ResolveComponent(Values[Index])...);
680     Вызывает this->AssignPreAnimatedValue(Entry.ValueHandle.StorageIndex, StorageRequirement, MoveTemp(NewValue))
```

<a id="sym-1474938"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 696 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValue(ContributorTypes...Values)
```

Передаёт управление CacheTrackedPreAnimatedValue с аргументами EPreAnimatedCaptureSourceTracking::CacheIfTracked, Values.... Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает CacheTrackedPreAnimatedValue(EPreAnimatedCaptureSourceTracking::CacheIfTracked, Values...)
```

<a id="sym-1474939"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CacheTrackedPreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 706 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::CacheTrackedPreAnimatedValue(EPreAnimatedCaptureSourceTracking TrackingMode,ContributorTypes...Values)
```

AST · строки 706–721

```
708 Если (ShouldTrackCaptureSource(TrackingMode, Values...))
710   Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(Values...);
712   Вызывает TrackCaptureSource(Entry, TrackingMode)
714   Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
715   Если (!IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement))
717     Объявляет — StorageType NewValue = this->Traits.CachePreAnimatedValue(this->Traits.ResolveComponent(Values)...);
718     Вызывает this->AssignPreAnimatedValue(Entry.ValueHandle.StorageIndex, StorageRequirement, MoveTemp(NewValue))
```

<a id="sym-1474940"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 728 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValue(const KeyType & InKey,OnCacheValue && CacheCallback,EPreAnimatedCaptureSourceTracking TrackingMode=EPreAnimatedCaptureSourceTracking::CacheIfTracked)
```

AST · строки 728–732

```
730 Операция — static_assert(StorageTraits::SupportsGrouping == false, "Grouped pre-animated state requires passing a group handle");
731 Вызывает CachePreAnimatedValue(FPreAnimatedStorageGroupHandle(), InKey, Forward<OnCacheValue>(CacheCallback), TrackingMode)
```

<a id="sym-1474941"></a>

## UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 739 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::CachePreAnimatedValue(FPreAnimatedStorageGroupHandle GroupHandle,const KeyType & InKey,OnCacheValue && CacheCallback,EPreAnimatedCaptureSourceTracking TrackingMode=EPreAnimatedCaptureSourceTracking::CacheIfTracked)
```

AST · строки 739–758

```
741 Вызывает ensureMsgf(GroupHandle.IsValid() || !StorageTraits::SupportsGrouping, TEXT("The group handle must be valid for pre-animated state that supports grouping, and invalid if not"))
743 Если (!ShouldTrackCaptureSource(TrackingMode, InKey))
745   Завершает вызов без значения
748 Объявляет — FPreAnimatedStorageIndex StorageIndex = GetOrCreateStorageIndex(InKey);
749 Объявляет — FPreAnimatedStateEntry Entry{ GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } };
750 Вызывает TrackCaptureSource(Entry, TrackingMode)
752 Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
753 Если (!IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement))
755   Объявляет — StorageType NewValue = CacheCallback(InKey);
756   Вызывает AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(NewValue))
```

<a id="sym-1474942"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingAndCachePreAnimatedValues

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 764 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingAndCachePreAnimatedValues(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<ContributorTypes>...InComponentTypes)
```

AST · строки 764–767

```
766 Вызывает BeginTrackingAndCachePreAnimatedValuesTask(Linker, TPreAnimatedStateTaskParams<ContributorTypes...>(), InComponentTypes...)
```

<a id="sym-1474943"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingAndCachePreAnimatedValuesTask

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 773 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingAndCachePreAnimatedValuesTask(UMovieSceneEntitySystemLinker * Linker,const TaskType & InParams,TComponentTypeID<ContributorTypes>...InComponentTypes)
```

AST · строки 773–811

```
775 Объявляет — auto VisitAllocation = [this, InParams](FEntityAllocationIteratorItem Item, TRead<FMovieSceneEntityID> EntityIDs, TRead<FRootInstanceHandle> RootInstanceHandles, TRead<ContributorTypes>... Inputs) { FPreAnimatedTrackerParams Params(Item); const int32 Num = Params.Num; const bool bWantsRestore = Params.bWantsRestoreState; if (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestore) { return; } FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData(); for (int32 Index = 0; Index < Num; ++Index) { FPreAnimatedStateEntry Entry = MakeEntry(Inputs[Index]...); EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], RootInstanceHandles[Index], bWantsRestore); EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry); if (!this->IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement)) { StorageType NewValue = this->Traits.CachePreAnimatedValue(this->Traits.ResolveComponent(Inputs[Index])...); this->AssignPreAnimatedValue(Entry.ValueHandle.StorageIndex, StorageRequirement, MoveTemp(NewValue)); } } };
803 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
805 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .ReadAllOf(InComponentTypes...) .CombineFilter(InParams.AdditionalFilter) .Iterate_PerAllocation(&Linker->EntityManager, VisitAllocation)
```

<a id="sym-1474944"></a>

## UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingAndCachePreAnimatedValuesTask::__anon63ff46c80402

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 776 · function

```
UE::MovieScene::TPreAnimatedStateStorage::BeginTrackingAndCachePreAnimatedValuesTask::__anon63ff46c80402(FEntityAllocationIteratorItem Item, TRead<FMovieSceneEntityID> EntityIDs, TRead<FRootInstanceHandle> RootInstanceHandles, TRead<ContributorTypes>... Inputs)
```

Лямбда AST · строки 776–801

```
775 Захват лямбды — [this, InParams]
777 Объявляет — FPreAnimatedTrackerParams Params(Item);
779 Объявляет — const int32 Num = Params.Num;
780 Объявляет — const bool bWantsRestore = Params.bWantsRestoreState;
782 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestore)
784   Завершает вызов без значения
787 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
788 Цикл — for (int32 Index = 0; Index < Num; ++Index)
790   Объявляет — FPreAnimatedStateEntry Entry = MakeEntry(Inputs[Index]...);
792   Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], RootInstanceHandles[Index], bWantsRestore)
794   Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
795   Если (!this->IsStorageRequirementSatisfied(Entry.ValueHandle.StorageIndex, StorageRequirement))
797     Объявляет — StorageType NewValue = this->Traits.CachePreAnimatedValue(this->Traits.ResolveComponent(Inputs[Index])...);
798     Вызывает this->AssignPreAnimatedValue(Entry.ValueHandle.StorageIndex, StorageRequirement, MoveTemp(NewValue))
```

<a id="sym-1474945"></a>

## UE::MovieScene::TPreAnimatedStateStorage::OnObjectReplaced

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 813 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::OnObjectReplaced(FPreAnimatedStorageIndex StorageIndex,const FObjectKey & OldObject,const FObjectKey & NewObject)
```

AST · строки 813–821

```
815 Объявляет — KeyType ExistingKey = this->GetKey(StorageIndex);
816 Если (StorageTraits::SupportsReplaceObject)
818   Вызывает this->Traits.ReplaceObject(ExistingKey, NewObject)
820 Вызывает this->ReplaceKey(StorageIndex, ExistingKey)
```

<a id="sym-1474946"></a>

## UE::MovieScene::TPreAnimatedStateStorage::ShouldTrackCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 826 · function

```
bool UE::MovieScene::TPreAnimatedStateStorage::ShouldTrackCaptureSource(EPreAnimatedCaptureSourceTracking TrackingMode,KeyArgs &&...InKeyArgs)
```

AST · строки 826–859

```
828 Выбор ветви — switch (TrackingMode)
830   Ветка EPreAnimatedCaptureSourceTracking::CacheIfTracked
833     Если (this->ParentExtension->IsCapturingGlobalState())
835       Возвращает true
840     Если (FPreAnimatedStateEntry Entry = FindEntry(InKeyArgs...))
842       Возвращает ensureMsgf(this->ParentExtension->MetaDataExists(Entry), TEXT("PreAnimatedStateEntry has allocated storage but no metadata exists to track it."))
844     Возвращает false
846     Выходит из ближайшего цикла или switch — break;
848   Ветка EPreAnimatedCaptureSourceTracking::AlwaysCache
851     Возвращает true
853     Выходит из ближайшего цикла или switch — break;
855   Ветка default
856     Вызывает ensureMsgf(false, TEXT("Unsupported tracking mode, no pre-animated state caching will occur!"))
857     Возвращает false
```

<a id="sym-1474947"></a>

## UE::MovieScene::TPreAnimatedStateStorage::TrackCaptureSource

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 865 · function

```
void UE::MovieScene::TPreAnimatedStateStorage::TrackCaptureSource(const FPreAnimatedStateEntry & Entry,EPreAnimatedCaptureSourceTracking TrackingMode)
```

AST · строки 865–895

```
867 Выбор ветви — switch (TrackingMode)
869   Ветка EPreAnimatedCaptureSourceTracking::CacheIfTracked
872     Если (this->ParentExtension->IsCapturingGlobalState())
874       Вызывает this->ParentExtension->EnsureMetaData(Entry)
875       Завершает вызов без значения
880     Вызывает ensureMsgf(Entry.IsValid() && this->ParentExtension->MetaDataExists(Entry), TEXT("PreAnimatedStateEntry has allocated storage but no metadata exists to track it."))
882     Выходит из ближайшего цикла или switch — break;
884   Ветка EPreAnimatedCaptureSourceTracking::AlwaysCache
887     Вызывает this->ParentExtension->AddSourceMetaData(Entry)
888     Завершает вызов без значения
890     Выходит из ближайшего цикла или switch — break;
892   Ветка default
893     Вызывает ensureMsgf(false, TEXT("Unsupported tracking mode, no pre-animated state caching will occur!"))
```

<a id="sym-1474948"></a>

## UE::MovieScene::TPreAnimatedStateStorage::FCachedData::FCachedData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 899 · function

```
UE::MovieScene::TPreAnimatedStateStorage::FCachedData::FCachedData()
```

AST · строки 899–902

```
900 Инициализирует — : bInitialized(false) , bPersistent(false)
902 Пустое тело функции.
```

<a id="sym-1474949"></a>

## UE::MovieScene::TPreAnimatedStateStorage::FCachedData::FCachedData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 904 · function

```
UE::MovieScene::TPreAnimatedStateStorage::FCachedData::FCachedData(const KeyType & InKey)
```

AST · строки 904–908

```
905 Инициализирует — : Key(InKey) , bInitialized(false) , bPersistent(false)
908 Пустое тело функции.
```

<a id="sym-1474950"></a>

## UE::MovieScene::TPreAnimatedStateStorage::FCachedData::FCachedData

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 910 · function

```
UE::MovieScene::TPreAnimatedStateStorage::FCachedData::FCachedData(const KeyType & InKey,StorageType && InValue)
```

AST · строки 910–915

```
911 Инициализирует — : Key(InKey) , Value(MoveTemp(InValue)) , bInitialized(true) , bPersistent(false)
915 Пустое тело функции.
```

<a id="sym-1474951"></a>

## UE::MovieScene::TSimplePreAnimatedStateTraits::RestorePreAnimatedValue

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.h, строка 966 · function

```
void UE::MovieScene::TSimplePreAnimatedStateTraits::RestorePreAnimatedValue(const KeyType & Key,StorageType & SavedValue,const FRestoreStateParams & Params)
```

Передаёт управление SavedValue.RestoreState с аргументами Key, Params. Сам вызов записан как отдельная инструкция.

AST · строки 966–969

```
968 Вызывает SavedValue.RestoreState(Key, Params)
```

<a id="sym-1474952"></a>

## UE::MovieScene::FPreAnimatedTrackerParams::FPreAnimatedTrackerParams

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 20 · prototype

```
UE::MovieScene::FPreAnimatedTrackerParams::FPreAnimatedTrackerParams(FEntityAllocationProxy Item)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469183)

<a id="sym-1474953"></a>

## UE::MovieScene::FPreAnimatedStorageIndex::FPreAnimatedStorageIndex

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 43 · function

```
UE::MovieScene::FPreAnimatedStorageIndex::FPreAnimatedStorageIndex()
```

AST · строки 43–45

```
44 Инициализирует — : Value(INDEX_NONE)
45 Пустое тело функции.
```

<a id="sym-1474954"></a>

## UE::MovieScene::FPreAnimatedStorageIndex::FPreAnimatedStorageIndex

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 47 · function

```
UE::MovieScene::FPreAnimatedStorageIndex::FPreAnimatedStorageIndex(int32 InNewValue)
```

AST · строки 47–49

```
48 Инициализирует — : Value(InNewValue)
49 Пустое тело функции.
```

<a id="sym-1474955"></a>

## UE::MovieScene::FPreAnimatedStorageIndex::operator =

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 51 · function

```
FPreAnimatedStorageIndex & UE::MovieScene::FPreAnimatedStorageIndex::operator =(int32 InNewValue)
```

Границы Ctags · строки 51–55

```
53 Записывает в Value значение InNewValue
54 Возвращает *this
```

<a id="sym-1474956"></a>

## UE::MovieScene::FPreAnimatedStorageIndex::IsValid

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 57 · function

```
bool UE::MovieScene::FPreAnimatedStorageIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

AST · строки 57–60

```
59 Возвращает Value != INDEX_NONE
```

<a id="sym-1474957"></a>

## UE::MovieScene::FPreAnimatedStorageIndex::operator bool

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 62 · function

```
UE::MovieScene::FPreAnimatedStorageIndex::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

Границы Ctags · строки 62–65

```
64 Возвращает Value != INDEX_NONE
```

<a id="sym-1474958"></a>

## UE::MovieScene::FPreAnimatedStorageIndex::operator int32

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 67 · function

```
UE::MovieScene::FPreAnimatedStorageIndex::operator int32() const
```

Границы Ctags · строки 67–71

```
69 Вызывает check(Value != INDEX_NONE)
70 Возвращает Value
```

<a id="sym-1474959"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 73 · function

```
uint32 UE::MovieScene::GetTypeHash(const FPreAnimatedStorageIndex & InIndex)
```

AST · строки 73–76

```
75 Возвращает ::GetTypeHash(InIndex.Value)
```

<a id="sym-1474960"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 77 · function

```
bool UE::MovieScene::operator ==(const FPreAnimatedStorageIndex & A,const FPreAnimatedStorageIndex & B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 77–80

```
79 Возвращает A.Value == B.Value
```

<a id="sym-1474961"></a>

## UE::MovieScene::FPreAnimatedStorageGroupHandle::FPreAnimatedStorageGroupHandle

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 87 · function

```
UE::MovieScene::FPreAnimatedStorageGroupHandle::FPreAnimatedStorageGroupHandle()
```

AST · строки 87–89

```
88 Инициализирует — : Value(INDEX_NONE)
89 Пустое тело функции.
```

<a id="sym-1474962"></a>

## UE::MovieScene::FPreAnimatedStorageGroupHandle::FPreAnimatedStorageGroupHandle

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 91 · function

```
UE::MovieScene::FPreAnimatedStorageGroupHandle::FPreAnimatedStorageGroupHandle(int32 InNewValue)
```

AST · строки 91–93

```
92 Инициализирует — : Value(InNewValue)
93 Пустое тело функции.
```

<a id="sym-1474963"></a>

## UE::MovieScene::FPreAnimatedStorageGroupHandle::operator =

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 95 · function

```
FPreAnimatedStorageGroupHandle & UE::MovieScene::FPreAnimatedStorageGroupHandle::operator =(int32 InNewValue)
```

Границы Ctags · строки 95–99

```
97 Записывает в Value значение InNewValue
98 Возвращает *this
```

<a id="sym-1474964"></a>

## UE::MovieScene::FPreAnimatedStorageGroupHandle::IsValid

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 101 · function

```
bool UE::MovieScene::FPreAnimatedStorageGroupHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

AST · строки 101–104

```
103 Возвращает Value != INDEX_NONE
```

<a id="sym-1474965"></a>

## UE::MovieScene::FPreAnimatedStorageGroupHandle::operator bool

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 106 · function

```
UE::MovieScene::FPreAnimatedStorageGroupHandle::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

Границы Ctags · строки 106–109

```
108 Возвращает Value != INDEX_NONE
```

<a id="sym-1474966"></a>

## UE::MovieScene::FPreAnimatedStorageGroupHandle::operator int32

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 111 · function

```
UE::MovieScene::FPreAnimatedStorageGroupHandle::operator int32() const
```

Границы Ctags · строки 111–115

```
113 Вызывает check(Value != INDEX_NONE)
114 Возвращает Value
```

<a id="sym-1474967"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 117 · function

```
uint32 UE::MovieScene::GetTypeHash(const FPreAnimatedStorageGroupHandle & InHandle)
```

AST · строки 117–120

```
119 Возвращает ::GetTypeHash(InHandle.Value)
```

<a id="sym-1474968"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 121 · function

```
bool UE::MovieScene::operator ==(const FPreAnimatedStorageGroupHandle & A,const FPreAnimatedStorageGroupHandle & B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 121–124

```
123 Возвращает A.Value == B.Value
```

<a id="sym-1474969"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 141 · function

```
uint32 UE::MovieScene::GetTypeHash(const FPreAnimatedStateCachedValueHandle & InEntry)
```

AST · строки 141–144

```
143 Возвращает GetTypeHash(InEntry.TypeID) ^ GetTypeHash(InEntry.StorageIndex)
```

<a id="sym-1474970"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 145 · function

```
bool UE::MovieScene::operator ==(const FPreAnimatedStateCachedValueHandle & A,const FPreAnimatedStateCachedValueHandle & B)
```

AST · строки 145–148

```
147 Возвращает A.TypeID == B.TypeID && A.StorageIndex == B.StorageIndex
```

<a id="sym-1474971"></a>

## UE::MovieScene::FPreAnimatedStateEntry::IsValid

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 164 · function

```
bool UE::MovieScene::FPreAnimatedStateEntry::IsValid() const
```

Возвращает результат ValueHandle.StorageIndex.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает ValueHandle.StorageIndex.IsValid()
```

<a id="sym-1474972"></a>

## UE::MovieScene::FPreAnimatedStateEntry::operator bool

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 169 · function

```
UE::MovieScene::FPreAnimatedStateEntry::operator bool() const
```

Возвращает результат ValueHandle.StorageIndex.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169–172

```
171 Возвращает ValueHandle.StorageIndex.IsValid()
```

<a id="sym-1474973"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 174 · function

```
uint32 UE::MovieScene::GetTypeHash(const FPreAnimatedStateEntry & InEntry)
```

AST · строки 174–177

```
176 Возвращает GetTypeHash(InEntry.GroupHandle) ^ GetTypeHash(InEntry.ValueHandle)
```

<a id="sym-1474974"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateTypes.h, строка 178 · function

```
bool UE::MovieScene::operator ==(const FPreAnimatedStateEntry & A,const FPreAnimatedStateEntry & B)
```

AST · строки 178–181

```
180 Возвращает A.GroupHandle == B.GroupHandle && A.ValueHandle == B.ValueHandle
```

<a id="sym-1474975"></a>

## UE::MovieScene::FPreAnimatedStorageID::FPreAnimatedStorageID

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 17 · prototype

```
UE::MovieScene::FPreAnimatedStorageID::FPreAnimatedStorageID()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1474976"></a>

## UE::MovieScene::FPreAnimatedStorageID::operator bool

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 19 · function

```
UE::MovieScene::FPreAnimatedStorageID::operator bool() const
```

Границы Ctags · строки 19–22

```
21 Возвращает TypeID != ~0u
```

<a id="sym-1474977"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 24 · function

```
uint32 UE::MovieScene::GetTypeHash(FPreAnimatedStorageID In)
```

AST · строки 24–27

```
26 Возвращает ::GetTypeHash(In.TypeID)
```

<a id="sym-1474978"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 29 · function

```
bool UE::MovieScene::operator <(FPreAnimatedStorageID A,FPreAnimatedStorageID B)
```

Результат определяет оператор < для левого операнда A.TypeID и правого операнда B.TypeID.

AST · строки 29–32

```
31 Возвращает A.TypeID < B.TypeID
```

<a id="sym-1474979"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 34 · function

```
bool UE::MovieScene::operator ==(FPreAnimatedStorageID A,FPreAnimatedStorageID B)
```

Результат определяет оператор == для левого операнда A.TypeID и правого операнда B.TypeID.

AST · строки 34–37

```
36 Возвращает A.TypeID == B.TypeID
```

<a id="sym-1474980"></a>

## UE::MovieScene::FPreAnimatedStorageID::FPreAnimatedStorageID

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 42 · function

```
UE::MovieScene::FPreAnimatedStorageID::FPreAnimatedStorageID(uint32 InTypeID)
```

AST · строки 42–44

```
43 Инициализирует — : TypeID(InTypeID)
44 Пустое тело функции.
```

<a id="sym-1474981"></a>

## UE::MovieScene::TAutoRegisterPreAnimatedStorageID::TAutoRegisterPreAnimatedStorageID

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.h, строка 58 · prototype

```
UE::MovieScene::TAutoRegisterPreAnimatedStorageID::TAutoRegisterPreAnimatedStorageID()
```

[Разбор связанной реализации](symbols-1475.md#sym-1474982)

Комментарий исходника

```
Definition is defined inside MovieScenePreAnimatedStorageID.inl
```

<a id="sym-1474982"></a>

## UE::MovieScene::TAutoRegisterPreAnimatedStorageID::TAutoRegisterPreAnimatedStorageID

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieScenePreAnimatedStorageID.inl, строка 15 · function

```
UE::MovieScene::TAutoRegisterPreAnimatedStorageID::TAutoRegisterPreAnimatedStorageID()
```

AST файла · строки 15–17

```
16 Инициализирует — : TPreAnimatedStorageID<StorageType>{ FPreAnimatedStateExtension::template RegisterStorage<StorageType>() }
17 Пустое тело функции.
```

<a id="sym-1474983"></a>

## UE::MovieScene::FRestoreStateParams::GetTerminalPlayer

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieSceneRestoreStateParams.h, строка 37 · prototype

```
IMovieScenePlayer * UE::MovieScene::FRestoreStateParams::GetTerminalPlayer() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469184)

Комментарий исходника

```
Retrieve a pointer to the player that is causing this state to be restored.
@note: may not be the same player that originally cached the state in the case where
2 completely different sequences animated the same object at the same time.
May be null in test harnesses
```

<a id="sym-1474984"></a>

## UE::MovieScene::FRestoreStateParams::GetTerminalPlaybackState

Source/Runtime/MovieScene/Public/Evaluation/PreAnimatedState/MovieSceneRestoreStateParams.h, строка 45 · prototype

```
TSharedPtr<FSharedPlaybackState> UE::MovieScene::FRestoreStateParams::GetTerminalPlaybackState() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469185)

Комментарий исходника

```
Retrieve a pointer to the shared playback state that is causing this state to be restored.
@note: may not relate to the same sequence instance that originally cached the state in the case where
2 completely different sequences animated the same object at the same time.
May be null in test harnesses
```

<a id="sym-1474985"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::FSequenceDirectorPlaybackCapability

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 26 · function

```
UE::MovieScene::FSequenceDirectorPlaybackCapability::FSequenceDirectorPlaybackCapability()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1474986"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::FSequenceDirectorPlaybackCapability

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 27 · function

```
UE::MovieScene::FSequenceDirectorPlaybackCapability::FSequenceDirectorPlaybackCapability(bool bInUseStrongCache)
```

AST · строки 27–27

```
27 Инициализирует — : bUseStrongCache(bInUseStrongCache)
27 Пустое тело функции.
```

<a id="sym-1474987"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::ResetDirectorInstances

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 32 · prototype

```
void UE::MovieScene::FSequenceDirectorPlaybackCapability::ResetDirectorInstances()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469188)

Комментарий исходника

```
Remove all director blueprint instances
```

<a id="sym-1474988"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::GetOrCreateDirectorInstance

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 35 · prototype

```
UObject * UE::MovieScene::FSequenceDirectorPlaybackCapability::GetOrCreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceIDRef SequenceID)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469190)

Комментарий исходника

```
Gets a new or existing director blueprint instance for the given root or sub sequence
```

<a id="sym-1474989"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::InvalidateCachedData

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 40 · prototype

```
void UE::MovieScene::FSequenceDirectorPlaybackCapability::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469189)

Комментарий исходника

```
IPlaybackCapability interface.
```

<a id="sym-1474990"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::FDirectorInstanceCache::GetReferencerName

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 50 · prototype

```
FString UE::MovieScene::FSequenceDirectorPlaybackCapability::FDirectorInstanceCache::GetReferencerName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1474991"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::FDirectorInstanceCache::AddReferencedObjects

Source/Runtime/MovieScene/Public/Evaluation/SequenceDirectorPlaybackCapability.h, строка 51 · prototype

```
void UE::MovieScene::FSequenceDirectorPlaybackCapability::FDirectorInstanceCache::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469187)

<a id="sym-1474992"></a>

## UE::MovieScene::IFolderEventHandler::OnTrackAdded

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 23 · function

```
void UE::MovieScene::IFolderEventHandler::OnTrackAdded(UMovieSceneTrack * Track)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1474993"></a>

## UE::MovieScene::IFolderEventHandler::OnTrackRemoved

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 24 · function

```
void UE::MovieScene::IFolderEventHandler::OnTrackRemoved(UMovieSceneTrack * Track)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1474994"></a>

## UE::MovieScene::IFolderEventHandler::OnObjectBindingAdded

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 26 · function

```
void UE::MovieScene::IFolderEventHandler::OnObjectBindingAdded(const FGuid & ObjectBinding)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1474995"></a>

## UE::MovieScene::IFolderEventHandler::OnObjectBindingRemoved

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 27 · function

```
void UE::MovieScene::IFolderEventHandler::OnObjectBindingRemoved(const FGuid & ObjectBinding)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1474996"></a>

## UE::MovieScene::IFolderEventHandler::OnChildFolderAdded

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 29 · function

```
void UE::MovieScene::IFolderEventHandler::OnChildFolderAdded(UMovieSceneFolder * Folder)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1474997"></a>

## UE::MovieScene::IFolderEventHandler::OnChildFolderRemoved

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 30 · function

```
void UE::MovieScene::IFolderEventHandler::OnChildFolderRemoved(UMovieSceneFolder * Folder)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1474998"></a>

## UE::MovieScene::IFolderEventHandler::OnPostUndo

Source/Runtime/MovieScene/Public/EventHandlers/IFolderEventHandler.h, строка 32 · function

```
void UE::MovieScene::IFolderEventHandler::OnPostUndo()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1474999"></a>

## UE::MovieScene::ISectionEventHandler::OnRowChanged

Source/Runtime/MovieScene/Public/EventHandlers/ISectionEventHandler.h, строка 20 · function

```
void UE::MovieScene::ISectionEventHandler::OnRowChanged(UMovieSceneSection *)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1475000"></a>

## UE::MovieScene::ISectionEventHandler::OnDecorationAdded

Source/Runtime/MovieScene/Public/EventHandlers/ISectionEventHandler.h, строка 22 · function

```
void UE::MovieScene::ISectionEventHandler::OnDecorationAdded(UObject * AddedDecoration)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

