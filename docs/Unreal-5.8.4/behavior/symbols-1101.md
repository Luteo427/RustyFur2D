# Записи 1100001–1101000

[По модулям](README.md) · [Предыдущий том](symbols-1100.md) · [Следующий том](symbols-1102.md)

<a id="sym-1100001"></a>

## UE::Sequencer::FViewModelIterationState::FViewModelIterationState

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 40 · prototype

```
UE::Sequencer::FViewModelIterationState::FViewModelIterationState(FViewModelIterationState &&)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098841)

<a id="sym-1100002"></a>

## UE::Sequencer::FViewModelIterationState::operator =

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 41 · prototype

```
FViewModelIterationState & UE::Sequencer::FViewModelIterationState::operator =(FViewModelIterationState &&)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098842)

<a id="sym-1100003"></a>

## UE::Sequencer::FViewModelIterationState::~FViewModelIterationState

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 43 · prototype

```
UE::Sequencer::FViewModelIterationState::~FViewModelIterationState()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098843)

<a id="sym-1100004"></a>

## UE::Sequencer::TPopulatableIteratorMixin::Populate

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 66 · function

```
void UE::Sequencer::TPopulatableIteratorMixin::Populate(ContainerType & OutContainer) const
```

AST · строки 66–72

```
68 Перебор — for (const EnumeratedType& Item : static_cast<const DerivedType&>(*this))
70   Вызывает OutContainer.Add(Item)
```

<a id="sym-1100005"></a>

## UE::Sequencer::TPopulatableIteratorMixin::Populate

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 84 · function

```
ContainerType<EnumeratedType> UE::Sequencer::TPopulatableIteratorMixin::Populate() const
```

AST · строки 84–89

```
86 Объявляет — ContainerType<EnumeratedType> Temp;
87 Вызывает Populate(Temp)
88 Возвращает Temp
```

<a id="sym-1100006"></a>

## UE::Sequencer::TPopulatableIteratorMixin::ToArray

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 95 · function

```
void UE::Sequencer::TPopulatableIteratorMixin::ToArray(TArray<EnumeratedType> & OutArray) const
```

Передаёт управление Populate с аргументами OutArray. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Populate(OutArray)
```

<a id="sym-1100007"></a>

## UE::Sequencer::TPopulatableIteratorMixin::ToArray

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 104 · function

```
TArray<EnumeratedType> UE::Sequencer::TPopulatableIteratorMixin::ToArray() const
```

AST · строки 104–107

```
106 Возвращает Populate<TArray>()
```

<a id="sym-1100008"></a>

## UE::Sequencer::TPopulatableIteratorMixin::FindBy

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 116 · function

```
EnumeratedType UE::Sequencer::TPopulatableIteratorMixin::FindBy(const ValueType & Value,ProjectionType Proj) const
```

AST · строки 116–126

```
118 Перебор — for (const EnumeratedType& Item : static_cast<const DerivedType&>(*this))
120   Если (Invoke(Proj, *Item) == Value)
122     Возвращает Item
125 Возвращает nullptr
```

<a id="sym-1100009"></a>

## UE::Sequencer::FViewModelSubListIterator::FViewModelSubListIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 134 · prototype

```
UE::Sequencer::FViewModelSubListIterator::FViewModelSubListIterator()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100010"></a>

## UE::Sequencer::FViewModelSubListIterator::FViewModelSubListIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 136 · function

```
UE::Sequencer::FViewModelSubListIterator::FViewModelSubListIterator(const FViewModelListHead * List)
```

AST · строки 136–138

```
137 Инициализирует — : State(List ? List->GetHead() : nullptr)
138 Пустое тело функции.
```

<a id="sym-1100011"></a>

## UE::Sequencer::FViewModelSubListIterator::FViewModelSubListIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 140 · function

```
UE::Sequencer::FViewModelSubListIterator::FViewModelSubListIterator(TSharedPtr<FViewModel> InStart)
```

AST · строки 140–142

```
141 Инициализирует — : State(InStart)
142 Пустое тело функции.
```

<a id="sym-1100012"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 145 · function

```
bool UE::Sequencer::operator !=(const FViewModelSubListIterator & A,const FViewModelSubListIterator & B)
```

Результат определяет оператор != для левого операнда A.State.ViewModel и правого операнда B.State.ViewModel.

AST · строки 145–145

```
145 Возвращает A.State.ViewModel != B.State.ViewModel
```

<a id="sym-1100013"></a>

## UE::Sequencer::FViewModelSubListIterator::operator bool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 148 · function

```
UE::Sequencer::FViewModelSubListIterator::operator bool() const
```

Границы Ctags · строки 148–148

```
148 Возвращает (bool)State.ViewModel
```

<a id="sym-1100014"></a>

## UE::Sequencer::FViewModelSubListIterator::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 151 · function

```
FViewModel * UE::Sequencer::FViewModelSubListIterator::operator ->() const
```

AST · строки 151–151

```
151 Вызывает check(State.ViewModel)
151 Возвращает State.ViewModel.Get()
```

<a id="sym-1100015"></a>

## UE::Sequencer::FViewModelSubListIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 153 · function

```
const FViewModelPtr & UE::Sequencer::FViewModelSubListIterator::operator *() const
```

Границы Ctags · строки 153–153

```
153 Возвращает State.ViewModel
```

<a id="sym-1100016"></a>

## UE::Sequencer::FViewModelSubListIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 156 · function

```
void UE::Sequencer::FViewModelSubListIterator::operator ++()
```

AST · строки 156–156

```
156 Вызывает check(State.ViewModel)
156 Записывает в State значение FViewModelIterationState(State.ViewModel->GetNextSibling())
```

<a id="sym-1100017"></a>

## UE::Sequencer::FViewModelSubListIterator::GetCurrentItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 159 · function

```
FViewModelPtr UE::Sequencer::FViewModelSubListIterator::GetCurrentItem() const
```

AST · строки 159–159

```
159 Возвращает State.ViewModel
```

<a id="sym-1100018"></a>

## UE::Sequencer::FViewModelSubListIterator::begin

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 161 · function

```
FViewModelSubListIterator UE::Sequencer::FViewModelSubListIterator::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 161–161

```
161 Возвращает *this
```

<a id="sym-1100019"></a>

## UE::Sequencer::FViewModelSubListIterator::end

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 162 · function

```
FViewModelSubListIterator UE::Sequencer::FViewModelSubListIterator::end() const
```

AST · строки 162–162

```
162 Возвращает FViewModelSubListIterator{ nullptr }
```

<a id="sym-1100020"></a>

## UE::Sequencer::FViewModelListIterator::FViewModelListIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 175 · function

```
UE::Sequencer::FViewModelListIterator::FViewModelListIterator(EViewModelListType InFilter=EViewModelListType::Everything)
```

AST · строки 175–178

```
176 Инициализирует — : NextList(nullptr) , Filter(InFilter)
178 Пустое тело функции.
```

<a id="sym-1100021"></a>

## UE::Sequencer::FViewModelListIterator::FViewModelListIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 180 · function

```
UE::Sequencer::FViewModelListIterator::FViewModelListIterator(const TSharedPtr<FViewModel> & InModel,EViewModelListType InFilter=EViewModelListType::Everything)
```

AST · строки 180–185

```
181 Инициализирует — : NextList(InModel ? InModel->FirstChildListHead : nullptr) , Filter(InFilter)
184 Вызывает FindNextValidIterator()
```

<a id="sym-1100022"></a>

## UE::Sequencer::FViewModelListIterator::FViewModelListIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 187 · function

```
UE::Sequencer::FViewModelListIterator::FViewModelListIterator(const FViewModelListHead * InListHead,EViewModelListType InFilter=EViewModelListType::Everything)
```

AST · строки 187–192

```
188 Инициализирует — : NextList(InListHead) , Filter(InFilter)
191 Вызывает FindNextValidIterator()
```

<a id="sym-1100023"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 194 · function

```
bool UE::Sequencer::operator !=(const FViewModelListIterator & A,const FViewModelListIterator & B)
```

AST · строки 194–197

```
196 Возвращает A.ListIterator != B.ListIterator || A.NextList != B.NextList
```

<a id="sym-1100024"></a>

## UE::Sequencer::FViewModelListIterator::operator bool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 198 · function

```
UE::Sequencer::FViewModelListIterator::operator bool() const
```

Границы Ctags · строки 198–198

```
198 Возвращает (bool)ListIterator
```

<a id="sym-1100025"></a>

## UE::Sequencer::FViewModelListIterator::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 199 · function

```
FViewModel * UE::Sequencer::FViewModelListIterator::operator ->() const
```

AST с фрагментами · строки 199–199

```
199 Возвращает ListIterator.operator->()
```

<a id="sym-1100026"></a>

## UE::Sequencer::FViewModelListIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 200 · function

```
const FViewModelPtr & UE::Sequencer::FViewModelListIterator::operator *() const
```

Границы Ctags · строки 200–200

```
200 Возвращает *ListIterator
```

<a id="sym-1100027"></a>

## UE::Sequencer::FViewModelListIterator::GetCurrentItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 201 · function

```
FViewModelPtr UE::Sequencer::FViewModelListIterator::GetCurrentItem() const
```

Возвращает результат ListIterator.GetCurrentItem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает ListIterator.GetCurrentItem()
```

<a id="sym-1100028"></a>

## UE::Sequencer::FViewModelListIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 203 · function

```
void UE::Sequencer::FViewModelListIterator::operator ++()
```

AST · строки 203–207

```
205 Операция — ++ListIterator
206 Вызывает FindNextValidIterator()
```

<a id="sym-1100029"></a>

## UE::Sequencer::FViewModelListIterator::begin

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 209 · function

```
FViewModelListIterator UE::Sequencer::FViewModelListIterator::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 209–209

```
209 Возвращает *this
```

<a id="sym-1100030"></a>

## UE::Sequencer::FViewModelListIterator::end

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 210 · function

```
FViewModelListIterator UE::Sequencer::FViewModelListIterator::end() const
```

AST · строки 210–210

```
210 Возвращает FViewModelListIterator{ nullptr }
```

<a id="sym-1100031"></a>

## UE::Sequencer::FViewModelListIterator::FindNextValidIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 214 · function

```
void UE::Sequencer::FViewModelListIterator::FindNextValidIterator()
```

AST · строки 214–230

```
216 Цикл с условием — while (!ListIterator && NextList)
219   Цикл с условием — while (NextList && !EnumHasAnyFlags(NextList->Type, Filter))
221     Записывает в NextList значение NextList->NextListHead
224   Если (NextList)
226     Записывает в ListIterator значение FViewModelSubListIterator(NextList)
227     Записывает в NextList значение NextList->NextListHead
```

<a id="sym-1100032"></a>

## UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 244 · function

```
UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator()
```

AST · строки 244–251

```
245 Инициализирует — : Value(nullptr) , Data(nullptr) , ArrayProjection(nullptr) , ArrayIndex(0) , ArrayNum(0)
250 Пустое тело функции.
```

<a id="sym-1100033"></a>

## UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 253 · function

```
UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator(const FViewModelListHead * DirectList)
```

AST · строки 253–260

```
254 Инициализирует — : Value(DirectList->GetHead()) , Data(DirectList) , ArrayProjection(nullptr) , ArrayIndex(0) , ArrayNum(0)
259 Пустое тело функции.
```

<a id="sym-1100034"></a>

## UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 263 · function

```
UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator(const TArray<TWeakViewModelPtr<T>> * InWeakArrayView)
```

AST с фрагментами · строки 263–270

```
264 Инициализирует — : Data(InWeakArrayView->GetData()) , ArrayIndex(-1) // Start off the front of the array and operator++ into it , ArrayNum(InWeakArrayView->Num())
268 Записывает в ArrayProjection значение &ProjectWeak<T>
269 Фрагмент с неоднозначным синтаксисом — operator++()
269 Операция — ;
```

<a id="sym-1100035"></a>

## UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 273 · function

```
UE::Sequencer::FViewModelVariantIterator::FViewModelVariantIterator(const TArray<TViewModelPtr<T>> * InStrongArrayView)
```

AST с фрагментами · строки 273–280

```
274 Инициализирует — : Data(InStrongArrayView->GetData()) , ArrayIndex(-1) // Start off the front of the array and operator++ into it , ArrayNum(InStrongArrayView->Num())
278 Записывает в ArrayProjection значение &ProjectStrong<T>
279 Фрагмент с неоднозначным синтаксисом — operator++()
279 Операция — ;
```

<a id="sym-1100036"></a>

## UE::Sequencer::FViewModelVariantIterator::GetCurrentItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 282 · function

```
const FViewModelPtr & UE::Sequencer::FViewModelVariantIterator::GetCurrentItem() const
```

Границы Ctags · строки 282–285

```
284 Возвращает Value
```

<a id="sym-1100037"></a>

## UE::Sequencer::FViewModelVariantIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 286 · function

```
const FViewModelPtr & UE::Sequencer::FViewModelVariantIterator::operator *() const
```

Границы Ctags · строки 286–289

```
288 Возвращает Value
```

<a id="sym-1100038"></a>

## UE::Sequencer::FViewModelVariantIterator::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 290 · function

```
FViewModel * UE::Sequencer::FViewModelVariantIterator::operator ->() const
```

AST · строки 290–294

```
292 Вызывает check(Value)
293 Возвращает Value.Get()
```

<a id="sym-1100039"></a>

## UE::Sequencer::FViewModelVariantIterator::operator bool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 295 · function

```
UE::Sequencer::FViewModelVariantIterator::operator bool() const
```

Границы Ctags · строки 295–298

```
297 Возвращает (bool)Value
```

<a id="sym-1100040"></a>

## UE::Sequencer::FViewModelVariantIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 299 · function

```
void UE::Sequencer::FViewModelVariantIterator::operator ++()
```

AST · строки 299–314

```
301 Если (ArrayProjection)
303   Записывает в Value значение nullptr
304   Цикл с условием — while (!Value && ArrayIndex < ArrayNum-1)
306     Операция — ++ArrayIndex
307     Записывает в Value значение ArrayProjection(ArrayIndex, Data)
310 Иначе
312   Записывает в Value значение Value->GetNextSibling()
```

<a id="sym-1100041"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 315 · function

```
bool UE::Sequencer::operator !=(const FViewModelVariantIterator & A,const FViewModelVariantIterator & B)
```

AST · строки 315–318

```
317 Возвращает A.Value != B.Value || A.Data != B.Data
```

<a id="sym-1100042"></a>

## UE::Sequencer::FViewModelVariantIterator::begin

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 320 · function

```
FViewModelVariantIterator UE::Sequencer::FViewModelVariantIterator::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 320–320

```
320 Возвращает *this
```

<a id="sym-1100043"></a>

## UE::Sequencer::FViewModelVariantIterator::end

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 321 · function

```
FViewModelVariantIterator UE::Sequencer::FViewModelVariantIterator::end() const
```

AST · строки 321–321

```
321 Объявляет — FViewModelVariantIterator List;
321 Записывает в List.Data значение Data
321 Возвращает List
```

<a id="sym-1100044"></a>

## UE::Sequencer::FViewModelVariantIterator::ProjectWeak

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 326 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModelVariantIterator::ProjectWeak(int32 Index,const void * InData)
```

AST · строки 326–330

```
328 Объявляет — const TWeakPtr<T>* DataPtr = static_cast<const TWeakPtr<T>*>(InData);
329 Возвращает DataPtr[Index].Pin()
```

<a id="sym-1100045"></a>

## UE::Sequencer::FViewModelVariantIterator::ProjectStrong

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 332 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FViewModelVariantIterator::ProjectStrong(int32 Index,const void * InData)
```

AST · строки 332–336

```
334 Объявляет — const TSharedPtr<T>* DataPtr = static_cast<const TSharedPtr<T>*>(InData);
335 Возвращает DataPtr[Index]
```

<a id="sym-1100046"></a>

## UE::Sequencer::FParentFirstChildIterator::FParentFirstChildIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 352 · function

```
UE::Sequencer::FParentFirstChildIterator::FParentFirstChildIterator(EViewModelListType InFilter=EViewModelListType::Everything)
```

AST · строки 352–356

```
353 Инициализирует — : Filter(InFilter) , DepthLimit(-1) , bIgnoreCurrentChildren(false)
356 Пустое тело функции.
```

<a id="sym-1100047"></a>

## UE::Sequencer::FParentFirstChildIterator::FParentFirstChildIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 358 · prototype

```
UE::Sequencer::FParentFirstChildIterator::FParentFirstChildIterator(const TSharedPtr<FViewModel> & StartAt,bool bIncludeThis=false,EViewModelListType InFilter=EViewModelListType::Everything)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098844)

<a id="sym-1100048"></a>

## UE::Sequencer::FParentFirstChildIterator::GetCurrentDepth

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 360 · function

```
int32 UE::Sequencer::FParentFirstChildIterator::GetCurrentDepth() const
```

Возвращает результат IterStack.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает IterStack.Num()
```

<a id="sym-1100049"></a>

## UE::Sequencer::FParentFirstChildIterator::GetCurrentItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 364 · function

```
const FViewModelPtr & UE::Sequencer::FParentFirstChildIterator::GetCurrentItem() const
```

Границы Ctags · строки 364–367

```
366 Возвращает CurrentItem
```

<a id="sym-1100050"></a>

## UE::Sequencer::FParentFirstChildIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 368 · function

```
const FViewModelPtr & UE::Sequencer::FParentFirstChildIterator::operator *() const
```

Границы Ctags · строки 368–371

```
370 Возвращает CurrentItem
```

<a id="sym-1100051"></a>

## UE::Sequencer::FParentFirstChildIterator::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 372 · function

```
FViewModel * UE::Sequencer::FParentFirstChildIterator::operator ->() const
```

Возвращает результат CurrentItem.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает CurrentItem.Get()
```

<a id="sym-1100052"></a>

## UE::Sequencer::FParentFirstChildIterator::operator bool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 376 · function

```
UE::Sequencer::FParentFirstChildIterator::operator bool() const
```

Границы Ctags · строки 376–379

```
378 Возвращает (bool)CurrentItem
```

<a id="sym-1100053"></a>

## UE::Sequencer::FParentFirstChildIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 380 · function

```
void UE::Sequencer::FParentFirstChildIterator::operator ++()
```

AST · строки 380–392

```
382 Если (bIgnoreCurrentChildren)
385   Записывает в bIgnoreCurrentChildren значение false
386   Вызывает IterateToNextSibling()
388 Иначе
390   Вызывает IterateToNext()
```

<a id="sym-1100054"></a>

## UE::Sequencer::FParentFirstChildIterator::SetMaxDepth

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 393 · function

```
void UE::Sequencer::FParentFirstChildIterator::SetMaxDepth()
```

AST · строки 393–396

```
395 Записывает в DepthLimit значение IterStack.Num()
```

<a id="sym-1100055"></a>

## UE::Sequencer::FParentFirstChildIterator::SetMaxDepth

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 397 · function

```
void UE::Sequencer::FParentFirstChildIterator::SetMaxDepth(int32 InDepthLimit)
```

Выполняет присваивание DepthLimit из InDepthLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–400

```
399 Записывает в DepthLimit значение InDepthLimit
```

<a id="sym-1100056"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 401 · function

```
bool UE::Sequencer::operator !=(const FParentFirstChildIterator & A,const FParentFirstChildIterator & B)
```

Результат определяет оператор != для левого операнда A.CurrentItem и правого операнда B.CurrentItem.

AST · строки 401–404

```
403 Возвращает A.CurrentItem != B.CurrentItem
```

<a id="sym-1100057"></a>

## UE::Sequencer::FParentFirstChildIterator::IgnoreCurrentChildren

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 410 · function

```
void UE::Sequencer::FParentFirstChildIterator::IgnoreCurrentChildren()
```

Выполняет присваивание bIgnoreCurrentChildren из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–413

```
412 Записывает в bIgnoreCurrentChildren значение true
```

<a id="sym-1100058"></a>

## UE::Sequencer::FParentFirstChildIterator::begin

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 415 · function

```
FParentFirstChildIterator UE::Sequencer::FParentFirstChildIterator::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 415–415

```
415 Возвращает *this
```

<a id="sym-1100059"></a>

## UE::Sequencer::FParentFirstChildIterator::end

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 416 · function

```
FParentFirstChildIterator UE::Sequencer::FParentFirstChildIterator::end() const
```

Возвращает результат FParentFirstChildIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает FParentFirstChildIterator()
```

<a id="sym-1100060"></a>

## UE::Sequencer::FParentFirstChildIterator::IterateToNext

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 420 · prototype

```
void UE::Sequencer::FParentFirstChildIterator::IterateToNext()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098845)

<a id="sym-1100061"></a>

## UE::Sequencer::FParentFirstChildIterator::IterateToNextChild

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 422 · prototype

```
bool UE::Sequencer::FParentFirstChildIterator::IterateToNextChild()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098846)

<a id="sym-1100062"></a>

## UE::Sequencer::FParentFirstChildIterator::IterateToNextSibling

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 424 · prototype

```
void UE::Sequencer::FParentFirstChildIterator::IterateToNextSibling()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098847)

<a id="sym-1100063"></a>

## UE::Sequencer::FParentModelIterator::FParentModelIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 447 · prototype

```
UE::Sequencer::FParentModelIterator::FParentModelIterator()
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100064"></a>

## UE::Sequencer::FParentModelIterator::FParentModelIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 449 · function

```
UE::Sequencer::FParentModelIterator::FParentModelIterator(TSharedPtr<FViewModel> StartAtChild,bool bIncludeThis=false)
```

AST · строки 449–459

```
451 Если (bIncludeThis)
453   Записывает в Node значение StartAtChild
455 Иначе
455   Если (StartAtChild)
457     Записывает в Node значение StartAtChild->GetParent()
```

<a id="sym-1100065"></a>

## UE::Sequencer::FParentModelIterator::GetCurrentItem

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 461 · function

```
const FViewModelPtr & UE::Sequencer::FParentModelIterator::GetCurrentItem() const
```

Границы Ctags · строки 461–464

```
463 Возвращает Node
```

<a id="sym-1100066"></a>

## UE::Sequencer::FParentModelIterator::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 465 · function

```
const FViewModelPtr & UE::Sequencer::FParentModelIterator::operator *() const
```

Границы Ctags · строки 465–468

```
467 Возвращает Node
```

<a id="sym-1100067"></a>

## UE::Sequencer::FParentModelIterator::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 469 · function

```
FViewModel * UE::Sequencer::FParentModelIterator::operator ->() const
```

Возвращает результат Node.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает Node.Get()
```

<a id="sym-1100068"></a>

## UE::Sequencer::FParentModelIterator::operator bool

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 473 · function

```
UE::Sequencer::FParentModelIterator::operator bool() const
```

Границы Ctags · строки 473–476

```
475 Возвращает (bool)Node
```

<a id="sym-1100069"></a>

## UE::Sequencer::FParentModelIterator::operator ++

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 477 · function

```
void UE::Sequencer::FParentModelIterator::operator ++()
```

AST · строки 477–480

```
479 Записывает в Node значение Node->GetParent()
```

<a id="sym-1100070"></a>

## UE::Sequencer::operator !=

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 481 · function

```
bool UE::Sequencer::operator !=(const FParentModelIterator & A,const FParentModelIterator & B)
```

Результат определяет оператор != для левого операнда A.Node и правого операнда B.Node.

AST · строки 481–484

```
483 Возвращает A.Node != B.Node
```

<a id="sym-1100071"></a>

## UE::Sequencer::FParentModelIterator::begin

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 486 · function

```
FParentModelIterator UE::Sequencer::FParentModelIterator::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 486–486

```
486 Возвращает *this
```

<a id="sym-1100072"></a>

## UE::Sequencer::FParentModelIterator::end

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 487 · function

```
FParentModelIterator UE::Sequencer::FParentModelIterator::end() const
```

Возвращает результат FParentModelIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает FParentModelIterator()
```

<a id="sym-1100073"></a>

## UE::Sequencer::TTypedIteratorBase::TTypedIteratorBase

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 502 · function

```
UE::Sequencer::TTypedIteratorBase::TTypedIteratorBase(ArgTypes &&...InArgs)
```

AST · строки 502–506

```
503 Инициализирует — : IteratorType(Forward<ArgTypes>(InArgs)...)
505 Вызывает GetCastResultOrContinue()
```

<a id="sym-1100074"></a>

## UE::Sequencer::TTypedIteratorBase::operator ->

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 508 · function

```
T * UE::Sequencer::TTypedIteratorBase::operator ->() const
```

AST с фрагментами · строки 508–508

```
508 Вызывает check(TypedValue)
508 Возвращает TypedValue.operator->()
```

<a id="sym-1100075"></a>

## UE::Sequencer::TTypedIteratorBase::operator *

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 509 · function

```
const TViewModelPtr<T> & UE::Sequencer::TTypedIteratorBase::operator *() const
```

Границы Ctags · строки 509–509

```
509 Вызывает check(TypedValue)
509 Возвращает TypedValue
```

<a id="sym-1100076"></a>

## UE::Sequencer::TTypedIteratorBase::operator ++

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 511 · function

```
void UE::Sequencer::TTypedIteratorBase::operator ++()
```

AST · строки 511–515

```
513 Вызывает IteratorType::operator++()
514 Вызывает GetCastResultOrContinue()
```

<a id="sym-1100077"></a>

## UE::Sequencer::TTypedIteratorBase::begin

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 517 · function

```
TTypedIterator<T,IteratorType> UE::Sequencer::TTypedIteratorBase::begin() const
```

Возвращает результат IteratorType::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–517

```
517 Возвращает IteratorType::begin()
```

<a id="sym-1100078"></a>

## UE::Sequencer::TTypedIteratorBase::end

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 518 · function

```
TTypedIterator<T,IteratorType> UE::Sequencer::TTypedIteratorBase::end() const
```

Возвращает результат IteratorType::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает IteratorType::end()
```

<a id="sym-1100079"></a>

## UE::Sequencer::TTypedIteratorBase::GetCastResultOrContinue

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 526 · function

```
void UE::Sequencer::TTypedIteratorBase::GetCastResultOrContinue()
```

AST · строки 526–539

```
528 Цикл с условием — while (*this)
530   Записывает в TypedValue значение IteratorType::GetCurrentItem()->template CastThisShared<T>()
531   Если (TypedValue)
533     Выходит из ближайшего цикла или switch — break;
537   Вызывает IteratorType::operator++()
```

<a id="sym-1100080"></a>

## UE::Sequencer::TTypedIterator::TTypedIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 548 · function

```
UE::Sequencer::TTypedIterator::TTypedIterator(ArgTypes &&...InArgs)
```

AST · строки 548–550

```
549 Инициализирует — : TTypedIteratorBase<T, IteratorType>(Forward<ArgTypes>(InArgs)...)
550 Пустое тело функции.
```

<a id="sym-1100081"></a>

## UE::Sequencer::TTypedIterator::TTypedIterator

Source/Editor/SequencerCore/Public/MVVM/ViewModels/ViewModelIterators.h, строка 557 · function

```
UE::Sequencer::TTypedIterator::TTypedIterator(ArgTypes &&...InArgs)
```

AST · строки 557–559

```
558 Инициализирует — : TTypedIteratorBase<T, FParentFirstChildIterator>(Forward<ArgTypes>(InArgs)...)
559 Пустое тело функции.
```

<a id="sym-1100082"></a>

## UE::Sequencer::FVirtualTrackArea::FVirtualTrackArea

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 30 · prototype

```
UE_API UE::Sequencer::FVirtualTrackArea::FVirtualTrackArea(const FTrackAreaViewModel & InTrackArea,SOutlinerView & InTreeView,const FGeometry & InTrackAreaGeometry)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098848)

Комментарий исходника

```
Construction responsibility is delegated to SSequencer. See SSequencer::GetVirtualTrackArea
```

<a id="sym-1100083"></a>

## UE::Sequencer::FVirtualTrackArea::PixelToVerticalOffset

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 33 · prototype

```
UE_API float UE::Sequencer::FVirtualTrackArea::PixelToVerticalOffset(float InPixel) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098849)

Комментарий исходника

```
Convert the specified pixel position into a virtual vertical offset from the absolute top of the tree
```

<a id="sym-1100084"></a>

## UE::Sequencer::FVirtualTrackArea::VerticalOffsetToPixel

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 37 · prototype

```
UE_API float UE::Sequencer::FVirtualTrackArea::VerticalOffsetToPixel(float InOffset) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098850)

Комментарий исходника

```
@note: Use with caution - not reliable where the specified offset is not on screen
```

<a id="sym-1100085"></a>

## UE::Sequencer::FVirtualTrackArea::PhysicalToVirtual

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 40 · prototype

```
UE_API FVector2D UE::Sequencer::FVirtualTrackArea::PhysicalToVirtual(FVector2D InPosition) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098851)

Комментарий исходника

```
Convert the specified physical point into a virtual point the absolute top of the tree
```

<a id="sym-1100086"></a>

## UE::Sequencer::FVirtualTrackArea::VirtualToPhysical

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 44 · prototype

```
UE_API FVector2D UE::Sequencer::FVirtualTrackArea::VirtualToPhysical(FVector2D InPosition) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098852)

Комментарий исходника

```
@note: Use with caution - not reliable where the specified point is not on screen
```

<a id="sym-1100087"></a>

## UE::Sequencer::FVirtualTrackArea::GetPhysicalSize

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 47 · prototype

```
UE_API FVector2D UE::Sequencer::FVirtualTrackArea::GetPhysicalSize() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098853)

Комментарий исходника

```
Get the physical size of the track area
```

<a id="sym-1100088"></a>

## UE::Sequencer::FVirtualTrackArea::HitTestNode

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 50 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FVirtualTrackArea::HitTestNode(float InPhysicalPosition) const
```

Комментарий исходника

```
Hit test at the specified physical position for a sequencer node
```

<a id="sym-1100089"></a>

## UE::Sequencer::FVirtualTrackArea::CachedTrackAreaGeometry

Source/Editor/SequencerCore/Public/MVVM/ViewModels/VirtualTrackArea.h, строка 53 · function

```
FGeometry UE::Sequencer::FVirtualTrackArea::CachedTrackAreaGeometry() const
```

AST · строки 53–53

```
53 Возвращает TrackAreaGeometry
```

<a id="sym-1100090"></a>

## UE::Sequencer::ITrackAreaHotspot::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 31 · prototype

```
UE::Sequencer::ITrackAreaHotspot::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,ITrackAreaHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1100091"></a>

## UE::Sequencer::ITrackAreaHotspot::~ITrackAreaHotspot

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 33 · prototype

```
UE::Sequencer::ITrackAreaHotspot::~ITrackAreaHotspot()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100092"></a>

## UE::Sequencer::ITrackAreaHotspot::UpdateOnHover

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 34 · prototype

```
void UE::Sequencer::ITrackAreaHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100093"></a>

## UE::Sequencer::ITrackAreaHotspot::GetTime

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 35 · function

```
TOptional<FFrameNumber> UE::Sequencer::ITrackAreaHotspot::GetTime() const
```

AST · строки 35–35

```
35 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1100094"></a>

## UE::Sequencer::ITrackAreaHotspot::GetOffsetTime

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 36 · function

```
TOptional<FFrameTime> UE::Sequencer::ITrackAreaHotspot::GetOffsetTime() const
```

AST · строки 36–36

```
36 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1100095"></a>

## UE::Sequencer::ITrackAreaHotspot::InitiateDrag

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 37 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::ITrackAreaHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-1100096"></a>

## UE::Sequencer::ITrackAreaHotspot::PopulateContextMenu

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 38 · function

```
bool UE::Sequencer::ITrackAreaHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1100097"></a>

## UE::Sequencer::ITrackAreaHotspot::GetCursor

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 39 · function

```
FCursorReply UE::Sequencer::ITrackAreaHotspot::GetCursor() const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1100098"></a>

## UE::Sequencer::ITrackAreaHotspot::GetCursorDecorator

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 40 · function

```
const FSlateBrush * UE::Sequencer::ITrackAreaHotspot::GetCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-1100099"></a>

## UE::Sequencer::ITrackAreaHotspot::Priority

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 43 · function

```
int32 UE::Sequencer::ITrackAreaHotspot::Priority() const
```

AST · строки 43–43

```
43 Возвращает 0
```

<a id="sym-1100100"></a>

## UE::Sequencer::HotspotCast

Source/Editor/SequencerCore/Public/MVVM/Views/ITrackAreaHotspot.h, строка 47 · function

```
TSharedPtr<T> UE::Sequencer::HotspotCast(const TSharedPtr<ITrackAreaHotspot> & InHotspot)
```

AST · строки 47–58

```
49 Если (ITrackAreaHotspot* HotspotPtr = InHotspot.Get())
51   Объявляет — T* Result = HotspotPtr->CastThis<T>();
52   Если (Result)
54     Возвращает TSharedPtr<T>(InHotspot, Result)
57 Возвращает nullptr
```

<a id="sym-1100101"></a>

## FKeyDrawParams::FKeyDrawParams

Source/Editor/SequencerCore/Public/MVVM/Views/KeyDrawParams.h, строка 24 · function

```
FKeyDrawParams::FKeyDrawParams()
```

AST · строки 24–29

```
25 Инициализирует — : BorderBrush(nullptr), FillBrush(nullptr) , BorderTint(FLinearColor::White), FillTint(FLinearColor::White) , FillOffset(0.f, 0.f) , ConnectionStyle(EKeyConnectionStyle::None)
29 Пустое тело функции.
```

<a id="sym-1100102"></a>

## operator ==

Source/Editor/SequencerCore/Public/MVVM/Views/KeyDrawParams.h, строка 31 · function

```
bool operator ==(const FKeyDrawParams & A,const FKeyDrawParams & B)
```

AST · строки 31–34

```
33 Возвращает A.BorderBrush == B.BorderBrush && A.FillBrush == B.FillBrush && A.BorderTint == B.BorderTint && A.FillTint == B.FillTint && A.FillOffset == B.FillOffset && A.ConnectionStyle == B.ConnectionStyle
```

<a id="sym-1100103"></a>

## operator !=

Source/Editor/SequencerCore/Public/MVVM/Views/KeyDrawParams.h, строка 35 · function

```
bool operator !=(const FKeyDrawParams & A,const FKeyDrawParams & B)
```

AST · строки 35–38

```
37 Возвращает !(A == B)
```

<a id="sym-1100104"></a>

## UE::Sequencer::IKeyRendererInterface::~IKeyRendererInterface

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 117 · prototype

```
UE::Sequencer::IKeyRendererInterface::~IKeyRendererInterface()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100105"></a>

## UE::Sequencer::IKeyRendererInterface::HasAnySelectedKeys

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 119 · prototype

```
bool UE::Sequencer::IKeyRendererInterface::HasAnySelectedKeys() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100106"></a>

## UE::Sequencer::IKeyRendererInterface::HasAnyPreviewSelectedKeys

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 120 · prototype

```
bool UE::Sequencer::IKeyRendererInterface::HasAnyPreviewSelectedKeys() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100107"></a>

## UE::Sequencer::IKeyRendererInterface::HasAnyHoveredKeys

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 121 · prototype

```
bool UE::Sequencer::IKeyRendererInterface::HasAnyHoveredKeys() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100108"></a>

## UE::Sequencer::IKeyRendererInterface::IsKeySelected

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 123 · prototype

```
bool UE::Sequencer::IKeyRendererInterface::IsKeySelected(const TViewModelPtr<IKeyExtension> &,FKeyHandle) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100109"></a>

## UE::Sequencer::IKeyRendererInterface::IsKeyHovered

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 124 · prototype

```
bool UE::Sequencer::IKeyRendererInterface::IsKeyHovered(const TViewModelPtr<IKeyExtension> &,FKeyHandle) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100110"></a>

## UE::Sequencer::IKeyRendererInterface::GetPreviewSelectionState

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 125 · prototype

```
EKeySelectionPreviewState UE::Sequencer::IKeyRendererInterface::GetPreviewSelectionState(const TViewModelPtr<IKeyExtension> &,FKeyHandle) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100111"></a>

## UE::Sequencer::FKeyBatchParameters::FKeyBatchParameters

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 130 · function

```
UE::Sequencer::FKeyBatchParameters::FKeyBatchParameters(const FTimeToPixel & InTimeToPixel)
```

AST · строки 130–141

```
131 Инициализирует — : ClientInterface(nullptr) , TimeToPixel(InTimeToPixel) , KeySizePx(12.f, 12.f) , ValidPlayRangeMin(TNumericLimits<int32>::Min()) , ValidPlayRangeMax(TNumericLimits<int32>::Max()) , CacheState(EViewDependentCacheFlags::None) , bShowCurve(false) , bShowKeyBars(true) , bCollapseChildren(false) , bUpdateViewIndependentData(true)
141 Пустое тело функции.
```

<a id="sym-1100112"></a>

## UE::Sequencer::FKeyRenderer::FKeyBar::IsValid

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 214 · function

```
bool UE::Sequencer::FKeyRenderer::FKeyBar::IsValid() const
```

AST · строки 214–217

```
216 Возвращает !Range.IsEmpty()
```

<a id="sym-1100113"></a>

## UE::Sequencer::FKeyRenderer::Initialize

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 223 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::Initialize(const FViewModelPtr & InViewModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098855)

Комментарий исходника

```
Initialize this renderer with a generic model
```

<a id="sym-1100114"></a>

## UE::Sequencer::FKeyRenderer::Initialize

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 228 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::Initialize(const TSet<FWeakViewModelPtr> & InViewModels)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098856)

Комментарий исходника

```
Initialize this renderer with multiple generic models
```

<a id="sym-1100115"></a>

## UE::Sequencer::FKeyRenderer::InitializeGrouped

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 233 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::InitializeGrouped(const TSet<FWeakViewModelPtr> & InViewModels,TMap<uint32,uint32> InGroupIDsByModelID)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098857)

Комментарий исходника

```
Initialize this renderer with multiple generic models, evaluating partial keys independently per logical group
```

<a id="sym-1100116"></a>

## UE::Sequencer::FKeyRenderer::Update

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 238 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::Update(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098861)

Комментарий исходника

```
Update any invalidated data required for drawing keys
```

<a id="sym-1100117"></a>

## UE::Sequencer::FKeyRenderer::DrawCurve

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 243 · prototype

```
UE_API int32 UE::Sequencer::FKeyRenderer::DrawCurve(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,const FKeyRendererPaintArgs & Args,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098870)

Комментарий исходника

```
Draw this batch's curve
```

<a id="sym-1100118"></a>

## UE::Sequencer::FKeyRenderer::Draw

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 248 · prototype

```
UE_API int32 UE::Sequencer::FKeyRenderer::Draw(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,const FKeyRendererPaintArgs & Args,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098871)

Комментарий исходника

```
Draw this batch
```

<a id="sym-1100119"></a>

## UE::Sequencer::FKeyRenderer::HitTestKeys

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 253 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::HitTestKeys(const FFrameTime & Time,TArray<FKeysForModel> & OutAllKeys,const bool bInLeftAlignCollision=false) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098859)

Комментарий исходника

```
Retrieve keys at the specified position
```

<a id="sym-1100120"></a>

## UE::Sequencer::FKeyRenderer::HitTestKeyBar

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 258 · prototype

```
UE_API bool UE::Sequencer::FKeyRenderer::HitTestKeyBar(const FFrameTime & Time,FKeyBar & OutKeyBar) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098860)

Комментарий исходника

```
Retrieve keys at the specified position
```

<a id="sym-1100121"></a>

## UE::Sequencer::FKeyRenderer::HasCurve

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 263 · prototype

```
UE_API bool UE::Sequencer::FKeyRenderer::HasCurve() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098858)

Комментарий исходника

```
Returns true if this renderer has a curve, false otherwise
```

<a id="sym-1100122"></a>

## UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::FCachedKeyDrawInformation

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 271 · function

```
UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::FCachedKeyDrawInformation(TViewModelPtr<IKeyExtension> KeyExtension,int32 InGroupIndex)
```

AST · строки 271–278

```
272 Инициализирует — : NextUnhandledIndex(0) , PreserveToIndex(0) , GroupIndex(InGroupIndex) , WeakKeyExtension(KeyExtension)
277 Вызывает KeyExtension->UpdateCachedKeys(CachedKeys)
```

<a id="sym-1100123"></a>

## UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::UpdateViewIndependentData

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 285 · prototype

```
EViewDependentCacheFlags UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::UpdateViewIndependentData()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098872)

Комментарий исходника

```
Attempt to update data that is not dependent upon the current view
@return EViewDependentCacheFlags::DataChanged if view-indipendent data was updated, EViewDependentCacheFlags::None otherwise
```

<a id="sym-1100124"></a>

## UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::CacheViewDependentData

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 293 · prototype

```
void UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::CacheViewDependentData(const FKeyBatchParameters & Params)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098873)

Комментарий исходника

```
Ensure that view-dependent data (such as which keys need drawing and how) is up to date

@param Params    The batch parameters
```

<a id="sym-1100125"></a>

## UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::Num

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 298 · function

```
int32 UE::Sequencer::FKeyRenderer::FCachedKeyDrawInformation::Num() const
```

Возвращает результат FramesInRange.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает FramesInRange.Num()
```

<a id="sym-1100126"></a>

## UE::Sequencer::FKeyRenderer::CacheKeyExtensions

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 367 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::CacheKeyExtensions(const FKeyBatchParameters & Params) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098863)

Комментарий исходника

```
Cache all the key extensions from our model
```

<a id="sym-1100127"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewIndependentData

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 373 · prototype

```
UE_API EViewDependentCacheFlags UE::Sequencer::FKeyRenderer::UpdateViewIndependentData() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098862)

Комментарий исходника

```
Attempt to update data that is not dependent upon the current view
@return EViewDependentCacheFlags::DataChanged if view-indipendent data was updated, EViewDependentCacheFlags::None otherwise
```

<a id="sym-1100128"></a>

## UE::Sequencer::FKeyRenderer::UpdateViewDependentData

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 379 · prototype

```
UE_API void UE::Sequencer::FKeyRenderer::UpdateViewDependentData(const FKeyBatchParameters & Params,const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098865)

Комментарий исходника

```
Ensure that view-dependent data (such as which keys need drawing and how) is up to date
```

<a id="sym-1100129"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 408 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(EViewDependentCacheFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1100130"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/SequencerCore/Public/MVVM/Views/KeyRenderer.h, строка 409 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(FKeyRenderer::EKeyRenderingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1100131"></a>

## UE::Sequencer::SColumnToggleWidget::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 32 · function

```
UE::Sequencer::SColumnToggleWidget::SLATE_BEGIN_ARGS(SColumnToggleWidget)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1100132"></a>

## UE::Sequencer::SColumnToggleWidget::SLATE_END_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 33 · prototype

```
UE::Sequencer::SColumnToggleWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1100133"></a>

## UE::Sequencer::SColumnToggleWidget::OnToggleOperationComplete

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 43 · function

```
void UE::Sequencer::SColumnToggleWidget::OnToggleOperationComplete()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1100134"></a>

## UE::Sequencer::SColumnToggleWidget::GetImageColorAndOpacity

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 46 · prototype

```
UE_API FSlateColor UE::Sequencer::SColumnToggleWidget::GetImageColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098880)

Комментарий исходника

```
Get the color and opacity of the column toggle widget.
```

<a id="sym-1100135"></a>

## UE::Sequencer::SColumnToggleWidget::IsEnabled

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 51 · function

```
bool UE::Sequencer::SColumnToggleWidget::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1100136"></a>

## UE::Sequencer::SColumnToggleWidget::IsActive

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 56 · prototype

```
bool UE::Sequencer::SColumnToggleWidget::IsActive() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100137"></a>

## UE::Sequencer::SColumnToggleWidget::SetIsActive

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 59 · prototype

```
void UE::Sequencer::SColumnToggleWidget::SetIsActive(const bool bInIsActive)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100138"></a>

## UE::Sequencer::SColumnToggleWidget::IsChildActive

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 62 · prototype

```
bool UE::Sequencer::SColumnToggleWidget::IsChildActive() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100139"></a>

## UE::Sequencer::SColumnToggleWidget::IsImplicitlyActive

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 65 · function

```
bool UE::Sequencer::SColumnToggleWidget::IsImplicitlyActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1100140"></a>

## UE::Sequencer::SColumnToggleWidget::GetActiveBrush

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 68 · prototype

```
const FSlateBrush * UE::Sequencer::SColumnToggleWidget::GetActiveBrush() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100141"></a>

## UE::Sequencer::SColumnToggleWidget::GetInactiveBrush

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 71 · function

```
const FSlateBrush * UE::Sequencer::SColumnToggleWidget::GetInactiveBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–71

```
71 Возвращает nullptr
```

<a id="sym-1100142"></a>

## UE::Sequencer::SColumnToggleWidget::GetBrush

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 77 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::SColumnToggleWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098881)

Комментарий исходника

```
Get the image this widget displays.
```

<a id="sym-1100143"></a>

## UE::Sequencer::SColumnToggleWidget::OnDragDetected

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 82 · prototype

```
UE_API FReply UE::Sequencer::SColumnToggleWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098882)

Комментарий исходника

```
Start a new drag/drop operation for this widget.
```

<a id="sym-1100144"></a>

## UE::Sequencer::SColumnToggleWidget::OnDragEnter

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 85 · prototype

```
UE_API void UE::Sequencer::SColumnToggleWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098883)

Комментарий исходника

```
If a matching column drag drop operation has entered this widget, set its item to the specified active state.
```

<a id="sym-1100145"></a>

## UE::Sequencer::SColumnToggleWidget::HandleClick

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 88 · prototype

```
UE_API FReply UE::Sequencer::SColumnToggleWidget::HandleClick()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098884)

Комментарий исходника

```
Handles left click-type inputs and potentially begins drag and drop operation.
```

<a id="sym-1100146"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseButtonDoubleClick

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 91 · prototype

```
UE_API FReply UE::Sequencer::SColumnToggleWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098885)

Комментарий исходника

```
Called when the mouse button is double clicked on this widget.
```

<a id="sym-1100147"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseButtonDown

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 94 · prototype

```
UE_API FReply UE::Sequencer::SColumnToggleWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098886)

Комментарий исходника

```
Called when the mouse button is pressed down on this widget.
```

<a id="sym-1100148"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseCaptureLost

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 97 · prototype

```
UE_API void UE::Sequencer::SColumnToggleWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098887)

Комментарий исходника

```
Called when this widget had captured the mouse, but that capture has been revoked for some reason.
```

<a id="sym-1100149"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseButtonUp

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 100 · prototype

```
UE_API FReply UE::Sequencer::SColumnToggleWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098888)

Комментарий исходника

```
Process a mouse up message.
```

<a id="sym-1100150"></a>

## UE::Sequencer::SColumnToggleWidget::Tick

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 103 · prototype

```
UE_API void UE::Sequencer::SColumnToggleWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098879)

Комментарий исходника

```
Tick this widget to update its cached state
```

<a id="sym-1100151"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseEnter

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 106 · prototype

```
UE_API void UE::Sequencer::SColumnToggleWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098889)

Комментарий исходника

```
Called when mouse enters the column widget.
```

<a id="sym-1100152"></a>

## UE::Sequencer::SColumnToggleWidget::OnMouseLeave

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 109 · prototype

```
UE_API void UE::Sequencer::SColumnToggleWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098890)

Комментарий исходника

```
Called when mouse leaves the column widget.
```

<a id="sym-1100153"></a>

## UE::Sequencer::SColumnToggleWidget::RefreshSequencerTree

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SColumnToggleWidget.h, строка 114 · prototype

```
UE_API void UE::Sequencer::SColumnToggleWidget::RefreshSequencerTree()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098891)

Комментарий исходника

```
Refreshes the Sequencer Tree. Can be used after toggle operation is complete if operation affects other items.
```

<a id="sym-1100154"></a>

## UE::Sequencer::SOutlinerColumnButton::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.h, строка 21 · function

```
UE::Sequencer::SOutlinerColumnButton::SLATE_BEGIN_ARGS(SOutlinerColumnButton)
```

AST · строки 21–25

```
22 Инициализирует — : _Image(nullptr) , _UncheckedImage(nullptr) , _IsFocusable(false)
25 Пустое тело функции.
```

<a id="sym-1100155"></a>

## UE::Sequencer::SOutlinerColumnButton::SLATE_ATTRIBUTE

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.h, строка 27 · prototype

```
UE::Sequencer::SOutlinerColumnButton::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1100156"></a>

## UE::Sequencer::SOutlinerColumnButton::GetColorAndOpacity

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.h, строка 47 · prototype

```
UE_API FSlateColor UE::Sequencer::SOutlinerColumnButton::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098941)

<a id="sym-1100157"></a>

## UE::Sequencer::SOutlinerColumnButton::GetImage

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.h, строка 49 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::SOutlinerColumnButton::GetImage() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098940)

<a id="sym-1100158"></a>

## UE::Sequencer::SOutlinerColumnButton::ToggleMenu

Source/Editor/SequencerCore/Public/MVVM/Views/OutlinerColumns/SOutlinerColumnButton.h, строка 51 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerColumnButton::ToggleMenu()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098942)

<a id="sym-1100159"></a>

## UE::Sequencer::SCompoundTrackLaneView::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 34 · function

```
UE::Sequencer::SCompoundTrackLaneView::SLATE_BEGIN_ARGS(SCompoundTrackLaneView)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1100160"></a>

## UE::Sequencer::SCompoundTrackLaneView::SLATE_END_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 35 · prototype

```
UE::Sequencer::SCompoundTrackLaneView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1100161"></a>

## UE::Sequencer::SCompoundTrackLaneView::~SCompoundTrackLaneView

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 38 · prototype

```
UE_API UE::Sequencer::SCompoundTrackLaneView::~SCompoundTrackLaneView()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098961)

<a id="sym-1100162"></a>

## UE::Sequencer::SCompoundTrackLaneView::Construct

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 41 · function

```
void UE::Sequencer::SCompoundTrackLaneView::Construct(const FArguments & InArgs)
```

Передаёт управление Construct с аргументами InArgs, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Construct(InArgs, nullptr)
```

<a id="sym-1100163"></a>

## UE::Sequencer::SCompoundTrackLaneView::Construct

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 46 · prototype

```
UE_API void UE::Sequencer::SCompoundTrackLaneView::Construct(const FArguments & InArgs,TSharedPtr<ITrackLaneWidgetSpace> InTrackLaneWidgetSpace)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098962)

<a id="sym-1100164"></a>

## UE::Sequencer::SCompoundTrackLaneView::AddWeakWidget

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 48 · prototype

```
UE_API void UE::Sequencer::SCompoundTrackLaneView::AddWeakWidget(TSharedPtr<ITrackLaneWidget> InWidget,TWeakPtr<STrackLane> InOwningLane)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098963)

<a id="sym-1100165"></a>

## UE::Sequencer::SCompoundTrackLaneView::AddStrongWidget

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 49 · prototype

```
UE_API void UE::Sequencer::SCompoundTrackLaneView::AddStrongWidget(TSharedPtr<ITrackLaneWidget> InWidget,TWeakPtr<STrackLane> InOwningLane)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098964)

<a id="sym-1100166"></a>

## UE::Sequencer::SCompoundTrackLaneView::OnArrangeChildren

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 52 · prototype

```
UE_API void UE::Sequencer::SCompoundTrackLaneView::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098965)

Комментарий исходника

```
~ SPanel Interface
```

<a id="sym-1100167"></a>

## UE::Sequencer::SCompoundTrackLaneView::ComputeDesiredSize

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 53 · prototype

```
UE_API FVector2D UE::Sequencer::SCompoundTrackLaneView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098966)

<a id="sym-1100168"></a>

## UE::Sequencer::SCompoundTrackLaneView::GetChildren

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 54 · prototype

```
UE_API FChildren * UE::Sequencer::SCompoundTrackLaneView::GetChildren()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098967)

<a id="sym-1100169"></a>

## UE::Sequencer::SCompoundTrackLaneView::OnPaint

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 56 · prototype

```
UE_API int32 UE::Sequencer::SCompoundTrackLaneView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098968)

<a id="sym-1100170"></a>

## UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 62 · prototype

```
UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot(TSharedPtr<ITrackLaneWidget> InInterface,TWeakPtr<STrackLane> InOwningLane)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098958)

<a id="sym-1100171"></a>

## UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 63 · prototype

```
UE::Sequencer::SCompoundTrackLaneView::FSlot::FSlot(TWeakPtr<ITrackLaneWidget> InWeakInterface,TWeakPtr<STrackLane> InOwningLane)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098959)

<a id="sym-1100172"></a>

## UE::Sequencer::SCompoundTrackLaneView::FSlot::GetInterface

Source/Editor/SequencerCore/Public/MVVM/Views/SCompoundTrackLaneView.h, строка 65 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::SCompoundTrackLaneView::FSlot::GetInterface() const
```

AST · строки 65–68

```
67 Возвращает Interface ? Interface : WeakInterface.Pin()
```

<a id="sym-1100173"></a>

## UE::Sequencer::SKeyNavigationButtons::DECLARE_DELEGATE_OneParam

Source/Editor/SequencerCore/Public/MVVM/Views/SKeyNavigationButtons.h, строка 49 · function

```
UE::Sequencer::SKeyNavigationButtons::DECLARE_DELEGATE_OneParam(FOnSetTime,FFrameTime)
```

Границы Ctags · строки 49–53

```
53 Пустое тело функции.
```

<a id="sym-1100174"></a>

## UE::Sequencer::SKeyNavigationButtons::SLATE_ARGUMENT

Source/Editor/SequencerCore/Public/MVVM/Views/SKeyNavigationButtons.h, строка 55 · prototype

```
UE::Sequencer::SKeyNavigationButtons::SLATE_ARGUMENT(EKeyNavigationButtons,Buttons)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1100175"></a>

## UE::Sequencer::SKeyNavigationButtons::OnPreviousKeyClicked

Source/Editor/SequencerCore/Public/MVVM/Views/SKeyNavigationButtons.h, строка 71 · prototype

```
UE_API FReply UE::Sequencer::SKeyNavigationButtons::OnPreviousKeyClicked()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098970)

<a id="sym-1100176"></a>

## UE::Sequencer::SKeyNavigationButtons::OnNextKeyClicked

Source/Editor/SequencerCore/Public/MVVM/Views/SKeyNavigationButtons.h, строка 72 · prototype

```
UE_API FReply UE::Sequencer::SKeyNavigationButtons::OnNextKeyClicked()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098971)

<a id="sym-1100177"></a>

## UE::Sequencer::SKeyNavigationButtons::OnAddKeyClicked

Source/Editor/SequencerCore/Public/MVVM/Views/SKeyNavigationButtons.h, строка 73 · prototype

```
UE_API FReply UE::Sequencer::SKeyNavigationButtons::OnAddKeyClicked()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098972)

<a id="sym-1100178"></a>

## UE::Sequencer::SOutlinerItemViewBase::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 52 · function

```
UE::Sequencer::SOutlinerItemViewBase::SLATE_BEGIN_ARGS(SOutlinerItemViewBase)
```

AST · строки 52–52

```
52 Инициализирует — : _ItemStyle(EOutlinerItemViewBaseStyle::Default), _IsReadOnly(false)
52 Пустое тело функции.
```

<a id="sym-1100179"></a>

## UE::Sequencer::SOutlinerItemViewBase::SLATE_ARGUMENT

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 53 · prototype

```
UE::Sequencer::SOutlinerItemViewBase::SLATE_ARGUMENT(EOutlinerItemViewBaseStyle,ItemStyle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1100180"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabel

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 71 · prototype

```
UE_API FText UE::Sequencer::SOutlinerItemViewBase::GetLabel() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098974)

Комментарий исходника

```
@return The color used to draw the display name.
```

<a id="sym-1100181"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabelColor

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 76 · prototype

```
UE_API FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098975)

Комментарий исходника

```
@return The color used to draw the display name.
```

<a id="sym-1100182"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabelFont

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 81 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::SOutlinerItemViewBase::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098976)

Комментарий исходника

```
@return The font used to draw the display name.
```

<a id="sym-1100183"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetLabelToolTipText

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 86 · prototype

```
UE_API FText UE::Sequencer::SOutlinerItemViewBase::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098977)

Комментарий исходника

```
@return The text displayed for the tool tip for the diplay name label.
```

<a id="sym-1100184"></a>

## UE::Sequencer::SOutlinerItemViewBase::IsRenameValid

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 91 · prototype

```
UE_API bool UE::Sequencer::SOutlinerItemViewBase::IsRenameValid(const FText & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098978)

Комментарий исходника

```
Returns whether a requested rename is valid.
```

<a id="sym-1100185"></a>

## UE::Sequencer::SOutlinerItemViewBase::OnNodeLabelTextCommitted

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 96 · prototype

```
UE_API void UE::Sequencer::SOutlinerItemViewBase::OnNodeLabelTextCommitted(const FText & NewLabel,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098979)

Комментарий исходника

```
Called when a new name has been committed in the text box.
```

<a id="sym-1100186"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconBrush

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 101 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::SOutlinerItemViewBase::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098980)

Комментарий исходника

```
@return The icon to use on the view
```

<a id="sym-1100187"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconTint

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 106 · prototype

```
UE_API FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetIconTint() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098981)

Комментарий исходника

```
@return A color tint to apply to the icon
```

<a id="sym-1100188"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconOverlayBrush

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 111 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::SOutlinerItemViewBase::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098982)

Комментарий исходника

```
@return The icon overlay (eg a spawnable badge) to use on the view
```

<a id="sym-1100189"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetIconToolTipText

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 116 · prototype

```
UE_API FText UE::Sequencer::SOutlinerItemViewBase::GetIconToolTipText() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098983)

Комментарий исходника

```
@return Tooltip text to apply to the icon
```

<a id="sym-1100190"></a>

## UE::Sequencer::SOutlinerItemViewBase::IsNodeLabelReadOnly

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 121 · prototype

```
UE_API bool UE::Sequencer::SOutlinerItemViewBase::IsNodeLabelReadOnly() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098984)

Комментарий исходника

```
Callback for checking whether the node label can be edited.
```

<a id="sym-1100191"></a>

## UE::Sequencer::SOutlinerItemViewBase::IsDimmed

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 126 · prototype

```
UE_API bool UE::Sequencer::SOutlinerItemViewBase::IsDimmed() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098985)

Комментарий исходника

```
Whether this node should be drawn dimmed or not
```

<a id="sym-1100192"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetHeight

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 128 · prototype

```
UE_API FOptionalSize UE::Sequencer::SOutlinerItemViewBase::GetHeight() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098986)

<a id="sym-1100193"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetForegroundBasedOnSelection

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 134 · prototype

```
UE_API FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetForegroundBasedOnSelection() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098989)

<a id="sym-1100194"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetNodeBorderImage

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 139 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::SOutlinerItemViewBase::GetNodeBorderImage() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098987)

Комментарий исходника

```
@return The border image to show in the tree node.
```

<a id="sym-1100195"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetNodeInnerBackgroundTint

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 144 · prototype

```
UE_API FSlateColor UE::Sequencer::SOutlinerItemViewBase::GetNodeInnerBackgroundTint() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098988)

Комментарий исходника

```
@return The tint to apply to the border image for the inner portion of the node.
```

<a id="sym-1100196"></a>

## UE::Sequencer::SOutlinerItemViewBase::GetExpanderVisibility

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerItemViewBase.h, строка 149 · prototype

```
UE_API EVisibility UE::Sequencer::SOutlinerItemViewBase::GetExpanderVisibility() const
```

Комментарий исходника

```
@return The expander visibility of this node.
```

<a id="sym-1100197"></a>

## UE::Sequencer::SOutlinerView::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 75 · function

```
UE::Sequencer::SOutlinerView::SLATE_BEGIN_ARGS(SOutlinerView)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1100198"></a>

## UE::Sequencer::SOutlinerView::SLATE_ARGUMENT

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 77 · prototype

```
UE::Sequencer::SOutlinerView::SLATE_ARGUMENT(TSharedPtr<FSequencerCoreSelection>,Selection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1100199"></a>

## UE::Sequencer::SOutlinerView::SOutlinerView

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 85 · prototype

```
UE_API UE::Sequencer::SOutlinerView::SOutlinerView()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098990)

<a id="sym-1100200"></a>

## UE::Sequencer::SOutlinerView::~SOutlinerView

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 86 · prototype

```
UE_API UE::Sequencer::SOutlinerView::~SOutlinerView()
```

[Разбор связанной реализации](symbols-1099.md#sym-1098991)

<a id="sym-1100201"></a>

## UE::Sequencer::SOutlinerView::Construct

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 89 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Construct(const FArguments & InArgs,TWeakPtr<FOutlinerViewModel> InWeakOutliner,const TSharedRef<STrackAreaView> & InTrackArea)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098992)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1100202"></a>

## UE::Sequencer::SOutlinerView::Tick

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 90 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098993)

<a id="sym-1100203"></a>

## UE::Sequencer::SOutlinerView::OnPaint

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 91 · prototype

```
UE_API int32 UE::Sequencer::SOutlinerView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098996)

<a id="sym-1100204"></a>

## UE::Sequencer::SOutlinerView::GetOutlinerModel

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 93 · prototype

```
UE_API TSharedPtr<FOutlinerViewModel> UE::Sequencer::SOutlinerView::GetOutlinerModel() const
```

[Разбор связанной реализации](symbols-1099.md#sym-1098994)

<a id="sym-1100205"></a>

## UE::Sequencer::SOutlinerView::GetNumRootNodes

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 96 · function

```
int32 UE::Sequencer::SOutlinerView::GetNumRootNodes() const
```

Возвращает результат RootNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает RootNodes.Num()
```

<a id="sym-1100206"></a>

## UE::Sequencer::SOutlinerView::GetVirtualTop

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 98 · prototype

```
UE_API float UE::Sequencer::SOutlinerView::GetVirtualTop() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099029)

<a id="sym-1100207"></a>

## UE::Sequencer::SOutlinerView::GetVisibleItems

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 100 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::GetVisibleItems(TArray<TViewModelPtr<IOutlinerExtension>> & OutItems) const
```

[Разбор связанной реализации](symbols-1099.md#sym-1099000)

<a id="sym-1100208"></a>

## UE::Sequencer::SOutlinerView::ForceSetSelectedItems

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 102 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::ForceSetSelectedItems(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InItems)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099001)

<a id="sym-1100209"></a>

## UE::Sequencer::SOutlinerView::HitTestNode

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 107 · prototype

```
UE_API TViewModelPtr<IOutlinerExtension> UE::Sequencer::SOutlinerView::HitTestNode(float InPhysical) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099002)

Комментарий исходника

```
Get the tree item model at the specified physical vertical position
```

<a id="sym-1100210"></a>

## UE::Sequencer::SOutlinerView::PhysicalToVirtual

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 110 · prototype

```
UE_API float UE::Sequencer::SOutlinerView::PhysicalToVirtual(float InPhysical) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099003)

Комментарий исходника

```
Convert the specified physical vertical position into an absolute virtual position, ignoring expanded states
```

<a id="sym-1100211"></a>

## UE::Sequencer::SOutlinerView::VirtualToPhysical

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 115 · prototype

```
UE_API float UE::Sequencer::SOutlinerView::VirtualToPhysical(float InVirtual) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099004)

Комментарий исходника

```
Convert the specified absolute virtual position into a physical position in the tree.
@note: Will not work reliably for virtual positions that are outside of the physical space
```

<a id="sym-1100212"></a>

## UE::Sequencer::SOutlinerView::ReportChildRowGeometry

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 117 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::ReportChildRowGeometry(const TViewModelPtr<IOutlinerExtension> & InNode,const FGeometry & InGeometry)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098998)

<a id="sym-1100213"></a>

## UE::Sequencer::SOutlinerView::Refresh

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 122 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Refresh()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099027)

Комментарий исходника

```
Refresh this tree as a result of the underlying tree data changing
```

<a id="sym-1100214"></a>

## UE::Sequencer::SOutlinerView::ToggleExpandCollapseNodes

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 125 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::ToggleExpandCollapseNodes(ETreeRecursion Recursion=ETreeRecursion::Recursive,bool bExpandAll=false,bool bCollapseAll=false)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099033)

Комментарий исходника

```
Expand or collapse nodes
```

<a id="sym-1100215"></a>

## UE::Sequencer::SOutlinerView::ScrollByDelta

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 128 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::ScrollByDelta(float DeltaInSlateUnits)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099028)

Комментарий исходника

```
Scroll this tree view by the specified number of slate units
```

<a id="sym-1100216"></a>

## UE::Sequencer::SOutlinerView::IsColumnVisible

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 130 · prototype

```
UE_API bool UE::Sequencer::SOutlinerView::IsColumnVisible(const FName & InName) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099042)

<a id="sym-1100217"></a>

## UE::Sequencer::SOutlinerView::ExpandCollapseNode

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 133 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::ExpandCollapseNode(TViewModelPtr<IOutlinerExtension> InDataModel,bool bExpansionState,ETreeRecursion Recursion)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099034)

Комментарий исходника

```
Set the item's expansion state, including all of its children
```

<a id="sym-1100218"></a>

## UE::Sequencer::SOutlinerView::OnGenerateRow

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 138 · prototype

```
UE_API TSharedRef<ITableRow> UE::Sequencer::SOutlinerView::OnGenerateRow(TWeakViewModelPtr<IOutlinerExtension> InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099040)

Комментарий исходника

```
Generate a row for a particular node
```

<a id="sym-1100219"></a>

## UE::Sequencer::SOutlinerView::CreateTrackLanesForRow

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 140 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::CreateTrackLanesForRow(TSharedRef<SOutlinerViewRow> InRow,TViewModelPtr<IOutlinerExtension> InDataModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099039)

<a id="sym-1100220"></a>

## UE::Sequencer::SOutlinerView::FindOrCreateParentLane

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 141 · prototype

```
UE_API TSharedPtr<STrackLane> UE::Sequencer::SOutlinerView::FindOrCreateParentLane(TViewModelPtr<IOutlinerExtension> InDataModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099038)

<a id="sym-1100221"></a>

## UE::Sequencer::SOutlinerView::OnGetChildren

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 144 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::OnGetChildren(TWeakViewModelPtr<IOutlinerExtension> InParent,TArray<TWeakViewModelPtr<IOutlinerExtension>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099037)

Комментарий исходника

```
Gather the children from the specified node
```

<a id="sym-1100222"></a>

## UE::Sequencer::SOutlinerView::GenerateWidgetForColumn

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 147 · prototype

```
UE_API TSharedRef<SWidget> UE::Sequencer::SOutlinerView::GenerateWidgetForColumn(TViewModelPtr<IOutlinerExtension> InDataModel,const FName & ColumnId,const TSharedRef<SOutlinerViewRow> & Row) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099041)

Комментарий исходника

```
Generate a widget for the specified Node and Column
```

<a id="sym-1100223"></a>

## UE::Sequencer::SOutlinerView::OnExpansionChanged

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 150 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::OnExpansionChanged(TWeakViewModelPtr<IOutlinerExtension> InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099035)

Комментарий исходника

```
Called when a node has been expanded or collapsed
```

<a id="sym-1100224"></a>

## UE::Sequencer::SOutlinerView::Private_UpdateParentHighlights

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 153 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Private_UpdateParentHighlights()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099019)

Комментарий исходника

```
Tree selection methods which must be overriden to maintain selection consistency with the rest of sequencer.
```

<a id="sym-1100225"></a>

## UE::Sequencer::SOutlinerView::Private_SetItemSelection

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 154 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Private_SetItemSelection(TWeakViewModelPtr<IOutlinerExtension> TheItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099020)

<a id="sym-1100226"></a>

## UE::Sequencer::SOutlinerView::Private_ClearSelection

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 155 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Private_ClearSelection()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099021)

<a id="sym-1100227"></a>

## UE::Sequencer::SOutlinerView::Private_SelectRangeFromCurrentTo

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 156 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Private_SelectRangeFromCurrentTo(TWeakViewModelPtr<IOutlinerExtension> InRangeSelectionEnd)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099022)

<a id="sym-1100228"></a>

## UE::Sequencer::SOutlinerView::Private_SignalSelectionChanged

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 157 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099023)

<a id="sym-1100229"></a>

## UE::Sequencer::SOutlinerView::OnRightMouseButtonDown

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 159 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::OnRightMouseButtonDown(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099013)

<a id="sym-1100230"></a>

## UE::Sequencer::SOutlinerView::OnRightMouseButtonUp

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 160 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::OnRightMouseButtonUp(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099014)

<a id="sym-1100231"></a>

## UE::Sequencer::SOutlinerView::OnDragOver

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 162 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099015)

<a id="sym-1100232"></a>

## UE::Sequencer::SOutlinerView::OnDrop

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 163 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099016)

<a id="sym-1100233"></a>

## UE::Sequencer::SOutlinerView::OnKeyDown

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 167 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099017)

<a id="sym-1100234"></a>

## UE::Sequencer::SOutlinerView::SetItemSelection

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 172 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::SetItemSelection()
```

Комментарий исходника

```
Private, unimplemented overloaded name for SetItemSelection to prevent external calls - use ForceSetItemSelection instead
```

<a id="sym-1100235"></a>

## UE::Sequencer::SOutlinerView::ClearSelection

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 174 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::ClearSelection()
```

Комментарий исходника

```
Private, unimplemented overloaded name for SetItemSelection to prevent external calls - use ForceSetItemSelection instead
```

<a id="sym-1100236"></a>

## UE::Sequencer::SOutlinerView::UpdateViewSelectionFromModel

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 176 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::UpdateViewSelectionFromModel()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099024)

<a id="sym-1100237"></a>

## UE::Sequencer::SOutlinerView::UpdateModelSelectionFromView

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 177 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::UpdateModelSelectionFromView()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099025)

<a id="sym-1100238"></a>

## UE::Sequencer::SOutlinerView::HandleTableViewScrolled

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 179 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::HandleTableViewScrolled(double InScrollOffset)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099030)

<a id="sym-1100239"></a>

## UE::Sequencer::SOutlinerView::UpdatePhysicalGeometry

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 180 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::UpdatePhysicalGeometry(bool bIsRefresh)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099031)

<a id="sym-1100240"></a>

## UE::Sequencer::SOutlinerView::OnContextMenuOpening

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 183 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::SOutlinerView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099026)

Комментарий исходника

```
Handles the context menu opening when right clicking on the tree view.
```

<a id="sym-1100241"></a>

## UE::Sequencer::SOutlinerView::SetItemExpansionRecursive

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 185 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::SetItemExpansionRecursive(TWeakViewModelPtr<IOutlinerExtension> InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099036)

<a id="sym-1100242"></a>

## UE::Sequencer::SOutlinerView::FCachedGeometry::FCachedGeometry

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 192 · function

```
UE::Sequencer::SOutlinerView::FCachedGeometry::FCachedGeometry(TWeakViewModelPtr<IOutlinerExtension> InWeakItem,float InPhysicalTop,float InPhysicalHeight,float InVirtualTop,float InVirtualHeight,float InVirtualNestedHeight)
```

AST · строки 192–199

```
196 Инициализирует — : WeakItem(MoveTemp(InWeakItem)) , PhysicalTop(InPhysicalTop), PhysicalHeight(InPhysicalHeight) , VirtualTop(InVirtualTop), VirtualHeight(InVirtualHeight), VirtualNestedHeight(InVirtualNestedHeight)
199 Пустое тело функции.
```

<a id="sym-1100243"></a>

## UE::Sequencer::SOutlinerView::GetAllVisibleNodes

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 207 · function

```
const TArray<FCachedGeometry> & UE::Sequencer::SOutlinerView::GetAllVisibleNodes() const
```

Границы Ctags · строки 207–207

```
207 Возвращает PhysicalNodes
```

<a id="sym-1100244"></a>

## UE::Sequencer::SOutlinerView::AddPinnedTreeView

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 210 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::AddPinnedTreeView(TSharedPtr<SOutlinerView> PinnedTreeView)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099011)

Комментарий исходника

```
Add a SOutlinerView object that should be modified or updated when this Treeview is updated
```

<a id="sym-1100245"></a>

## UE::Sequencer::SOutlinerView::SetPrimaryTreeView

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 213 · function

```
void UE::Sequencer::SOutlinerView::SetPrimaryTreeView(TSharedPtr<SOutlinerView> InPrimaryTreeView)
```

Выполняет присваивание PrimaryTreeView из InPrimaryTreeView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в PrimaryTreeView значение InPrimaryTreeView
```

<a id="sym-1100246"></a>

## UE::Sequencer::SOutlinerView::SetShowPinned

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 216 · function

```
void UE::Sequencer::SOutlinerView::SetShowPinned(bool bShowPinned)
```

Выполняет присваивание bShowPinnedNodes из bShowPinned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в bShowPinnedNodes значение bShowPinned
```

<a id="sym-1100247"></a>

## UE::Sequencer::SOutlinerView::SetOutlinerColumns

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 219 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::SetOutlinerColumns(const TArray<TSharedPtr<IOutlinerColumn>> & InOutlinerColumns)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099012)

Комментарий исходника

```
Updates the list of visible outliner columns and regenerates columns in the outliner view
```

<a id="sym-1100248"></a>

## UE::Sequencer::SOutlinerView::CreateOutlinerColumnsForGroup

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 226 · prototype

```
UE_API int32 UE::Sequencer::SOutlinerView::CreateOutlinerColumnsForGroup(int32 ColumnIndex,EOutlinerColumnGroup Group)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099005)

<a id="sym-1100249"></a>

## UE::Sequencer::SOutlinerView::UpdateOutlinerColumns

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 229 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::UpdateOutlinerColumns()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099009)

Комментарий исходника

```
Populate the map of column definitions, and add relevant columns to the header row. Must be called when outliner columns change
```

<a id="sym-1100250"></a>

## UE::Sequencer::SOutlinerView::InsertSeparatorColumn

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 232 · prototype

```
UE_API void UE::Sequencer::SOutlinerView::InsertSeparatorColumn(int32 InsertIndex,int32 SeparatorID)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099007)

Комментарий исходника

```
Insert a separator column at the specified column index, with a unique identifier
```

<a id="sym-1100251"></a>

## UE::Sequencer::SOutlinerView::OnDragRow

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 234 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerView::OnDragRow(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TSharedRef<SOutlinerViewRow> InRow)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098997)

<a id="sym-1100252"></a>

## UE::Sequencer::SOutlinerView::OnItemToString_Debug

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerView.h, строка 236 · prototype

```
UE_API FString UE::Sequencer::SOutlinerView::OnItemToString_Debug(TWeakViewModelPtr<IOutlinerExtension> InWeakModel)
```

[Разбор связанной реализации](symbols-1099.md#sym-1098995)

<a id="sym-1100253"></a>

## UE::Sequencer::SOutlinerViewRow::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 23 · prototype

```
UE::Sequencer::SOutlinerViewRow::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedRef<SWidget>,FOnGenerateWidgetForColumn,TViewModelPtr<IOutlinerExtension>,const FName &,const TSharedRef<SOutlinerViewRow> &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetForColumn,TViewModelPtr<IOutlinerExtension>,const FName &,const TSharedRef<SOutlinerViewRow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1100254"></a>

## UE::Sequencer::SOutlinerViewRow::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 24 · prototype

```
UE::Sequencer::SOutlinerViewRow::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FDetectDrag,const FGeometry &,const FPointerEvent &,TSharedRef<SOutlinerViewRow>)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FDetectDrag,const FGeometry &,const FPointerEvent &,TSharedRef<SOutlinerViewRow>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1100255"></a>

## UE::Sequencer::SOutlinerViewRow::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 25 · prototype

```
UE::Sequencer::SOutlinerViewRow::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsColumnVisible,const FName &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsColumnVisible,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1100256"></a>

## UE::Sequencer::SOutlinerViewRow::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 27 · function

```
UE::Sequencer::SOutlinerViewRow::SLATE_BEGIN_ARGS(SOutlinerViewRow)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1100257"></a>

## UE::Sequencer::SOutlinerViewRow::SLATE_EVENT

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 30 · prototype

```
UE::Sequencer::SOutlinerViewRow::SLATE_EVENT(FIsColumnVisible,OnGetColumnVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate to invoke to retrieve a specific column's visibility
```

<a id="sym-1100258"></a>

## UE::Sequencer::SOutlinerViewRow::~SOutlinerViewRow

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 44 · prototype

```
UE_API UE::Sequencer::SOutlinerViewRow::~SOutlinerViewRow()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099044)

Комментарий исходника

```
Destroy this widget
```

<a id="sym-1100259"></a>

## UE::Sequencer::SOutlinerViewRow::GetDataModel

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 47 · prototype

```
UE_API TViewModelPtr<IOutlinerExtension> UE::Sequencer::SOutlinerViewRow::GetDataModel() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099057)

Комментарий исходника

```
Get the model to which this row relates
```

<a id="sym-1100260"></a>

## UE::Sequencer::SOutlinerViewRow::GetTrackLane

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 55 · prototype

```
UE_API TSharedPtr<STrackLane> UE::Sequencer::SOutlinerViewRow::GetTrackLane(bool bOnlyOwnTrackLane=false) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099060)

Комментарий исходника

```
Gets the track lane we relate to
@param bOnlyOwnTrackLane  Whether to return nullptr if our referenced track lane wasn't created
						 by our own outliner item view-model 
@return The track lane for this row
```

<a id="sym-1100261"></a>

## UE::Sequencer::SOutlinerViewRow::SetTrackLane

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 62 · prototype

```
UE_API void UE::Sequencer::SOutlinerViewRow::SetTrackLane(const TSharedPtr<STrackLane> & InTrackLane)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099061)

Комментарий исходника

```
Adds a reference to track lane, either because:
 - It is a parent row's track lane that we want to be kept alive when the parent row disappears out of view, or
 - It is a track lane that was created by our outliner view-model
```

<a id="sym-1100262"></a>

## UE::Sequencer::SOutlinerViewRow::IsSelectable

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 65 · prototype

```
UE_API bool UE::Sequencer::SOutlinerViewRow::IsSelectable() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099051)

Комментарий исходника

```
Whether the underlying data model is selectable
```

<a id="sym-1100263"></a>

## UE::Sequencer::SOutlinerViewRow::GetBorder

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 67 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::SOutlinerViewRow::GetBorder() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099062)

<a id="sym-1100264"></a>

## UE::Sequencer::SOutlinerViewRow::Tick

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 69 · prototype

```
UE_API void UE::Sequencer::SOutlinerViewRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099050)

<a id="sym-1100265"></a>

## UE::Sequencer::SOutlinerViewRow::OnArrangeChildren

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 71 · prototype

```
UE_API void UE::Sequencer::SOutlinerViewRow::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099046)

<a id="sym-1100266"></a>

## UE::Sequencer::SOutlinerViewRow::OnPaint

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 73 · prototype

```
UE_API int32 UE::Sequencer::SOutlinerViewRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099047)

<a id="sym-1100267"></a>

## UE::Sequencer::SOutlinerViewRow::OnPaintDropIndicator

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 75 · prototype

```
UE_API int32 UE::Sequencer::SOutlinerViewRow::OnPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099053)

<a id="sym-1100268"></a>

## UE::Sequencer::SOutlinerViewRow::ConstructChildren

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 77 · prototype

```
UE_API void UE::Sequencer::SOutlinerViewRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099045)

<a id="sym-1100269"></a>

## UE::Sequencer::SOutlinerViewRow::OnMouseEnter

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 79 · prototype

```
UE_API void UE::Sequencer::SOutlinerViewRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099058)

<a id="sym-1100270"></a>

## UE::Sequencer::SOutlinerViewRow::OnMouseLeave

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 81 · prototype

```
UE_API void UE::Sequencer::SOutlinerViewRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099059)

<a id="sym-1100271"></a>

## UE::Sequencer::SOutlinerViewRow::IsColumnVisible

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 83 · prototype

```
UE_API bool UE::Sequencer::SOutlinerViewRow::IsColumnVisible(const FName & InColumnName) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099049)

<a id="sym-1100272"></a>

## UE::Sequencer::SOutlinerViewRow::OnDragDetected

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 86 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerViewRow::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099052)

Комментарий исходника

```
Called whenever a drag is detected by the tree view.
```

<a id="sym-1100273"></a>

## UE::Sequencer::SOutlinerViewRow::OnCanAcceptDrop

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 89 · prototype

```
UE_API TOptional<EItemDropZone> UE::Sequencer::SOutlinerViewRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TWeakViewModelPtr<IOutlinerExtension> InDataModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099054)

Комментарий исходника

```
Called to determine whether a current drag operation is valid for this row.
```

<a id="sym-1100274"></a>

## UE::Sequencer::SOutlinerViewRow::OnAcceptDrop

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 92 · prototype

```
UE_API FReply UE::Sequencer::SOutlinerViewRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TWeakViewModelPtr<IOutlinerExtension> InDataModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099055)

Комментарий исходника

```
Called to complete a drag and drop onto this drop.
```

<a id="sym-1100275"></a>

## UE::Sequencer::SOutlinerViewRow::GenerateWidgetForColumn

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 96 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::SOutlinerViewRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099048)

<a id="sym-1100276"></a>

## UE::Sequencer::SOutlinerViewRow::ComputeDesiredSize

Source/Editor/SequencerCore/Public/MVVM/Views/SOutlinerViewRow.h, строка 98 · prototype

```
UE_API FVector2D UE::Sequencer::SOutlinerViewRow::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099056)

<a id="sym-1100277"></a>

## UE::Sequencer::STrackAreaLaneView::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaLaneView.h, строка 23 · function

```
UE::Sequencer::STrackAreaLaneView::SLATE_BEGIN_ARGS(STrackAreaLaneView)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1100278"></a>

## UE::Sequencer::STrackAreaLaneView::SLATE_DEFAULT_SLOT

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaLaneView.h, строка 24 · prototype

```
UE::Sequencer::STrackAreaLaneView::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1100279"></a>

## UE::Sequencer::STrackAreaLaneView::AsWidget

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaLaneView.h, строка 30 · prototype

```
UE_API TSharedRef<const SWidget> UE::Sequencer::STrackAreaLaneView::AsWidget() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099084)

Комментарий исходника

```
~ ITrackLaneWidget
```

<a id="sym-1100280"></a>

## UE::Sequencer::STrackAreaLaneView::GetAlignment

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaLaneView.h, строка 31 · prototype

```
UE_API FTrackLaneScreenAlignment UE::Sequencer::STrackAreaLaneView::GetAlignment(const ITrackLaneWidgetSpace & InScreenSpace,const FGeometry & InParentGeometry) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099085)

<a id="sym-1100281"></a>

## UE::Sequencer::STrackAreaLaneView::GetRelativeTimeToPixel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaLaneView.h, строка 33 · prototype

```
UE_API FTimeToPixel UE::Sequencer::STrackAreaLaneView::GetRelativeTimeToPixel() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099086)

<a id="sym-1100282"></a>

## UE::Sequencer::FTrackAreaSlot::FTrackAreaSlot

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 63 · prototype

```
UE::Sequencer::FTrackAreaSlot::FTrackAreaSlot(const TSharedPtr<STrackLane> & InSlotContent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099087)

Комментарий исходника

```
Construction from a track lane
```

<a id="sym-1100283"></a>

## UE::Sequencer::STrackAreaView::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 85 · function

```
UE::Sequencer::STrackAreaView::SLATE_BEGIN_ARGS(STrackAreaView)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1100284"></a>

## UE::Sequencer::STrackAreaView::SLATE_END_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 89 · prototype

```
UE::Sequencer::STrackAreaView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1100285"></a>

## UE::Sequencer::STrackAreaView::~STrackAreaView

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 92 · prototype

```
UE_API UE::Sequencer::STrackAreaView::~STrackAreaView()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099089)

<a id="sym-1100286"></a>

## UE::Sequencer::STrackAreaView::Construct

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 95 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::Construct(const FArguments & InArgs,TWeakPtr<FTrackAreaViewModel> InWeakViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099090)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1100287"></a>

## UE::Sequencer::STrackAreaView::GetViewModel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 97 · prototype

```
UE_API TSharedPtr<FTrackAreaViewModel> UE::Sequencer::STrackAreaView::GetViewModel() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099092)

<a id="sym-1100288"></a>

## UE::Sequencer::STrackAreaView::SetVirtualPosition

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 99 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::SetVirtualPosition(float InVirtualTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1100289"></a>

## UE::Sequencer::STrackAreaView::GetFallbackTimeToPixel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 101 · prototype

```
UE_API TSharedPtr<FTimeToPixel> UE::Sequencer::STrackAreaView::GetFallbackTimeToPixel() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099093)

<a id="sym-1100290"></a>

## UE::Sequencer::STrackAreaView::GetTimeToPixel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 102 · prototype

```
UE_API TSharedPtr<FTimeToPixel> UE::Sequencer::STrackAreaView::GetTimeToPixel(const FGuid & InViewSpaceID=FGuid ()) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099094)

<a id="sym-1100291"></a>

## UE::Sequencer::STrackAreaView::Empty

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 107 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::Empty()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099100)

Комментарий исходника

```
Empty the track area
```

<a id="sym-1100292"></a>

## UE::Sequencer::STrackAreaView::PurgeDeadTrackSlots

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 110 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::PurgeDeadTrackSlots()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099101)

Комментарий исходника

```
Drop slots whose track lane has been destroyed because no row holds it any more.
```

<a id="sym-1100293"></a>

## UE::Sequencer::STrackAreaView::AddTrackSlot

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 113 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::AddTrackSlot(const TViewModelPtr<IOutlinerExtension> & InDataModel,const TSharedPtr<STrackLane> & InSlot)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099102)

Комментарий исходника

```
Add a new track slot to this area for the given node. The slot will be automatically cleaned up when all external references to the supplied slot are removed.
```

<a id="sym-1100294"></a>

## UE::Sequencer::STrackAreaView::FindTrackSlot

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 116 · prototype

```
UE_API TSharedPtr<STrackLane> UE::Sequencer::STrackAreaView::FindTrackSlot(const TViewModelPtr<IOutlinerExtension> & InDataModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099103)

Комментарий исходника

```
Attempt to find an existing slot relating to the given node
```

<a id="sym-1100295"></a>

## UE::Sequencer::STrackAreaView::SetOutliner

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 119 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::SetOutliner(const TSharedPtr<SOutlinerView> & InOutliner)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099099)

Комментарий исходника

```
Assign a tree view to this track area.
```

<a id="sym-1100296"></a>

## UE::Sequencer::STrackAreaView::GetOutliner

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 120 · function

```
TWeakPtr<SOutlinerView> UE::Sequencer::STrackAreaView::GetOutliner() const
```

Возвращает результат WeakOutliner.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает WeakOutliner.Pin()
```

<a id="sym-1100297"></a>

## UE::Sequencer::STrackAreaView::SetShowPinned

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 123 · function

```
void UE::Sequencer::STrackAreaView::SetShowPinned(bool bShowPinned)
```

Выполняет присваивание bShowPinnedNodes из bShowPinned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в bShowPinnedNodes значение bShowPinned
```

<a id="sym-1100298"></a>

## UE::Sequencer::STrackAreaView::ShowPinned

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 124 · function

```
bool UE::Sequencer::STrackAreaView::ShowPinned() const
```

AST · строки 124–124

```
124 Возвращает bShowPinnedNodes
```

<a id="sym-1100299"></a>

## UE::Sequencer::STrackAreaView::SetIsPinned

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 127 · function

```
void UE::Sequencer::STrackAreaView::SetIsPinned(bool bInIsPinned)
```

Выполняет присваивание bIsPinned из bInIsPinned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в bIsPinned значение bInIsPinned
```

<a id="sym-1100300"></a>

## UE::Sequencer::STrackAreaView::IsPinned

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 128 · function

```
bool UE::Sequencer::STrackAreaView::IsPinned() const
```

AST · строки 128–128

```
128 Возвращает bIsPinned
```

<a id="sym-1100301"></a>

## UE::Sequencer::STrackAreaView::GetPaintLayers

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 130 · prototype

```
UE_API const FTrackAreaViewLayers & UE::Sequencer::STrackAreaView::GetPaintLayers() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099091)

<a id="sym-1100302"></a>

## UE::Sequencer::STrackAreaView::BlendDefaultTrackColor

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 131 · prototype

```
UE_API FLinearColor UE::Sequencer::STrackAreaView::BlendDefaultTrackColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099098)

<a id="sym-1100303"></a>

## UE::Sequencer::STrackAreaView::OnMouseButtonDown

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 136 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099110)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-1100304"></a>

## UE::Sequencer::STrackAreaView::OnMouseButtonUp

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 137 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099111)

<a id="sym-1100305"></a>

## UE::Sequencer::STrackAreaView::OnMouseButtonDoubleClick

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 138 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099112)

<a id="sym-1100306"></a>

## UE::Sequencer::STrackAreaView::OnMouseMove

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 139 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099114)

<a id="sym-1100307"></a>

## UE::Sequencer::STrackAreaView::OnMouseWheel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 140 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099115)

<a id="sym-1100308"></a>

## UE::Sequencer::STrackAreaView::OnMouseEnter

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 141 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099116)

<a id="sym-1100309"></a>

## UE::Sequencer::STrackAreaView::OnMouseLeave

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 142 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099117)

<a id="sym-1100310"></a>

## UE::Sequencer::STrackAreaView::OnPaint

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 143 · prototype

```
UE_API int32 UE::Sequencer::STrackAreaView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099107)

<a id="sym-1100311"></a>

## UE::Sequencer::STrackAreaView::OnMouseCaptureLost

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 144 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099118)

<a id="sym-1100312"></a>

## UE::Sequencer::STrackAreaView::OnCursorQuery

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 145 · prototype

```
UE_API FCursorReply UE::Sequencer::STrackAreaView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099119)

<a id="sym-1100313"></a>

## UE::Sequencer::STrackAreaView::Tick

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 146 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099120)

<a id="sym-1100314"></a>

## UE::Sequencer::STrackAreaView::OnArrangeChildren

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 147 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099104)

<a id="sym-1100315"></a>

## UE::Sequencer::STrackAreaView::ComputeDesiredSize

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 148 · prototype

```
UE_API FVector2D UE::Sequencer::STrackAreaView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099105)

<a id="sym-1100316"></a>

## UE::Sequencer::STrackAreaView::GetChildren

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 149 · prototype

```
UE_API FChildren * UE::Sequencer::STrackAreaView::GetChildren()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099106)

<a id="sym-1100317"></a>

## UE::Sequencer::STrackAreaView::OnDragEnter

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 150 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099121)

<a id="sym-1100318"></a>

## UE::Sequencer::STrackAreaView::OnDragLeave

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 151 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099122)

<a id="sym-1100319"></a>

## UE::Sequencer::STrackAreaView::OnDragOver

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 152 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099123)

<a id="sym-1100320"></a>

## UE::Sequencer::STrackAreaView::OnDrop

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 153 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099124)

<a id="sym-1100321"></a>

## UE::Sequencer::STrackAreaView::SupportsKeyboardFocus

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 154 · function

```
bool UE::Sequencer::STrackAreaView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-1100322"></a>

## UE::Sequencer::STrackAreaView::OnKeyDown

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 155 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099108)

<a id="sym-1100323"></a>

## UE::Sequencer::STrackAreaView::OnKeyUp

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 156 · prototype

```
UE_API FReply UE::Sequencer::STrackAreaView::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099109)

<a id="sym-1100324"></a>

## UE::Sequencer::STrackAreaView::GetScreenSpace

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 159 · prototype

```
UE_API FTimeToPixel UE::Sequencer::STrackAreaView::GetScreenSpace(const FGuid & InViewSpaceID=FGuid ()) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099095)

Комментарий исходника

```
~ Begin ITrackLaneWidgetSpace Interface
```

<a id="sym-1100325"></a>

## UE::Sequencer::STrackAreaView::OnResized

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 164 · function

```
void UE::Sequencer::STrackAreaView::OnResized(const FVector2D & OldSize,const FVector2D & NewSize)
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1100326"></a>

## UE::Sequencer::STrackAreaView::UpdateHoverStates

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 167 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099113)

Комментарий исходника

```
Update any hover state required for the track area
```

<a id="sym-1100327"></a>

## UE::Sequencer::STrackAreaView::HandleViewSpaceAdded

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 171 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::HandleViewSpaceAdded(const FGuid & InID,TSharedPtr<FTrackAreaViewSpace> ViewSpace)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099096)

<a id="sym-1100328"></a>

## UE::Sequencer::STrackAreaView::HandleViewSpaceRemoved

Source/Editor/SequencerCore/Public/MVVM/Views/STrackAreaView.h, строка 172 · prototype

```
UE_API void UE::Sequencer::STrackAreaView::HandleViewSpaceRemoved(const FGuid & InID,TSharedPtr<FTrackAreaViewSpace> ViewSpace)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099097)

<a id="sym-1100329"></a>

## UE::Sequencer::STrackLane::SLATE_BEGIN_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 35 · function

```
UE::Sequencer::STrackLane::SLATE_BEGIN_ARGS(STrackLane)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1100330"></a>

## UE::Sequencer::STrackLane::SLATE_END_ARGS

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 36 · prototype

```
UE::Sequencer::STrackLane::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1100331"></a>

## UE::Sequencer::STrackLane::~STrackLane

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 39 · prototype

```
UE_API UE::Sequencer::STrackLane::~STrackLane()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099128)

<a id="sym-1100332"></a>

## UE::Sequencer::STrackLane::Construct

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 42 · prototype

```
UE_API void UE::Sequencer::STrackLane::Construct(const FArguments & InArgs,TWeakPtr<STrackAreaView> InTrackAreaView,TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerItem,TSharedPtr<STrackLane> InParentLane,const FTrackAreaParameters & InTrackParams,const TSharedRef<SOutlinerView> & InTreeView)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099129)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1100333"></a>

## UE::Sequencer::STrackLane::OnPaint

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 45 · prototype

```
UE_API int32 UE::Sequencer::STrackLane::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099141)

Комментарий исходника

```
~ SWidget Interface
```

<a id="sym-1100334"></a>

## UE::Sequencer::STrackLane::Tick

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 46 · prototype

```
UE_API void UE::Sequencer::STrackLane::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099143)

<a id="sym-1100335"></a>

## UE::Sequencer::STrackLane::OnMouseButtonDown

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 47 · prototype

```
UE_API FReply UE::Sequencer::STrackLane::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099149)

<a id="sym-1100336"></a>

## UE::Sequencer::STrackLane::OnMouseButtonUp

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 48 · prototype

```
UE_API FReply UE::Sequencer::STrackLane::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099150)

<a id="sym-1100337"></a>

## UE::Sequencer::STrackLane::OnMouseMove

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 49 · prototype

```
UE_API FReply UE::Sequencer::STrackLane::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099151)

<a id="sym-1100338"></a>

## UE::Sequencer::STrackLane::OnCursorQuery

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 50 · prototype

```
UE_API FCursorReply UE::Sequencer::STrackLane::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099152)

<a id="sym-1100339"></a>

## UE::Sequencer::STrackLane::OnArrangeChildren

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 53 · prototype

```
UE_API void UE::Sequencer::STrackLane::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099140)

Комментарий исходника

```
~ SPanel Interface
```

<a id="sym-1100340"></a>

## UE::Sequencer::STrackLane::ComputeDesiredSize

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 54 · prototype

```
UE_API FVector2D UE::Sequencer::STrackLane::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099145)

<a id="sym-1100341"></a>

## UE::Sequencer::STrackLane::GetChildren

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 55 · function

```
FChildren * UE::Sequencer::STrackLane::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 55–55

```
55 Возвращает &Children
```

<a id="sym-1100342"></a>

## UE::Sequencer::STrackLane::GetOutlinerItem

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 58 · prototype

```
UE_API TViewModelPtr<IOutlinerExtension> UE::Sequencer::STrackLane::GetOutlinerItem() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099130)

Комментарий исходника

```
Gets the outliner view-model that created this track lane
```

<a id="sym-1100343"></a>

## UE::Sequencer::STrackLane::GetTrackAreaView

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 60 · prototype

```
UE_API TSharedPtr<STrackAreaView> UE::Sequencer::STrackLane::GetTrackAreaView() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099132)

<a id="sym-1100344"></a>

## UE::Sequencer::STrackLane::GetParentLane

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 61 · prototype

```
UE_API TSharedPtr<STrackLane> UE::Sequencer::STrackLane::GetParentLane() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099131)

<a id="sym-1100345"></a>

## UE::Sequencer::STrackLane::GetTimeToPixel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 62 · prototype

```
UE_API TSharedPtr<FTimeToPixel> UE::Sequencer::STrackLane::GetTimeToPixel() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099133)

<a id="sym-1100346"></a>

## UE::Sequencer::STrackLane::GetChildLanes

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 64 · prototype

```
UE_API TArrayView<const TWeakPtr<STrackLane>> UE::Sequencer::STrackLane::GetChildLanes() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099134)

<a id="sym-1100347"></a>

## UE::Sequencer::STrackLane::GetAllWidgets

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 66 · function

```
const TMap<FWeakViewModelPtr,TSharedPtr<ITrackLaneWidget>> & UE::Sequencer::STrackLane::GetAllWidgets() const
```

Границы Ctags · строки 66–66

```
66 Возвращает WidgetsByModel
```

<a id="sym-1100348"></a>

## UE::Sequencer::STrackLane::GetVerticalPosition

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 69 · prototype

```
UE_API float UE::Sequencer::STrackLane::GetVerticalPosition() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099147)

Комментарий исходника

```
Gets the vertical offset of this track lane
```

<a id="sym-1100349"></a>

## UE::Sequencer::STrackLane::SetVerticalPosition

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 71 · prototype

```
UE_API void UE::Sequencer::STrackLane::SetVerticalPosition(float InPosition)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099146)

Комментарий исходника

```
Sets the vertical offset of this track lane
```

<a id="sym-1100350"></a>

## UE::Sequencer::STrackLane::PositionParentTrackLanes

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 79 · prototype

```
UE_API void UE::Sequencer::STrackLane::PositionParentTrackLanes(TViewModelPtr<IOutlinerExtension> InItem,float InItemTop)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099148)

Комментарий исходника

```
Sets the vertical offset of this track lane and all parent track lanes given the vertical offset of
a particular outliner item inside the current track lane (i.e. an outliner item that's a child of the 
item that created this track lane)
Note that the given item *could* actually be the one that created this track lane.
```

<a id="sym-1100351"></a>

## UE::Sequencer::STrackLane::IsPinned

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 82 · prototype

```
UE_API bool UE::Sequencer::STrackLane::IsPinned() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099135)

Комментарий исходника

```
Returns whether the outliner item that created this track lane is pinned or not
```

<a id="sym-1100352"></a>

## UE::Sequencer::STrackLane::FindWidgetForModel

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 84 · prototype

```
UE_API TSharedPtr<ITrackLaneWidget> UE::Sequencer::STrackLane::FindWidgetForModel(const FWeakViewModelPtr & InModel) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099137)

<a id="sym-1100353"></a>

## UE::Sequencer::STrackLane::PaintLaneForeground

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 88 · prototype

```
UE_API int32 UE::Sequencer::STrackLane::PaintLaneForeground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099142)

<a id="sym-1100354"></a>

## UE::Sequencer::STrackLane::OnHierarchyUpdated

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 90 · prototype

```
UE_API void UE::Sequencer::STrackLane::OnHierarchyUpdated()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099136)

<a id="sym-1100355"></a>

## UE::Sequencer::STrackLane::RecreateWidgets

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 91 · prototype

```
UE_API void UE::Sequencer::STrackLane::RecreateWidgets()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099138)

<a id="sym-1100356"></a>

## UE::Sequencer::STrackLane::FSlot::FSlot

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 113 · prototype

```
UE::Sequencer::STrackLane::FSlot::FSlot(TSharedPtr<ITrackLaneWidget> InInterface)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099125)

<a id="sym-1100357"></a>

## UE::Sequencer::STrackLane::FSlot::~FSlot

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 114 · prototype

```
UE::Sequencer::STrackLane::FSlot::~FSlot()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099126)

<a id="sym-1100358"></a>

## UE::Sequencer::STrackLane::FDragParameters::FDragParameters

Source/Editor/SequencerCore/Public/MVVM/Views/STrackLane.h, строка 127 · function

```
UE::Sequencer::STrackLane::FDragParameters::FDragParameters(float InOriginalHeight,float InDragStartY)
```

AST · строки 127–127

```
127 Инициализирует — : OriginalHeight(InOriginalHeight), DragStartY(InDragStartY)
127 Пустое тело функции.
```

<a id="sym-1100359"></a>

## UE::Sequencer::FInputHandlerStack::FInputHandlerStack

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 38 · function

```
UE::Sequencer::FInputHandlerStack::FInputHandlerStack()
```

AST · строки 38–38

```
38 Инициализирует — : CapturedIndex(INDEX_NONE)
38 Пустое тело функции.
```

<a id="sym-1100360"></a>

## UE::Sequencer::FInputHandlerStack::AddHandler

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 41 · function

```
void UE::Sequencer::FInputHandlerStack::AddHandler(ISequencerInputHandler * Handler)
```

Передаёт управление Handlers.Add с аргументами Handler. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает Handlers.Add(Handler)
```

<a id="sym-1100361"></a>

## UE::Sequencer::FInputHandlerStack::SetHandlerAt

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 44 · function

```
void UE::Sequencer::FInputHandlerStack::SetHandlerAt(int32 Index,ISequencerInputHandler * Handler)
```

AST · строки 44–59

```
46 Если (Handlers.IsValidIndex(Index))
48   Если (Handlers[Index] != Handler)
50     Если (CapturedIndex != INDEX_NONE)
52       Записывает в CapturedIndex значение INDEX_NONE
53       Вызывает OnEndCapture.Broadcast()
57   Записывает в Handlers[Index] значение Handler
```

<a id="sym-1100362"></a>

## UE::Sequencer::FInputHandlerStack::GetCapturedIndex

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 62 · function

```
int32 UE::Sequencer::FInputHandlerStack::GetCapturedIndex() const
```

AST · строки 62–62

```
62 Возвращает CapturedIndex
```

<a id="sym-1100363"></a>

## UE::Sequencer::FInputHandlerStack::HandleMouseButtonDown

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 65 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ProcessEvent с аргументами &ISequencerInputHandler::OnMouseButtonDown, OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает ProcessEvent(&ISequencerInputHandler::OnMouseButtonDown, OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100364"></a>

## UE::Sequencer::FInputHandlerStack::HandleMouseButtonUp

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 71 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ProcessEvent с аргументами &ISequencerInputHandler::OnMouseButtonUp, OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ProcessEvent(&ISequencerInputHandler::OnMouseButtonUp, OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100365"></a>

## UE::Sequencer::FInputHandlerStack::HandleMouseDoubleClick

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 77 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleMouseDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ProcessEvent с аргументами &ISequencerInputHandler::OnMouseButtonDoubleClick, OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает ProcessEvent(&ISequencerInputHandler::OnMouseButtonDoubleClick, OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100366"></a>

## UE::Sequencer::FInputHandlerStack::HandleMouseMove

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 83 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ProcessEvent с аргументами &ISequencerInputHandler::OnMouseMove, OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает ProcessEvent(&ISequencerInputHandler::OnMouseMove, OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100367"></a>

## UE::Sequencer::FInputHandlerStack::HandleMouseWheel

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 89 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ProcessEvent с аргументами &ISequencerInputHandler::OnMouseWheel, OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает ProcessEvent(&ISequencerInputHandler::OnMouseWheel, OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100368"></a>

## UE::Sequencer::FInputHandlerStack::HandleKeyDown

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 94 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleKeyDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат ProcessKeyEvent с аргументами &ISequencerInputHandler::OnKeyDown, OwnerWidget, MyGeometry, InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает ProcessKeyEvent(&ISequencerInputHandler::OnKeyDown, OwnerWidget, MyGeometry, InKeyEvent)
```

<a id="sym-1100369"></a>

## UE::Sequencer::FInputHandlerStack::HandleKeyUp

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 99 · function

```
FReply UE::Sequencer::FInputHandlerStack::HandleKeyUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат ProcessKeyEvent с аргументами &ISequencerInputHandler::OnKeyUp, OwnerWidget, MyGeometry, InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает ProcessKeyEvent(&ISequencerInputHandler::OnKeyUp, OwnerWidget, MyGeometry, InKeyEvent)
```

<a id="sym-1100370"></a>

## UE::Sequencer::FInputHandlerStack::ProcessEvent

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 108 · function

```
FReply UE::Sequencer::FInputHandlerStack::ProcessEvent(InputHandlerFunction Function,SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST с фрагментами · строки 108–137

```
110 Объявляет — FReply Reply = FReply::Unhandled();
113 Если (CapturedIndex != INDEX_NONE && Handlers[CapturedIndex])
115   Записывает в Reply значение (Handlers[CapturedIndex]->*Function)(OwnerWidget, MyGeometry, MouseEvent)
116   Если (Reply.IsEventHandled())
118     Возвращает ProcessReply(Reply, CapturedIndex)
122 Цикл — for (int32 Index = 0; Index < Handlers.Num(); ++Index)
124   Если (!Handlers[Index] || CapturedIndex == Index)
126     Переходит к следующей итерации — continue;
129   Записывает в Reply значение (Handlers[Index]->*Function)(OwnerWidget, MyGeometry, MouseEvent)
130   Если (Reply.IsEventHandled())
132     Возвращает ProcessReply(Reply, Index)
136 Возвращает Reply
```

<a id="sym-1100371"></a>

## UE::Sequencer::FInputHandlerStack::ProcessReply

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 139 · function

```
const FReply & UE::Sequencer::FInputHandlerStack::ProcessReply(const FReply & Reply,int32 ThisIndex)
```

Границы Ctags · строки 139–152

```
141 Если (Reply.GetMouseCaptor().IsValid())
143   Записывает в CapturedIndex значение ThisIndex
144   Вызывает OnBeginCapture.Broadcast()
146 Иначе
146   Если (Reply.ShouldReleaseMouse())
148     Записывает в CapturedIndex значение INDEX_NONE
149     Вызывает OnEndCapture.Broadcast()
151 Возвращает Reply
```

<a id="sym-1100372"></a>

## UE::Sequencer::FInputHandlerStack::ProcessKeyEvent

Source/Editor/SequencerCore/Public/MVVM/Views/SequencerInputHandlerStack.h, строка 155 · function

```
FReply UE::Sequencer::FInputHandlerStack::ProcessKeyEvent(KeyInputHandlerFunction Function,SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST с фрагментами · строки 155–184

```
157 Объявляет — FReply Reply = FReply::Unhandled();
160 Если (CapturedIndex != INDEX_NONE && Handlers[CapturedIndex])
162   Записывает в Reply значение (Handlers[CapturedIndex]->*Function)(OwnerWidget, MyGeometry, KeyEvent)
163   Если (Reply.IsEventHandled())
165     Возвращает Reply
169 Цикл — for (int32 Index = 0; Index < Handlers.Num(); ++Index)
171   Если (!Handlers[Index] || CapturedIndex == Index)
173     Переходит к следующей итерации — continue;
176   Записывает в Reply значение (Handlers[Index]->*Function)(OwnerWidget, MyGeometry, KeyEvent)
177   Если (Reply.IsEventHandled())
179     Возвращает Reply
183 Возвращает Reply
```

<a id="sym-1100373"></a>

## TListTypeTraits::AddReferencedObjects

Source/Editor/SequencerCore/Public/MVVM/Views/TreeViewTraits.h, строка 21 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<PtrType> &,TSet<PtrType> &,TMap<const U *,PtrType> &)
```

AST · строки 21–25

```
25 Пустое тело функции.
```

<a id="sym-1100374"></a>

## TListTypeTraits::IsPtrValid

Source/Editor/SequencerCore/Public/MVVM/Views/TreeViewTraits.h, строка 27 · function

```
bool TListTypeTraits::IsPtrValid(const PtrType & InPtr)
```

AST · строки 27–30

```
29 Возвращает (bool)InPtr.Pin()
```

<a id="sym-1100375"></a>

## TListTypeTraits::ResetPtr

Source/Editor/SequencerCore/Public/MVVM/Views/TreeViewTraits.h, строка 32 · function

```
void TListTypeTraits::ResetPtr(PtrType & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в InPtr значение nullptr
```

<a id="sym-1100376"></a>

## TListTypeTraits::MakeNullPtr

Source/Editor/SequencerCore/Public/MVVM/Views/TreeViewTraits.h, строка 37 · function

```
PtrType TListTypeTraits::MakeNullPtr()
```

Возвращает результат PtrType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает PtrType()
```

<a id="sym-1100377"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Editor/SequencerCore/Public/MVVM/Views/TreeViewTraits.h, строка 42 · function

```
PtrType TListTypeTraits::NullableItemTypeConvertToItemType(const PtrType & InPtr)
```

AST · строки 42–45

```
44 Возвращает InPtr
```

<a id="sym-1100378"></a>

## TListTypeTraits::DebugDump

Source/Editor/SequencerCore/Public/MVVM/Views/TreeViewTraits.h, строка 47 · function

```
FString TListTypeTraits::DebugDump(PtrType InPtr)
```

AST с фрагментами · строки 47–51

```
49 Объявляет — UE::Sequencer::TViewModelPtr<ExtensionType> Pinned = InPtr.Pin();
50 Возвращает Pinned ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)Pinned.AsModel().Get()) : FString(TEXT("nullptr"))
```

<a id="sym-1100379"></a>

## UE::Sequencer::MakeButton

Source/Editor/SequencerCore/Public/MVVM/Views/ViewUtilities.h, строка 19 · prototype

```
TSharedRef<SWidget> UE::Sequencer::MakeButton(FText HoverText,const FSlateBrush * Image,const FOnClicked & HandleClicked,const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099153)

<a id="sym-1100380"></a>

## UE::Sequencer::MakeButton

Source/Editor/SequencerCore/Public/MVVM/Views/ViewUtilities.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::Sequencer::MakeButton(FText HoverText,const FSlateBrush * Image,const FOnGetContent & HandleGetMenuContent,const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099154)

<a id="sym-1100381"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Public/MVVM/Views/ViewUtilities.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnClicked & HandleClicked,const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099155)

<a id="sym-1100382"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Public/MVVM/Views/ViewUtilities.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnGetContent & HandleGetMenuContent,const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099156)

<a id="sym-1100383"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Public/MVVM/Views/ViewUtilities.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnClicked & OnClicked,const TAttribute<bool> & HoverState,const TAttribute<bool> & IsEnabled)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099158)

<a id="sym-1100384"></a>

## UE::Sequencer::MakeAddButton

Source/Editor/SequencerCore/Public/MVVM/Views/ViewUtilities.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::Sequencer::MakeAddButton(FText HoverText,const FOnGetContent & HandleGetMenuContent,const TAttribute<bool> & HoverState,const TAttribute<bool> & IsEnabled)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099157)

<a id="sym-1100385"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FSequencerOutlinerSelectionChanged)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FSequencerOutlinerSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1100386"></a>

## USequencerOutlinerScriptingObject::Initialize

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 28 · prototype

```
void USequencerOutlinerScriptingObject::Initialize(UE::Sequencer::TViewModelPtr<UE::Sequencer::FOutlinerViewModel> InOutliner)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099159)

<a id="sym-1100387"></a>

## USequencerOutlinerScriptingObject::GetRootNode

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 31 · prototype

```
FSequencerViewModelScriptingStruct USequencerOutlinerScriptingObject::GetRootNode() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099161)

<a id="sym-1100388"></a>

## USequencerOutlinerScriptingObject::GetChildren

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 34 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetChildren(FSequencerViewModelScriptingStruct Node,FName TypeName=NAME_None) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099162)

<a id="sym-1100389"></a>

## USequencerOutlinerScriptingObject::GetSelection

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 37 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetSelection() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099163)

<a id="sym-1100390"></a>

## USequencerOutlinerScriptingObject::SetSelection

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 40 · prototype

```
void USequencerOutlinerScriptingObject::SetSelection(const TArray<FSequencerViewModelScriptingStruct> & InSelection)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099164)

<a id="sym-1100391"></a>

## USequencerOutlinerScriptingObject::GetMuteNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 44 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetMuteNodes()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099165)

Комментарий исходника

```
Mute
```

<a id="sym-1100392"></a>

## USequencerOutlinerScriptingObject::SetMuteNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 47 · prototype

```
void USequencerOutlinerScriptingObject::SetMuteNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInMuted)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099166)

<a id="sym-1100393"></a>

## USequencerOutlinerScriptingObject::GetSoloNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 51 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetSoloNodes()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099167)

Комментарий исходника

```
Solo
```

<a id="sym-1100394"></a>

## USequencerOutlinerScriptingObject::SetSoloNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 54 · prototype

```
void USequencerOutlinerScriptingObject::SetSoloNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInSoloed)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099168)

<a id="sym-1100395"></a>

## USequencerOutlinerScriptingObject::GetDeactivatedNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 58 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetDeactivatedNodes()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099169)

Комментарий исходника

```
Deactivated
```

<a id="sym-1100396"></a>

## USequencerOutlinerScriptingObject::SetDeactivatedNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 61 · prototype

```
void USequencerOutlinerScriptingObject::SetDeactivatedNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInDeactivated)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099170)

<a id="sym-1100397"></a>

## USequencerOutlinerScriptingObject::GetLockedNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 65 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetLockedNodes()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099171)

Комментарий исходника

```
Locked
```

<a id="sym-1100398"></a>

## USequencerOutlinerScriptingObject::SetLockedNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 68 · prototype

```
void USequencerOutlinerScriptingObject::SetLockedNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInLocked)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099172)

<a id="sym-1100399"></a>

## USequencerOutlinerScriptingObject::GetPinnedNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 72 · prototype

```
TArray<FSequencerViewModelScriptingStruct> USequencerOutlinerScriptingObject::GetPinnedNodes()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099173)

Комментарий исходника

```
Pinned
```

<a id="sym-1100400"></a>

## USequencerOutlinerScriptingObject::SetPinnedNodes

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 75 · prototype

```
void USequencerOutlinerScriptingObject::SetPinnedNodes(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bInPinned)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099174)

<a id="sym-1100401"></a>

## USequencerOutlinerScriptingObject::SetExpansion

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 79 · prototype

```
void USequencerOutlinerScriptingObject::SetExpansion(const TArray<FSequencerViewModelScriptingStruct> & InNodes,bool bExpanded)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099175)

Комментарий исходника

```
Expansion
```

<a id="sym-1100402"></a>

## USequencerOutlinerScriptingObject::IsExpanded

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 82 · prototype

```
bool USequencerOutlinerScriptingObject::IsExpanded(FSequencerViewModelScriptingStruct InNode) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099176)

<a id="sym-1100403"></a>

## USequencerOutlinerScriptingObject::BroadcastSelectionChanged

Source/Editor/SequencerCore/Public/Scripting/OutlinerScriptingObject.h, строка 90 · prototype

```
void USequencerOutlinerScriptingObject::BroadcastSelectionChanged()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099160)

<a id="sym-1100404"></a>

## USequencerScriptingLayer::Initialize

Source/Editor/SequencerCore/Public/Scripting/SequencerScriptingLayer.h, строка 24 · prototype

```
void USequencerScriptingLayer::Initialize(TSharedPtr<UE::Sequencer::FEditorViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099177)

<a id="sym-1100405"></a>

## FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct

Source/Editor/SequencerCore/Public/Scripting/ViewModelScriptingStruct.h, строка 17 · prototype

```
FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct()
```

[Разбор связанной реализации](symbols-1100.md#sym-1099178)

<a id="sym-1100406"></a>

## FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct

Source/Editor/SequencerCore/Public/Scripting/ViewModelScriptingStruct.h, строка 19 · prototype

```
FSequencerViewModelScriptingStruct::FSequencerViewModelScriptingStruct(UE::Sequencer::FViewModelPtr InViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099179)

<a id="sym-1100407"></a>

## operator ==

Source/Editor/SequencerCore/Public/Scripting/ViewModelScriptingStruct.h, строка 21 · function

```
bool operator ==(const FSequencerViewModelScriptingStruct & A,const FSequencerViewModelScriptingStruct & B)
```

Результат определяет оператор == для левого операнда A.WeakViewModel и правого операнда B.WeakViewModel.

AST · строки 21–24

```
23 Возвращает A.WeakViewModel == B.WeakViewModel
```

<a id="sym-1100408"></a>

## USequencerViewModelStructExtensions::GetLabel

Source/Editor/SequencerCore/Public/Scripting/ViewModelScriptingStruct.h, строка 53 · prototype

```
FString USequencerViewModelStructExtensions::GetLabel(const FSequencerViewModelScriptingStruct & ViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099180)

<a id="sym-1100409"></a>

## USequencerViewModelStructExtensions::GetPath

Source/Editor/SequencerCore/Public/Scripting/ViewModelScriptingStruct.h, строка 56 · prototype

```
FString USequencerViewModelStructExtensions::GetPath(const FSequencerViewModelScriptingStruct & ViewModel)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099181)

<a id="sym-1100410"></a>

## UE::Sequencer::INonLinearTimeTransform::~INonLinearTimeTransform

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 14 · prototype

```
UE::Sequencer::INonLinearTimeTransform::~INonLinearTimeTransform()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100411"></a>

## UE::Sequencer::INonLinearTimeTransform::SourceToView

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 16 · prototype

```
double UE::Sequencer::INonLinearTimeTransform::SourceToView(double Seconds) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100412"></a>

## UE::Sequencer::INonLinearTimeTransform::ViewToSource

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 17 · prototype

```
double UE::Sequencer::INonLinearTimeTransform::ViewToSource(double Source) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100413"></a>

## UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 29 · prototype

```
UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace(const FGeometry & AllottedGeometry,const TRange<double> & InLocalViewRange,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099189)

<a id="sym-1100414"></a>

## UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 31 · prototype

```
UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace(float WidthPx,const TRange<double> & InLocalViewRange,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-1100.md#sym-1099190)

<a id="sym-1100415"></a>

## UE::Sequencer::FTimeToPixelSpace::CreateNonLinear

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 33 · prototype

```
FTimeToPixelSpace UE::Sequencer::FTimeToPixelSpace::CreateNonLinear(TSharedPtr<INonLinearTimeTransform> InNonLinearTransform) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099191)

<a id="sym-1100416"></a>

## UE::Sequencer::FTimeToPixelSpace::SecondsToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 41 · prototype

```
float UE::Sequencer::FTimeToPixelSpace::SecondsToPixel(double Time) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099192)

Комментарий исходника

```
Converts a time to a pixel point relative to the geometry of a widget (passed into the constructor)

@param Time	The time to convert
@return The pixel equivalent of the time
```

<a id="sym-1100417"></a>

## UE::Sequencer::FTimeToPixelSpace::SecondsDeltaToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 49 · prototype

```
float UE::Sequencer::FTimeToPixelSpace::SecondsDeltaToPixel(double TimeDelta) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099193)

Комментарий исходника

```
Converts a time delta to a pixel delta

@param TimeDelta  The time delta to convert
@return           The pixel equivalent of the delta time
```

<a id="sym-1100418"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelToSeconds

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 57 · prototype

```
double UE::Sequencer::FTimeToPixelSpace::PixelToSeconds(float PixelX) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099194)

Комментарий исходника

```
Converts a pixel value to time 

@param PixelX The x value of a pixel coordinate relative to the geometry that was passed into the constructor.
@return The time where the pixel is located
```

<a id="sym-1100419"></a>

## UE::Sequencer::FTimeToPixelSpace::FrameToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 65 · prototype

```
float UE::Sequencer::FTimeToPixelSpace::FrameToPixel(const FFrameTime & Time) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099195)

Комментарий исходника

```
Converts a frame time to a pixel point relative to the geometry of a widget (passed into the constructor)

@param Time The time to convert
@return The pixel equivalent of the frame time
```

<a id="sym-1100420"></a>

## UE::Sequencer::FTimeToPixelSpace::FrameDeltaToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 73 · prototype

```
float UE::Sequencer::FTimeToPixelSpace::FrameDeltaToPixel(const FFrameTime & TimeDelta) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099196)

Комментарий исходника

```
Converts a frame delta value to pixel delta

@param TimeDelta   The time delta to convert
@return            The pixel equivalent of the delta time
```

<a id="sym-1100421"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelToFrame

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 81 · prototype

```
FFrameTime UE::Sequencer::FTimeToPixelSpace::PixelToFrame(float PixelX) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099197)

Комментарий исходника

```
Converts a pixel value to frame time 

@param PixelX The x value of a pixel coordinate relative to the geometry that was passed into the constructor.
@return The frame time where the pixel is located
```

<a id="sym-1100422"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelDeltaToFrame

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 89 · prototype

```
FFrameTime UE::Sequencer::FTimeToPixelSpace::PixelDeltaToFrame(float PixelDelta) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099198)

Комментарий исходника

```
Converts a pixel delta value to delta frame time 

@param PixelDelta The delta value in pixel space
@return The equivalent delta frame time
```

<a id="sym-1100423"></a>

## UE::Sequencer::FTimeToPixelSpace::PixelDeltaToSeconds

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 97 · prototype

```
double UE::Sequencer::FTimeToPixelSpace::PixelDeltaToSeconds(float PixelDelta) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099199)

Комментарий исходника

```
Converts a pixel delta value to delta seconds time 

@param PixelDelta The delta value in pixel space
@return The equivalent delta time in seconds
```

<a id="sym-1100424"></a>

## UE::Sequencer::FTimeToPixelSpace::GetTickResolution

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 102 · prototype

```
FFrameRate UE::Sequencer::FTimeToPixelSpace::GetTickResolution() const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099200)

Комментарий исходника

```
Retrieve the tick resolution of the current sequence
```

<a id="sym-1100425"></a>

## UE::Sequencer::FTimeToPixelSpace::RelativeTo

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 107 · prototype

```
FTimeToPixelSpace UE::Sequencer::FTimeToPixelSpace::RelativeTo(const FFrameTime & FrameZero) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099201)

Комментарий исходника

```
Make this converter relative to the specified time (ie, such that pixel 0 == FrameAmount)
```

<a id="sym-1100426"></a>

## UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 112 · function

```
UE::Sequencer::FTimeToPixelSpace::FTimeToPixelSpace()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1100427"></a>

## FTimeToPixel::FTimeToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 134 · prototype

```
FTimeToPixel::FTimeToPixel()
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1100428"></a>

## FTimeToPixel::FTimeToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 136 · function

```
FTimeToPixel::FTimeToPixel(const FGeometry & AllottedGeometry,const TRange<double> & InLocalViewRange,const FFrameRate & InTickResolution)
```

AST · строки 136–139

```
137 Инициализирует — : UE::Sequencer::FTimeToPixelSpace(AllottedGeometry.GetLocalSize().X, InLocalViewRange, InTickResolution)
138 Пустое тело функции.
```

<a id="sym-1100429"></a>

## FTimeToPixel::FTimeToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 141 · function

```
FTimeToPixel::FTimeToPixel(float WidthPx,const TRange<double> & InLocalViewRange,const FFrameRate & InTickResolution)
```

AST · строки 141–144

```
142 Инициализирует — : UE::Sequencer::FTimeToPixelSpace(WidthPx, InLocalViewRange, InTickResolution)
143 Пустое тело функции.
```

<a id="sym-1100430"></a>

## FTimeToPixel::FTimeToPixel

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 146 · function

```
FTimeToPixel::FTimeToPixel(const UE::Sequencer::FTimeToPixelSpace & InOther)
```

AST · строки 146–149

```
147 Инициализирует — : UE::Sequencer::FTimeToPixelSpace(InOther)
148 Пустое тело функции.
```

<a id="sym-1100431"></a>

## FTimeToPixel::CreateNonLinear

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 151 · function

```
FTimeToPixel FTimeToPixel::CreateNonLinear(TSharedPtr<UE::Sequencer::INonLinearTimeTransform> InNonLinearTransform) const
```

AST · строки 151–156

```
153 Объявляет — FTimeToPixel Copy = *this;
154 Записывает в Copy.NonLinearTransform значение InNonLinearTransform
155 Возвращает Copy
```

<a id="sym-1100432"></a>

## FTimeToPixel::operator =

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 158 · function

```
FTimeToPixel & FTimeToPixel::operator =(const UE::Sequencer::FTimeToPixelSpace & InOther)
```

Границы Ctags · строки 158–162

```
160 Записывает в static_cast<UE::Sequencer::FTimeToPixelSpace&>(*this) значение InOther
161 Возвращает *this
```

<a id="sym-1100433"></a>

## FTimeToPixel::RelativeTo

Source/Editor/SequencerCore/Public/TimeToPixel.h, строка 167 · prototype

```
FTimeToPixel FTimeToPixel::RelativeTo(const FFrameTime & FrameZero) const
```

[Разбор связанной реализации](symbols-1100.md#sym-1099202)

Комментарий исходника

```
Make this converter relative to the specified time (ie, such that pixel 0 == FrameAmount)
```

<a id="sym-1100434"></a>

## ITimeSliderController::GetViewRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 7 · function

```
FAnimatedRange ITimeSliderController::GetViewRange() const
```

Возвращает результат FAnimatedRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FAnimatedRange()
```

<a id="sym-1100435"></a>

## ITimeSliderController::GetClampRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 12 · function

```
FAnimatedRange ITimeSliderController::GetClampRange() const
```

Возвращает результат FAnimatedRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FAnimatedRange()
```

<a id="sym-1100436"></a>

## ITimeSliderController::GetPlayRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 17 · function

```
TRange<FFrameNumber> ITimeSliderController::GetPlayRange() const
```

AST · строки 17–20

```
19 Возвращает TRange<FFrameNumber>()
```

<a id="sym-1100437"></a>

## ITimeSliderController::GetTimeBounds

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 22 · function

```
TRange<FFrameNumber> ITimeSliderController::GetTimeBounds() const
```

AST · строки 22–25

```
24 Возвращает TRange<FFrameNumber>()
```

<a id="sym-1100438"></a>

## ITimeSliderController::GetSelectionRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 27 · function

```
TRange<FFrameNumber> ITimeSliderController::GetSelectionRange() const
```

AST · строки 27–30

```
29 Возвращает TRange<FFrameNumber>()
```

<a id="sym-1100439"></a>

## ITimeSliderController::GetScrubPosition

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 32 · function

```
FFrameTime ITimeSliderController::GetScrubPosition() const
```

Возвращает результат FFrameTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FFrameTime()
```

<a id="sym-1100440"></a>

## ITimeSliderController::SetScrubPosition

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 37 · function

```
void ITimeSliderController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1100441"></a>

## ITimeSliderController::SetStoppedPosition

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 41 · function

```
void ITimeSliderController::SetStoppedPosition(FFrameTime InTime)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1100442"></a>

## ITimeSliderController::SetViewRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 45 · function

```
void ITimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1100443"></a>

## ITimeSliderController::SetClampRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 49 · function

```
void ITimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1100444"></a>

## ITimeSliderController::SetPlayRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 53 · function

```
void ITimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1100445"></a>

## ITimeSliderController::SetSelectionRange

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 57 · function

```
void ITimeSliderController::SetSelectionRange(const TRange<FFrameNumber> & NewRange)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1100446"></a>

## ITimeSliderController::SetPlaybackStatus

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 61 · function

```
void ITimeSliderController::SetPlaybackStatus(ETimeSliderPlaybackStatus InStatus)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1100447"></a>

## ITimeSliderController::GetPlaybackStatus

Source/Editor/SequencerWidgets/Private/ITimeSlider.cpp, строка 65 · function

```
ETimeSliderPlaybackStatus ITimeSliderController::GetPlaybackStatus() const
```

AST · строки 65–68

```
67 Возвращает ETimeSliderPlaybackStatus::Stopped
```

<a id="sym-1100448"></a>

## SSequencerTimeSlider::Construct

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 16 · function

```
void SSequencerTimeSlider::Construct(const SSequencerTimeSlider::FArguments & InArgs,TSharedRef<ITimeSliderController> InTimeSliderController)
```

AST · строки 16–20

```
18 Записывает в TimeSliderController значение InTimeSliderController
19 Записывает в bMirrorLabels значение InArgs._MirrorLabels
```

<a id="sym-1100449"></a>

## SSequencerTimeSlider::OnPaint

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 22 · function

```
int32 SSequencerTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 22–27

```
24 Объявляет — int32 NewLayer = TimeSliderController->OnPaintTimeSlider( bMirrorLabels, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
26 Возвращает FMath::Max( NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) ) )
```

<a id="sym-1100450"></a>

## SSequencerTimeSlider::OnMouseEnter

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 29 · function

```
void SSequencerTimeSlider::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление TimeSliderController->OnMouseEnter с аргументами  *this, MyGeometry, MouseEvent . Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает TimeSliderController->OnMouseEnter( *this, MyGeometry, MouseEvent )
```

<a id="sym-1100451"></a>

## SSequencerTimeSlider::OnMouseLeave

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 34 · function

```
void SSequencerTimeSlider::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление TimeSliderController->OnMouseLeave с аргументами  *this, MouseEvent . Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает TimeSliderController->OnMouseLeave( *this, MouseEvent )
```

<a id="sym-1100452"></a>

## SSequencerTimeSlider::OnMouseButtonDown

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 39 · function

```
FReply SSequencerTimeSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 39–43

```
41 Вызывает TimeSliderController->OnTimeSliderMouseButtonDown( *this, MyGeometry, MouseEvent )
42 Возвращает FReply::Handled().CaptureMouse(AsShared()).PreventThrottling()
```

<a id="sym-1100453"></a>

## SSequencerTimeSlider::OnMouseButtonUp

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 45 · function

```
FReply SSequencerTimeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnTimeSliderMouseButtonUp с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TimeSliderController->OnTimeSliderMouseButtonUp( *this, MyGeometry, MouseEvent )
```

<a id="sym-1100454"></a>

## SSequencerTimeSlider::OnMouseMove

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 50 · function

```
FReply SSequencerTimeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnTimeSliderMouseMove с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TimeSliderController->OnTimeSliderMouseMove( *this, MyGeometry, MouseEvent )
```

<a id="sym-1100455"></a>

## SSequencerTimeSlider::OnMouseButtonDoubleClick

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 55 · function

```
FReply SSequencerTimeSlider::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseButtonDoubleClick с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TimeSliderController->OnMouseButtonDoubleClick( *this, MyGeometry, MouseEvent )
```

<a id="sym-1100456"></a>

## SSequencerTimeSlider::ComputeDesiredSize

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 60 · function

```
FVector2D SSequencerTimeSlider::ComputeDesiredSize(float) const
```

AST · строки 60–63

```
62 Возвращает FVector2D(100, TimeSliderController->ComputeHeight())
```

<a id="sym-1100457"></a>

## SSequencerTimeSlider::OnMouseWheel

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 65 · function

```
FReply SSequencerTimeSlider::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnTimeSliderMouseWheel с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает TimeSliderController->OnTimeSliderMouseWheel( *this, MyGeometry, MouseEvent )
```

<a id="sym-1100458"></a>

## SSequencerTimeSlider::OnCursorQuery

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 70 · function

```
FCursorReply SSequencerTimeSlider::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат TimeSliderController->OnCursorQuery с аргументами  *this, MyGeometry, CursorEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TimeSliderController->OnCursorQuery( *this, MyGeometry, CursorEvent )
```

<a id="sym-1100459"></a>

## SSequencerTimeSlider::OnFocusLost

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.cpp, строка 75 · function

```
void SSequencerTimeSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление TimeSliderController->OnFocusLost с аргументами  *this, InFocusEvent . Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает TimeSliderController->OnFocusLost( *this, InFocusEvent )
```

<a id="sym-1100460"></a>

## SSequencerTimeSlider::SLATE_BEGIN_ARGS

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 24 · function

```
SSequencerTimeSlider::SLATE_BEGIN_ARGS(SSequencerTimeSlider)
```

AST · строки 24–26

```
25 Инициализирует — : _MirrorLabels( false )
26 Пустое тело функции.
```

<a id="sym-1100461"></a>

## SSequencerTimeSlider::SLATE_ARGUMENT

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 28 · prototype

```
SSequencerTimeSlider::SLATE_ARGUMENT(bool,MirrorLabels)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If we should mirror the labels on the timeline
```

<a id="sym-1100462"></a>

## SSequencerTimeSlider::ComputeDesiredSize

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 41 · prototype

```
FVector2D SSequencerTimeSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100456)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1100463"></a>

## SSequencerTimeSlider::OnPaint

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 42 · prototype

```
int32 SSequencerTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100449)

<a id="sym-1100464"></a>

## SSequencerTimeSlider::OnMouseEnter

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 43 · prototype

```
void SSequencerTimeSlider::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100450)

<a id="sym-1100465"></a>

## SSequencerTimeSlider::OnMouseLeave

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 44 · prototype

```
void SSequencerTimeSlider::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100451)

<a id="sym-1100466"></a>

## SSequencerTimeSlider::OnMouseButtonDown

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 45 · prototype

```
FReply SSequencerTimeSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100452)

<a id="sym-1100467"></a>

## SSequencerTimeSlider::OnMouseButtonUp

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 46 · prototype

```
FReply SSequencerTimeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100453)

<a id="sym-1100468"></a>

## SSequencerTimeSlider::OnMouseButtonDoubleClick

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 47 · prototype

```
FReply SSequencerTimeSlider::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100455)

<a id="sym-1100469"></a>

## SSequencerTimeSlider::OnMouseMove

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 48 · prototype

```
FReply SSequencerTimeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100454)

<a id="sym-1100470"></a>

## SSequencerTimeSlider::OnMouseWheel

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 49 · prototype

```
FReply SSequencerTimeSlider::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100457)

<a id="sym-1100471"></a>

## SSequencerTimeSlider::OnCursorQuery

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 50 · prototype

```
FCursorReply SSequencerTimeSlider::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100458)

<a id="sym-1100472"></a>

## SSequencerTimeSlider::OnFocusLost

Source/Editor/SequencerWidgets/Private/SSequencerTimeSlider.h, строка 51 · prototype

```
void SSequencerTimeSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100459)

<a id="sym-1100473"></a>

## STimeRange::Construct

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 38 · function

```
void STimeRange::Construct(const STimeRange::FArguments & InArgs,TSharedRef<ITimeSliderController> InTimeSliderController)
```

AST · строки 38–251

```
40 Записывает в TimeSliderController значение InTimeSliderController
41 Записывает в PlaybackRangeStartColor значение InArgs._PlaybackRangeStartColor
42 Записывает в PlaybackRangeEndColor значение InArgs._PlaybackRangeEndColor
44 Объявляет — TSharedRef<SWidget> WorkingRangeStart = SNullWidget::NullWidget, WorkingRangeEnd = SNullWidget::NullWidget;
45 Если (InArgs._ShowWorkingRange)
47   Записывает в WorkingRangeStart значение SNew(SSpinBox<double>) .IsEnabled(InArgs._EnableWorkingRange) .Value(this, &STimeRange::WorkingStartTime) .ToolTipText(LOCTEXT("WorkingRangeStart", "Working Range Start")) .OnValueCommitted(this, &STimeRange::OnWorkingStartTimeCommitted) .OnValueChanged(this, &STimeRange::OnWorkingStartTimeChanged) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(InArgs._NumericTypeInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &STimeRange::GetSpinboxDelta) .LinearDeltaSensitivity(25)
61   Записывает в WorkingRangeEnd значение SNew(SSpinBox<double>) .IsEnabled(InArgs._EnableWorkingRange) .Value(this, &STimeRange::WorkingEndTime) .ToolTipText(LOCTEXT("WorkingRangeEnd", "Working Range End")) .OnValueCommitted( this, &STimeRange::OnWorkingEndTimeCommitted ) .OnValueChanged( this, &STimeRange::OnWorkingEndTimeChanged ) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(InArgs._NumericTypeInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &STimeRange::GetSpinboxDelta) .LinearDeltaSensitivity(25)
76 Объявляет — TSharedRef<SWidget> ViewRangeStart = SNullWidget::NullWidget, ViewRangeEnd = SNullWidget::NullWidget;
77 Если (InArgs._ShowViewRange)
79   Записывает в ViewRangeStart значение SNew(SSpinBox<double>) .IsEnabled(InArgs._EnableViewRange) .Value(this, &STimeRange::ViewStartTime) .ToolTipText(LOCTEXT("ViewStartTimeTooltip", "View Range Start Time")) .OnValueCommitted( this, &STimeRange::OnViewStartTimeCommitted ) .OnValueChanged( this, &STimeRange::OnViewStartTimeChanged ) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(InArgs._NumericTypeInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &STimeRange::GetSpinboxDelta) .LinearDeltaSensitivity(25)
94   Записывает в ViewRangeEnd значение SNew(SSpinBox<double>) .IsEnabled(InArgs._EnableViewRange) .Value(this, &STimeRange::ViewEndTime) .ToolTipText(LOCTEXT("ViewEndTimeTooltip", "View Range End Time")) .OnValueCommitted( this, &STimeRange::OnViewEndTimeCommitted ) .OnValueChanged( this, &STimeRange::OnViewEndTimeChanged ) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(InArgs._NumericTypeInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &STimeRange::GetSpinboxDelta) .LinearDeltaSensitivity(25)
109 Объявляет — TSharedRef<SWidget> PlaybackRangeStart = SNullWidget::NullWidget, PlaybackRangeEnd = SNullWidget::NullWidget;
110 Если (InArgs._ShowPlaybackRange)
112   Записывает в PlaybackRangeStart значение SNew(SSpinBox<double>) .IsEnabled(InArgs._EnablePlaybackRange) .Value(this, &STimeRange::PlayStartTime) .ToolTipText(LOCTEXT("PlayStartTimeTooltip", "Playback Range Start Time")) .OnValueCommitted(this, &STimeRange::OnPlayStartTimeCommitted) .OnValueChanged(this, &STimeRange::OnPlayStartTimeChanged) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(InArgs._NumericTypeInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &STimeRange::GetSpinboxDelta) .LinearDeltaSensitivity(25)
127   Записывает в PlaybackRangeEnd значение SNew(SSpinBox<double>) .IsEnabled(InArgs._EnablePlaybackRange) .Value(this, &STimeRange::PlayEndTime) .ToolTipText(LOCTEXT("PlayEndTimeTooltip", "Playback Range Stop Time")) .OnValueCommitted( this, &STimeRange::OnPlayEndTimeCommitted ) .OnValueChanged( this, &STimeRange::OnPlayEndTimeChanged ) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(InArgs._NumericTypeInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &STimeRange::GetSpinboxDelta) .LinearDeltaSensitivity(25)
142 Операция — this->ChildSlot .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SBox) .Visibility(InArgs._ShowWorkingRange ? EVisibility::Visible : EVisibility::Collapsed) .MinDesiredWidth(64.f) .HAlign(HAlign_Center) [ WorkingRangeStart ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SBox) .MinDesiredWidth(64.f) .HAlign(HAlign_Center) .Visibility(InArgs._ShowPlaybackRange ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SBorder) .Padding(0.f) .BorderImage(nullptr) .ForegroundColor(PlaybackRangeStartColor) [ PlaybackRangeStart ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SBox) .Visibility(InArgs._ShowViewRange ? EVisibility::Visible : EVisibility::Collapsed) .MinDesiredWidth(64.f) .HAlign(HAlign_Center) [ ViewRangeStart ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 4.0f) .VAlign(VAlign_Center) [ InArgs._CenterContent.Widget ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SBox) .Visibility(InArgs._ShowViewRange ? EVisibility::Visible : EVisibility::Collapsed) .MinDesiredWidth(64.f) .HAlign(HAlign_Center) [ ViewRangeEnd ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SBox) .MinDesiredWidth(64.f) .HAlign(HAlign_Center) .Visibility(InArgs._ShowPlaybackRange ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SBorder) .Padding(0.f) .BorderImage(nullptr) .ForegroundColor(PlaybackRangeEndColor) [ PlaybackRangeEnd ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(SBox) .MinDesiredWidth(64.f) .HAlign(HAlign_Center) .Visibility(InArgs._ShowWorkingRange ? EVisibility::Visible : EVisibility::Collapsed) [ WorkingRangeEnd ] ] ]
```

<a id="sym-1100474"></a>

## STimeRange::WorkingStartTime

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 253 · function

```
double STimeRange::WorkingStartTime() const
```

AST · строки 253–258

```
255 Объявляет — FFrameRate Rate = TimeSliderController->GetTickResolution();
256 Объявляет — FFrameTime Time = TimeSliderController->GetClampRange().GetLowerBoundValue() * Rate;
257 Возвращает Time.GetFrame().Value
```

<a id="sym-1100475"></a>

## STimeRange::WorkingEndTime

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 260 · function

```
double STimeRange::WorkingEndTime() const
```

AST · строки 260–265

```
262 Объявляет — FFrameRate Rate = TimeSliderController->GetTickResolution();
263 Объявляет — FFrameTime Time = TimeSliderController->GetClampRange().GetUpperBoundValue() * Rate;
264 Возвращает Time.GetFrame().Value
```

<a id="sym-1100476"></a>

## STimeRange::ViewStartTime

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 267 · function

```
double STimeRange::ViewStartTime() const
```

AST · строки 267–274

```
269 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
272 Объявляет — FFrameTime Time = TimeSliderController->GetViewRange().GetLowerBoundValue() * TickResolution;
273 Возвращает Time.GetFrame().Value
```

<a id="sym-1100477"></a>

## STimeRange::ViewEndTime

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 276 · function

```
double STimeRange::ViewEndTime() const
```

AST · строки 276–283

```
278 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
281 Объявляет — FFrameTime Time = TimeSliderController->GetViewRange().GetUpperBoundValue() * TickResolution;
282 Возвращает Time.GetFrame().Value
```

<a id="sym-1100478"></a>

## STimeRange::GetSpinboxDelta

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 285 · function

```
double STimeRange::GetSpinboxDelta() const
```

AST · строки 285–288

```
287 Возвращает TimeSliderController->GetTickResolution().AsDecimal() * TimeSliderController->GetDisplayRate().AsInterval()
```

<a id="sym-1100479"></a>

## STimeRange::PlayStartTime

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 290 · function

```
double STimeRange::PlayStartTime() const
```

AST · строки 290–294

```
292 Объявляет — FFrameNumber LowerBound = UE::MovieScene::DiscreteInclusiveLower(TimeSliderController->GetPlayRange());
293 Возвращает LowerBound.Value
```

<a id="sym-1100480"></a>

## STimeRange::PlayEndTime

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 296 · function

```
double STimeRange::PlayEndTime() const
```

AST · строки 296–300

```
298 Объявляет — FFrameNumber UpperBound = UE::MovieScene::DiscreteExclusiveUpper(TimeSliderController->GetPlayRange());
299 Возвращает UpperBound.Value
```

<a id="sym-1100481"></a>

## STimeRange::OnWorkingStartTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 302 · function

```
void STimeRange::OnWorkingStartTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

Передаёт управление OnWorkingStartTimeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает OnWorkingStartTimeChanged(NewValue)
```

<a id="sym-1100482"></a>

## STimeRange::OnWorkingEndTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 307 · function

```
void STimeRange::OnWorkingEndTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

Передаёт управление OnWorkingEndTimeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает OnWorkingEndTimeChanged(NewValue)
```

<a id="sym-1100483"></a>

## STimeRange::OnViewStartTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 312 · function

```
void STimeRange::OnViewStartTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

Передаёт управление OnViewStartTimeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает OnViewStartTimeChanged(NewValue)
```

<a id="sym-1100484"></a>

## STimeRange::OnViewEndTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 317 · function

```
void STimeRange::OnViewEndTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

Передаёт управление OnViewEndTimeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает OnViewEndTimeChanged(NewValue)
```

<a id="sym-1100485"></a>

## STimeRange::OnPlayStartTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 322 · function

```
void STimeRange::OnPlayStartTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

Передаёт управление OnPlayStartTimeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает OnPlayStartTimeChanged(NewValue)
```

<a id="sym-1100486"></a>

## STimeRange::OnPlayEndTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 327 · function

```
void STimeRange::OnPlayEndTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

Передаёт управление OnPlayEndTimeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает OnPlayEndTimeChanged(NewValue)
```

<a id="sym-1100487"></a>

## STimeRange::OnWorkingStartTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 332 · function

```
void STimeRange::OnWorkingStartTimeChanged(double NewValue)
```

AST · строки 332–344

```
334 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
335 Объявляет — double Time = TickResolution.AsSeconds(FFrameTime::FromDecimal(NewValue));
338 Вызывает TimeSliderController->SetClampRange(Time, TimeSliderController->GetClampRange().GetUpperBoundValue())
340 Если (Time > TimeSliderController->GetViewRange().GetLowerBoundValue())
342   Вызывает OnViewStartTimeChanged(NewValue)
```

<a id="sym-1100488"></a>

## STimeRange::OnWorkingEndTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 346 · function

```
void STimeRange::OnWorkingEndTimeChanged(double NewValue)
```

AST · строки 346–358

```
348 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
349 Объявляет — double Time = TickResolution.AsSeconds(FFrameTime::FromDecimal(NewValue));
352 Вызывает TimeSliderController->SetClampRange(TimeSliderController->GetClampRange().GetLowerBoundValue(), Time)
354 Если (Time < TimeSliderController->GetViewRange().GetUpperBoundValue())
356   Вызывает OnViewEndTimeChanged(NewValue)
```

<a id="sym-1100489"></a>

## STimeRange::OnViewStartTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 360 · function

```
void STimeRange::OnViewStartTimeChanged(double NewValue)
```

AST · строки 360–389

```
362 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
363 Объявляет — double Time = TickResolution.AsSeconds(FFrameTime::FromDecimal(NewValue));
365 Объявляет — double ViewStartTime = TimeSliderController->GetViewRange().GetLowerBoundValue();
366 Объявляет — double ViewEndTime = TimeSliderController->GetViewRange().GetUpperBoundValue();
368 Объявляет — double ClampStartTime = TimeSliderController.Get()->GetClampRange().GetLowerBoundValue();
369 Объявляет — double ClampEndTime = TimeSliderController.Get()->GetClampRange().GetUpperBoundValue();
371 Если (Time >= ViewEndTime)
373   Объявляет — double ViewDuration = ViewEndTime - ViewStartTime;
374   Записывает в ViewEndTime значение Time + ViewDuration
376   Если (ViewEndTime > TimeSliderController.Get()->GetClampRange().GetUpperBoundValue())
378     Вызывает TimeSliderController->SetClampRange(TimeSliderController->GetClampRange().GetLowerBoundValue(), ViewEndTime)
383 Если (Time < TimeSliderController.Get()->GetClampRange().GetLowerBoundValue())
385   Вызывает TimeSliderController->SetClampRange(Time, TimeSliderController->GetClampRange().GetUpperBoundValue())
388 Вызывает TimeSliderController->SetViewRange(Time, ViewEndTime, EViewRangeInterpolation::Immediate)
```

<a id="sym-1100490"></a>

## STimeRange::OnViewEndTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 392 · function

```
void STimeRange::OnViewEndTimeChanged(double NewValue)
```

AST · строки 392–417

```
394 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
395 Объявляет — double Time = TickResolution.AsSeconds(FFrameTime::FromDecimal(NewValue));
397 Объявляет — double ViewStartTime = TimeSliderController->GetViewRange().GetLowerBoundValue();
398 Объявляет — double ViewEndTime = TimeSliderController->GetViewRange().GetUpperBoundValue();
400 Если (Time <= ViewStartTime)
402   Объявляет — double ViewDuration = ViewEndTime - ViewStartTime;
403   Записывает в ViewStartTime значение Time - ViewDuration
405   Если (ViewStartTime < TimeSliderController.Get()->GetClampRange().GetLowerBoundValue())
407     Вызывает TimeSliderController->SetClampRange(ViewStartTime, TimeSliderController->GetClampRange().GetUpperBoundValue())
411 Если (Time > TimeSliderController->GetClampRange().GetUpperBoundValue())
413   Вызывает TimeSliderController->SetClampRange(TimeSliderController->GetClampRange().GetLowerBoundValue(), Time)
416 Вызывает TimeSliderController->SetViewRange(ViewStartTime, Time, EViewRangeInterpolation::Immediate)
```

<a id="sym-1100491"></a>

## STimeRange::OnPlayStartTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 419 · function

```
void STimeRange::OnPlayStartTimeChanged(double NewValue)
```

AST · строки 419–451

```
421 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
422 Объявляет — FFrameTime Time = FFrameTime::FromDecimal(NewValue);
423 Объявляет — double TimeInSeconds = TickResolution.AsSeconds(Time);
425 Объявляет — TRange<FFrameNumber> PlayRange = TimeSliderController->GetPlayRange();
426 Объявляет — FFrameNumber PlayDuration;
427 Если (Time.FrameNumber >= UE::MovieScene::DiscreteExclusiveUpper(PlayRange))
429   Записывает в PlayDuration значение UE::MovieScene::DiscreteExclusiveUpper(PlayRange) - UE::MovieScene::DiscreteInclusiveLower(PlayRange)
431 Иначе
433   Записывает в PlayDuration значение UE::MovieScene::DiscreteExclusiveUpper(PlayRange) - Time.FrameNumber
436 Вызывает TimeSliderController->SetPlayRange(Time.FrameNumber, PlayDuration.Value)
439 Если (TimeInSeconds < TimeSliderController.Get()->GetClampRange().GetLowerBoundValue())
441   Вызывает OnViewStartTimeChanged(NewValue)
444 Объявляет — FFrameNumber PlayEnd = TimeSliderController->GetPlayRange().GetUpperBoundValue();
445 Объявляет — double PlayEndSeconds = PlayEnd / TickResolution;
447 Если (PlayEndSeconds > TimeSliderController.Get()->GetClampRange().GetUpperBoundValue())
449   Вызывает OnViewEndTimeChanged(TickResolution.AsFrameNumber(PlayEndSeconds).Value)
```

<a id="sym-1100492"></a>

## STimeRange::OnPlayEndTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.cpp, строка 453 · function

```
void STimeRange::OnPlayEndTimeChanged(double NewValue)
```

AST · строки 453–487

```
455 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
456 Объявляет — FFrameTime Time = FFrameTime::FromDecimal(NewValue);
457 Объявляет — double TimeInSeconds = TickResolution.AsSeconds(Time);
459 Объявляет — TRange<FFrameNumber> PlayRange = TimeSliderController->GetPlayRange();
460 Объявляет — FFrameNumber PlayDuration;
461 Объявляет — FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(PlayRange);
462 Если (Time.FrameNumber <= StartFrame)
464   Записывает в PlayDuration значение UE::MovieScene::DiscreteExclusiveUpper(PlayRange) - StartFrame
465   Записывает в StartFrame значение Time.FrameNumber - PlayDuration
467 Иначе
469   Записывает в PlayDuration значение Time.FrameNumber - StartFrame
472 Вызывает TimeSliderController->SetPlayRange(StartFrame, PlayDuration.Value)
475 Если (TimeInSeconds > TimeSliderController->GetClampRange().GetUpperBoundValue())
477   Вызывает OnViewEndTimeChanged(NewValue)
480 Объявляет — FFrameNumber PlayStart = TimeSliderController->GetPlayRange().GetLowerBoundValue();
481 Объявляет — double PlayStartSeconds = PlayStart / TickResolution;
483 Если (PlayStartSeconds < TimeSliderController.Get()->GetClampRange().GetLowerBoundValue())
485   Вызывает OnViewStartTimeChanged(TickResolution.AsFrameNumber(PlayStartSeconds).Value)
```

<a id="sym-1100493"></a>

## STimeRange::SLATE_BEGIN_ARGS

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 16 · function

```
STimeRange::SLATE_BEGIN_ARGS(STimeRange)
```

AST · строки 16–22

```
17 Инициализирует — : _ShowWorkingRange(true) , _ShowViewRange(false) , _ShowPlaybackRange(true) , _PlaybackRangeStartColor(FLinearColor::Red) , _PlaybackRangeEndColor(FLinearColor::Green)
22 Пустое тело функции.
```

<a id="sym-1100494"></a>

## STimeRange::SLATE_ATTRIBUTE

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 24 · prototype

```
STimeRange::SLATE_ATTRIBUTE(TSharedPtr<INumericTypeInterface<double>>,NumericTypeInterface)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Whether to show the working range
```

<a id="sym-1100495"></a>

## STimeRange::GetSpinboxDelta

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 53 · prototype

```
double STimeRange::GetSpinboxDelta() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100478)

<a id="sym-1100496"></a>

## STimeRange::PlayStartTime

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 57 · prototype

```
double STimeRange::PlayStartTime() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100479)

<a id="sym-1100497"></a>

## STimeRange::PlayEndTime

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 58 · prototype

```
double STimeRange::PlayEndTime() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100480)

<a id="sym-1100498"></a>

## STimeRange::OnPlayStartTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 60 · prototype

```
void STimeRange::OnPlayStartTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100485)

<a id="sym-1100499"></a>

## STimeRange::OnPlayEndTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 61 · prototype

```
void STimeRange::OnPlayEndTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100486)

<a id="sym-1100500"></a>

## STimeRange::OnPlayStartTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 63 · prototype

```
void STimeRange::OnPlayStartTimeChanged(double NewValue)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100491)

<a id="sym-1100501"></a>

## STimeRange::OnPlayEndTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 64 · prototype

```
void STimeRange::OnPlayEndTimeChanged(double NewValue)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100492)

<a id="sym-1100502"></a>

## STimeRange::ViewStartTime

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 68 · prototype

```
double STimeRange::ViewStartTime() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100476)

<a id="sym-1100503"></a>

## STimeRange::ViewEndTime

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 69 · prototype

```
double STimeRange::ViewEndTime() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100477)

<a id="sym-1100504"></a>

## STimeRange::OnViewStartTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 71 · prototype

```
void STimeRange::OnViewStartTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100483)

<a id="sym-1100505"></a>

## STimeRange::OnViewEndTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 72 · prototype

```
void STimeRange::OnViewEndTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100484)

<a id="sym-1100506"></a>

## STimeRange::OnViewStartTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 74 · prototype

```
void STimeRange::OnViewStartTimeChanged(double NewValue)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100489)

<a id="sym-1100507"></a>

## STimeRange::OnViewEndTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 75 · prototype

```
void STimeRange::OnViewEndTimeChanged(double NewValue)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100490)

<a id="sym-1100508"></a>

## STimeRange::WorkingStartTime

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 79 · prototype

```
double STimeRange::WorkingStartTime() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100474)

<a id="sym-1100509"></a>

## STimeRange::WorkingEndTime

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 80 · prototype

```
double STimeRange::WorkingEndTime() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100475)

<a id="sym-1100510"></a>

## STimeRange::OnWorkingStartTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 82 · prototype

```
void STimeRange::OnWorkingStartTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100481)

<a id="sym-1100511"></a>

## STimeRange::OnWorkingEndTimeCommitted

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 83 · prototype

```
void STimeRange::OnWorkingEndTimeCommitted(double NewValue,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100482)

<a id="sym-1100512"></a>

## STimeRange::OnWorkingStartTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 85 · prototype

```
void STimeRange::OnWorkingStartTimeChanged(double NewValue)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100487)

<a id="sym-1100513"></a>

## STimeRange::OnWorkingEndTimeChanged

Source/Editor/SequencerWidgets/Private/STimeRange.h, строка 86 · prototype

```
void STimeRange::OnWorkingEndTimeChanged(double NewValue)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100488)

<a id="sym-1100514"></a>

## STimeRangeSlider::Construct

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 29 · function

```
void STimeRangeSlider::Construct(const FArguments & InArgs,TSharedRef<ITimeSliderController> InTimeSliderController)
```

AST · строки 29–36

```
31 Записывает в TimeSliderController значение InTimeSliderController
32 Записывает в LastViewRange значение TimeSliderController->GetViewRange()
34 Вызывает ResetState()
35 Вызывает ResetHoveredState()
```

<a id="sym-1100515"></a>

## STimeRangeSlider::ComputeDragDelta

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 38 · function

```
double STimeRangeSlider::ComputeDragDelta(const FPointerEvent & MouseEvent,double GeometryWidth) const
```

AST · строки 38–53

```
40 Объявляет — double StartTime = 0;
41 Объявляет — double EndTime = 0;
43 Если (TimeSliderController.IsValid())
45   Записывает в StartTime значение TimeSliderController->GetClampRange().GetLowerBoundValue()
46   Записывает в EndTime значение TimeSliderController->GetClampRange().GetUpperBoundValue()
48 Объявляет — double DragDistance = (MouseEvent.GetScreenSpacePosition() - MouseDownPosition).X;
50 Объявляет — const double Width = (GeometryWidth - TimeRangeSliderConstants::HandleSize * 2);
51 Объявляет — const double PixelToUnits = FMath::IsNearlyZero(Width) ? 0 : (EndTime - StartTime) / Width;
52 Возвращает DragDistance * PixelToUnits
```

<a id="sym-1100516"></a>

## STimeRangeSlider::ComputeHandleOffsets

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 55 · function

```
void STimeRangeSlider::ComputeHandleOffsets(double & LeftHandleOffset,double & HandleOffset,double & RightHandleOffset,double GeometryWidth) const
```

AST · строки 55–83

```
57 Объявляет — double StartTime = 0;
58 Объявляет — double InTime = 0;
59 Объявляет — double OutTime = 0;
60 Объявляет — double EndTime = 0;
62 Если (TimeSliderController.IsValid())
64   Записывает в StartTime значение TimeSliderController->GetClampRange().GetLowerBoundValue()
65   Записывает в InTime значение TimeSliderController->GetViewRange().GetLowerBoundValue()
66   Записывает в OutTime значение TimeSliderController->GetViewRange().GetUpperBoundValue()
67   Записывает в EndTime значение TimeSliderController->GetClampRange().GetUpperBoundValue()
70 Объявляет — const double UnitsToPixel = (GeometryWidth - TimeRangeSliderConstants::HandleSize*2) / (EndTime - StartTime);
72 Записывает в LeftHandleOffset значение (InTime - StartTime) * UnitsToPixel
73 Записывает в HandleOffset значение LeftHandleOffset + TimeRangeSliderConstants::HandleSize
74 Записывает в RightHandleOffset значение HandleOffset + (OutTime - InTime) * UnitsToPixel
76 Объявляет — double ScrubberWidth = RightHandleOffset-LeftHandleOffset-TimeRangeSliderConstants::HandleSize;
77 Если (ScrubberWidth < (double)TimeRangeSliderConstants::MinimumScrubberWidth)
79   Записывает в HandleOffset значение HandleOffset - (TimeRangeSliderConstants::MinimumScrubberWidth - ScrubberWidth) / 2.0
80   Записывает в LeftHandleOffset значение HandleOffset - TimeRangeSliderConstants::HandleSize
81   Записывает в RightHandleOffset значение HandleOffset + TimeRangeSliderConstants::MinimumScrubberWidth
```

<a id="sym-1100517"></a>

## STimeRangeSlider::ComputeDesiredSize

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 86 · function

```
FVector2D STimeRangeSlider::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 4.0f * TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FVector2D(4.0f * TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize)
```

<a id="sym-1100518"></a>

## STimeRangeSlider::OnPaint

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 92 · function

```
int32 STimeRangeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 92–140

```
94 Объявляет — const int32 BackgroundLayer = LayerId+1;
95 Объявляет — const int32 SliderBoxLayer = BackgroundLayer+1;
96 Объявляет — const int32 HandleLayer = SliderBoxLayer+1;
98 Объявляет — static const FSlateBrush* RangeHandleLeft = FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.RangeHandleLeft" ) );
99 Объявляет — static const FSlateBrush* RangeHandleRight = FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.RangeHandleRight" ) );
100 Объявляет — static const FSlateBrush* RangeHandle = FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.RangeHandle" ) );
102 Объявляет — double LeftHandleOffset = 0;
103 Объявляет — double HandleOffset = 0;
104 Объявляет — double RightHandleOffset = 0;
105 Вызывает ComputeHandleOffsets(LeftHandleOffset, HandleOffset, RightHandleOffset, AllottedGeometry.GetLocalSize().X)
107 Объявляет — static const FName SelectionColorName("SelectionColor");
108 Объявляет — FLinearColor SelectionColor = FAppStyle::GetSlateColor(SelectionColorName).GetColor(FWidgetStyle());
111 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(RightHandleOffset-LeftHandleOffset-TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize), FSlateLayoutTransform(FVector2f(HandleOffset, 0.0f))), RangeHandle, ESlateDrawEffect::None, (bHandleDragged || bHandleHovered) ? SelectionColor : FLinearColor::Gray)
120 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize), FSlateLayoutTransform(FVector2f(LeftHandleOffset, 0.0f))), RangeHandleLeft, ESlateDrawEffect::None, (bLeftHandleDragged || bLeftHandleHovered) ? SelectionColor : FLinearColor::Gray)
129 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize), FSlateLayoutTransform(FVector2f(RightHandleOffset, 0.0f))), RangeHandleRight, ESlateDrawEffect::None, (bRightHandleDragged || bRightHandleHovered) ? SelectionColor : FLinearColor::Gray)
137 Вызывает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ))
139 Возвращает LayerId
```

<a id="sym-1100519"></a>

## STimeRangeSlider::OnMouseButtonDown

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 142 · function

```
FReply STimeRangeSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 142–167

```
144 Записывает в MouseDownPosition значение MouseEvent.GetScreenSpacePosition()
145 Если (TimeSliderController.IsValid())
147   Записывает в MouseDownViewRange значение TimeSliderController->GetViewRange()
150 Если (bHandleHovered)
152   Записывает в bHandleDragged значение true
153   Возвращает FReply::Handled().CaptureMouse(AsShared())
155 Иначе
155   Если (bLeftHandleHovered)
157     Записывает в bLeftHandleDragged значение true
158     Возвращает FReply::Handled().CaptureMouse(AsShared())
160   Иначе
160     Если (bRightHandleHovered)
162       Записывает в bRightHandleDragged значение true
163       Возвращает FReply::Handled().CaptureMouse(AsShared())
166 Возвращает FReply::Unhandled()
```

<a id="sym-1100520"></a>

## STimeRangeSlider::OnMouseButtonUp

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 169 · function

```
FReply STimeRangeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 169–174

```
171 Вызывает ResetState()
173 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1100521"></a>

## STimeRangeSlider::OnMouseMove

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 176 · function

```
FReply STimeRangeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 176–274

```
178 Если (HasMouseCapture())
180   Объявляет — double DragDelta = ComputeDragDelta(MouseEvent, MyGeometry.GetAbsoluteSize().X);
182   Объявляет — ITimeSliderController* TimeSliderControllerPtr = TimeSliderController.Get();
183   Если (!TimeSliderControllerPtr)
185     Возвращает FReply::Handled()
188   Если (bHandleDragged)
190     Объявляет — double NewIn = MouseDownViewRange.GetLowerBoundValue() + DragDelta;
191     Объявляет — double NewOut = MouseDownViewRange.GetUpperBoundValue() + DragDelta;
193     Объявляет — TRange<double> ClampRange = TimeSliderControllerPtr->GetClampRange();
194     Если (NewIn < ClampRange.GetLowerBoundValue())
196       Записывает в NewIn значение ClampRange.GetLowerBoundValue()
197       Записывает в NewOut значение NewIn + (MouseDownViewRange.GetUpperBoundValue() - MouseDownViewRange.GetLowerBoundValue())
199     Иначе
199       Если (NewOut > ClampRange.GetUpperBoundValue())
201         Записывает в NewOut значение ClampRange.GetUpperBoundValue()
202         Записывает в NewIn значение NewOut - (MouseDownViewRange.GetUpperBoundValue() - MouseDownViewRange.GetLowerBoundValue())
205     Вызывает TimeSliderControllerPtr->SetViewRange(NewIn, NewOut, EViewRangeInterpolation::Immediate)
207   Иначе
207     Если (bLeftHandleDragged || bRightHandleDragged)
209       Объявляет — double NewIn = 0;
210       Объявляет — double NewOut = 0;
212       Если (bLeftHandleDragged)
214         Записывает в NewIn значение MouseDownViewRange.GetLowerBoundValue() + DragDelta
216         Записывает в NewOut значение MouseDownViewRange.GetUpperBoundValue()
217         Если (MouseEvent.IsShiftDown())
219           Обновляет NewOut операцией -= с DragDelta
222       Иначе
224         Записывает в NewIn значение MouseDownViewRange.GetLowerBoundValue()
225         Если (MouseEvent.IsShiftDown())
227           Обновляет NewIn операцией -= с DragDelta
230         Записывает в NewOut значение MouseDownViewRange.GetUpperBoundValue() + DragDelta
235       Если (NewIn >= NewOut)
237         Возвращает FReply::Handled()
240       Вызывает TimeSliderControllerPtr->SetViewRange(NewIn, NewOut, EViewRangeInterpolation::Immediate)
243   Возвращает FReply::Handled()
245 Иначе
247   Вызывает ResetHoveredState()
249   Объявляет — double LeftHandleOffset = 0;
250   Объявляет — double HandleOffset = 0;
251   Объявляет — double RightHandleOffset = 0;
252   Вызывает ComputeHandleOffsets(LeftHandleOffset, HandleOffset, RightHandleOffset, MyGeometry.GetLocalSize().X)
254   Объявляет — FGeometry LeftHandleRect = MyGeometry.MakeChild(FVector2D(TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize), FSlateLayoutTransform(FVector2D(LeftHandleOffset, 0)));
255   Объявляет — FGeometry RightHandleRect = MyGeometry.MakeChild(FVector2D(TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize), FSlateLayoutTransform(FVector2D(RightHandleOffset, 0)));
256   Объявляет — FGeometry HandleRect = MyGeometry.MakeChild(FVector2D(RightHandleOffset-LeftHandleOffset-TimeRangeSliderConstants::HandleSize, TimeRangeSliderConstants::HandleSize), FSlateLayoutTransform(FVector2D(HandleOffset, 0)));
258   Объявляет — FVector2D LocalMousePosition = MouseEvent.GetScreenSpacePosition();
260   Если (HandleRect.IsUnderLocation(LocalMousePosition))
262     Записывает в bHandleHovered значение true
264   Иначе
264     Если (LeftHandleRect.IsUnderLocation(LocalMousePosition))
266       Записывает в bLeftHandleHovered значение true
268     Иначе
268       Если (RightHandleRect.IsUnderLocation(LocalMousePosition))
270         Записывает в bRightHandleHovered значение true
273 Возвращает FReply::Unhandled()
```

<a id="sym-1100522"></a>

## STimeRangeSlider::OnMouseLeave

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 276 · function

```
void STimeRangeSlider::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 276–284

```
278 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
280 Если (!HasMouseCapture())
282   Вызывает ResetHoveredState()
```

<a id="sym-1100523"></a>

## STimeRangeSlider::OnMouseButtonDoubleClick

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 286 · function

```
FReply STimeRangeSlider::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 286–316

```
288 Вызывает ResetState()
290 Вызывает OnMouseMove(MyGeometry, MouseEvent)
292 Если (bHandleHovered)
294   Если (TimeSliderController.IsValid())
296     Если (FMath::IsNearlyEqual(TimeSliderController->GetViewRange().GetLowerBoundValue(), TimeSliderController->GetClampRange().GetLowerBoundValue()) && FMath::IsNearlyEqual(TimeSliderController->GetViewRange().GetUpperBoundValue(), TimeSliderController->GetClampRange().GetUpperBoundValue()))
299       Если (!LastViewRange.IsEmpty())
301         Вызывает TimeSliderController->SetViewRange(LastViewRange.GetLowerBoundValue(), LastViewRange.GetUpperBoundValue(), EViewRangeInterpolation::Immediate)
304     Иначе
306       Записывает в LastViewRange значение TimeSliderController->GetViewRange()
307       Вызывает TimeSliderController->SetViewRange(TimeSliderController->GetClampRange().GetLowerBoundValue(), TimeSliderController->GetClampRange().GetUpperBoundValue(), EViewRangeInterpolation::Immediate)
311   Вызывает ResetState()
312   Возвращает FReply::Handled()
314 Вызывает ResetState()
315 Возвращает FReply::Unhandled()
```

<a id="sym-1100524"></a>

## STimeRangeSlider::ResetState

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 318 · function

```
void STimeRangeSlider::ResetState()
```

AST · строки 318–324

```
320 Записывает в bHandleDragged значение false
321 Записывает в bLeftHandleDragged значение false
322 Записывает в bRightHandleDragged значение false
323 Вызывает ResetHoveredState()
```

<a id="sym-1100525"></a>

## STimeRangeSlider::ResetHoveredState

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.cpp, строка 326 · function

```
void STimeRangeSlider::ResetHoveredState()
```

AST · строки 326–331

```
328 Записывает в bHandleHovered значение false
329 Записывает в bLeftHandleHovered значение false
330 Записывает в bRightHandleHovered значение false
```

<a id="sym-1100526"></a>

## STimeRangeSlider::SLATE_BEGIN_ARGS

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 25 · function

```
STimeRangeSlider::SLATE_BEGIN_ARGS(STimeRangeSlider)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1100527"></a>

## STimeRangeSlider::SLATE_DEFAULT_SLOT

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 26 · prototype

```
STimeRangeSlider::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1100528"></a>

## STimeRangeSlider::ComputeDesiredSize

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 32 · prototype

```
FVector2D STimeRangeSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100517)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1100529"></a>

## STimeRangeSlider::OnPaint

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 33 · prototype

```
int32 STimeRangeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100518)

<a id="sym-1100530"></a>

## STimeRangeSlider::OnMouseButtonDown

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 34 · prototype

```
FReply STimeRangeSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100519)

<a id="sym-1100531"></a>

## STimeRangeSlider::OnMouseButtonUp

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 35 · prototype

```
FReply STimeRangeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100520)

<a id="sym-1100532"></a>

## STimeRangeSlider::OnMouseMove

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 36 · prototype

```
FReply STimeRangeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100521)

<a id="sym-1100533"></a>

## STimeRangeSlider::OnMouseLeave

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 37 · prototype

```
void STimeRangeSlider::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100522)

<a id="sym-1100534"></a>

## STimeRangeSlider::OnMouseButtonDoubleClick

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 38 · prototype

```
FReply STimeRangeSlider::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100523)

<a id="sym-1100535"></a>

## STimeRangeSlider::ResetState

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 41 · prototype

```
void STimeRangeSlider::ResetState()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100524)

<a id="sym-1100536"></a>

## STimeRangeSlider::ResetHoveredState

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 42 · prototype

```
void STimeRangeSlider::ResetHoveredState()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100525)

<a id="sym-1100537"></a>

## STimeRangeSlider::ComputeDragDelta

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 43 · prototype

```
double STimeRangeSlider::ComputeDragDelta(const FPointerEvent & MouseEvent,double GeometryWidth) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100515)

<a id="sym-1100538"></a>

## STimeRangeSlider::ComputeHandleOffsets

Source/Editor/SequencerWidgets/Private/STimeRangeSlider.h, строка 44 · prototype

```
void STimeRangeSlider::ComputeHandleOffsets(double & LeftHandleOffset,double & RightHandleOffset,double & HandleOffset,double GeometryWidth) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100516)

<a id="sym-1100539"></a>

## FSequencerWidgetsModule::CreateTimeSlider

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 28 · function

```
TSharedRef<ITimeSlider> FSequencerWidgetsModule::CreateTimeSlider(const TSharedRef<ITimeSliderController> & InController,bool bMirrorLabels)
```

AST · строки 28–32

```
30 Возвращает SNew(SSequencerTimeSlider, InController) .MirrorLabels(bMirrorLabels)
```

<a id="sym-1100540"></a>

## FSequencerWidgetsModule::CreateTimeSlider

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 34 · function

```
TSharedRef<ITimeSlider> FSequencerWidgetsModule::CreateTimeSlider(const TSharedRef<ITimeSliderController> & InController,const TAttribute<EVisibility> & VisibilityDelegate,bool bMirrorLabels)
```

AST · строки 34–39

```
36 Возвращает SNew(SSequencerTimeSlider, InController) .Visibility(VisibilityDelegate) .MirrorLabels(bMirrorLabels)
```

<a id="sym-1100541"></a>

## FSequencerWidgetsModule::CreateTimeRangeSlider

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 41 · function

```
TSharedRef<SWidget> FSequencerWidgetsModule::CreateTimeRangeSlider(const TSharedRef<class ITimeSliderController> & InController)
```

Возвращает результат SNew с аргументами  STimeRangeSlider, InController . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает SNew( STimeRangeSlider, InController )
```

<a id="sym-1100542"></a>

## FSequencerWidgetsModule::CreateTimeRange

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 46 · function

```
TSharedRef<ITimeSlider> FSequencerWidgetsModule::CreateTimeRange(const FTimeRangeArgs & InArgs,const TSharedRef<SWidget> & Content)
```

AST · строки 46–62

```
48 Возвращает SNew( STimeRange, InArgs.Controller ) .NumericTypeInterface(InArgs.NumericTypeInterface) .Visibility(InArgs.VisibilityDelegate) .ShowWorkingRange(!!(InArgs.ShowRanges & EShowRange::WorkingRange)) .ShowViewRange(!!(InArgs.ShowRanges & EShowRange::ViewRange)) .ShowPlaybackRange(!!(InArgs.ShowRanges & EShowRange::PlaybackRange)) .EnableWorkingRange(!!(InArgs.EnableRanges & EShowRange::WorkingRange)) .EnableViewRange(!!(InArgs.EnableRanges & EShowRange::ViewRange)) .EnablePlaybackRange(!!(InArgs.EnableRanges & EShowRange::PlaybackRange)) .PlaybackRangeStartColor(InArgs.PlaybackRangeStartColor) .PlaybackRangeEndColor(InArgs.PlaybackRangeEndColor) [ Content ]
```

<a id="sym-1100543"></a>

## FSequencerWidgetsModule::StartupModule

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 66 · function

```
void FSequencerWidgetsModule::StartupModule()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1100544"></a>

## FSequencerWidgetsModule::ShutdownModule

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 67 · function

```
void FSequencerWidgetsModule::ShutdownModule()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1100545"></a>

## IMPLEMENT_MODULE

Source/Editor/SequencerWidgets/Private/SequencerWidgetsModule.cpp, строка 71 · prototype

```
IMPLEMENT_MODULE(FSequencerWidgetsModule,SequencerWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1100546"></a>

## FPendingWidgetFocus::FPendingWidgetFocus

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 8 · function

```
FPendingWidgetFocus::FPendingWidgetFocus(const TArray<FName> & InTypesKeepingFocus)
```

AST · строки 8–10

```
9 Инициализирует — : KeepingFocus(InTypesKeepingFocus)
10 Пустое тело функции.
```

<a id="sym-1100547"></a>

## FPendingWidgetFocus::MakeNoTextEdit

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 12 · function

```
FPendingWidgetFocus FPendingWidgetFocus::MakeNoTextEdit()
```

AST · строки 12–19

```
14 Объявляет — static TArray<FName> EditableTextTypes({"SEditableText"});
17 Объявляет — static FPendingWidgetFocus NewPendingFocus(EditableTextTypes);
18 Возвращает NewPendingFocus
```

<a id="sym-1100548"></a>

## FPendingWidgetFocus::~FPendingWidgetFocus

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 21 · function

```
FPendingWidgetFocus::~FPendingWidgetFocus()
```

AST · строки 21–40

```
23 Вызывает PendingFocusFunction.Reset()
25 Если (FSlateApplication::IsInitialized())
27   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
28   Если (PreInputKeyDownHandle.IsValid())
30     Вызывает SlateApplication.OnApplicationPreInputKeyDownListener().Remove(PreInputKeyDownHandle)
32   Если (PreInputButtonDownHandle.IsValid())
34     Вызывает SlateApplication.OnApplicationMousePreInputButtonDownListener().Remove(PreInputButtonDownHandle)
38 Вызывает PreInputKeyDownHandle.Reset()
39 Вызывает PreInputButtonDownHandle.Reset()
```

<a id="sym-1100549"></a>

## FPendingWidgetFocus::SetPendingFocusIfNeeded

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 42 · function

```
void FPendingWidgetFocus::SetPendingFocusIfNeeded(const TWeakPtr<SWidget> & InWidget)
```

AST · строки 42–71

```
44 Если (!FSlateApplication::IsInitialized())
46   Завершает вызов без значения
49 Если (!IsEnabled())
51   Завершает вызов без значения
54 Если (!CanFocusBeStolen())
56   Вызывает PendingFocusFunction.Reset()
57   Завершает вызов без значения
60 Записывает в PendingFocusFunction значение [WidgetFocus = InWidget]() { if (WidgetFocus.IsValid()) { TSharedPtr<SWidget> Widget = WidgetFocus.Pin(); FSlateApplication::Get().ForEachUser([&Widget](FSlateUser& User) { User.SetFocus(Widget.ToSharedRef()); }); } }
```

<a id="sym-1100550"></a>

## FPendingWidgetFocus::SetPendingFocusIfNeeded::__anon374b311c0102

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 61 · function

```
FPendingWidgetFocus::SetPendingFocusIfNeeded::__anon374b311c0102()
```

Лямбда AST · строки 61–70

```
60 Захват лямбды — [WidgetFocus = InWidget]
62 Если (WidgetFocus.IsValid())
64   Объявляет — TSharedPtr<SWidget> Widget = WidgetFocus.Pin();
65   Вызывает FSlateApplication::Get().ForEachUser([&Widget](FSlateUser& User) { User.SetFocus(Widget.ToSharedRef()); })
```

<a id="sym-1100551"></a>

## FPendingWidgetFocus::SetPendingFocusIfNeeded::__anon374b311c0102::__anon374b311c0202

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 66 · function

```
FPendingWidgetFocus::SetPendingFocusIfNeeded::__anon374b311c0102::__anon374b311c0202(FSlateUser& User)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&Widget]
67 Вызывает User.SetFocus(Widget.ToSharedRef())
```

<a id="sym-1100552"></a>

## FPendingWidgetFocus::ResetPendingFocus

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 73 · function

```
void FPendingWidgetFocus::ResetPendingFocus()
```

Передаёт управление PendingFocusFunction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает PendingFocusFunction.Reset()
```

<a id="sym-1100553"></a>

## FPendingWidgetFocus::Enable

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 78 · function

```
void FPendingWidgetFocus::Enable(const bool InEnabled)
```

AST · строки 78–107

```
80 Если (!FSlateApplication::IsInitialized())
82   Вызывает PendingFocusFunction.Reset()
83   Вызывает PreInputKeyDownHandle.Reset()
84   Вызывает PreInputButtonDownHandle.Reset()
85   Завершает вызов без значения
88 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
89 Если (PreInputKeyDownHandle.IsValid())
91   Вызывает SlateApplication.OnApplicationPreInputKeyDownListener().Remove(PreInputKeyDownHandle)
92   Вызывает PreInputKeyDownHandle.Reset()
94 Если (PreInputButtonDownHandle.IsValid())
96   Вызывает SlateApplication.OnApplicationMousePreInputButtonDownListener().Remove(PreInputButtonDownHandle)
97   Вызывает PreInputButtonDownHandle.Reset()
100 Вызывает PendingFocusFunction.Reset()
102 Если (InEnabled)
104   Записывает в PreInputKeyDownHandle значение SlateApplication.OnApplicationPreInputKeyDownListener().AddRaw(this, &FPendingWidgetFocus::OnPreInputKeyDown)
105   Записывает в PreInputButtonDownHandle значение SlateApplication.OnApplicationMousePreInputButtonDownListener().AddRaw(this, &FPendingWidgetFocus::OnPreInputButtonDown)
```

<a id="sym-1100554"></a>

## FPendingWidgetFocus::IsEnabled

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 109 · function

```
bool FPendingWidgetFocus::IsEnabled() const
```

AST · строки 109–112

```
111 Возвращает PreInputKeyDownHandle.IsValid() && PreInputButtonDownHandle.IsValid()
```

<a id="sym-1100555"></a>

## FPendingWidgetFocus::OnPreInputKeyDown

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 114 · function

```
void FPendingWidgetFocus::OnPreInputKeyDown(const FKeyEvent &)
```

AST · строки 114–121

```
116 Если (PendingFocusFunction)
118   Вызывает PendingFocusFunction()
119   Вызывает PendingFocusFunction.Reset()
```

<a id="sym-1100556"></a>

## FPendingWidgetFocus::OnPreInputButtonDown

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 123 · function

```
void FPendingWidgetFocus::OnPreInputButtonDown(const FPointerEvent &)
```

Передаёт управление PendingFocusFunction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–128

```
127 Вызывает PendingFocusFunction.Reset()
```

<a id="sym-1100557"></a>

## FPendingWidgetFocus::CanFocusBeStolen

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 130 · function

```
bool FPendingWidgetFocus::CanFocusBeStolen() const
```

AST · строки 130–150

```
132 Если (!KeepingFocus.IsEmpty())
134   Объявляет — bool bShouldCurrentFocusBeKept = false;
136   Если (FSlateApplication::IsInitialized())
138     Вызывает FSlateApplication::Get().ForEachUser([this, &bShouldCurrentFocusBeKept](const FSlateUser& User) { if (TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget()) { bShouldCurrentFocusBeKept = KeepingFocus.Contains(FocusedWidget->GetType()); } })
147   Возвращает !bShouldCurrentFocusBeKept
149 Возвращает true
```

<a id="sym-1100558"></a>

## FPendingWidgetFocus::CanFocusBeStolen::__anon374b311c0302

Source/Editor/SequencerWidgets/Private/WidgetFocusUtils.cpp, строка 139 · function

```
FPendingWidgetFocus::CanFocusBeStolen::__anon374b311c0302(const FSlateUser& User)
```

Лямбда AST · строки 139–144

```
138 Захват лямбды — [this, &bShouldCurrentFocusBeKept]
140 Если (TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget())
142   Записывает в bShouldCurrentFocusBeKept значение KeepingFocus.Contains(FocusedWidget->GetType())
```

<a id="sym-1100559"></a>

## FAnimatedRange::FAnimatedRange

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 13 · function

```
FAnimatedRange::FAnimatedRange()
```

AST · строки 13–13

```
13 Инициализирует — : TRange()
13 Пустое тело функции.
```

<a id="sym-1100560"></a>

## FAnimatedRange::FAnimatedRange

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 15 · function

```
FAnimatedRange::FAnimatedRange(double LowerBound,double UpperBound)
```

AST · строки 15–15

```
15 Инициализирует — : TRange(LowerBound, UpperBound)
15 Пустое тело функции.
```

<a id="sym-1100561"></a>

## FAnimatedRange::FAnimatedRange

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 17 · function

```
FAnimatedRange::FAnimatedRange(const TRange<double> & InRange)
```

AST · строки 17–17

```
17 Инициализирует — : TRange(InRange)
17 Пустое тело функции.
```

<a id="sym-1100562"></a>

## FAnimatedRange::WrapAttribute

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 20 · function

```
TAttribute<TRange<double>> FAnimatedRange::WrapAttribute(const TAttribute<FAnimatedRange> & InAttribute)
```

AST · строки 20–24

```
22 Операция — typedef TAttribute<TRange<double>> Attr;
23 Возвращает Attr::Create(Attr::FGetter::CreateLambda([=]() { return InAttribute.Get(); }))
```

<a id="sym-1100563"></a>

## FAnimatedRange::WrapAttribute::__anon23c1fca00102

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 23 · function

```
FAnimatedRange::WrapAttribute::__anon23c1fca00102()
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [=]
23 Возвращает InAttribute.Get()
```

<a id="sym-1100564"></a>

## FAnimatedRange::WrapAttribute

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 27 · function

```
TAttribute<FAnimatedRange> FAnimatedRange::WrapAttribute(const TAttribute<TRange<double>> & InAttribute)
```

AST · строки 27–31

```
29 Операция — typedef TAttribute<FAnimatedRange> Attr;
30 Возвращает Attr::Create(Attr::FGetter::CreateLambda([=]() { return InAttribute.Get(); }))
```

<a id="sym-1100565"></a>

## FAnimatedRange::WrapAttribute::__anon23c1fca00202

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 30 · function

```
FAnimatedRange::WrapAttribute::__anon23c1fca00202()
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [=]
30 Возвращает InAttribute.Get()
```

<a id="sym-1100566"></a>

## FAnimatedRange::GetAnimationTarget

Source/Editor/SequencerWidgets/Public/AnimatedRange.h, строка 34 · function

```
const TRange<double> & FAnimatedRange::GetAnimationTarget() const
```

Границы Ctags · строки 34–37

```
36 Возвращает AnimationTarget.IsSet() ? AnimationTarget.GetValue() : *this
```

<a id="sym-1100567"></a>

## ENUM_CLASS_FLAGS

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EShowRange)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1100568"></a>

## FTimeRangeArgs::FTimeRangeArgs

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 28 · function

```
FTimeRangeArgs::FTimeRangeArgs(EShowRange InShowRanges,TSharedRef<ITimeSliderController> InController,TAttribute<EVisibility> InVisibilityDelegate,TAttribute<TSharedPtr<INumericTypeInterface<double>>> InNumericTypeInterface,FLinearColor InPlaybackRangeStartColor=FLinearColor::Green,FLinearColor InPlaybackRangeEndColor=FLinearColor::Red)
```

AST · строки 28–44

```
36 Инициализирует — : ShowRanges(InShowRanges) , EnableRanges(InShowRanges) , Controller(InController) , VisibilityDelegate(InVisibilityDelegate) , NumericTypeInterface(InNumericTypeInterface) , PlaybackRangeStartColor(InPlaybackRangeStartColor) , PlaybackRangeEndColor(InPlaybackRangeEndColor)
43 Пустое тело функции.
```

<a id="sym-1100569"></a>

## FTimeRangeArgs::FTimeRangeArgs

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 46 · function

```
FTimeRangeArgs::FTimeRangeArgs(EShowRange InShowRanges,EShowRange InEnableRanges,TSharedRef<ITimeSliderController> InController,TAttribute<EVisibility> InVisibilityDelegate,TAttribute<TSharedPtr<INumericTypeInterface<double>>> InNumericTypeInterface,FLinearColor InPlaybackRangeStartColor=FLinearColor::Green,FLinearColor InPlaybackRangeEndColor=FLinearColor::Red)
```

AST · строки 46–63

```
55 Инициализирует — : ShowRanges(InShowRanges) , EnableRanges(InEnableRanges) , Controller(InController) , VisibilityDelegate(InVisibilityDelegate) , NumericTypeInterface(InNumericTypeInterface) , PlaybackRangeStartColor(InPlaybackRangeStartColor) , PlaybackRangeEndColor(InPlaybackRangeEndColor)
62 Пустое тело функции.
```

<a id="sym-1100570"></a>

## ISequencerWidgetsModule::CreateTimeSlider

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 89 · prototype

```
TSharedRef<ITimeSlider> ISequencerWidgetsModule::CreateTimeSlider(const TSharedRef<ITimeSliderController> & InController,bool bMirrorLabels)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100571"></a>

## ISequencerWidgetsModule::CreateTimeSlider

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 90 · prototype

```
TSharedRef<ITimeSlider> ISequencerWidgetsModule::CreateTimeSlider(const TSharedRef<ITimeSliderController> & InController,const TAttribute<EVisibility> & VisibilityDelegate,bool bMirrorLabels)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100572"></a>

## ISequencerWidgetsModule::CreateTimeRangeSlider

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 91 · prototype

```
TSharedRef<SWidget> ISequencerWidgetsModule::CreateTimeRangeSlider(const TSharedRef<class ITimeSliderController> & InController)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100573"></a>

## ISequencerWidgetsModule::CreateTimeRange

Source/Editor/SequencerWidgets/Public/ISequencerWidgetsModule.h, строка 92 · prototype

```
TSharedRef<ITimeSlider> ISequencerWidgetsModule::CreateTimeRange(const FTimeRangeArgs & InArgs,const TSharedRef<SWidget> & Content)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100574"></a>

## FPaintPlaybackRangeArgs::FPaintPlaybackRangeArgs

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 21 · function

```
FPaintPlaybackRangeArgs::FPaintPlaybackRangeArgs()
```

AST · строки 21–23

```
22 Инициализирует — : StartBrush(nullptr), EndBrush(nullptr), BrushWidth(0.f), SolidFillOpacity(0.f)
23 Пустое тело функции.
```

<a id="sym-1100575"></a>

## FPaintPlaybackRangeArgs::FPaintPlaybackRangeArgs

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 25 · function

```
FPaintPlaybackRangeArgs::FPaintPlaybackRangeArgs(const FSlateBrush * InStartBrush,const FSlateBrush * InEndBrush,float InBrushWidth)
```

AST · строки 25–27

```
26 Инициализирует — : StartBrush(InStartBrush), EndBrush(InEndBrush), BrushWidth(InBrushWidth)
27 Пустое тело функции.
```

<a id="sym-1100576"></a>

## FPaintViewAreaArgs::FPaintViewAreaArgs

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 40 · function

```
FPaintViewAreaArgs::FPaintViewAreaArgs()
```

AST · строки 40–42

```
41 Инициализирует — : bDisplayTickLines(false), bDisplayScrubPosition(false), bDisplayMarkedFrames(false)
42 Пустое тело функции.
```

<a id="sym-1100577"></a>

## ITimeSliderController::~ITimeSliderController

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 68 · prototype

```
ITimeSliderController::~ITimeSliderController()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100578"></a>

## ITimeSliderController::OnPaintTimeSlider

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 70 · prototype

```
int32 ITimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100579"></a>

## ITimeSliderController::OnPaintViewArea

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 72 · prototype

```
int32 ITimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100580"></a>

## ITimeSliderController::OnTimeSliderMouseButtonDown

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 74 · function

```
FReply ITimeSliderController::OnTimeSliderMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает OnMouseButtonDown(OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100581"></a>

## ITimeSliderController::OnTimeSliderMouseButtonUp

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 79 · function

```
FReply ITimeSliderController::OnTimeSliderMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseButtonUp с аргументами OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает OnMouseButtonUp(OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100582"></a>

## ITimeSliderController::OnTimeSliderMouseMove

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 84 · function

```
FReply ITimeSliderController::OnTimeSliderMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseMove с аргументами OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает OnMouseMove(OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100583"></a>

## ITimeSliderController::OnTimeSliderMouseWheel

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 89 · function

```
FReply ITimeSliderController::OnTimeSliderMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseWheel с аргументами OwnerWidget, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает OnMouseWheel(OwnerWidget, MyGeometry, MouseEvent)
```

<a id="sym-1100584"></a>

## ITimeSliderController::ComputeHeight

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 94 · function

```
double ITimeSliderController::ComputeHeight() const
```

AST · строки 94–94

```
94 Возвращает 22.0
```

<a id="sym-1100585"></a>

## ITimeSliderController::GetDisplayRate

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 97 · prototype

```
FFrameRate ITimeSliderController::GetDisplayRate() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100586"></a>

## ITimeSliderController::GetTickResolution

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 100 · prototype

```
FFrameRate ITimeSliderController::GetTickResolution() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100587"></a>

## ITimeSliderController::GetViewRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 103 · prototype

```
FAnimatedRange ITimeSliderController::GetViewRange() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100434)

Комментарий исходника

```
Get the current view range for this controller
```

<a id="sym-1100588"></a>

## ITimeSliderController::GetClampRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 106 · prototype

```
FAnimatedRange ITimeSliderController::GetClampRange() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100435)

Комментарий исходника

```
Get the current clamp range for this controller
```

<a id="sym-1100589"></a>

## ITimeSliderController::GetPlayRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 109 · prototype

```
TRange<FFrameNumber> ITimeSliderController::GetPlayRange() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100436)

Комментарий исходника

```
Get the current play range for this controller
```

<a id="sym-1100590"></a>

## ITimeSliderController::GetTimeBounds

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 112 · prototype

```
TRange<FFrameNumber> ITimeSliderController::GetTimeBounds() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100437)

Комментарий исходника

```
Get the current time bounds for this controller. The time bounds should be a subset of the playback range.
```

<a id="sym-1100591"></a>

## ITimeSliderController::GetSelectionRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 115 · prototype

```
TRange<FFrameNumber> ITimeSliderController::GetSelectionRange() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100438)

Комментарий исходника

```
Get the current selection range for this controller
```

<a id="sym-1100592"></a>

## ITimeSliderController::GetScrubPosition

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 118 · prototype

```
FFrameTime ITimeSliderController::GetScrubPosition() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100439)

Комментарий исходника

```
Get the current time for the Scrub handle which indicates what range is being evaluated.
```

<a id="sym-1100593"></a>

## ITimeSliderController::SetScrubPosition

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 121 · prototype

```
void ITimeSliderController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100440)

Комментарий исходника

```
Set the current time for the Scrub handle which indicates what range is being evaluated.
```

<a id="sym-1100594"></a>

## ITimeSliderController::SetStoppedPosition

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 124 · prototype

```
void ITimeSliderController::SetStoppedPosition(FFrameTime InTime)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100441)

Комментарий исходника

```
Set the current time for the handle when playback is stopped
```

<a id="sym-1100595"></a>

## ITimeSliderController::SetPlaybackStatus

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 127 · prototype

```
void ITimeSliderController::SetPlaybackStatus(ETimeSliderPlaybackStatus InStatus)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100446)

Комментарий исходника

```
Set the playback status for the controller
```

<a id="sym-1100596"></a>

## ITimeSliderController::GetPlaybackStatus

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 130 · prototype

```
ETimeSliderPlaybackStatus ITimeSliderController::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100447)

Комментарий исходника

```
Get the playback status for the controller, by default it is ETimeSliderPlaybackStatus::Stopped
```

<a id="sym-1100597"></a>

## ITimeSliderController::SetViewRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 140 · prototype

```
void ITimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100442)

Комментарий исходника

```
Set a new range based on a min, max and an interpolation mode

@param NewRangeMin		The new lower bound of the range
@param NewRangeMax		The new upper bound of the range
@param Interpolation		How to set the new range (either immediately, or animated)
```

<a id="sym-1100598"></a>

## ITimeSliderController::SetClampRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 148 · prototype

```
void ITimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100443)

Комментарий исходника

```
Set a new clamp range based on a min, max

@param NewRangeMin		The new lower bound of the clamp range
@param NewRangeMax		The new upper bound of the clamp range
```

<a id="sym-1100599"></a>

## ITimeSliderController::SetPlayRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 156 · prototype

```
void ITimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100444)

Комментарий исходника

```
Set a new playback range based on a min, max

@param RangeStart		The new lower bound of the playback range
@param RangeDuration		The total number of frames that we play for
```

<a id="sym-1100600"></a>

## ITimeSliderController::SetSelectionRange

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 163 · prototype

```
void ITimeSliderController::SetSelectionRange(const TRange<FFrameNumber> & NewRange)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100445)

Комментарий исходника

```
Set a new selection range

@param NewRange		The new selection range
```

<a id="sym-1100601"></a>

## ITimeSlider::SLATE_BEGIN_ARGS

Source/Editor/SequencerWidgets/Public/ITimeSlider.h, строка 172 · function

```
ITimeSlider::SLATE_BEGIN_ARGS(ITimeSlider)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1100602"></a>

## STemporarilyFocusedSpinBox::Setup

Source/Editor/SequencerWidgets/Public/STemporarilyFocusedSpinBox.h, строка 16 · function

```
void STemporarilyFocusedSpinBox::Setup()
```

AST · строки 16–19

```
18 Записывает в PreviousFocusedWidget значение FSlateApplication::Get().GetKeyboardFocusedWidget()
```

<a id="sym-1100603"></a>

## STemporarilyFocusedSpinBox::Refocus

Source/Editor/SequencerWidgets/Public/STemporarilyFocusedSpinBox.h, строка 21 · function

```
void STemporarilyFocusedSpinBox::Refocus()
```

AST · строки 21–27

```
23 Если (PreviousFocusedWidget.IsValid())
25   Вызывает FSlateApplication::Get().SetKeyboardFocus(PreviousFocusedWidget.Pin())
```

<a id="sym-1100604"></a>

## ENUM_CLASS_FLAGS

Source/Editor/SequencerWidgets/Public/TimeSliderArgs.h, строка 38 · prototype

```
ENUM_CLASS_FLAGS(ENearestKeyOption)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1100605"></a>

## FTimeSliderArgs::FTimeSliderArgs

Source/Editor/SequencerWidgets/Public/TimeSliderArgs.h, строка 42 · function

```
FTimeSliderArgs::FTimeSliderArgs()
```

AST · строки 42–47

```
43 Инициализирует — : ScrubPosition(0) , ViewRange(FAnimatedRange(0.0f, 5.0f)) , ClampRange(FAnimatedRange(-FLT_MAX / 2.f, FLT_MAX / 2.f)) , AllowZoom(true)
47 Пустое тело функции.
```

<a id="sym-1100606"></a>

## FPendingWidgetFocus::FPendingWidgetFocus

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 26 · prototype

```
FPendingWidgetFocus::FPendingWidgetFocus()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1100607"></a>

## FPendingWidgetFocus::FPendingWidgetFocus

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 27 · prototype

```
UE_API FPendingWidgetFocus::FPendingWidgetFocus(const TArray<FName> & InTypesKeepingFocus)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100546)

<a id="sym-1100608"></a>

## FPendingWidgetFocus::MakeNoTextEdit

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 29 · prototype

```
UE_API FPendingWidgetFocus FPendingWidgetFocus::MakeNoTextEdit()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100547)

<a id="sym-1100609"></a>

## FPendingWidgetFocus::~FPendingWidgetFocus

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 31 · prototype

```
UE_API FPendingWidgetFocus::~FPendingWidgetFocus()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100548)

<a id="sym-1100610"></a>

## FPendingWidgetFocus::Enable

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 33 · prototype

```
UE_API void FPendingWidgetFocus::Enable(const bool InEnabled)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100553)

<a id="sym-1100611"></a>

## FPendingWidgetFocus::IsEnabled

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 34 · prototype

```
UE_API bool FPendingWidgetFocus::IsEnabled() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100554)

<a id="sym-1100612"></a>

## FPendingWidgetFocus::SetPendingFocusIfNeeded

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 36 · prototype

```
UE_API void FPendingWidgetFocus::SetPendingFocusIfNeeded(const TWeakPtr<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100549)

<a id="sym-1100613"></a>

## FPendingWidgetFocus::ResetPendingFocus

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 37 · prototype

```
UE_API void FPendingWidgetFocus::ResetPendingFocus()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100552)

<a id="sym-1100614"></a>

## FPendingWidgetFocus::OnPreInputKeyDown

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 41 · prototype

```
UE_API void FPendingWidgetFocus::OnPreInputKeyDown(const FKeyEvent &)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100555)

<a id="sym-1100615"></a>

## FPendingWidgetFocus::OnPreInputButtonDown

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 42 · prototype

```
UE_API void FPendingWidgetFocus::OnPreInputButtonDown(const FPointerEvent &)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100556)

<a id="sym-1100616"></a>

## FPendingWidgetFocus::CanFocusBeStolen

Source/Editor/SequencerWidgets/Public/WidgetFocusUtils.h, строка 43 · prototype

```
UE_API bool FPendingWidgetFocus::CanFocusBeStolen() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100557)

<a id="sym-1100617"></a>

## FMeshHierarchyCmd::Exec_Editor

Source/Editor/SkeletalMeshEditor/Private/MeshHierarchyCmd.cpp, строка 15 · function

```
bool FMeshHierarchyCmd::Exec_Editor(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 15–53

```
17 Объявляет — bool bResult = false;
18 Если (FParse::Command(&Cmd, TEXT("TMH")))
20   Вызывает Ar.Log(TEXT("Starting Mesh Test"))
21   Объявляет — FARFilter Filter;
22   Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
24   Объявляет — TArray<FAssetData> SkeletalMeshes;
25   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
26   Вызывает AssetRegistryModule.Get().GetAssets(Filter, SkeletalMeshes)
28   Объявляет — const FText StatusUpdate = NSLOCTEXT("MeshHierarchyCmd", "RemoveUnusedBones_ProcessingAssets", "Processing Skeletal Meshes");
29   Вызывает GWarn->BeginSlowTask(StatusUpdate, true)
32   Цикл — for (int32 MeshIdx = 0; MeshIdx < SkeletalMeshes.Num(); ++MeshIdx)
34     Вызывает GWarn->StatusUpdate(MeshIdx, SkeletalMeshes.Num(), StatusUpdate)
36     Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(SkeletalMeshes[MeshIdx].GetAsset());
37     Если (Mesh->GetSkeleton())
39       Объявляет — FName MeshRoot = Mesh->GetRefSkeleton().GetBoneName(0);
40       Объявляет — FName SkelRoot = Mesh->GetSkeleton()->GetReferenceSkeleton().GetBoneName(0);
42       Если (MeshRoot != SkelRoot)
44         Вызывает Ar.Logf(TEXT("Mesh Found '%s' %s->%s"), *Mesh->GetName(), *MeshRoot.ToString(), *SkelRoot.ToString())
49   Вызывает GWarn->EndSlowTask()
50   Вызывает Ar.Log(TEXT("Mesh Test Finished"))
52 Возвращает bResult
```

<a id="sym-1100618"></a>

## FMeshHierarchyCmd::Exec_Editor

Source/Editor/SkeletalMeshEditor/Private/MeshHierarchyCmd.h, строка 12 · prototype

```
bool FMeshHierarchyCmd::Exec_Editor(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100617)

Комментарий исходника

```
Console commands, see embeded usage statement *
```

<a id="sym-1100619"></a>

## SControlRigMappingWindow::Construct

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 26 · function

```
void SControlRigMappingWindow::Construct(const FArguments & InArgs,const TWeakObjectPtr<class USkeletalMesh> & InEditableMesh,FSimpleMulticastDelegate & InOnPostUndo)
```

AST · строки 26–149

```
28 Записывает в EditableSkeletalMeshPtr значение InEditableMesh
29 Вызывает InOnPostUndo.Add(FSimpleDelegate::CreateSP(this, &SControlRigMappingWindow::PostUndo))
31 Объявляет — const FString DocLink = TEXT("Shared/Editors/Persona");
32 Операция — ChildSlot [ SNew (SVerticalBox) + SVerticalBox::Slot() .Padding(5, 5) .AutoHeight() [ // explain this is Control Rig window // and what it is SNew(STextBlock) .TextStyle( FAppStyle::Get(), "Persona.RetargetManager.ImportantText" ) .Text(LOCTEXT("ControlRigMapping_Title", "Configure Control Rig Settings")) ] + SVerticalBox::Slot() .Padding(5, 5) .AutoHeight() [ // explainint this is Control Rig window // and what it is SNew(STextBlock) .AutoWrapText(true) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("ControlRigMappingTooltip", "Add new Control Rig, and remap or edit mapping information."), NULL, DocLink, TEXT("NodeMapping"))) .Font(FAppStyle::GetFontStyle(TEXT("Persona.RetargetManager.FilterFont"))) .Text(LOCTEXT("ControlRigMappingDescription", "You can add/delete Control Rig Mapping Configuration.")) ] // select and combo box + SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2) .AutoWidth() [ // is this safe with uobject? - i.e. if this gets GC-ed? SAssignNew(MappingOptionBox, SComboBox< TSharedPtr<class UNodeMappingContainer*> >) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&MappingOptionBoxList) .OnGenerateWidget(this, &SControlRigMappingWindow::HandleMappingOptionBoxGenerateWidget) .OnSelectionChanged(this, &SControlRigMappingWindow::HandleMappingOptionBoxSelectionChanged) [ SNew(STextBlock) .Text(this, &SControlRigMappingWindow::HandleMappingOptionBoxContentText) .Font(FAppStyle::GetFontStyle(TEXT("Persona.RetargetManager.FilterFont"))) ] ] // add new or delete button +SHorizontalBox::Slot() .Padding(2) .AutoWidth() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(this, &SControlRigMappingWindow::OnAddNodeMappingButtonClicked)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("AddNodeMappingButton_Label", "Add New")) ] +SHorizontalBox::Slot() .Padding(2) .AutoWidth() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(this, &SControlRigMappingWindow::OnDeleteNodeMappingButtonClicked)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("DeleteNodeMappingButton_Label", "Delete Current")) ] +SHorizontalBox::Slot() .Padding(2) .AutoWidth() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(this, &SControlRigMappingWindow::OnRefreshNodeMappingButtonClicked)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("RefreshNodeMappingButton_Label", "Refresh Mapping")) ] ] +SVerticalBox::Slot() .Padding(2, 5) .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(500) .Content() [ // add bone mapper window SAssignNew(BoneMappingWidget, SBoneMappingBase, InOnPostUndo) .OnBoneMappingChanged(this, &SControlRigMappingWindow::OnBoneMappingChanged) .OnGetBoneMapping(this, &SControlRigMappingWindow::GetBoneMapping) .OnCreateBoneMapping(this, &SControlRigMappingWindow::CreateBoneMappingList) .OnGetReferenceSkeleton(this, &SControlRigMappingWindow::GetReferenceSkeleton) ] ] +SVerticalBox::Slot() .Padding(2, 5) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ]
148 Вызывает RefreshList()
```

<a id="sym-1100620"></a>

## SControlRigMappingWindow::PostUndo

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 151 · function

```
void SControlRigMappingWindow::PostUndo()
```

Передаёт управление RefreshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает RefreshList()
```

<a id="sym-1100621"></a>

## SControlRigMappingWindow::HandleMappingOptionBoxGenerateWidget

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 156 · function

```
TSharedRef<SWidget> SControlRigMappingWindow::HandleMappingOptionBoxGenerateWidget(TSharedPtr<class UNodeMappingContainer * > Item)
```

AST · строки 156–162

```
159 Возвращает SNew(STextBlock) .Text(FText::FromString(*(*Item)->GetDisplayName())) .Font(FAppStyle::GetFontStyle(TEXT("Persona.RetargetManager.FilterFont")))
```

<a id="sym-1100622"></a>

## SControlRigMappingWindow::HandleMappingOptionBoxSelectionChanged

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 164 · function

```
void SControlRigMappingWindow::HandleMappingOptionBoxSelectionChanged(TSharedPtr<class UNodeMappingContainer * > Item,ESelectInfo::Type SelectInfo)
```

AST · строки 164–178

```
166 Цикл — for (int32 Index=0; Index <MappingOptionBoxList.Num(); ++Index)
168   Если (MappingOptionBoxList[Index] == Item)
170     Записывает в CurrentlySelectedIndex значение Index
171     Выходит из ближайшего цикла или switch — break;
176 Вызывает MappingOptionBox->RefreshOptions()
177 Вызывает BoneMappingWidget->RefreshBoneMappingList()
```

<a id="sym-1100623"></a>

## SControlRigMappingWindow::HandleMappingOptionBoxContentText

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 180 · function

```
FText SControlRigMappingWindow::HandleMappingOptionBoxContentText() const
```

AST · строки 180–188

```
182 Если (MappingOptionBoxList.IsValidIndex(CurrentlySelectedIndex))
184   Возвращает FText::FromString(*(*MappingOptionBoxList[CurrentlySelectedIndex])->GetDisplayName())
187 Возвращает LOCTEXT("ControlRigMappingWindow_NoneSelected", "None Selected. Create New.")
```

<a id="sym-1100624"></a>

## SControlRigMappingWindow::AddNodeMapping

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 190 · function

```
void SControlRigMappingWindow::AddNodeMapping(UBlueprint * NewSourceControlRig)
```

AST · строки 190–224

```
192 Если ( ensureAlways(EditableSkeletalMeshPtr.IsValid()) )
198   Объявляет — USkeletalMesh* SkeletalMesh = EditableSkeletalMeshPtr.Get();
199   Объявляет — TArray<TObjectPtr<UNodeMappingContainer>>& NodeMappingData = SkeletalMesh->GetNodeMappingData();
200   Цикл — for (int32 Index = 0; Index < NodeMappingData.Num(); ++Index)
202     Если (NewSourceControlRig == NodeMappingData[Index]->GetSourceAsset())
204       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ControlRigConfigAlreadyExists", "The same Control Rig configuration already exists in this mesh. Edit current existing setting."))
205       Завершает вызов без значения
210   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ControlRigMapping_AddNew", "Add New Mapping"));
212   Вызывает SkeletalMesh->Modify()
213   Объявляет — UNodeMappingContainer* NewMapperObject = NewObject<UNodeMappingContainer>(SkeletalMesh);
214   Вызывает NewMapperObject->SetSourceAsset(NewSourceControlRig)
216   Вызывает NewMapperObject->SetTargetAsset(SkeletalMesh)
218   Вызывает NewMapperObject->AddDefaultMapping()
219   Записывает в CurrentlySelectedIndex значение SkeletalMesh->GetNodeMappingData().Add(NewMapperObject)
221   Вызывает RefreshList()
```

<a id="sym-1100625"></a>

## SControlRigMappingWindow::OnDeleteNodeMappingButtonClicked

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 226 · function

```
FReply SControlRigMappingWindow::OnDeleteNodeMappingButtonClicked()
```

AST · строки 226–242

```
228 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ControlRigMapping_Delete", "Delete Selected Mapping"));
231 Объявляет — USkeletalMesh* SkeletalMesh = EditableSkeletalMeshPtr.Get();
232 Объявляет — TArray<TObjectPtr<UNodeMappingContainer>>& NodeMappingData = SkeletalMesh->GetNodeMappingData();
233 Если (NodeMappingData.IsValidIndex(CurrentlySelectedIndex))
235   Вызывает SkeletalMesh->Modify()
236   Вызывает NodeMappingData.RemoveAt(CurrentlySelectedIndex)
237   Записывает в CurrentlySelectedIndex значение (NodeMappingData.Num() > 0) ? 0 : INDEX_NONE
238   Вызывает RefreshList()
241 Возвращает FReply::Handled()
```

<a id="sym-1100626"></a>

## SControlRigMappingWindow::OnRefreshNodeMappingButtonClicked

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 244 · function

```
FReply SControlRigMappingWindow::OnRefreshNodeMappingButtonClicked()
```

AST · строки 244–261

```
247 Объявляет — USkeletalMesh* SkeletalMesh = EditableSkeletalMeshPtr.Get();
248 Если (SkeletalMesh->GetNodeMappingData().IsValidIndex(CurrentlySelectedIndex))
250   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ControlRigMapping_Refresh", "Refresh Node Mapping"));
252   Объявляет — UNodeMappingContainer* Container = GetCurrentBoneMappingContainer();
253   Если (SkeletalMesh && Container)
255     Вызывает SkeletalMesh->Modify()
256     Вызывает Container->RefreshDataFromAssets()
260 Возвращает FReply::Handled()
```

<a id="sym-1100627"></a>

## SControlRigMappingWindow::OnAddNodeMapping

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 262 · function

```
void SControlRigMappingWindow::OnAddNodeMapping()
```

AST · строки 262–299

```
265 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
267 Объявляет — FAssetPickerConfig AssetPickerConfig;
268 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
269 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
270 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SControlRigMappingWindow::OnAssetSelectedFromMeshPicker)
271 Записывает в AssetPickerConfig.bAllowNullSelection значение false
272 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
273 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SControlRigMappingWindow::OnShouldFilterAnimAsset)
275 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .WidthOverride(384) .HeightOverride(768) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.25f, 0.25f, 0.25f, 1.f)) .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ] ];
292 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), Widget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu) )
```

<a id="sym-1100628"></a>

## SControlRigMappingWindow::OnAddNodeMappingButtonClicked

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 301 · function

```
FReply SControlRigMappingWindow::OnAddNodeMappingButtonClicked()
```

AST · строки 301–305

```
303 Вызывает OnAddNodeMapping()
304 Возвращает FReply::Handled()
```

<a id="sym-1100629"></a>

## SControlRigMappingWindow::OnAssetSelectedFromMeshPicker

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 307 · function

```
void SControlRigMappingWindow::OnAssetSelectedFromMeshPicker(const FAssetData & AssetData)
```

AST · строки 307–312

```
310 Вызывает AddNodeMapping(Cast<UBlueprint>(AssetData.GetAsset()))
311 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1100630"></a>

## SControlRigMappingWindow::OnShouldFilterAnimAsset

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 314 · function

```
bool SControlRigMappingWindow::OnShouldFilterAnimAsset(const FAssetData & AssetData) const
```

AST · строки 314–335

```
316 Объявляет — FString ParentClassName;
317 Если (AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
319   Если (ParentClassName.IsEmpty() == false)
321     Объявляет — UClass* ParentClass = UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(ParentClassName));
322     Цикл с условием — while (ParentClass && ParentClass != UObject::StaticClass())
324       Если (ParentClass->ImplementsInterface(UNodeMappingProviderInterface::StaticClass()))
326         Возвращает false
329       Записывает в ParentClass значение ParentClass->GetSuperClass()
334 Возвращает true
```

<a id="sym-1100631"></a>

## SControlRigMappingWindow::RefreshList

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 337 · function

```
void SControlRigMappingWindow::RefreshList()
```

AST · строки 337–363

```
342 Вызывает MappingOptionBoxList.Empty()
343 Объявляет — TArray<TObjectPtr<UNodeMappingContainer>>& NodeMappingData = EditableSkeletalMeshPtr->GetNodeMappingData();
344 Цикл — for (int32 Index = 0; Index < NodeMappingData.Num(); ++Index)
346   Объявляет — class UNodeMappingContainer* MappingData = NodeMappingData[Index];
347   Если (MappingData)
349     Вызывает MappingOptionBoxList.Add(MakeShareable(new UNodeMappingContainer*(MappingData)))
351   Иначе
354     Вызывает ensureAlwaysMsgf(false, TEXT("Invalid node mapping data exists. This will cause issue with later indices."))
358 Записывает в CurrentlySelectedIndex значение (MappingOptionBoxList.Num() > 0) ? 0 : INDEX_NONE
360 Вызывает MappingOptionBox->RefreshOptions()
362 Вызывает BoneMappingWidget->RefreshBoneMappingList()
```

<a id="sym-1100632"></a>

## SControlRigMappingWindow::GetCurrentBoneMappingContainer

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 365 · function

```
class:UNodeMappingContainer * SControlRigMappingWindow::GetCurrentBoneMappingContainer() const
```

AST · строки 365–378

```
367 Если (EditableSkeletalMeshPtr.IsValid())
369   Объявляет — USkeletalMesh* Mesh = EditableSkeletalMeshPtr.Get();
370   Объявляет — TArray<TObjectPtr<UNodeMappingContainer>>& NodeMappingData = Mesh->GetNodeMappingData();
371   Если (NodeMappingData.IsValidIndex(CurrentlySelectedIndex))
373     Возвращает NodeMappingData[CurrentlySelectedIndex]
377 Возвращает nullptr
```

<a id="sym-1100633"></a>

## SControlRigMappingWindow::OnBoneMappingChanged

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 380 · function

```
void SControlRigMappingWindow::OnBoneMappingChanged(FName NodeName,FName BoneName)
```

AST · строки 380–389

```
383 Объявляет — USkeletalMesh* Mesh = EditableSkeletalMeshPtr.Get();
384 Объявляет — UNodeMappingContainer* Container = GetCurrentBoneMappingContainer();
385 Если (Mesh && Container)
387   Вызывает Container->AddMapping(NodeName, BoneName)
```

<a id="sym-1100634"></a>

## SControlRigMappingWindow::GetBoneMapping

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 391 · function

```
FName SControlRigMappingWindow::GetBoneMapping(FName NodeName)
```

AST · строки 391–401

```
393 Объявляет — UNodeMappingContainer* Container = GetCurrentBoneMappingContainer();
394 Если (Container)
396   Объявляет — const FName* Target = Container->GetNodeMappingTable().Find(NodeName);
396   Операция — ;
397   Возвращает Target? (*Target) : NAME_None
400 Возвращает NAME_None
```

<a id="sym-1100635"></a>

## SControlRigMappingWindow::CreateBoneMappingList

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 403 · function

```
void SControlRigMappingWindow::CreateBoneMappingList(const FString & SearchText,TArray<TSharedPtr<FDisplayedBoneMappingInfo>> & BoneMappingList)
```

AST · строки 403–437

```
405 Вызывает BoneMappingList.Empty()
407 Объявляет — const FReferenceSkeleton RefSkeleton = EditableSkeletalMeshPtr.Get()->GetRefSkeleton();
408 Объявляет — UNodeMappingContainer* Container = GetCurrentBoneMappingContainer();
409 Если (Container)
411   Объявляет — bool bDoFiltering = !SearchText.IsEmpty();
412   Объявляет — const TMap<FName, FNodeItem>& SourceItems = Container->GetSourceItems();
413   Объявляет — const TMap<FName, FName>& SourceToTarget = Container->GetNodeMappingTable();
415   Если ( SourceItems.Num() > 0 )
417     Цикл — for ( auto Iter = SourceItems.CreateConstIterator() ; Iter; ++Iter )
419       Объявляет — const FName& Name = Iter.Key();
420       Объявляет — const FString& DisplayName = Name.ToString();
421       Объявляет — const FName* BoneName = SourceToTarget.Find(Name);
423       Если (bDoFiltering)
426         Если (!DisplayName.Contains(SearchText) && (BoneName && !(*BoneName).ToString().Contains(SearchText)))
428           Переходит к следующей итерации — continue;
432       Объявляет — TSharedRef<FDisplayedBoneMappingInfo> Info = FDisplayedBoneMappingInfo::Make(Name, DisplayName);
433       Вызывает BoneMappingList.Add(Info)
```

<a id="sym-1100636"></a>

## SControlRigMappingWindow::GetReferenceSkeleton

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.cpp, строка 439 · function

```
const struct FReferenceSkeleton & SControlRigMappingWindow::GetReferenceSkeleton() const
```

Границы Ctags · строки 439–443

```
441 Объявляет — static FReferenceSkeleton DummySkeleton;
442 Возвращает (EditableSkeletalMeshPtr.IsValid())? EditableSkeletalMeshPtr.Get()->GetRefSkeleton() : DummySkeleton
```

<a id="sym-1100637"></a>

## SControlRigMappingWindow::SLATE_BEGIN_ARGS

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 20 · function

```
SControlRigMappingWindow::SLATE_BEGIN_ARGS(SControlRigMappingWindow)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1100638"></a>

## SControlRigMappingWindow::SLATE_END_ARGS

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 22 · prototype

```
SControlRigMappingWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1100639"></a>

## SControlRigMappingWindow::PostUndo

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 47 · prototype

```
void SControlRigMappingWindow::PostUndo()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100620)

Комментарий исходника

```
Delegate for undo/redo transaction *
```

<a id="sym-1100640"></a>

## SControlRigMappingWindow::HandleMappingOptionBoxGenerateWidget

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 50 · prototype

```
TSharedRef<SWidget> SControlRigMappingWindow::HandleMappingOptionBoxGenerateWidget(TSharedPtr<class UNodeMappingContainer * > Item)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100621)

Комментарий исходника

```
UI Handler for drop down combo box
```

<a id="sym-1100641"></a>

## SControlRigMappingWindow::HandleMappingOptionBoxSelectionChanged

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 51 · prototype

```
void SControlRigMappingWindow::HandleMappingOptionBoxSelectionChanged(TSharedPtr<class UNodeMappingContainer * > Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100622)

<a id="sym-1100642"></a>

## SControlRigMappingWindow::HandleMappingOptionBoxContentText

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 52 · prototype

```
FText SControlRigMappingWindow::HandleMappingOptionBoxContentText() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100623)

<a id="sym-1100643"></a>

## SControlRigMappingWindow::OnAddNodeMappingButtonClicked

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 55 · prototype

```
FReply SControlRigMappingWindow::OnAddNodeMappingButtonClicked()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100628)

Комментарий исходника

```
Button handler *
```

<a id="sym-1100644"></a>

## SControlRigMappingWindow::OnDeleteNodeMappingButtonClicked

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 56 · prototype

```
FReply SControlRigMappingWindow::OnDeleteNodeMappingButtonClicked()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100625)

<a id="sym-1100645"></a>

## SControlRigMappingWindow::OnRefreshNodeMappingButtonClicked

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 57 · prototype

```
FReply SControlRigMappingWindow::OnRefreshNodeMappingButtonClicked()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100626)

<a id="sym-1100646"></a>

## SControlRigMappingWindow::OnAddNodeMapping

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 61 · prototype

```
void SControlRigMappingWindow::OnAddNodeMapping()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100627)

Комментарий исходника

```
Handler for adding new retarget source. It displays the asset picker
```

<a id="sym-1100647"></a>

## SControlRigMappingWindow::AddNodeMapping

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 65 · prototype

```
void SControlRigMappingWindow::AddNodeMapping(UBlueprint * NewSourceController)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100624)

<a id="sym-1100648"></a>

## SControlRigMappingWindow::OnAssetSelectedFromMeshPicker

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 66 · prototype

```
void SControlRigMappingWindow::OnAssetSelectedFromMeshPicker(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100629)

<a id="sym-1100649"></a>

## SControlRigMappingWindow::OnShouldFilterAnimAsset

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 68 · prototype

```
bool SControlRigMappingWindow::OnShouldFilterAnimAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100630)

Комментарий исходника

```
Delegate to handle filtering of asset pickers
```

<a id="sym-1100650"></a>

## SControlRigMappingWindow::RefreshList

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 70 · prototype

```
void SControlRigMappingWindow::RefreshList()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100631)

Комментарий исходника

```
refresh drop down list
```

<a id="sym-1100651"></a>

## SControlRigMappingWindow::OnBoneMappingChanged

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 73 · prototype

```
void SControlRigMappingWindow::OnBoneMappingChanged(FName NodeName,FName BoneName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100633)

Комментарий исходника

```
bone mapping interface
```

<a id="sym-1100652"></a>

## SControlRigMappingWindow::GetBoneMapping

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 74 · prototype

```
FName SControlRigMappingWindow::GetBoneMapping(FName NodeName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100634)

<a id="sym-1100653"></a>

## SControlRigMappingWindow::GetReferenceSkeleton

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 75 · prototype

```
const struct FReferenceSkeleton & SControlRigMappingWindow::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100636)

<a id="sym-1100654"></a>

## SControlRigMappingWindow::CreateBoneMappingList

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 76 · prototype

```
void SControlRigMappingWindow::CreateBoneMappingList(const FString & SearchText,TArray<TSharedPtr<FDisplayedBoneMappingInfo>> & BoneMappingList)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100635)

<a id="sym-1100655"></a>

## SControlRigMappingWindow::GetCurrentBoneMappingContainer

Source/Editor/SkeletalMeshEditor/Private/SControlRigMappingWindow.h, строка 78 · prototype

```
class:UNodeMappingContainer * SControlRigMappingWindow::GetCurrentBoneMappingContainer() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100632)

<a id="sym-1100656"></a>

## FSkeletalMeshClothingSystemUtilities::AssignClothingToSection

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshClothingSystemUtilities.cpp, строка 14 · function

```
bool FSkeletalMeshClothingSystemUtilities::AssignClothingToSection(USkeletalMesh * SkeletalMesh,UClothingAssetBase * ClothingAsset,int32 SkeletalMeshLodIndex,int32 SkeletalMeshSection,int32 ClothingLodIndex,FString * OutError)
```

AST · строки 14–78

```
16 Если (!SkeletalMesh || !SkeletalMesh->GetImportedModel())
18   Если (OutError)
18     Записывает в *OutError значение TEXT("SkeletalMesh or its imported model is null.")
19   Возвращает false
22 Если (!ClothingAsset)
24   Если (OutError)
24     Записывает в *OutError значение TEXT("ClothingAsset is null.")
25   Возвращает false
28 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(SkeletalMeshLodIndex))
30   Если (OutError)
30     Записывает в *OutError значение FString::Printf(TEXT("LOD index %d is out of range (mesh has %d LODs)."), SkeletalMeshLodIndex, SkeletalMesh->GetImportedModel()->LODModels.Num())
31   Возвращает false
34 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[SkeletalMeshLodIndex];
35 Если (!LODModel.Sections.IsValidIndex(SkeletalMeshSection))
37   Если (OutError)
37     Записывает в *OutError значение FString::Printf(TEXT("Section index %d is out of range (LOD %d has %d sections)."), SkeletalMeshSection, SkeletalMeshLodIndex, LODModel.Sections.Num())
38   Возвращает false
41 Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SkeletalMeshSection];
43 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
44 Объявляет — FScopedTransaction Transaction( LOCTEXT("AssignClothing", "Assign Section Cloth"));
46 Вызывает SkeletalMesh->Modify()
47 Вызывает ClothingAsset->Modify()
49 Объявляет — FSkelMeshSourceSectionUserData& OriginalSectionData = LODModel.UserSectionsData.FindOrAdd(Section.OriginalDataSectionIndex);
52 Объявляет — auto ClearOriginalSectionUserData = [&OriginalSectionData]() { OriginalSectionData.CorrespondClothAssetIndex = INDEX_NONE; OriginalSectionData.ClothingData.AssetGuid = FGuid(); OriginalSectionData.ClothingData.AssetLodIndex = INDEX_NONE; };
59 Если (UClothingAssetBase* CurrentAsset = SkeletalMesh->GetSectionClothingAsset(SkeletalMeshLodIndex, SkeletalMeshSection))
61   Вызывает CurrentAsset->Modify()
62   Вызывает CurrentAsset->UnbindFromSkeletalMesh(SkeletalMesh, SkeletalMeshLodIndex, SkeletalMeshSection)
63   Вызывает ClearOriginalSectionUserData()
66 Если (ClothingAsset->BindToSkeletalMesh(SkeletalMesh, SkeletalMeshLodIndex, SkeletalMeshSection, ClothingLodIndex))
68   Объявляет — int32 AssetIndex = INDEX_NONE;
69   Вызывает verify(SkeletalMesh->GetMeshClothingAssets().Find(ClothingAsset, AssetIndex))
70   Записывает в OriginalSectionData.CorrespondClothAssetIndex значение static_cast<int16>(AssetIndex)
71   Записывает в OriginalSectionData.ClothingData.AssetGuid значение ClothingAsset->GetAssetGuid()
72   Записывает в OriginalSectionData.ClothingData.AssetLodIndex значение ClothingLodIndex
73   Возвращает true
76 Если (OutError)
76   Записывает в *OutError значение FString::Printf(TEXT("Failed to bind clothing asset '%s' to LOD %d section %d (clothing LOD %d may be invalid or incompatible)."), *ClothingAsset->GetName(), SkeletalMeshLodIndex, SkeletalMeshSection, ClothingLodIndex)
77 Возвращает false
```

<a id="sym-1100657"></a>

## FSkeletalMeshClothingSystemUtilities::AssignClothingToSection::__anonfb94ccc90102

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshClothingSystemUtilities.cpp, строка 53 · function

```
FSkeletalMeshClothingSystemUtilities::AssignClothingToSection::__anonfb94ccc90102()
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — [&OriginalSectionData]
54 Записывает в OriginalSectionData.CorrespondClothAssetIndex значение INDEX_NONE
55 Записывает в OriginalSectionData.ClothingData.AssetGuid значение FGuid()
56 Записывает в OriginalSectionData.ClothingData.AssetLodIndex значение INDEX_NONE
```

<a id="sym-1100658"></a>

## FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshClothingSystemUtilities.cpp, строка 80 · function

```
bool FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection(USkeletalMesh * SkeletalMesh,int32 LodIndex,int32 SectionIndex,FString * OutError)
```

AST · строки 80–121

```
82 Если (!SkeletalMesh || !SkeletalMesh->GetImportedModel())
84   Если (OutError)
84     Записывает в *OutError значение TEXT("SkeletalMesh or its imported model is null.")
85   Возвращает false
88 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LodIndex))
90   Если (OutError)
90     Записывает в *OutError значение FString::Printf(TEXT("LOD index %d is out of range (mesh has %d LODs)."), LodIndex, SkeletalMesh->GetImportedModel()->LODModels.Num())
91   Возвращает false
94 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LodIndex];
95 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
97   Если (OutError)
97     Записывает в *OutError значение FString::Printf(TEXT("Section index %d is out of range (LOD %d has %d sections)."), SectionIndex, LodIndex, LODModel.Sections.Num())
98   Возвращает false
101 Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
103 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
104 Объявляет — FScopedTransaction Transaction( LOCTEXT("RemoveClothing", "Remove Cloth from Section"));
106 Вызывает SkeletalMesh->Modify()
108 Объявляет — FSkelMeshSourceSectionUserData& OriginalSectionData = LODModel.UserSectionsData.FindOrAdd(Section.OriginalDataSectionIndex);
111 Если (UClothingAssetBase* CurrentAsset = SkeletalMesh->GetSectionClothingAsset(LodIndex, SectionIndex))
113   Вызывает CurrentAsset->Modify()
114   Вызывает CurrentAsset->UnbindFromSkeletalMesh(SkeletalMesh, LodIndex, SectionIndex)
115   Записывает в OriginalSectionData.CorrespondClothAssetIndex значение INDEX_NONE
116   Записывает в OriginalSectionData.ClothingData.AssetGuid значение FGuid()
117   Записывает в OriginalSectionData.ClothingData.AssetLodIndex значение INDEX_NONE
118   Возвращает true
120 Возвращает false
```

<a id="sym-1100659"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 95 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1100660"></a>

## FSkeletalMeshEditor::FSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 99 · function

```
FSkeletalMeshEditor::FSkeletalMeshEditor()
```

AST · строки 99–106

```
101 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
102 Если (Editor != nullptr)
104   Вызывает Editor->RegisterForUndo(this)
```

<a id="sym-1100661"></a>

## FSkeletalMeshEditor::~FSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 108 · function

```
FSkeletalMeshEditor::~FSkeletalMeshEditor()
```

AST · строки 108–139

```
110 Если (FReimportManager::Instance())
112   Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
115 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
116 Если (Editor != nullptr)
118   Вызывает Editor->UnregisterForUndo(this)
125 Объявляет — const FEditorModeID ClothModeID = FName("ClothPaintMode");
126 Вызывает GetEditorModeManager().DestroyMode(ClothModeID)
134 Если (PersonaToolkit.IsValid())
136   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
137   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
```

<a id="sym-1100662"></a>

## IsReductionParentBaseLODUseSkeletalMeshBuildWorkflow

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 141 · function

```
bool IsReductionParentBaseLODUseSkeletalMeshBuildWorkflow(USkeletalMesh * SkeletalMesh,int32 TestLODIndex)
```

AST · строки 141–161

```
143 Объявляет — FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(TestLODIndex);
144 Если (LODInfo == nullptr || !SkeletalMesh->GetImportedModel() || !SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(TestLODIndex))
146   Возвращает false
148 Если (SkeletalMesh->HasMeshDescription(TestLODIndex))
150   Возвращает true
152 Если (LODInfo->bHasBeenSimplified || SkeletalMesh->IsReductionActive(TestLODIndex))
154   Объявляет — int32 ReduceBaseLOD = LODInfo->ReductionSettings.BaseLOD;
155   Если (ReduceBaseLOD < TestLODIndex)
157     Возвращает IsReductionParentBaseLODUseSkeletalMeshBuildWorkflow(SkeletalMesh, ReduceBaseLOD)
160 Возвращает false
```

<a id="sym-1100663"></a>

## FSkeletalMeshEditor::OnRequestClose

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 163 · function

```
bool FSkeletalMeshEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 163–233

```
165 Объявляет — bool bAllowClose = GetEditorModeManager().OnRequestClose();
166 Если (!bAllowClose)
168   Возвращает false
171 Если (PersonaToolkit.IsValid() && SkeletalMesh)
173   Объявляет — bool bHaveModifiedLOD = false;
174   Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMesh->GetLODNum(); ++LODIndex)
176     Объявляет — FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LODIndex);
177     Если (LODInfo == nullptr || !SkeletalMesh->GetImportedModel() || !SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
179       Переходит к следующей итерации — continue;
182     Объявляет — bool bValidLODSettings = false;
183     Если (SkeletalMesh->GetLODSettings() != nullptr)
185       Объявляет — const int32 NumSettings = FMath::Min(SkeletalMesh->GetLODSettings()->GetNumberOfSettings(), SkeletalMesh->GetLODNum());
186       Если (LODIndex < NumSettings)
188         Записывает в bValidLODSettings значение true
191     Объявляет — const FSkeletalMeshLODGroupSettings* SkeletalMeshLODGroupSettings = bValidLODSettings ? &SkeletalMesh->GetLODSettings()->GetSettingsForLODLevel(LODIndex) : nullptr;
193     Объявляет — FGuid BuildGUID = LODInfo->ComputeDeriveDataCacheKey(SkeletalMeshLODGroupSettings);
194     Если (LODInfo->BuildGUID != BuildGUID)
196       Записывает в bHaveModifiedLOD значение true
197       Выходит из ближайшего цикла или switch — break;
199     Объявляет — FString BuildStringID = SkeletalMesh->GetImportedModel()->LODModels[LODIndex].GetLODModelDeriveDataKey();
200     Если (SkeletalMesh->GetImportedModel()->LODModels[LODIndex].BuildStringID != BuildStringID)
202       Записывает в bHaveModifiedLOD значение true
203       Выходит из ближайшего цикла или switch — break;
207   Если (bHaveModifiedLOD && InCloseReason != EAssetEditorCloseReason::AssetForceDeleted)
210     Объявляет — EAppReturnType::Type OkCancelReply = FMessageDialog::Open( EAppMsgType::OkCancel, FText::Format(LOCTEXT("SkeletalMeshEditorShouldApplyLODChanges", "We have to apply level of detail changes to {0} before exiting the skeletal mesh editor."), FText::FromString(PersonaToolkit->GetMesh()->GetName())) );
215     Выбор ветви — switch (OkCancelReply)
217       Ветка EAppReturnType::Ok
219         Вызывает SkeletalMesh->MarkPackageDirty()
220         Вызывает SkeletalMesh->PostEditChange()
221         Записывает в bAllowClose значение true
223         Выходит из ближайшего цикла или switch — break;
224       Ветка EAppReturnType::Cancel
226         Записывает в bAllowClose значение false
227         Выходит из ближайшего цикла или switch — break;
232 Возвращает bAllowClose
```

<a id="sym-1100664"></a>

## FSkeletalMeshEditor::SaveAsset_Execute

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 235 · function

```
void FSkeletalMeshEditor::SaveAsset_Execute()
```

AST · строки 235–239

```
237 Вызывает OnPreSaveAssetDelegate.Broadcast()
238 Вызывает ISkeletalMeshEditor::SaveAsset_Execute()
```

<a id="sym-1100665"></a>

## FSkeletalMeshEditor::SaveAssetAs_Execute

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 241 · function

```
void FSkeletalMeshEditor::SaveAssetAs_Execute()
```

AST · строки 241–245

```
243 Вызывает OnPreSaveAssetAsDelegate.Broadcast()
244 Вызывает ISkeletalMeshEditor::SaveAssetAs_Execute()
```

<a id="sym-1100666"></a>

## FSkeletalMeshEditor::RegisterTabSpawners

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 247 · function

```
void FSkeletalMeshEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 247–252

```
249 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
251 Записывает в SkeletalMeshEditorMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SkeletalMeshEditor", "SkeletalMeshEditor"))
```

<a id="sym-1100667"></a>

## FSkeletalMeshEditor::UnregisterTabSpawners

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 254 · function

```
void FSkeletalMeshEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-1100668"></a>

## FSkeletalMeshEditor::InitSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 259 · function

```
void FSkeletalMeshEditor::InitSkeletalMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USkeletalMesh * InSkeletalMesh)
```

AST · строки 259–329

```
261 Записывает в SkeletalMesh значение InSkeletalMesh
264 Если (FReimportManager::Instance())
266   Вызывает FReimportManager::Instance()->OnPostReimport().AddRaw(this, &FSkeletalMeshEditor::HandlePostReimport)
269 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
270 Записывает в PersonaToolkitArgs.OnPreviewSceneSettingsCustomized значение FOnPreviewSceneSettingsCustomized::FDelegate::CreateSP(this, &FSkeletalMeshEditor::HandleOnPreviewSceneSettingsCustomized)
272 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
273 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InSkeletalMesh, PersonaToolkitArgs)
275 Вызывает PersonaToolkit->GetPreviewScene()->SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode::ReferencePose)
277 Вызывает PersonaModule.RecordAssetOpened(FAssetData(InSkeletalMesh))
279 Объявляет — TSharedPtr<IPersonaPreviewScene> PreviewScene = PersonaToolkit->GetPreviewScene();
281 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
282 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP(this, &FSkeletalMeshEditor::HandleSelectionChanged)
283 Записывает в SkeletonTreeArgs.PreviewScene значение PreviewScene
284 Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
285 Записывает в SkeletonTreeArgs.bAllowInvisibleItemSelection значение true
287 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
288 Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(PersonaToolkit->GetSkeleton(), SkeletonTreeArgs)
290 Записывает в MorphTargetViewer значение PersonaModule.CreateDefaultMorphTargetViewerWidget(PreviewScene.ToSharedRef(), OnPostUndo)
292 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
293 Объявляет — const bool bCreateDefaultToolbar = true;
294 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, SkeletalMeshEditorAppIdentifier, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InSkeletalMesh)
296 Если (UModeManagerInteractiveToolsContext* ToolsContext = GetEditorModeManager().GetInteractiveToolsContext())
298   Вызывает ToolsContext->SetViewportInteractionsEnabled(true)
301 Объявляет — TSharedPtr<class IToolkitHost> PinnedToolkitHost = ToolkitHost.Pin();
302 Вызывает check(PinnedToolkitHost.IsValid())
303 Записывает в ModeUILayer значение MakeShareable(new FSkeletalMeshEditorModeUILayer(PinnedToolkitHost.Get()))
304 Вызывает ModeUILayer->SetModeMenuCategory(SkeletalMeshEditorMenuCategory)
306 Вызывает BindCommands()
308 Вызывает AddApplicationMode( SkeletalMeshEditorModes::SkeletalMeshEditorMode, MakeShareable(new FSkeletalMeshEditorMode(SharedThis(this), SkeletonTree.ToSharedRef(), MorphTargetViewer.ToSharedRef())))
312 Вызывает SetCurrentMode(SkeletalMeshEditorModes::SkeletalMeshEditorMode)
314 Вызывает ExtendMenu()
315 Вызывает ExtendToolbar()
316 Вызывает RegenerateMenusAndToolbars()
319 Вызывает PreviewScene->RegisterOnMeshClick(FOnMeshClick::CreateSP(this, &FSkeletalMeshEditor::HandleMeshClick))
320 Вызывает PreviewScene->SetAllowMeshHitProxies(true)
323 Объявляет — ISkeletalMeshEditorModule& SkeletalMeshEditorModule = FModuleManager::GetModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
324 Объявляет — const TArray<ISkeletalMeshEditorModule::FOnSkeletalMeshEditorInitialized>& PostInitDelegates = SkeletalMeshEditorModule.GetPostEditorInitDelegates();
325 Перебор — for (const auto& PostInitDelegate : PostInitDelegates)
327   Вызывает PostInitDelegate.ExecuteIfBound(SharedThis<ISkeletalMeshEditor>(this))
```

<a id="sym-1100669"></a>

## FSkeletalMeshEditor::OnBuildViewportInteractions

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 331 · function

```
void FSkeletalMeshEditor::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

AST · строки 331–338

```
333 Вызывает ISkeletalMeshEditor::OnBuildViewportInteractions(Source)
334 Если (Source)
336   Вызывает Source->AddInteraction<UFrustumSelectInteraction>()
```

<a id="sym-1100670"></a>

## FSkeletalMeshEditor::OnToolkitHostingStarted

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 340 · function

```
void FSkeletalMeshEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 340–345

```
342 Вызывает ISkeletalMeshEditor::OnToolkitHostingStarted(Toolkit)
344 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
```

<a id="sym-1100671"></a>

## FSkeletalMeshEditor::OnToolkitHostingFinished

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 347 · function

```
void FSkeletalMeshEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 347–352

```
349 Вызывает ISkeletalMeshEditor::OnToolkitHostingFinished(Toolkit)
351 Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1100672"></a>

## FSkeletalMeshEditor::PostInitAssetEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 354 · function

```
void FSkeletalMeshEditor::PostInitAssetEditor()
```

Передаёт управление ISkeletalMeshEditor::PostInitAssetEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 354–359

```
356 Вызывает ISkeletalMeshEditor::PostInitAssetEditor()
```

<a id="sym-1100673"></a>

## FSkeletalMeshEditor::GetToolkitFName

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 361 · function

```
FName FSkeletalMeshEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SkeletalMeshEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает FName("SkeletalMeshEditor")
```

<a id="sym-1100674"></a>

## FSkeletalMeshEditor::GetBaseToolkitName

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 366 · function

```
FText FSkeletalMeshEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "SkeletalMeshEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает LOCTEXT("AppLabel", "SkeletalMeshEditor")
```

<a id="sym-1100675"></a>

## FSkeletalMeshEditor::GetWorldCentricTabPrefix

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 371 · function

```
FString FSkeletalMeshEditor::GetWorldCentricTabPrefix() const
```

AST · строки 371–374

```
373 Возвращает LOCTEXT("WorldCentricTabPrefix", "SkeletalMeshEditor ").ToString()
```

<a id="sym-1100676"></a>

## FSkeletalMeshEditor::GetWorldCentricTabColorScale

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 376 · function

```
FLinearColor FSkeletalMeshEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1100677"></a>

## FSkeletalMeshEditor::AddReferencedObjects

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 381 · function

```
void FSkeletalMeshEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SkeletalMesh. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает Collector.AddReferencedObject(SkeletalMesh)
```

<a id="sym-1100678"></a>

## FSkeletalMeshEditor::BindCommands

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 386 · function

```
void FSkeletalMeshEditor::BindCommands()
```

AST · строки 386–419

```
388 Вызывает FSkeletalMeshEditorCommands::Register()
390 Объявляет — constexpr bool bWithNewFileFalse = false;
391 Объявляет — constexpr bool bWithDialogFalse = false;
392 Объявляет — constexpr bool bWithDialogTrue = true;
394 Объявляет — const FSkeletalMeshEditorCommands Commands = FSkeletalMeshEditorCommands::Get();
395 Вызывает ToolkitCommands->MapAction(Commands.ReimportMesh, FExecuteAction::CreateSP(this, &FSkeletalMeshEditor::HandleReimportMesh, FReimportParameters((int32)INDEX_NONE, bWithNewFileFalse, bWithDialogFalse)))
398 Вызывает ToolkitCommands->MapAction(Commands.ReimportAllMesh, FExecuteAction::CreateSP(this, &FSkeletalMeshEditor::HandleReimportAllMesh, FReimportParameters((int32)INDEX_NONE, bWithNewFileFalse, bWithDialogFalse)))
401 Вызывает ToolkitCommands->MapAction(Commands.ReimportWithDialog, FExecuteAction::CreateSP(this, &FSkeletalMeshEditor::HandleReimportMesh, FReimportParameters((int32)INDEX_NONE, bWithNewFileFalse, bWithDialogTrue)))
404 Вызывает ToolkitCommands->MapAction(FPersonaCommonCommands::Get().TogglePlay, FExecuteAction::CreateRaw(&GetPersonaToolkit()->GetPreviewScene().Get(), &IPersonaPreviewScene::TogglePlayback))
408 Вызывает ToolkitCommands->MapAction(Commands.BakeMaterials, FExecuteAction::CreateSP(this, &FSkeletalMeshEditor::BakeMaterials), FCanExecuteAction())
413 Объявляет — static constexpr bool bSelectedOnly = true;
414 Вызывает ToolkitCommands->MapAction(Commands.ResetBoneTransforms, FExecuteAction::CreateSP(GetSkeletonTree(), &ISkeletonTree::ResetBoneTransforms, bSelectedOnly))
417 Вызывает ToolkitCommands->MapAction(Commands.ResetAllBonesTransforms, FExecuteAction::CreateSP(GetSkeletonTree(), &ISkeletonTree::ResetBoneTransforms, !bSelectedOnly))
```

<a id="sym-1100679"></a>

## FSkeletalMeshEditor::GetSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 421 · function

```
TSharedPtr<FSkeletalMeshEditor> FSkeletalMeshEditor::GetSkeletalMeshEditor(const FToolMenuContext & InMenuContext)
```

AST · строки 421–432

```
423 Если (USkeletalMeshToolMenuContext* Context = InMenuContext.FindContext<USkeletalMeshToolMenuContext>())
425   Если (Context->SkeletalMeshEditor.IsValid())
427     Возвращает StaticCastSharedPtr<FSkeletalMeshEditor>(Context->SkeletalMeshEditor.Pin())
431 Возвращает TSharedPtr<FSkeletalMeshEditor>()
```

<a id="sym-1100680"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 434 · function

```
void FSkeletalMeshEditor::RegisterReimportContextMenu(const FName InBaseMenuName,bool bWithDialog)
```

AST · строки 434–625

```
436 Объявляет — static auto ReimportMeshWithNewFileAction = [](const FToolMenuContext& InMenuContext, int32 SourceFileIndex, bool bWithDialog) { constexpr bool bWithNewFileTrue = true; TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenuContext); if (SkeletalMeshEditor.IsValid()) { if (USkeletalMesh* FoundSkeletalMesh = SkeletalMeshEditor->SkeletalMesh) { if (UFbxSkeletalMeshImportData* SkeletalMeshImportData = Cast<UFbxSkeletalMeshImportData>(FoundSkeletalMesh->GetAssetImportData())) { SkeletalMeshImportData->ImportContentType = SourceFileIndex == 0 ? EFBXImportContentType::FBXICT_All : SourceFileIndex == 1 ? EFBXImportContentType::FBXICT_Geometry : EFBXImportContentType::FBXICT_SkinningWeights; } SkeletalMeshEditor->HandleReimportMesh(FReimportParameters(SourceFileIndex, bWithNewFileTrue, bWithDialog)); } } };
454 Объявляет — static auto ReimportAction = [](const FToolMenuContext& InMenuContext, const int32 SourceFileIndex, const bool bReimportAll, const bool bWithNewFile, const bool bWithDialog) { TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenuContext); if (SkeletalMeshEditor.IsValid()) { if (USkeletalMesh* FoundSkeletalMesh = SkeletalMeshEditor->SkeletalMesh) { UFbxSkeletalMeshImportData* SkeletalMeshImportData = FoundSkeletalMesh ? Cast<UFbxSkeletalMeshImportData>(FoundSkeletalMesh->GetAssetImportData()) : nullptr; if (SkeletalMeshImportData) { SkeletalMeshImportData->ImportContentType = SourceFileIndex == 0 ? EFBXImportContentType::FBXICT_All : SourceFileIndex == 1 ? EFBXImportContentType::FBXICT_Geometry : EFBXImportContentType::FBXICT_SkinningWeights; } if (bReimportAll) { SkeletalMeshEditor->HandleReimportAllMesh(FReimportParameters(SourceFileIndex, bWithNewFile, bWithDialog)); } else { SkeletalMeshEditor->HandleReimportMesh(FReimportParameters(SourceFileIndex, bWithNewFile, bWithDialog)); } } } };
479 Объявляет — static auto CreateReimportSubMenu = [](UToolMenu* InMenu, bool bReimportAll, bool bWithNewFile, bool bWithDialog) { TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context); if (SkeletalMeshEditor.IsValid()) { USkeletalMesh* InSkeletalMesh = SkeletalMeshEditor->SkeletalMesh; if (InSkeletalMesh && InSkeletalMesh->GetAssetImportData()) { //Get the data TArray<FString> SourceFilePaths; InSkeletalMesh->GetAssetImportData()->ExtractFilenames(SourceFilePaths); TArray<FString> SourceFileLabels; InSkeletalMesh->GetAssetImportData()->ExtractDisplayLabels(SourceFileLabels); if (SourceFileLabels.Num() > 0 && SourceFileLabels.Num() == SourceFilePaths.Num()) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); for (int32 SourceFileIndex = 0; SourceFileIndex < SourceFileLabels.Num(); ++SourceFileIndex) { FText ReimportLabel = FText::Format(LOCTEXT("ReimportNoLabel", "SourceFile {0}"), SourceFileIndex); FText ReimportLabelTooltip = FText::Format(LOCTEXT("ReimportNoLabelTooltip", "Reimport File: {0}"), FText::FromString(SourceFilePaths[SourceFileIndex])); if (SourceFileLabels[SourceFileIndex].Len() > 0) { ReimportLabel = FText::Format(LOCTEXT("ReimportLabel", "{0}"), FText::FromString(SourceFileLabels[SourceFileIndex])); ReimportLabelTooltip = FText::Format(LOCTEXT("ReimportLabelTooltip", "Reimport {0} File: {1}"), FText::FromString(SourceFileLabels[SourceFileIndex]), FText::FromString(SourceFilePaths[SourceFileIndex])); } Section.AddMenuEntry( NAME_None, ReimportLabel, ReimportLabelTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportAction, SourceFileIndex, bReimportAll, bWithNewFile, bWithDialog) ); } } } } };
519 Если (!UToolMenus::Get()->IsMenuRegistered(UToolMenus::JoinMenuPaths(InBaseMenuName, bWithDialog ? "ReimportWithDialogContextMenu" : "ReimportContextMenu")))
521   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(UToolMenus::JoinMenuPaths(InBaseMenuName, bWithDialog ? "ReimportWithDialogContextMenu" : "ReimportContextMenu"));
522   Вызывает ToolMenu->AddDynamicSection("Section", FNewToolMenuDelegate::CreateLambda([bWithDialog](UToolMenu* InMenu) { TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context); if (SkeletalMeshEditor.IsValid()) { USkeletalMesh* InSkeletalMesh = SkeletalMeshEditor->SkeletalMesh; bool bShowSubMenu = InSkeletalMesh != nullptr && InSkeletalMesh->GetAssetImportData() != nullptr && InSkeletalMesh->GetAssetImportData()->GetSourceFileCount() > 1; constexpr bool bWithNewFileFalse = false; constexpr bool bWithNewFileTrue = true; FToolMenuSection& Section = InMenu->AddSection("Section"); if (!bShowSubMenu) { //Reimport Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportMesh, FReimportParameters(0, bWithNewFileFalse, bWithDialog)))); Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportMesh, FReimportParameters(0, bWithNewFileTrue, bWithDialog)))); //Reimport ALL Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportAllMesh, FReimportParameters(0, bWithNewFileFalse, bWithDialog)))); Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportAllMesh, FReimportParameters(0, bWithNewFileTrue, bWithDialog)))); Section.AddSubMenu( "ReimportMultiSources", LOCTEXT("ReimportMultiSources", "Reimport Content"), LOCTEXT("ReimportMultiSourcesTooltip", "Reimport Geometry or Skinning Weights content, this will create multi import source file."), FNewToolMenuDelegate::CreateLambda([bWithDialog](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context); if (SkeletalMeshEditor.IsValid()) { Section.AddMenuEntry( "ReimportGeometryContentLabel", LOCTEXT("ReimportGeometryContentLabel", "Geometry"), LOCTEXT("ReimportGeometryContentLabelTooltipTooltip", "Reimport Geometry Only"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportMeshWithNewFileAction, 1, bWithDialog) ); Section.AddMenuEntry( "ReimportSkinningAndWeightsContentLabel", LOCTEXT("ReimportSkinningAndWeightsContentLabel", "Skinning And Weights"), LOCTEXT("ReimportSkinningAndWeightsContentLabelTooltipTooltip", "Reimport Skinning And Weights Only"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportMeshWithNewFileAction, 2, bWithDialog) ); } })); } else { //Create 4 submenu: Reimport, ReimportWithNewFile, ReimportAll and ReimportAllWithNewFile Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, false, false, bWithDialog)); Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, false, true, bWithDialog)); Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, true, false, bWithDialog)); Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, true, true, bWithDialog)); } } }))
```

<a id="sym-1100681"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70102

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 437 · function

```
FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70102(const FToolMenuContext& InMenuContext, int32 SourceFileIndex, bool bWithDialog)
```

Лямбда AST · строки 437–452

```
436 Захват лямбды — []
438 Объявляет — constexpr bool bWithNewFileTrue = true;
439 Объявляет — TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenuContext);
440 Если (SkeletalMeshEditor.IsValid())
442   Если (USkeletalMesh* FoundSkeletalMesh = SkeletalMeshEditor->SkeletalMesh)
444     Если (UFbxSkeletalMeshImportData* SkeletalMeshImportData = Cast<UFbxSkeletalMeshImportData>(FoundSkeletalMesh->GetAssetImportData()))
446       Записывает в SkeletalMeshImportData->ImportContentType значение SourceFileIndex == 0 ? EFBXImportContentType::FBXICT_All : SourceFileIndex == 1 ? EFBXImportContentType::FBXICT_Geometry : EFBXImportContentType::FBXICT_SkinningWeights
449     Вызывает SkeletalMeshEditor->HandleReimportMesh(FReimportParameters(SourceFileIndex, bWithNewFileTrue, bWithDialog))
```

<a id="sym-1100682"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70202

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 455 · function

```
FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70202(const FToolMenuContext& InMenuContext, const int32 SourceFileIndex, const bool bReimportAll, const bool bWithNewFile, const bool bWithDialog)
```

Лямбда AST · строки 455–477

```
454 Захват лямбды — []
456 Объявляет — TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenuContext);
457 Если (SkeletalMeshEditor.IsValid())
459   Если (USkeletalMesh* FoundSkeletalMesh = SkeletalMeshEditor->SkeletalMesh)
461     Объявляет — UFbxSkeletalMeshImportData* SkeletalMeshImportData = FoundSkeletalMesh ? Cast<UFbxSkeletalMeshImportData>(FoundSkeletalMesh->GetAssetImportData()) : nullptr;
462     Если (SkeletalMeshImportData)
464       Записывает в SkeletalMeshImportData->ImportContentType значение SourceFileIndex == 0 ? EFBXImportContentType::FBXICT_All : SourceFileIndex == 1 ? EFBXImportContentType::FBXICT_Geometry : EFBXImportContentType::FBXICT_SkinningWeights
467     Если (bReimportAll)
469       Вызывает SkeletalMeshEditor->HandleReimportAllMesh(FReimportParameters(SourceFileIndex, bWithNewFile, bWithDialog))
471     Иначе
473       Вызывает SkeletalMeshEditor->HandleReimportMesh(FReimportParameters(SourceFileIndex, bWithNewFile, bWithDialog))
```

<a id="sym-1100683"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70302

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 480 · function

```
FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70302(UToolMenu* InMenu, bool bReimportAll, bool bWithNewFile, bool bWithDialog)
```

Лямбда AST · строки 480–517

```
479 Захват лямбды — []
481 Объявляет — TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context);
482 Если (SkeletalMeshEditor.IsValid())
484   Объявляет — USkeletalMesh* InSkeletalMesh = SkeletalMeshEditor->SkeletalMesh;
485   Если (InSkeletalMesh && InSkeletalMesh->GetAssetImportData())
488     Объявляет — TArray<FString> SourceFilePaths;
489     Вызывает InSkeletalMesh->GetAssetImportData()->ExtractFilenames(SourceFilePaths)
490     Объявляет — TArray<FString> SourceFileLabels;
491     Вызывает InSkeletalMesh->GetAssetImportData()->ExtractDisplayLabels(SourceFileLabels)
493     Если (SourceFileLabels.Num() > 0 && SourceFileLabels.Num() == SourceFilePaths.Num())
495       Объявляет — FToolMenuSection& Section = InMenu->AddSection("Reimport");
496       Цикл — for (int32 SourceFileIndex = 0; SourceFileIndex < SourceFileLabels.Num(); ++SourceFileIndex)
498         Объявляет — FText ReimportLabel = FText::Format(LOCTEXT("ReimportNoLabel", "SourceFile {0}"), SourceFileIndex);
499         Объявляет — FText ReimportLabelTooltip = FText::Format(LOCTEXT("ReimportNoLabelTooltip", "Reimport File: {0}"), FText::FromString(SourceFilePaths[SourceFileIndex]));
500         Если (SourceFileLabels[SourceFileIndex].Len() > 0)
502           Записывает в ReimportLabel значение FText::Format(LOCTEXT("ReimportLabel", "{0}"), FText::FromString(SourceFileLabels[SourceFileIndex]))
503           Записывает в ReimportLabelTooltip значение FText::Format(LOCTEXT("ReimportLabelTooltip", "Reimport {0} File: {1}"), FText::FromString(SourceFileLabels[SourceFileIndex]), FText::FromString(SourceFilePaths[SourceFileIndex]))
506         Вызывает Section.AddMenuEntry( NAME_None, ReimportLabel, ReimportLabelTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportAction, SourceFileIndex, bReimportAll, bWithNewFile, bWithDialog) )
```

<a id="sym-1100684"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70402

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 523 · function

```
FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70402(UToolMenu* InMenu)
```

Лямбда AST · строки 523–623

```
522 Захват лямбды — [bWithDialog]
524 Объявляет — TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context);
525 Если (SkeletalMeshEditor.IsValid())
527   Объявляет — USkeletalMesh* InSkeletalMesh = SkeletalMeshEditor->SkeletalMesh;
528   Объявляет — bool bShowSubMenu = InSkeletalMesh != nullptr && InSkeletalMesh->GetAssetImportData() != nullptr && InSkeletalMesh->GetAssetImportData()->GetSourceFileCount() > 1;
530   Объявляет — constexpr bool bWithNewFileFalse = false;
531   Объявляет — constexpr bool bWithNewFileTrue = true;
533   Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
534   Если (!bShowSubMenu)
537     Вызывает Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportMesh, FReimportParameters(0, bWithNewFileFalse, bWithDialog))))
544     Вызывает Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportMesh, FReimportParameters(0, bWithNewFileTrue, bWithDialog))))
552     Вызывает Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportAllMesh, FReimportParameters(0, bWithNewFileFalse, bWithDialog))))
559     Вызывает Section.AddMenuEntry( FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SkeletalMeshEditor.ToSharedRef(), &FSkeletalMeshEditor::HandleReimportAllMesh, FReimportParameters(0, bWithNewFileTrue, bWithDialog))))
566     Вызывает Section.AddSubMenu( "ReimportMultiSources", LOCTEXT("ReimportMultiSources", "Reimport Content"), LOCTEXT("ReimportMultiSourcesTooltip", "Reimport Geometry or Skinning Weights content, this will create multi import source file."), FNewToolMenuDelegate::CreateLambda([bWithDialog](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context); if (SkeletalMeshEditor.IsValid()) { Section.AddMenuEntry( "ReimportGeometryContentLabel", LOCTEXT("ReimportGeometryContentLabel", "Geometry"), LOCTEXT("ReimportGeometryContentLabelTooltipTooltip", "Reimport Geometry Only"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportMeshWithNewFileAction, 1, bWithDialog) ); Section.AddMenuEntry( "ReimportSkinningAndWeightsContentLabel", LOCTEXT("ReimportSkinningAndWeightsContentLabel", "Skinning And Weights"), LOCTEXT("ReimportSkinningAndWeightsContentLabelTooltipTooltip", "Reimport Skinning And Weights Only"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportMeshWithNewFileAction, 2, bWithDialog) ); } }))
595   Иначе
598     Вызывает Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMesh->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, false, false, bWithDialog))
604     Вызывает Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportMeshWithNewFile->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, false, true, bWithDialog))
610     Вызывает Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMesh->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, true, false, bWithDialog))
616     Вызывает Section.AddSubMenu( FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetCommandName(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetLabel(), FSkeletalMeshEditorCommands::Get().ReimportAllMeshWithNewFile->GetDescription(), FNewToolMenuDelegate::CreateLambda(CreateReimportSubMenu, true, true, bWithDialog))
```

<a id="sym-1100685"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70402::__anon0e7e04d70502

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 571 · function

```
FSkeletalMeshEditor::RegisterReimportContextMenu::__anon0e7e04d70402::__anon0e7e04d70502(UToolMenu* InMenu)
```

Лямбда AST · строки 571–593

```
570 Захват лямбды — [bWithDialog]
572 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Reimport");
574 Объявляет — TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InMenu->Context);
575 Если (SkeletalMeshEditor.IsValid())
577   Вызывает Section.AddMenuEntry( "ReimportGeometryContentLabel", LOCTEXT("ReimportGeometryContentLabel", "Geometry"), LOCTEXT("ReimportGeometryContentLabelTooltipTooltip", "Reimport Geometry Only"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportMeshWithNewFileAction, 1, bWithDialog) )
585   Вызывает Section.AddMenuEntry( "ReimportSkinningAndWeightsContentLabel", LOCTEXT("ReimportSkinningAndWeightsContentLabel", "Skinning And Weights"), LOCTEXT("ReimportSkinningAndWeightsContentLabelTooltipTooltip", "Reimport Skinning And Weights Only"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FToolMenuExecuteAction::CreateLambda(ReimportMeshWithNewFileAction, 2, bWithDialog) )
```

<a id="sym-1100686"></a>

## FSkeletalMeshEditor::ExtendToolbar

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 627 · function

```
void FSkeletalMeshEditor::ExtendToolbar()
```

AST · строки 627–705

```
631 Объявляет — FName ParentName;
632 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
634 Объявляет — constexpr bool bWithDialogFalse = false;
635 Объявляет — constexpr bool bWithDialogTrue = true;
636 Вызывает RegisterReimportContextMenu(MenuName, bWithDialogFalse)
637 Вызывает RegisterReimportContextMenu(MenuName, bWithDialogTrue)
639 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
640 Объявляет — const FToolMenuInsert SectionInsertLocation("Asset", EToolMenuInsertType::After);
643 Вызывает ToolMenu->AddDynamicSection("Persona", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InToolMenu->Context); if (SkeletalMeshEditor.IsValid() && SkeletalMeshEditor->PersonaToolkit.IsValid()) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); FPersonaModule::FCommonToolbarExtensionArgs Args; Args.bPreviewMesh = false; PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args); } }), SectionInsertLocation)
658 Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("Mesh", FText(), SectionInsertLocation);
660 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FSkeletalMeshEditorCommands::Get().ReimportMesh))
662 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton("ReimportContextMenu", FUIAction(), FNewToolMenuDelegate(), FText(), FText(), FSlateIcon(), true))
664 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FSkeletalMeshEditorCommands::Get().ReimportWithDialog))
666 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton("ReimportWithDialogContextMenu", FUIAction(), FNewToolMenuDelegate(), FText(), FText(), FSlateIcon(), true))
670 Если (ToolbarExtender.IsValid())
672   Вызывает RemoveToolbarExtender(ToolbarExtender)
673   Вызывает ToolbarExtender.Reset()
676 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
678 Вызывает AddToolbarExtender(ToolbarExtender)
680 Объявляет — ISkeletalMeshEditorModule& SkeletalMeshEditorModule = FModuleManager::GetModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
681 Вызывает AddToolbarExtender(SkeletalMeshEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
683 Объявляет — TArray<ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender> ToolbarExtenderDelegates = SkeletalMeshEditorModule.GetAllSkeletalMeshEditorToolbarExtenders();
685 Перебор — for (auto& ToolbarExtenderDelegate : ToolbarExtenderDelegates)
687   Если (ToolbarExtenderDelegate.IsBound())
689     Вызывает AddToolbarExtender(ToolbarExtenderDelegate.Execute(GetToolkitCommands(), SharedThis(this)))
693 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ParentToolbarBuilder) { // Second toolbar on right side FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(SkeletalMesh); AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily)); } ))
```

<a id="sym-1100687"></a>

## FSkeletalMeshEditor::ExtendToolbar::__anon0e7e04d70602

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 644 · function

```
FSkeletalMeshEditor::ExtendToolbar::__anon0e7e04d70602(UToolMenu* InToolMenu)
```

Лямбда AST · строки 644–653

```
643 Захват лямбды — []
645 Объявляет — TSharedPtr<FSkeletalMeshEditor> SkeletalMeshEditor = GetSkeletalMeshEditor(InToolMenu->Context);
646 Если (SkeletalMeshEditor.IsValid() && SkeletalMeshEditor->PersonaToolkit.IsValid())
648   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
649   Объявляет — FPersonaModule::FCommonToolbarExtensionArgs Args;
650   Записывает в Args.bPreviewMesh значение false
651   Вызывает PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args)
```

<a id="sym-1100688"></a>

## FSkeletalMeshEditor::ExtendToolbar::__anon0e7e04d70702

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 698 · function

```
FSkeletalMeshEditor::ExtendToolbar::__anon0e7e04d70702(FToolBarBuilder& ParentToolbarBuilder)
```

Лямбда AST · строки 698–703

```
697 Захват лямбды — [this]
700 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
701 Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(SkeletalMesh);
702 Вызывает AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily))
```

<a id="sym-1100689"></a>

## FSkeletalMeshEditor::InitToolMenuContext

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 707 · function

```
void FSkeletalMeshEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 707–718

```
709 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
711 Объявляет — USkeletalMeshToolMenuContext* Context = NewObject<USkeletalMeshToolMenuContext>();
712 Записывает в Context->SkeletalMeshEditor значение SharedThis(this)
713 Вызывает MenuContext.AddObject(Context)
715 Объявляет — UPersonaToolMenuContext* PersonaContext = NewObject<UPersonaToolMenuContext>();
716 Вызывает PersonaContext->SetToolkit(GetPersonaToolkit())
717 Вызывает MenuContext.AddObject(PersonaContext)
```

<a id="sym-1100690"></a>

## FSkeletalMeshEditor::AddViewportOverlayWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 720 · function

```
void FSkeletalMeshEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 720–726

```
722 Если (Viewport.IsValid())
724   Вызывает Viewport->AddOverlayWidget(InOverlaidWidget, ZOrder)
```

<a id="sym-1100691"></a>

## FSkeletalMeshEditor::RemoveViewportOverlayWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 729 · function

```
void FSkeletalMeshEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

AST · строки 729–735

```
731 Если (Viewport.IsValid())
733   Вызывает Viewport->RemoveOverlayWidget(InOverlaidWidget)
```

<a id="sym-1100692"></a>

## FSkeletalMeshEditor::ProcessCommandBindings

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 737 · function

```
bool FSkeletalMeshEditor::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

AST · строки 737–745

```
739 Если (HostedToolkit.IsValid() && HostedToolkit->ProcessCommandBindings(InKeyEvent))
741   Возвращает true
744 Возвращает ISkeletalMeshEditor::ProcessCommandBindings(InKeyEvent)
```

<a id="sym-1100693"></a>

## FSkeletalMeshEditor::OnRemoveSectionFromLodAndBelowMenuItemClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 748 · function

```
void FSkeletalMeshEditor::OnRemoveSectionFromLodAndBelowMenuItemClicked(int32 LodIndex,int32 SectionIndex)
```

AST · строки 748–780

```
750 Если (SkeletalMesh == nullptr || !SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LodIndex) || !SkeletalMesh->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex))
752   Завершает вызов без значения
754 Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = SkeletalMesh->GetLODInfo(LodIndex);
755 Если (SkeletalMeshLODInfo == nullptr)
757   Завершает вызов без значения
759 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeGenerateUpTo", "Set Generate Up To"));
760 Вызывает SkeletalMesh->Modify()
762 Записывает в SkeletalMesh->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex значение LodIndex
763 Объявляет — FSkeletalMeshUpdateContext UpdateContext;
764 Записывает в UpdateContext.SkeletalMesh значение SkeletalMesh
765 Вызывает UpdateContext.AssociatedComponents.Push(GetPersonaToolkit()->GetPreviewMeshComponent())
767 Объявляет — TArray<int32> BaseLodIndexes;
768 Вызывает BaseLodIndexes.Add(LodIndex)
769 Цикл — for (int32 GenerateLodIndex = LodIndex + 1; GenerateLodIndex < SkeletalMesh->GetImportedModel()->LODModels.Num(); ++GenerateLodIndex)
771   Объявляет — const FSkeletalMeshLODInfo* CurrentSkeletalMeshLODInfo = SkeletalMesh->GetLODInfo(GenerateLodIndex);
772   Если (CurrentSkeletalMeshLODInfo != nullptr && CurrentSkeletalMeshLODInfo->bHasBeenSimplified && BaseLodIndexes.Contains(CurrentSkeletalMeshLODInfo->ReductionSettings.BaseLOD))
774     Вызывает FLODUtilities::SimplifySkeletalMeshLOD(UpdateContext, GenerateLodIndex, GetTargetPlatformManagerRef().GetRunningTargetPlatform(), true)
775     Вызывает BaseLodIndexes.Add(GenerateLodIndex)
778 Вызывает SkeletalMesh->PostEditChange()
779 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1100694"></a>

## FSkeletalMeshEditor::FillApplyClothingAssetMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 782 · function

```
void FSkeletalMeshEditor::FillApplyClothingAssetMenu(FMenuBuilder & MenuBuilder,int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 782–825

```
784 Если (const USkeletalMesh* const Mesh = GetPersonaToolkit()->GetPreviewMesh())
786   Вызывает MenuBuilder.BeginSection(TEXT("ApplyClothingMenu"), LOCTEXT("ApplyClothingMenuHeader", "Available Assets"))
788   Перебор — for (UClothingAssetBase* const Asset : Mesh->GetMeshClothingAssets())
790     Если (Asset)
792       Объявляет — FUIAction Action;
793       Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &FSkeletalMeshEditor::CanApplyClothing, InLodIndex, InSectionIndex)
795       Если (const UClothingAssetCommon* const AssetCommon = Cast<UClothingAssetCommon>(Asset))
797         Объявляет — const int32 NumClothLods = AssetCommon->GetNumLods();
798         Цикл — for (int32 ClothLodIndex = 0; ClothLodIndex < NumClothLods; ++ClothLodIndex)
800           Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &FSkeletalMeshEditor::OnApplyClothingAssetClicked, Asset, InLodIndex, InSectionIndex, ClothLodIndex)
802           Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ApplyClothingMenuItem", "{0} - LOD{1}"), FText::FromString(Asset->GetName()), FText::AsNumber(ClothLodIndex)), LOCTEXT("ApplyClothingMenuItem_ToolTip", "Apply this clothing data to the selected mesh LOD and section"), FSlateIcon(), Action)
809       Иначе
811         Объявляет — const int32 ClothLodIndex = InLodIndex;
812         Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &FSkeletalMeshEditor::OnApplyClothingAssetClicked, Asset, InLodIndex, InSectionIndex, ClothLodIndex)
814         Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Asset->GetName()), LOCTEXT("ApplyClothingMenuItem_ToolTip", "Apply this clothing data to the selected mesh LOD and section"), FSlateIcon(), Action)
823   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1100695"></a>

## FSkeletalMeshEditor::FillCreateClothingMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 827 · function

```
void FSkeletalMeshEditor::FillCreateClothingMenu(FMenuBuilder & MenuBuilder,int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 827–845

```
829 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
831 Если (!Mesh)
833   Завершает вызов без значения
836 Объявляет — TSharedRef<SWidget> Widget = SNew(SCreateClothingSettingsPanel) .Mesh(Mesh) .MeshName(Mesh->GetName()) .LodIndex(InLodIndex) .SectionIndex(InSectionIndex) .OnCreateRequested(this, &FSkeletalMeshEditor::OnCreateClothingAssetMenuItemClicked) .bIsSubImport(false);
844 Вызывает MenuBuilder.AddWidget(Widget, FText::GetEmpty(), true, false)
```

<a id="sym-1100696"></a>

## FSkeletalMeshEditor::FillCreateClothingLodMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 847 · function

```
void FSkeletalMeshEditor::FillCreateClothingLodMenu(FMenuBuilder & MenuBuilder,int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 847–865

```
849 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
851 Если (!Mesh)
853   Завершает вызов без значения
856 Объявляет — TSharedRef<SWidget> Widget = SNew(SCreateClothingSettingsPanel) .Mesh(Mesh) .MeshName(Mesh->GetName()) .LodIndex(InLodIndex) .SectionIndex(InSectionIndex) .OnCreateRequested(this, &FSkeletalMeshEditor::OnCreateClothingAssetMenuItemClicked) .bIsSubImport(true);
864 Вызывает MenuBuilder.AddWidget(Widget, FText::GetEmpty(), true, false)
```

<a id="sym-1100697"></a>

## FSkeletalMeshEditor::OnRemoveClothingAssetMenuItemClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 867 · function

```
void FSkeletalMeshEditor::OnRemoveClothingAssetMenuItemClicked(int32 InLodIndex,int32 InSectionIndex)
```

Передаёт управление RemoveClothing с аргументами InLodIndex, InSectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 867–870

```
869 Вызывает RemoveClothing(InLodIndex, InSectionIndex)
```

<a id="sym-1100698"></a>

## FSkeletalMeshEditor::OnCreateClothingAssetMenuItemClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 872 · function

```
void FSkeletalMeshEditor::OnCreateClothingAssetMenuItemClicked(FSkeletalMeshClothBuildParams & Params)
```

AST · строки 872–956

```
875 Вызывает FSlateApplication::Get().DismissAllMenus()
877 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
879 Если (Mesh)
881   Вызывает Mesh->Modify()
883   Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
885   Если (Params.bRemoveFromMesh)
888     Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(Mesh);
891     Вызывает Mesh->RemoveMeshSection(Params.LodIndex, Params.SourceSection)
895   Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(Mesh);
898   Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>("ClothingSystemEditorInterface");
899   Объявляет — UClothingAssetFactoryBase* AssetFactory = ClothingEditorModule.GetClothingAssetFactory();
902   Если (Params.TargetAsset.IsValid())
904     Объявляет — UClothingAssetBase* TargetAssetPtr = Params.TargetAsset.Get();
905     Объявляет — int32 SectionIndex = -1, AssetLodIndex = -1;
906     Если (Params.bRemapParameters)
908       Если (TargetAssetPtr && Mesh->GetImportedModel()->LODModels.IsValidIndex(Params.TargetLod))
911         Объявляет — FSkeletalMeshLODModel& SkelLod = Mesh->GetImportedModel()->LODModels[Params.TargetLod];
912         Цикл — for (int32 i = 0; i < SkelLod.Sections.Num(); ++i)
914           Если (SkelLod.Sections[i].ClothingData.AssetGuid == TargetAssetPtr->GetAssetGuid())
916             Записывает в SectionIndex значение i
917             Записывает в AssetLodIndex значение SkelLod.Sections[i].ClothingData.AssetLodIndex
918             Вызывает RemoveClothing(Params.TargetLod, SectionIndex)
919             Выходит из ближайшего цикла или switch — break;
925     Вызывает AssetFactory->ImportLodToClothing(Mesh, Params)
927     Если (Params.bRemapParameters)
930       Если (TargetAssetPtr && SectionIndex > -1)
932         Вызывает ApplyClothing(TargetAssetPtr, Params.TargetLod, SectionIndex, AssetLodIndex)
936   Иначе
938     Объявляет — UClothingAssetBase* NewClothingAsset = AssetFactory->CreateFromSkeletalMesh(Mesh, Params);
940     Если (NewClothingAsset)
942       Вызывает Mesh->AddClothingAsset(NewClothingAsset)
947   Объявляет — UDebugSkelMeshComponent * MeshComponent = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent();
948   Если (MeshComponent)
950     Вызывает MeshComponent->SetSelectedEditorSection(INDEX_NONE)
951     Вызывает MeshComponent->SetSelectedEditorMaterial(INDEX_NONE)
952     Вызывает MeshComponent->SetMaterialPreview(INDEX_NONE)
953     Вызывает MeshComponent->SetSectionPreview(INDEX_NONE)
```

<a id="sym-1100699"></a>

## FSkeletalMeshEditor::OnApplyClothingAssetClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 958 · function

```
void FSkeletalMeshEditor::OnApplyClothingAssetClicked(UClothingAssetBase * InAssetToApply,int32 InMeshLodIndex,int32 InMeshSectionIndex,int32 InClothLodIndex)
```

Передаёт управление ApplyClothing с аргументами InAssetToApply, InMeshLodIndex, InMeshSectionIndex, InClothLodIndex. Сам вызов записан как отдельная инструкция.

AST · строки 958–961

```
960 Вызывает ApplyClothing(InAssetToApply, InMeshLodIndex, InMeshSectionIndex, InClothLodIndex)
```

<a id="sym-1100700"></a>

## FSkeletalMeshEditor::CanApplyClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 963 · function

```
bool FSkeletalMeshEditor::CanApplyClothing(int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 963–983

```
965 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
967 Если (Mesh->GetMeshClothingAssets().Num() > 0)
969   Объявляет — FSkeletalMeshModel* MeshResource = Mesh->GetImportedModel();
971   Если (MeshResource->LODModels.IsValidIndex(InLodIndex))
973     Объявляет — FSkeletalMeshLODModel& LodModel = MeshResource->LODModels[InLodIndex];
975     Если (LodModel.Sections.IsValidIndex(InSectionIndex))
977       Возвращает !LodModel.Sections[InSectionIndex].HasClothingData()
982 Возвращает false
```

<a id="sym-1100701"></a>

## FSkeletalMeshEditor::CanRemoveClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 985 · function

```
bool FSkeletalMeshEditor::CanRemoveClothing(int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 985–1002

```
987 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
989 Объявляет — FSkeletalMeshModel* MeshResource = Mesh->GetImportedModel();
991 Если (MeshResource->LODModels.IsValidIndex(InLodIndex))
993   Объявляет — FSkeletalMeshLODModel& LodModel = MeshResource->LODModels[InLodIndex];
995   Если (LodModel.Sections.IsValidIndex(InSectionIndex))
997     Возвращает LodModel.Sections[InSectionIndex].HasClothingData()
1001 Возвращает false
```

<a id="sym-1100702"></a>

## FSkeletalMeshEditor::CanCreateClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1004 · function

```
bool FSkeletalMeshEditor::CanCreateClothing(int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 1004–1023

```
1006 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
1008 Объявляет — FSkeletalMeshModel* MeshResource = Mesh->GetImportedModel();
1010 Если (MeshResource->LODModels.IsValidIndex(InLodIndex))
1012   Объявляет — FSkeletalMeshLODModel& LodModel = MeshResource->LODModels[InLodIndex];
1014   Если (LodModel.Sections.IsValidIndex(InSectionIndex))
1016     Объявляет — FSkelMeshSection& Section = LodModel.Sections[InSectionIndex];
1018     Возвращает !Section.HasClothingData()
1022 Возвращает false
```

<a id="sym-1100703"></a>

## FSkeletalMeshEditor::CanCreateClothingLod

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1025 · function

```
bool FSkeletalMeshEditor::CanCreateClothingLod(int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 1025–1030

```
1027 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
1029 Возвращает Mesh && Mesh->GetMeshClothingAssets().Num() > 0 && CanApplyClothing(InLodIndex, InSectionIndex)
```

<a id="sym-1100704"></a>

## FSkeletalMeshEditor::ApplyClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1032 · function

```
void FSkeletalMeshEditor::ApplyClothing(UClothingAssetBase * InAsset,int32 InLodIndex,int32 InSectionIndex,int32 InClothingLod)
```

AST · строки 1032–1051

```
1034 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetPreviewMesh();
1036 Если (Mesh == nullptr)
1038   Завершает вызов без значения
1040 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
1042 Если (InAsset)
1044   Вызывает FSkeletalMeshClothingSystemUtilities::AssignClothingToSection(Mesh, InAsset, InLodIndex, InSectionIndex, InClothingLod, nullptr)
1046 Иначе
1048   Вызывает FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection(Mesh, InLodIndex, InSectionIndex, nullptr)
```

<a id="sym-1100705"></a>

## FSkeletalMeshEditor::RemoveClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1053 · function

```
void FSkeletalMeshEditor::RemoveClothing(int32 InLodIndex,int32 InSectionIndex)
```

AST · строки 1053–1065

```
1055 Объявляет — USkeletalMesh* const Mesh = GetPersonaToolkit()->GetPreviewMesh();
1057 Если (!Mesh)
1059   Завершает вызов без значения
1061 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
1063 Вызывает FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection(Mesh, InLodIndex, InSectionIndex, nullptr)
```

<a id="sym-1100706"></a>

## FSkeletalMeshEditor::ExtendMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1067 · function

```
void FSkeletalMeshEditor::ExtendMenu()
```

AST · строки 1067–1223

```
1069 Записывает в MenuExtender значение MakeShareable(new FExtender)
1071 Вызывает AddMenuExtender(MenuExtender)
1073 Объявляет — ISkeletalMeshEditorModule& SkeletalMeshEditorModule = FModuleManager::GetModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
1074 Вызывает AddMenuExtender(SkeletalMeshEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
1076 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
1078 Объявляет — UToolMenu* AssetMenu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Asset");
1080 Объявляет — FToolMenuSection& AssetSection = AssetMenu->FindOrAddSection("AssetEditorActions");
1081 Объявляет — const FName SkeletalMeshToolkitName = GetToolkitFName();
1082 Вызывает AssetSection.AddDynamicEntry("AssetManagerEditorSkeletalMeshCommands", FNewToolMenuSectionDelegate::CreateLambda([SkeletalMeshToolkitName](FToolMenuSection& InSection) { UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>(); if (MenuContext && MenuContext->Toolkit.IsValid() && MenuContext->Toolkit.Pin()->GetToolkitFName() == SkeletalMeshToolkitName) { InSection.AddMenuEntry(FSkeletalMeshEditorCommands::Get().BakeMaterials); } } ))
1094 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportMenuId))
1096   Объявляет — UToolMenu* ViewportMenu = UToolMenus::Get()->RegisterMenu(ViewportMenuId);
1097   Объявляет — FToolMenuSection& AssetSection = ViewportMenu->AddSection("Asset", LOCTEXT("MeshClickMenu_Section_Asset", "Asset"));
1098   Вызывает AssetSection.AddDynamicEntry("DynamicAssetEntries", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (USkeletalMeshEditorContextMenuContext* MenuContext = InSection.FindContext<USkeletalMeshEditorContextMenuContext>()) { const int32 LodIndex = MenuContext->LodIndex; const int32 SectionIndex = MenuContext->SectionIndex; TSharedRef<SWidget> InfoWidget = SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(2.5f, 5.0f, 2.5f, 0.0f)) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) //.Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(FText::Format(LOCTEXT("MeshClickMenu_SectionInfo", "LOD{0} - Section {1}"), LodIndex, SectionIndex)) ] ] ]; InSection.AddEntry(FToolMenuEntry::InitWidget("InfoWidget", InfoWidget, FText::GetEmpty(), true, false, true)); } }))
1131   Объявляет — FToolMenuSection& ClothSection = ViewportMenu->AddSection("Clothing", LOCTEXT("MeshClickMenu_Section_Clothing", "Clothing"));
1132   Вызывает ClothSection.AddDynamicEntry("DynamicClothingEntries", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (USkeletalMeshEditorContextMenuContext* MenuContext = InSection.FindContext<USkeletalMeshEditorContextMenuContext>()) { TSharedPtr<FSkeletalMeshEditor> Editor = GetSkeletalMeshEditor(InSection.Context); if(Editor.IsValid()) { const int32 LodIndex = MenuContext->LodIndex; const int32 SectionIndex = MenuContext->SectionIndex; InSection.AddSubMenu( "ApplyClothing", LOCTEXT("MeshClickMenu_AssetApplyMenu", "Apply Clothing Data..."), LOCTEXT("MeshClickMenu_AssetApplyMenu_ToolTip", "Select clothing data to apply to the selected section."), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Editor.Get(), &FSkeletalMeshEditor::FillApplyClothingAssetMenu, LodIndex, SectionIndex)), FToolUIActionChoice(FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanApplyClothing, LodIndex, SectionIndex) )), EUserInterfaceActionType::Button ); InSection.AddMenuEntry( "RemoveClothing", LOCTEXT("MeshClickMenu_RemoveClothing", "Remove Clothing Data"), LOCTEXT("MeshClickMenu_RemoveClothing_ToolTip", "Remove the currently assigned clothing data."), FSlateIcon(), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::OnRemoveClothingAssetMenuItemClicked, LodIndex, SectionIndex), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanRemoveClothing, LodIndex, SectionIndex) )) ); InSection.AddSubMenu( "CreateClothing", LOCTEXT("MeshClickMenu_CreateClothing_Label", "Create Clothing Data from Section"), LOCTEXT("MeshClickMenu_CreateClothing_ToolTip", "Create a new clothing data using the selected section as a simulation mesh"), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Editor.Get(), &FSkeletalMeshEditor::FillCreateClothingMenu, LodIndex, SectionIndex)), FToolUIActionChoice(FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanCreateClothing, LodIndex, SectionIndex) )), EUserInterfaceActionType::Button ); InSection.AddSubMenu( "CreateClothingLOD", LOCTEXT("MeshClickMenu_CreateClothingNewLod_Label", "Create Clothing LOD from Section"), LOCTEXT("MeshClickMenu_CreateClothingNewLod_ToolTip", "Create a clothing simulation mesh from the selected section and add it as a LOD to existing clothing data."), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Editor.Get(), &FSkeletalMeshEditor::FillCreateClothingLodMenu, LodIndex, SectionIndex)), FToolUIActionChoice(FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanCreateClothingLod, LodIndex, SectionIndex) )), EUserInterfaceActionType::Button ); } } }))
1192   Объявляет — FToolMenuSection& LODSection = ViewportMenu->AddSection("LOD", LOCTEXT("MeshClickMenu_Section_LOD", "LOD"));
1193   Вызывает LODSection.AddDynamicEntry("DynamicLODEntries", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (USkeletalMeshEditorContextMenuContext* MenuContext = InSection.FindContext<USkeletalMeshEditorContextMenuContext>()) { TSharedPtr<FSkeletalMeshEditor> Editor = GetSkeletalMeshEditor(InSection.Context); if (Editor.IsValid()) { const int32 LodIndex = MenuContext->LodIndex; const int32 SectionIndex = MenuContext->SectionIndex; if (Editor->SkeletalMesh != nullptr && Editor->SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LodIndex)) { const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = Editor->SkeletalMesh->GetLODInfo(LodIndex); if (SkeletalMeshLODInfo != nullptr) { InSection.AddMenuEntry( "RemoveSectionFromLodAndBelow", FText::Format(LOCTEXT("MeshClickMenu_RemoveSectionFromLodAndBelow", "Generate section {1} up to LOD {0}"), LodIndex, SectionIndex), FText::Format(LOCTEXT("MeshClickMenu_RemoveSectionFromLodAndBelow_Tooltip", "Generated LODs will use section {1} up to LOD {0}, and ignore it for lower quality LODs"), LodIndex, SectionIndex), FSlateIcon(), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::OnRemoveSectionFromLodAndBelowMenuItemClicked, LodIndex, SectionIndex) )) ); } } } } }))
```

<a id="sym-1100707"></a>

## FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70802

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1083 · function

```
FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70802(FToolMenuSection& InSection)
```

Лямбда AST · строки 1083–1089

```
1082 Захват лямбды — [SkeletalMeshToolkitName]
1084 Объявляет — UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>();
1085 Если (MenuContext && MenuContext->Toolkit.IsValid() && MenuContext->Toolkit.Pin()->GetToolkitFName() == SkeletalMeshToolkitName)
1087   Вызывает InSection.AddMenuEntry(FSkeletalMeshEditorCommands::Get().BakeMaterials)
```

<a id="sym-1100708"></a>

## FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70902

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1099 · function

```
FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70902(FToolMenuSection& InSection)
```

Лямбда AST · строки 1099–1129

```
1098 Захват лямбды — []
1100 Если (USkeletalMeshEditorContextMenuContext* MenuContext = InSection.FindContext<USkeletalMeshEditorContextMenuContext>())
1102   Объявляет — const int32 LodIndex = MenuContext->LodIndex;
1103   Объявляет — const int32 SectionIndex = MenuContext->SectionIndex;
1105   Объявляет — TSharedRef<SWidget> InfoWidget = SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(2.5f, 5.0f, 2.5f, 0.0f)) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) //.Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(FText::Format(LOCTEXT("MeshClickMenu_SectionInfo", "LOD{0} - Section {1}"), LodIndex, SectionIndex)) ] ] ];
1127   Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget("InfoWidget", InfoWidget, FText::GetEmpty(), true, false, true))
```

<a id="sym-1100709"></a>

## FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70a02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1133 · function

```
FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1133–1190

```
1132 Захват лямбды — []
1134 Если (USkeletalMeshEditorContextMenuContext* MenuContext = InSection.FindContext<USkeletalMeshEditorContextMenuContext>())
1136   Объявляет — TSharedPtr<FSkeletalMeshEditor> Editor = GetSkeletalMeshEditor(InSection.Context);
1137   Если (Editor.IsValid())
1139     Объявляет — const int32 LodIndex = MenuContext->LodIndex;
1140     Объявляет — const int32 SectionIndex = MenuContext->SectionIndex;
1142     Вызывает InSection.AddSubMenu( "ApplyClothing", LOCTEXT("MeshClickMenu_AssetApplyMenu", "Apply Clothing Data..."), LOCTEXT("MeshClickMenu_AssetApplyMenu_ToolTip", "Select clothing data to apply to the selected section."), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Editor.Get(), &FSkeletalMeshEditor::FillApplyClothingAssetMenu, LodIndex, SectionIndex)), FToolUIActionChoice(FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanApplyClothing, LodIndex, SectionIndex) )), EUserInterfaceActionType::Button )
1154     Вызывает InSection.AddMenuEntry( "RemoveClothing", LOCTEXT("MeshClickMenu_RemoveClothing", "Remove Clothing Data"), LOCTEXT("MeshClickMenu_RemoveClothing_ToolTip", "Remove the currently assigned clothing data."), FSlateIcon(), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::OnRemoveClothingAssetMenuItemClicked, LodIndex, SectionIndex), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanRemoveClothing, LodIndex, SectionIndex) )) )
1165     Вызывает InSection.AddSubMenu( "CreateClothing", LOCTEXT("MeshClickMenu_CreateClothing_Label", "Create Clothing Data from Section"), LOCTEXT("MeshClickMenu_CreateClothing_ToolTip", "Create a new clothing data using the selected section as a simulation mesh"), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Editor.Get(), &FSkeletalMeshEditor::FillCreateClothingMenu, LodIndex, SectionIndex)), FToolUIActionChoice(FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanCreateClothing, LodIndex, SectionIndex) )), EUserInterfaceActionType::Button )
1177     Вызывает InSection.AddSubMenu( "CreateClothingLOD", LOCTEXT("MeshClickMenu_CreateClothingNewLod_Label", "Create Clothing LOD from Section"), LOCTEXT("MeshClickMenu_CreateClothingNewLod_ToolTip", "Create a clothing simulation mesh from the selected section and add it as a LOD to existing clothing data."), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Editor.Get(), &FSkeletalMeshEditor::FillCreateClothingLodMenu, LodIndex, SectionIndex)), FToolUIActionChoice(FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::CanCreateClothingLod, LodIndex, SectionIndex) )), EUserInterfaceActionType::Button )
```

<a id="sym-1100710"></a>

## FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70b02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1194 · function

```
FSkeletalMeshEditor::ExtendMenu::__anon0e7e04d70b02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1194–1221

```
1193 Захват лямбды — []
1195 Если (USkeletalMeshEditorContextMenuContext* MenuContext = InSection.FindContext<USkeletalMeshEditorContextMenuContext>())
1197   Объявляет — TSharedPtr<FSkeletalMeshEditor> Editor = GetSkeletalMeshEditor(InSection.Context);
1198   Если (Editor.IsValid())
1200     Объявляет — const int32 LodIndex = MenuContext->LodIndex;
1201     Объявляет — const int32 SectionIndex = MenuContext->SectionIndex;
1203     Если (Editor->SkeletalMesh != nullptr && Editor->SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LodIndex))
1205       Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = Editor->SkeletalMesh->GetLODInfo(LodIndex);
1206       Если (SkeletalMeshLODInfo != nullptr)
1208         Вызывает InSection.AddMenuEntry( "RemoveSectionFromLodAndBelow", FText::Format(LOCTEXT("MeshClickMenu_RemoveSectionFromLodAndBelow", "Generate section {1} up to LOD {0}"), LodIndex, SectionIndex), FText::Format(LOCTEXT("MeshClickMenu_RemoveSectionFromLodAndBelow_Tooltip", "Generated LODs will use section {1} up to LOD {0}, and ignore it for lower quality LODs"), LodIndex, SectionIndex), FSlateIcon(), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Editor.Get(), &FSkeletalMeshEditor::OnRemoveSectionFromLodAndBelowMenuItemClicked, LodIndex, SectionIndex) )) )
```

<a id="sym-1100711"></a>

## FSkeletalMeshEditor::BakeMaterials

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1225 · function

```
void FSkeletalMeshEditor::BakeMaterials()
```

AST · строки 1225–1232

```
1227 Если (GetPersonaToolkit()->GetPreviewMeshComponent() != nullptr)
1229   Объявляет — const IMeshMergeModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities");
1230   Вызывает Module.GetUtilities().BakeMaterialsForComponent(GetPersonaToolkit()->GetPreviewMeshComponent())
```

<a id="sym-1100712"></a>

## FSkeletalMeshEditor::HandleObjectsSelected

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1234 · function

```
void FSkeletalMeshEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

AST · строки 1234–1240

```
1236 Если (DetailsView.IsValid())
1238   Вызывает DetailsView->SetObjects(InObjects)
```

<a id="sym-1100713"></a>

## FSkeletalMeshEditor::HandleObjectSelected

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1242 · function

```
void FSkeletalMeshEditor::HandleObjectSelected(UObject * InObject)
```

AST · строки 1242–1248

```
1244 Если (DetailsView.IsValid())
1246   Вызывает DetailsView->SetObject(InObject)
```

<a id="sym-1100714"></a>

## FSkeletalMeshEditor::HandleSelectionChanged

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1250 · function

```
void FSkeletalMeshEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 1250–1274

```
1252 Вызывает RouteTreeSelectionToModeManager(InSelectedItems)
1254 Если (DetailsView.IsValid())
1256   Объявляет — TArray<UObject*> Objects;
1257   Вызывает Algo::TransformIf(InSelectedItems, Objects, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() != nullptr; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject(); })
1258   Вызывает DetailsView->SetObjects(Objects)
1260   Если (Binding.IsValid())
1262     Объявляет — TArray<FName> BoneSelection;
1263     Вызывает Algo::TransformIf(InSelectedItems, BoneSelection, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { const bool bIsBoneType = InItem->IsOfTypeByName("FSkeletonTreeBoneItem"); const bool bIsNotNone = InItem->GetRowItemName() != NAME_None; return bIsBoneType && bIsNotNone; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem){ return InItem->GetRowItemName(); })
1271     Вызывает Binding->GetNotifier()->Notify(BoneSelection, ESkeletalMeshNotifyType::BonesSelected)
```

<a id="sym-1100715"></a>

## FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70c02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1257 · function

```
FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70c02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1100715)

<a id="sym-1100716"></a>

## FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70d02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1257 · function

```
FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70d02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1100716)

<a id="sym-1100717"></a>

## FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70e02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1265 · function

```
FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70e02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Лямбда AST · строки 1265–1269

```
1264 Захват лямбды — []
1266 Объявляет — const bool bIsBoneType = InItem->IsOfTypeByName("FSkeletonTreeBoneItem");
1267 Объявляет — const bool bIsNotNone = InItem->GetRowItemName() != NAME_None;
1268 Возвращает bIsBoneType && bIsNotNone
```

<a id="sym-1100718"></a>

## FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70f02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1270 · function

```
FSkeletalMeshEditor::HandleSelectionChanged::__anon0e7e04d70f02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Лямбда AST · строки 1270–1270

```
1270 Захват лямбды — []
1270 Возвращает InItem->GetRowItemName()
```

<a id="sym-1100719"></a>

## FSkeletalMeshEditor::PostUndo

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1276 · function

```
void FSkeletalMeshEditor::PostUndo(bool bSuccess)
```

Передаёт управление OnPostUndo.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1276–1279

```
1278 Вызывает OnPostUndo.Broadcast()
```

<a id="sym-1100720"></a>

## FSkeletalMeshEditor::PostRedo

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1281 · function

```
void FSkeletalMeshEditor::PostRedo(bool bSuccess)
```

Передаёт управление OnPostUndo.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1281–1284

```
1283 Вызывает OnPostUndo.Broadcast()
```

<a id="sym-1100721"></a>

## FSkeletalMeshEditor::Tick

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1286 · function

```
void FSkeletalMeshEditor::Tick(float DeltaTime)
```

AST · строки 1286–1289

```
1288 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1100722"></a>

## FSkeletalMeshEditor::GetStatId

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1291 · function

```
TStatId FSkeletalMeshEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSkeletalMeshEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1294

```
1293 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSkeletalMeshEditor, STATGROUP_Tickables)
```

<a id="sym-1100723"></a>

## FSkeletalMeshEditor::HandleDetailsCreated

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1296 · function

```
void FSkeletalMeshEditor::HandleDetailsCreated(const TSharedRef<IDetailsView> & InDetailsView)
```

Выполняет присваивание DetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1296–1299

```
1298 Записывает в DetailsView значение InDetailsView
```

<a id="sym-1100724"></a>

## FSkeletalMeshEditor::HandleMeshDetailsCreated

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1301 · function

```
void FSkeletalMeshEditor::HandleMeshDetailsCreated(const TSharedRef<IDetailsView> & InDetailsView)
```

AST · строки 1301–1305

```
1303 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1304 Вызывает PersonaModule.CustomizeMeshDetails(InDetailsView, GetPersonaToolkit())
```

<a id="sym-1100725"></a>

## FSkeletalMeshEditor::HandleViewportCreated

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1307 · function

```
void FSkeletalMeshEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InViewport)
```

AST · строки 1307–1337

```
1309 Записывает в Viewport значение InViewport
1310 Объявляет — FEditorViewportClient& ViewportClient = InViewport->GetViewportClient();
1313 Если (FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(&ViewportClient))
1315   Вызывает AnimViewportClient->OnSetBoneSize.BindLambda([InSkeletalMesh=SkeletalMesh](float InBoneSize) { if (InSkeletalMesh) { InSkeletalMesh->Modify(); InSkeletalMesh->SetBoneDrawSize(InBoneSize); } })
1324   Вызывает AnimViewportClient->OnGetBoneSize.BindLambda([InSkeletalMesh=SkeletalMesh]() -> float { if (InSkeletalMesh) { return InSkeletalMesh->GetBoneDrawSize(); } return 1.0f; })
1336 Вызывает ViewportClient.ReceivedFocus(ViewportClient.Viewport)
```

<a id="sym-1100726"></a>

## FSkeletalMeshEditor::HandleViewportCreated::__anon0e7e04d71002

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1316 · function

```
FSkeletalMeshEditor::HandleViewportCreated::__anon0e7e04d71002(float InBoneSize)
```

Лямбда AST · строки 1316–1322

```
1315 Захват лямбды — [InSkeletalMesh=SkeletalMesh]
1317 Если (InSkeletalMesh)
1319   Вызывает InSkeletalMesh->Modify()
1320   Вызывает InSkeletalMesh->SetBoneDrawSize(InBoneSize)
```

<a id="sym-1100727"></a>

## FSkeletalMeshEditor::HandleViewportCreated::__anon0e7e04d71102

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1325 · function

```
float FSkeletalMeshEditor::HandleViewportCreated::__anon0e7e04d71102()
```

Лямбда AST · строки 1325–1332

```
1324 Захват лямбды — [InSkeletalMesh=SkeletalMesh]
1326 Если (InSkeletalMesh)
1328   Возвращает InSkeletalMesh->GetBoneDrawSize()
1331 Возвращает 1.0f
```

<a id="sym-1100728"></a>

## FSkeletalMeshEditor::HandleGetAsset

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1339 · function

```
UObject * FSkeletalMeshEditor::HandleGetAsset()
```

Возвращает результат GetEditingObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1339–1342

```
1341 Возвращает GetEditingObject()
```

<a id="sym-1100729"></a>

## FSkeletalMeshEditor::HandleReimportMeshInternal

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1344 · function

```
TFuture<bool> FSkeletalMeshEditor::HandleReimportMeshInternal(const FReimportParameters & ReimportParameters)
```

AST · строки 1344–1381

```
1346 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
1349 Объявляет — constexpr bool bAutomatedFalse = false;
1350 Объявляет — UE::Interchange::FAssetImportResultRef Result = FReimportManager::Instance()->ReimportAsync(SkeletalMesh, true, true, TEXT(""), nullptr, ReimportParameters.SourceFileIndex, ReimportParameters.bWithNewFile, bAutomatedFalse, ReimportParameters.bReimportWithDialog);
1352 Вызывает Result->OnDone([Promise, SkeletonTreePtr = SkeletonTree, WeakSkeletalMesh = TWeakObjectPtr<USkeletalMesh>(SkeletalMesh)](UE::Interchange::FImportResult& Result) { auto ResetComponent = [Promise, SkeletonTreePtr, WeakSkeletalMesh, &Result]() { // Refresh skeleton tree SkeletonTreePtr->Refresh(); const TArray<UInterchangeResult*>& Results = Result.GetResults()->GetResults(); for (const UInterchangeResult* InterchangeResult : Results) { if (InterchangeResult->IsA<UInterchangeResultError_ReimportFail>()) { Promise->SetValue(false); return; } } Promise->SetValue(true); }; if (IsInGameThread()) { ResetComponent(); } else { Async(EAsyncExecution::TaskGraphMainThread, MoveTemp(ResetComponent)); } })
1380 Возвращает Promise->GetFuture()
```

<a id="sym-1100730"></a>

## FSkeletalMeshEditor::HandleReimportMeshInternal::__anon0e7e04d71202

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1353 · function

```
FSkeletalMeshEditor::HandleReimportMeshInternal::__anon0e7e04d71202(UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 1353–1379

```
1352 Захват лямбды — [Promise, SkeletonTreePtr = SkeletonTree, WeakSkeletalMesh = TWeakObjectPtr<USkeletalMesh>(SkeletalMesh)]
1354 Объявляет — auto ResetComponent = [Promise, SkeletonTreePtr, WeakSkeletalMesh, &Result]() { // Refresh skeleton tree SkeletonTreePtr->Refresh(); const TArray<UInterchangeResult*>& Results = Result.GetResults()->GetResults(); for (const UInterchangeResult* InterchangeResult : Results) { if (InterchangeResult->IsA<UInterchangeResultError_ReimportFail>()) { Promise->SetValue(false); return; } } Promise->SetValue(true); };
1371 Если (IsInGameThread())
1373   Вызывает ResetComponent()
1375 Иначе
1377   Вызывает Async(EAsyncExecution::TaskGraphMainThread, MoveTemp(ResetComponent))
```

<a id="sym-1100731"></a>

## FSkeletalMeshEditor::HandleReimportMeshInternal::__anon0e7e04d71202::__anon0e7e04d71302

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1355 · function

```
FSkeletalMeshEditor::HandleReimportMeshInternal::__anon0e7e04d71202::__anon0e7e04d71302()
```

Лямбда AST · строки 1355–1369

```
1354 Захват лямбды — [Promise, SkeletonTreePtr, WeakSkeletalMesh, &Result]
1357 Вызывает SkeletonTreePtr->Refresh()
1359 Объявляет — const TArray<UInterchangeResult*>& Results = Result.GetResults()->GetResults();
1360 Перебор — for (const UInterchangeResult* InterchangeResult : Results)
1362   Если (InterchangeResult->IsA<UInterchangeResultError_ReimportFail>())
1364     Вызывает Promise->SetValue(false)
1365     Завершает вызов без значения
1368 Вызывает Promise->SetValue(true)
```

<a id="sym-1100732"></a>

## FSkeletalMeshEditor::HandleReimportMesh

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1383 · function

```
void FSkeletalMeshEditor::HandleReimportMesh(const FReimportParameters ReimportParameters)
```

AST · строки 1383–1388

```
1385 Объявляет — TSharedPtr<FScopedSuspendAlternateSkinWeightPreview> ScopedSuspendAlternateSkinnWeightPreview = MakeShared<FScopedSuspendAlternateSkinWeightPreview>(SkeletalMesh);
1386 Объявляет — TSharedPtr<FScopedSkeletalMeshReregisterContexts> ScopedReregisterComponents = MakeShared<FScopedSkeletalMeshReregisterContexts>(SkeletalMesh);
1387 Вызывает HandleReimportMeshInternal(ReimportParameters).Then([ScopedSuspendAlternateSkinnWeightPreview, ScopedReregisterComponents](TFuture<bool> ReimportResult) {})
```

<a id="sym-1100733"></a>

## FSkeletalMeshEditor::HandleReimportMesh::__anon0e7e04d71402

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1387 · function

```
FSkeletalMeshEditor::HandleReimportMesh::__anon0e7e04d71402(TFuture<bool> ReimportResult)
```

Лямбда AST · строки 1387–1387

```
1387 Захват лямбды — [ScopedSuspendAlternateSkinnWeightPreview, ScopedReregisterComponents]
1387 Пустое тело функции.
```

<a id="sym-1100734"></a>

## FSkeletalMeshEditor::HandlePostReimport

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1390 · function

```
void FSkeletalMeshEditor::HandlePostReimport(UObject * InObject,bool bSuccess)
```

AST · строки 1390–1404

```
1394 Если (!bSuccess || InObject != SkeletalMesh)
1396   Завершает вызов без значения
1399 Если (SkeletonTree.IsValid())
1401   Вызывает SkeletonTree->DeselectAll()
1402   Вызывает SkeletonTree->Refresh()
```

<a id="sym-1100735"></a>

## ReimportLodInChain

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1406 · function

```
TFuture<bool> ReimportLodInChain(USkeletalMesh * SkeletalMesh,UDebugSkelMeshComponent * PreviewMeshComponent,bool bWithNewFile,TSharedPtr<TArray<bool>> Dependencies,int32 LodIndex)
```

AST · строки 1406–1491

```
1412 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
1414 Если (SkeletalMesh->GetLODNum() <= LodIndex)
1417   Вызывает Promise->SetValue(false)
1418   Возвращает Promise->GetFuture()
1421 Объявляет — TArray<bool>& DependenciesRef = *Dependencies.Get();
1424 Если (!SkeletalMesh->GetLODInfo(LodIndex)->bImportWithBaseMesh)
1426   Если (SkeletalMesh->GetLODInfo(LodIndex)->bHasBeenSimplified == false)
1428     Объявляет — FString SourceFilenameBackup = SkeletalMesh->GetLODInfo(LodIndex)->SourceImportFilename;
1429     Если (bWithNewFile)
1431       Вызывает SkeletalMesh->GetLODInfo(LodIndex)->SourceImportFilename.Empty()
1434     Вызывает FbxMeshUtils::ImportMeshLODDialog(SkeletalMesh, LodIndex, false).Then([Promise, SkeletalMesh, bWithNewFile, LodIndex, SourceFilenameBackup, PreviewMeshComponent, Dependencies](TFuture<bool> FutureResult) { TArray<bool>& DependenciesRef = *Dependencies.Get(); const bool bResult = FutureResult.Get(); if (!bResult) { if (bWithNewFile) { SkeletalMesh->GetLODInfo(LodIndex)->SourceImportFilename = SourceFilenameBackup; } } else { DependenciesRef[LodIndex] = true; } //Iterate the next lod chain if (SkeletalMesh->GetLODNum() > LodIndex + 1) { ReimportLodInChain(SkeletalMesh, PreviewMeshComponent, bWithNewFile, Dependencies, LodIndex + 1).Then([Promise](TFuture<bool> ReimportLodInChainFutureResult) { const bool bReimportLodInChainResult = ReimportLodInChainFutureResult.Get(); Promise->SetValue(bReimportLodInChainResult); }); } else { Promise->SetValue(bResult); } })
1464     Возвращает Promise->GetFuture()
1466   Иначе
1466     Если (DependenciesRef[SkeletalMesh->GetLODInfo(LodIndex)->ReductionSettings.BaseLOD])
1469       Объявляет — FSkeletalMeshUpdateContext UpdateContext;
1470       Записывает в UpdateContext.SkeletalMesh значение SkeletalMesh
1471       Вызывает UpdateContext.AssociatedComponents.Push(PreviewMeshComponent)
1472       Вызывает FLODUtilities::SimplifySkeletalMeshLOD(UpdateContext, LodIndex, GetTargetPlatformManagerRef().GetRunningTargetPlatform(), false)
1473       Записывает в DependenciesRef[LodIndex] значение true
1477 Если (SkeletalMesh->GetLODNum() > LodIndex + 1)
1479   Вызывает ReimportLodInChain(SkeletalMesh, PreviewMeshComponent, bWithNewFile, Dependencies, LodIndex + 1).Then([Promise](TFuture<bool> ReimportLodInChainFutureResult) { const bool bReimportLodInChainResult = ReimportLodInChainFutureResult.Get(); Promise->SetValue(bReimportLodInChainResult); })
1485 Иначе
1488   Вызывает Promise->SetValue(true)
1490 Возвращает Promise->GetFuture()
```

<a id="sym-1100736"></a>

## ReimportLodInChain::__anon0e7e04d71502

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1435 · function

```
ReimportLodInChain::__anon0e7e04d71502(TFuture<bool> FutureResult)
```

Лямбда AST · строки 1435–1463

```
1434 Захват лямбды — [Promise, SkeletalMesh, bWithNewFile, LodIndex, SourceFilenameBackup, PreviewMeshComponent, Dependencies]
1436 Объявляет — TArray<bool>& DependenciesRef = *Dependencies.Get();
1437 Объявляет — const bool bResult = FutureResult.Get();
1438 Если (!bResult)
1440   Если (bWithNewFile)
1442     Записывает в SkeletalMesh->GetLODInfo(LodIndex)->SourceImportFilename значение SourceFilenameBackup
1445 Иначе
1447   Записывает в DependenciesRef[LodIndex] значение true
1451 Если (SkeletalMesh->GetLODNum() > LodIndex + 1)
1453   Вызывает ReimportLodInChain(SkeletalMesh, PreviewMeshComponent, bWithNewFile, Dependencies, LodIndex + 1).Then([Promise](TFuture<bool> ReimportLodInChainFutureResult) { const bool bReimportLodInChainResult = ReimportLodInChainFutureResult.Get(); Promise->SetValue(bReimportLodInChainResult); })
1459 Иначе
1461   Вызывает Promise->SetValue(bResult)
```

<a id="sym-1100737"></a>

## ReimportLodInChain::__anon0e7e04d71502::__anon0e7e04d71602

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1454 · function

```
ReimportLodInChain::__anon0e7e04d71502::__anon0e7e04d71602(TFuture<bool> ReimportLodInChainFutureResult)
```

Лямбда AST · строки 1454–1457

```
1453 Захват лямбды — [Promise]
1455 Объявляет — const bool bReimportLodInChainResult = ReimportLodInChainFutureResult.Get();
1456 Вызывает Promise->SetValue(bReimportLodInChainResult)
```

<a id="sym-1100738"></a>

## ReimportLodInChain::__anon0e7e04d71702

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1480 · function

```
ReimportLodInChain::__anon0e7e04d71702(TFuture<bool> ReimportLodInChainFutureResult)
```

Лямбда AST · строки 1480–1483

```
1479 Захват лямбды — [Promise]
1481 Объявляет — const bool bReimportLodInChainResult = ReimportLodInChainFutureResult.Get();
1482 Вызывает Promise->SetValue(bReimportLodInChainResult)
```

<a id="sym-1100739"></a>

## ReimportAllCustomLODs

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1493 · function

```
TFuture<bool> ReimportAllCustomLODs(USkeletalMesh * SkeletalMesh,UDebugSkelMeshComponent * PreviewMeshComponent,bool bWithNewFile)
```

AST · строки 1493–1507

```
1495 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
1497 Объявляет — TSharedPtr<TArray<bool>> Dependencies = MakeShared<TArray<bool>>();
1498 Вызывает Dependencies->AddZeroed(SkeletalMesh->GetLODNum())
1500 Объявляет — int32 LodIndex = 1;
1501 Вызывает ReimportLodInChain(SkeletalMesh, PreviewMeshComponent, bWithNewFile, Dependencies, LodIndex).Then([Promise](TFuture<bool> FutureResult) { bool bResult = FutureResult.Get(); Promise->SetValue(bResult); })
1506 Возвращает Promise->GetFuture()
```

<a id="sym-1100740"></a>

## ReimportAllCustomLODs::__anon0e7e04d71802

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1502 · function

```
ReimportAllCustomLODs::__anon0e7e04d71802(TFuture<bool> FutureResult)
```

Лямбда AST · строки 1502–1505

```
1501 Захват лямбды — [Promise]
1503 Объявляет — bool bResult = FutureResult.Get();
1504 Вызывает Promise->SetValue(bResult)
```

<a id="sym-1100741"></a>

## FSkeletalMeshEditor::HandleReimportAllMeshInternal

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1509 · function

```
void FSkeletalMeshEditor::HandleReimportAllMeshInternal(const FReimportParameters & ReimportParameters)
```

AST · строки 1509–1527

```
1512 Если (SkeletalMesh)
1514   Объявляет — TSharedPtr<FScopedSuspendAlternateSkinWeightPreview> ScopedSuspendAlternateSkinnWeightPreview = MakeShared<FScopedSuspendAlternateSkinWeightPreview>(SkeletalMesh);
1515   Объявляет — TSharedPtr<FScopedSkeletalMeshReregisterContexts> ScopedReregisterComponents = MakeShared<FScopedSkeletalMeshReregisterContexts>(SkeletalMesh);
1517   Вызывает HandleReimportMeshInternal(ReimportParameters).Then([this, ReimportParameters, ScopedSuspendAlternateSkinnWeightPreview, ScopedReregisterComponents](TFuture<bool> Result) { check(IsInGameThread()); //import all custom LODs if (Result.Get() && SkeletalMesh->GetLODNum() > 1) { ReimportAllCustomLODs(SkeletalMesh.Get(), GetPersonaToolkit()->GetPreviewMeshComponent(), ReimportParameters.bWithNewFile); } })
```

<a id="sym-1100742"></a>

## FSkeletalMeshEditor::HandleReimportAllMeshInternal::__anon0e7e04d71902

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1518 · function

```
FSkeletalMeshEditor::HandleReimportAllMeshInternal::__anon0e7e04d71902(TFuture<bool> Result)
```

Лямбда AST · строки 1518–1525

```
1517 Захват лямбды — [this, ReimportParameters, ScopedSuspendAlternateSkinnWeightPreview, ScopedReregisterComponents]
1519 Вызывает check(IsInGameThread())
1521 Если (Result.Get() && SkeletalMesh->GetLODNum() > 1)
1523   Вызывает ReimportAllCustomLODs(SkeletalMesh.Get(), GetPersonaToolkit()->GetPreviewMeshComponent(), ReimportParameters.bWithNewFile)
```

<a id="sym-1100743"></a>

## FSkeletalMeshEditor::HandleReimportAllMesh

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1529 · function

```
void FSkeletalMeshEditor::HandleReimportAllMesh(const FReimportParameters ReimportParameters)
```

Передаёт управление HandleReimportAllMeshInternal с аргументами ReimportParameters. Сам вызов записан как отдельная инструкция.

AST · строки 1529–1532

```
1531 Вызывает HandleReimportAllMeshInternal(ReimportParameters)
```

<a id="sym-1100744"></a>

## FSkeletalMeshEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1535 · function

```
void FSkeletalMeshEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1535–1542

```
1537 Вызывает DetailBuilder.HideCategory("Mesh")
1538 Вызывает DetailBuilder.HideCategory("Physics")
1541 Вызывает DetailBuilder.HideCategory("Additional Meshes")
```

<a id="sym-1100745"></a>

## FSkeletalMeshEditor::IsMeshSectionSelectionChecked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1544 · function

```
bool FSkeletalMeshEditor::IsMeshSectionSelectionChecked() const
```

AST · строки 1544–1547

```
1546 Возвращает GetPersonaToolkit()->GetPreviewScene()->AllowMeshHitProxies()
```

<a id="sym-1100746"></a>

## FSkeletalMeshEditor::HandleMeshClick

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1549 · function

```
void FSkeletalMeshEditor::HandleMeshClick(HActor * HitProxy,const FViewportClick & Click)
```

AST · строки 1549–1575

```
1551 Объявляет — USkeletalMeshComponent* Component = GetPersonaToolkit()->GetPreviewMeshComponent();
1552 Если (Component)
1554   Вызывает Component->SetSelectedEditorSection(HitProxy->SectionIndex)
1555   Вызывает Component->PushSelectionToProxy()
1557   Если (Click.GetKey() == EKeys::RightMouseButton)
1559     Объявляет — USkeletalMeshEditorContextMenuContext* MenuContext = NewObject<USkeletalMeshEditorContextMenuContext>();
1560     Записывает в MenuContext->LodIndex значение Component->GetPredictedLODLevel()
1561     Записывает в MenuContext->SectionIndex значение HitProxy->SectionIndex
1563     Объявляет — FToolMenuContext ToolMenuContext(MenuContext);
1564     Вызывает InitToolMenuContext(ToolMenuContext)
1566     Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetActiveTopLevelWindow().ToSharedRef(), FWidgetPath(), UToolMenus::Get()->GenerateWidget(ViewportMenuId, ToolMenuContext), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1100747"></a>

## FSkeletalMeshEditor::GetBinding

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1577 · function

```
TSharedPtr<ISkeletalMeshEditorBinding> FSkeletalMeshEditor::GetBinding()
```

AST · строки 1577–1585

```
1579 Если (!Binding)
1581   Записывает в Binding значение MakeShared<FSkeletalMeshEditorBinding>(SharedThis(this))
1584 Возвращает Binding
```

<a id="sym-1100748"></a>

## FSkeletalMeshEditor::OnPreSaveAsset

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1587 · function

```
FSimpleMulticastDelegate & FSkeletalMeshEditor::OnPreSaveAsset()
```

Границы Ctags · строки 1587–1590

```
1589 Возвращает OnPreSaveAssetDelegate
```

<a id="sym-1100749"></a>

## FSkeletalMeshEditor::OnPreSaveAssetAs

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1592 · function

```
FSimpleMulticastDelegate & FSkeletalMeshEditor::OnPreSaveAssetAs()
```

Границы Ctags · строки 1592–1595

```
1594 Возвращает OnPreSaveAssetAsDelegate
```

<a id="sym-1100750"></a>

## FSkeletalMeshEditor::GetResetBoneTransformsCommand

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1597 · function

```
TSharedPtr<FUICommandInfo> FSkeletalMeshEditor::GetResetBoneTransformsCommand()
```

AST · строки 1597–1601

```
1599 Объявляет — const FSkeletalMeshEditorCommands Commands = FSkeletalMeshEditorCommands::Get();
1600 Возвращает Commands.ResetBoneTransforms
```

<a id="sym-1100751"></a>

## FSkeletalMeshEditor::GetResetAllBonesTransformsCommand

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1603 · function

```
TSharedPtr<FUICommandInfo> FSkeletalMeshEditor::GetResetAllBonesTransformsCommand()
```

AST · строки 1603–1607

```
1605 Объявляет — const FSkeletalMeshEditorCommands Commands = FSkeletalMeshEditorCommands::Get();
1606 Возвращает Commands.ResetAllBonesTransforms
```

<a id="sym-1100752"></a>

## FSkeletalMeshEditorBinding::FSkeletalMeshEditorBinding

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1609 · function

```
FSkeletalMeshEditorBinding::FSkeletalMeshEditorBinding(TSharedRef<FSkeletalMeshEditor> InEditor)
```

AST · строки 1609–1611

```
1610 Инициализирует — : Editor(InEditor)
1611 Пустое тело функции.
```

<a id="sym-1100753"></a>

## FSkeletalMeshEditorBinding::GetNotifier

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1613 · function

```
TSharedPtr<ISkeletalMeshNotifier> FSkeletalMeshEditorBinding::GetNotifier()
```

AST · строки 1613–1620

```
1615 Если (!Notifier)
1617   Записывает в Notifier значение MakeShared<FSkeletalMeshEditorNotifier>(Editor.Pin().ToSharedRef())
1619 Возвращает Notifier
```

<a id="sym-1100754"></a>

## FSkeletalMeshEditorBinding::GetNameFunction

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1622 · function

```
ISkeletalMeshEditorBinding::NameFunction FSkeletalMeshEditorBinding::GetNameFunction()
```

AST · строки 1622–1634

```
1624 Возвращает [this](HHitProxy* InHitProxy) -> TOptional<FName> { if (const HPersonaBoneHitProxy* BoneHitProxy = HitProxyCast<HPersonaBoneHitProxy>(InHitProxy)) { return BoneHitProxy->BoneName; } static const TOptional<FName> Dummy; return Dummy; }
```

<a id="sym-1100755"></a>

## FSkeletalMeshEditorBinding::GetNameFunction::__anon0e7e04d71a02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1625 · function

```
TOptional<FName> FSkeletalMeshEditorBinding::GetNameFunction::__anon0e7e04d71a02(HHitProxy* InHitProxy)
```

Лямбда AST · строки 1625–1633

```
1624 Захват лямбды — [this]
1626 Если (const HPersonaBoneHitProxy* BoneHitProxy = HitProxyCast<HPersonaBoneHitProxy>(InHitProxy))
1628   Возвращает BoneHitProxy->BoneName
1631 Объявляет — static const TOptional<FName> Dummy;
1632 Возвращает Dummy
```

<a id="sym-1100756"></a>

## FSkeletalMeshEditorBinding::GetSelectedBones

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1636 · function

```
TArray<FName> FSkeletalMeshEditorBinding::GetSelectedBones() const
```

AST · строки 1636–1652

```
1638 Объявляет — TArray<FName> Selection;
1640 Если (!Editor.IsValid())
1642   Возвращает Selection
1645 Объявляет — const TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = Editor.Pin()->GetSkeletonTree()->GetSelectedItems();
1647 Вызывает Algo::TransformIf(SelectedItems, Selection, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->IsOfTypeByName("FSkeletonTreeBoneItem") && InItem->GetRowItemName() != NAME_None; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetRowItemName(); })
1651 Возвращает Selection
```

<a id="sym-1100757"></a>

## FSkeletalMeshEditorBinding::GetSelectedBones::__anon0e7e04d71b02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1648 · function

```
FSkeletalMeshEditorBinding::GetSelectedBones::__anon0e7e04d71b02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Лямбда AST · строки 1648–1648

```
1648 Захват лямбды — []
1648 Возвращает InItem->IsOfTypeByName("FSkeletonTreeBoneItem") && InItem->GetRowItemName() != NAME_None
```

<a id="sym-1100758"></a>

## FSkeletalMeshEditorBinding::GetSelectedBones::__anon0e7e04d71c02

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1649 · function

```
FSkeletalMeshEditorBinding::GetSelectedBones::__anon0e7e04d71c02(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Лямбда AST · строки 1649–1649

```
1649 Захват лямбды — []
1649 Возвращает InItem->GetRowItemName()
```

<a id="sym-1100759"></a>

## FSkeletalMeshEditorNotifier::FSkeletalMeshEditorNotifier

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1654 · function

```
FSkeletalMeshEditorNotifier::FSkeletalMeshEditorNotifier(TSharedRef<FSkeletalMeshEditor> InEditor)
```

AST · строки 1654–1657

```
1655 Инициализирует — : ISkeletalMeshNotifier() , Editor(InEditor)
1657 Пустое тело функции.
```

<a id="sym-1100760"></a>

## FSkeletalMeshEditorNotifier::HandleNotification

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.cpp, строка 1659 · function

```
void FSkeletalMeshEditorNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 1659–1703

```
1661 Если (Notifying() || !Editor.IsValid())
1663   Завершает вызов без значения
1666 Объявляет — TSharedRef<ISkeletonTree> SkeletonTree = Editor.Pin()->GetSkeletonTree();
1668 Выбор ветви — switch (InNotifyType)
1670   Ветка ESkeletalMeshNotifyType::BonesAdded
1671     Вызывает SkeletonTree->DeselectAll()
1672     Вызывает SkeletonTree->Refresh()
1673     Выходит из ближайшего цикла или switch — break;
1674   Ветка ESkeletalMeshNotifyType::BonesRemoved
1675     Вызывает SkeletonTree->DeselectAll()
1676     Вызывает SkeletonTree->Refresh()
1677     Выходит из ближайшего цикла или switch — break;
1678   Ветка ESkeletalMeshNotifyType::BonesMoved
1679     Выходит из ближайшего цикла или switch — break;
1680   Ветка ESkeletalMeshNotifyType::BonesSelected
1681     Вызывает SkeletonTree->DeselectAll()
1682     Если (!BoneNames.IsEmpty())
1684       Перебор — for (const FName BoneName: BoneNames)
1686         Вызывает SkeletonTree->SetSelectedBone(BoneName, ESelectInfo::Direct)
1689     Выходит из ближайшего цикла или switch — break;
1690   Ветка ESkeletalMeshNotifyType::BonesRenamed
1691     Вызывает SkeletonTree->DeselectAll()
1692     Вызывает SkeletonTree->Refresh()
1693     Если (!BoneNames.IsEmpty())
1695       Вызывает SkeletonTree->SetSelectedBone(BoneNames[0], ESelectInfo::Direct)
1697     Выходит из ближайшего цикла или switch — break;
1698   Ветка ESkeletalMeshNotifyType::HierarchyChanged
1699     Вызывает SkeletonTree->DeselectAll()
1700     Вызывает SkeletonTree->Refresh()
1701     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1100761"></a>

## FSkeletalMeshEditor::FSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 57 · prototype

```
FSkeletalMeshEditor::FSkeletalMeshEditor()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100660)

<a id="sym-1100762"></a>

## FSkeletalMeshEditor::~FSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 59 · prototype

```
FSkeletalMeshEditor::~FSkeletalMeshEditor()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100661)

<a id="sym-1100763"></a>

## FSkeletalMeshEditor::InitSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 62 · prototype

```
void FSkeletalMeshEditor::InitSkeletalMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100668)

Комментарий исходника

```
Edits the specified Skeleton object
```

<a id="sym-1100764"></a>

## FSkeletalMeshEditor::OnToolkitHostingStarted

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 65 · prototype

```
void FSkeletalMeshEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100670)

Комментарий исходника

```
FPersonaAssetEditorToolkit
```

<a id="sym-1100765"></a>

## FSkeletalMeshEditor::OnToolkitHostingFinished

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 66 · prototype

```
void FSkeletalMeshEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100671)

<a id="sym-1100766"></a>

## FSkeletalMeshEditor::PostInitAssetEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 67 · prototype

```
void FSkeletalMeshEditor::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100672)

<a id="sym-1100767"></a>

## FSkeletalMeshEditor::GetPersonaToolkit

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 70 · function

```
TSharedRef<class IPersonaToolkit> FSkeletalMeshEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-1100768"></a>

## FSkeletalMeshEditor::RegisterTabSpawners

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 73 · prototype

```
void FSkeletalMeshEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100666)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1100769"></a>

## FSkeletalMeshEditor::UnregisterTabSpawners

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 74 · prototype

```
void FSkeletalMeshEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100667)

<a id="sym-1100770"></a>

## FSkeletalMeshEditor::GetToolkitFName

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 75 · prototype

```
FName FSkeletalMeshEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100673)

<a id="sym-1100771"></a>

## FSkeletalMeshEditor::GetBaseToolkitName

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 76 · prototype

```
FText FSkeletalMeshEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100674)

<a id="sym-1100772"></a>

## FSkeletalMeshEditor::GetWorldCentricTabPrefix

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 77 · prototype

```
FString FSkeletalMeshEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100675)

<a id="sym-1100773"></a>

## FSkeletalMeshEditor::GetWorldCentricTabColorScale

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 78 · prototype

```
FLinearColor FSkeletalMeshEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100676)

<a id="sym-1100774"></a>

## FSkeletalMeshEditor::InitToolMenuContext

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 79 · prototype

```
void FSkeletalMeshEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100689)

<a id="sym-1100775"></a>

## FSkeletalMeshEditor::AddViewportOverlayWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 81 · prototype

```
void FSkeletalMeshEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100690)

<a id="sym-1100776"></a>

## FSkeletalMeshEditor::RemoveViewportOverlayWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 82 · prototype

```
void FSkeletalMeshEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100691)

<a id="sym-1100777"></a>

## FSkeletalMeshEditor::ProcessCommandBindings

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 85 · prototype

```
bool FSkeletalMeshEditor::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100692)

Комментарий исходника

```
FBaseToolkit overrides
```

<a id="sym-1100778"></a>

## FSkeletalMeshEditor::OnRequestClose

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 88 · prototype

```
bool FSkeletalMeshEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100663)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface.
```

<a id="sym-1100779"></a>

## FSkeletalMeshEditor::SaveAsset_Execute

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 89 · prototype

```
void FSkeletalMeshEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100664)

<a id="sym-1100780"></a>

## FSkeletalMeshEditor::SaveAssetAs_Execute

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 90 · prototype

```
void FSkeletalMeshEditor::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100665)

<a id="sym-1100781"></a>

## FSkeletalMeshEditor::PostUndo

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 94 · prototype

```
void FSkeletalMeshEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100719)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1100782"></a>

## FSkeletalMeshEditor::PostRedo

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 95 · prototype

```
void FSkeletalMeshEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100720)

<a id="sym-1100783"></a>

## FSkeletalMeshEditor::Tick

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 98 · prototype

```
void FSkeletalMeshEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100721)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-1100784"></a>

## FSkeletalMeshEditor::GetStatId

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 99 · prototype

```
TStatId FSkeletalMeshEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100722)

<a id="sym-1100785"></a>

## FSkeletalMeshEditor::GetTickableTickType

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 100 · function

```
ETickableTickType FSkeletalMeshEditor::GetTickableTickType() const
```

AST · строки 100–100

```
100 Возвращает ETickableTickType::Always
```

<a id="sym-1100786"></a>

## FSkeletalMeshEditor::GetDocumentationLink

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 103 · function

```
FString FSkeletalMeshEditor::GetDocumentationLink() const
```

AST · строки 103–106

```
105 Возвращает FString(TEXT("AnimatingObjects/SkeletalMeshAnimation/Persona/Modes/Mesh"))
```

<a id="sym-1100787"></a>

## FSkeletalMeshEditor::AddReferencedObjects

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 109 · prototype

```
void FSkeletalMeshEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100677)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1100788"></a>

## FSkeletalMeshEditor::GetReferencerName

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 110 · function

```
FString FSkeletalMeshEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSkeletalMeshEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает TEXT("FSkeletalMeshEditor")
```

<a id="sym-1100789"></a>

## FSkeletalMeshEditor::GetSkeletonTree

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 116 · function

```
TSharedRef<class ISkeletonTree> FSkeletalMeshEditor::GetSkeletonTree() const
```

Возвращает результат SkeletonTree.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает SkeletonTree.ToSharedRef()
```

<a id="sym-1100790"></a>

## FSkeletalMeshEditor::GetMorphTargetViewer

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 119 · function

```
TSharedRef<class IMorphTargetViewer> FSkeletalMeshEditor::GetMorphTargetViewer() const
```

Возвращает результат MorphTargetViewer.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает MorphTargetViewer.ToSharedRef()
```

<a id="sym-1100791"></a>

## FSkeletalMeshEditor::HandleDetailsCreated

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 121 · prototype

```
void FSkeletalMeshEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100723)

<a id="sym-1100792"></a>

## FSkeletalMeshEditor::HandleMeshDetailsCreated

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 123 · prototype

```
void FSkeletalMeshEditor::HandleMeshDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100724)

<a id="sym-1100793"></a>

## FSkeletalMeshEditor::HandleViewportCreated

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 125 · prototype

```
void FSkeletalMeshEditor::HandleViewportCreated(const TSharedRef<class IPersonaViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100725)

<a id="sym-1100794"></a>

## FSkeletalMeshEditor::HandleGetAsset

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 127 · prototype

```
UObject * FSkeletalMeshEditor::HandleGetAsset()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100728)

<a id="sym-1100795"></a>

## FSkeletalMeshEditor::HandleObjectsSelected

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 129 · prototype

```
void FSkeletalMeshEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100712)

<a id="sym-1100796"></a>

## FSkeletalMeshEditor::GetHostedToolkit

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 132 · function

```
TSharedPtr<IToolkit> FSkeletalMeshEditor::GetHostedToolkit() const
```

AST · строки 132–132

```
132 Возвращает HostedToolkit
```

<a id="sym-1100797"></a>

## FSkeletalMeshEditor::GetBinding

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 134 · prototype

```
TSharedPtr<ISkeletalMeshEditorBinding> FSkeletalMeshEditor::GetBinding()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100747)

<a id="sym-1100798"></a>

## FSkeletalMeshEditor::OnPreSaveAsset

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 135 · prototype

```
FSimpleMulticastDelegate & FSkeletalMeshEditor::OnPreSaveAsset()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100748)

<a id="sym-1100799"></a>

## FSkeletalMeshEditor::OnPreSaveAssetAs

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 136 · prototype

```
FSimpleMulticastDelegate & FSkeletalMeshEditor::OnPreSaveAssetAs()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100749)

<a id="sym-1100800"></a>

## FSkeletalMeshEditor::GetResetBoneTransformsCommand

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 137 · prototype

```
TSharedPtr<FUICommandInfo> FSkeletalMeshEditor::GetResetBoneTransformsCommand()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100750)

<a id="sym-1100801"></a>

## FSkeletalMeshEditor::GetResetAllBonesTransformsCommand

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 138 · prototype

```
TSharedPtr<FUICommandInfo> FSkeletalMeshEditor::GetResetAllBonesTransformsCommand()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100751)

<a id="sym-1100802"></a>

## FSkeletalMeshEditor::OnBuildViewportInteractions

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 141 · prototype

```
void FSkeletalMeshEditor::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100669)

<a id="sym-1100803"></a>

## FSkeletalMeshEditor::HandleObjectSelected

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 144 · prototype

```
void FSkeletalMeshEditor::HandleObjectSelected(UObject * InObject)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100713)

<a id="sym-1100804"></a>

## FSkeletalMeshEditor::HandleSelectionChanged

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 146 · prototype

```
void FSkeletalMeshEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100714)

<a id="sym-1100805"></a>

## FSkeletalMeshEditor::FReimportParameters::FReimportParameters

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 150 · function

```
FSkeletalMeshEditor::FReimportParameters::FReimportParameters(int32 InSourceFileIndex,bool bInWithNewFile,bool bInReimportWithDialog)
```

AST · строки 150–154

```
151 Инициализирует — : SourceFileIndex(InSourceFileIndex) , bWithNewFile(bInWithNewFile) , bReimportWithDialog(bInReimportWithDialog)
154 Пустое тело функции.
```

<a id="sym-1100806"></a>

## FSkeletalMeshEditor::HandleReimportMesh

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 161 · prototype

```
void FSkeletalMeshEditor::HandleReimportMesh(const FReimportParameters ReimportParameters)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100732)

<a id="sym-1100807"></a>

## FSkeletalMeshEditor::HandleReimportMeshInternal

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 162 · prototype

```
TFuture<bool> FSkeletalMeshEditor::HandleReimportMeshInternal(const FReimportParameters & ReimportParameters)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100729)

<a id="sym-1100808"></a>

## FSkeletalMeshEditor::HandleReimportAllMesh

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 164 · prototype

```
void FSkeletalMeshEditor::HandleReimportAllMesh(const FReimportParameters ReimportParameters)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100743)

<a id="sym-1100809"></a>

## FSkeletalMeshEditor::HandleReimportAllMeshInternal

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 165 · prototype

```
void FSkeletalMeshEditor::HandleReimportAllMeshInternal(const FReimportParameters & ReimportParameters)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100741)

<a id="sym-1100810"></a>

## FSkeletalMeshEditor::HandlePostReimport

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 170 · prototype

```
void FSkeletalMeshEditor::HandlePostReimport(UObject * InObject,bool bSuccess)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100734)

Комментарий исходника

```
Refreshes the skeleton tree when our edited mesh is re-imported outside of this editor's
own re-import button (Content Browser, scripted, drag-drop, etc.). The in-editor button
has its own refresh path inside HandleReimportMeshInternal's OnDone callback.
```

<a id="sym-1100811"></a>

## FSkeletalMeshEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 172 · prototype

```
void FSkeletalMeshEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100744)

<a id="sym-1100812"></a>

## FSkeletalMeshEditor::IsMeshSectionSelectionChecked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 175 · prototype

```
bool FSkeletalMeshEditor::IsMeshSectionSelectionChecked() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100745)

Комментарий исходника

```
Callback for checking whether the UV drawing is switched on.
```

<a id="sym-1100813"></a>

## FSkeletalMeshEditor::HandleMeshClick

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 177 · prototype

```
void FSkeletalMeshEditor::HandleMeshClick(HActor * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100746)

<a id="sym-1100814"></a>

## FSkeletalMeshEditor::FillApplyClothingAssetMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 180 · prototype

```
void FSkeletalMeshEditor::FillApplyClothingAssetMenu(FMenuBuilder & MenuBuilder,int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100694)

Комментарий исходника

```
Clothing menu handlers (builds and handles clothing context menu options)
```

<a id="sym-1100815"></a>

## FSkeletalMeshEditor::FillCreateClothingMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 181 · prototype

```
void FSkeletalMeshEditor::FillCreateClothingMenu(FMenuBuilder & MenuBuilder,int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100695)

<a id="sym-1100816"></a>

## FSkeletalMeshEditor::FillCreateClothingLodMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 182 · prototype

```
void FSkeletalMeshEditor::FillCreateClothingLodMenu(FMenuBuilder & MenuBuilder,int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100696)

<a id="sym-1100817"></a>

## FSkeletalMeshEditor::OnRemoveClothingAssetMenuItemClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 183 · prototype

```
void FSkeletalMeshEditor::OnRemoveClothingAssetMenuItemClicked(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100697)

<a id="sym-1100818"></a>

## FSkeletalMeshEditor::OnCreateClothingAssetMenuItemClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 184 · prototype

```
void FSkeletalMeshEditor::OnCreateClothingAssetMenuItemClicked(FSkeletalMeshClothBuildParams & Params)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100698)

<a id="sym-1100819"></a>

## FSkeletalMeshEditor::OnApplyClothingAssetClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 185 · prototype

```
void FSkeletalMeshEditor::OnApplyClothingAssetClicked(UClothingAssetBase * InAssetToApply,int32 InMeshLodIndex,int32 InMeshSectionIndex,int32 InClothLodIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100699)

<a id="sym-1100820"></a>

## FSkeletalMeshEditor::CanApplyClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 187 · prototype

```
bool FSkeletalMeshEditor::CanApplyClothing(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100700)

<a id="sym-1100821"></a>

## FSkeletalMeshEditor::CanRemoveClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 188 · prototype

```
bool FSkeletalMeshEditor::CanRemoveClothing(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100701)

<a id="sym-1100822"></a>

## FSkeletalMeshEditor::CanCreateClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 189 · prototype

```
bool FSkeletalMeshEditor::CanCreateClothing(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100702)

<a id="sym-1100823"></a>

## FSkeletalMeshEditor::CanCreateClothingLod

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 190 · prototype

```
bool FSkeletalMeshEditor::CanCreateClothingLod(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100703)

<a id="sym-1100824"></a>

## FSkeletalMeshEditor::ApplyClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 192 · prototype

```
void FSkeletalMeshEditor::ApplyClothing(UClothingAssetBase * InAsset,int32 InLodIndex,int32 InSectionIndex,int32 InClothingLod)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100704)

<a id="sym-1100825"></a>

## FSkeletalMeshEditor::RemoveClothing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 193 · prototype

```
void FSkeletalMeshEditor::RemoveClothing(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100705)

<a id="sym-1100826"></a>

## FSkeletalMeshEditor::OnRemoveSectionFromLodAndBelowMenuItemClicked

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 197 · prototype

```
void FSkeletalMeshEditor::OnRemoveSectionFromLodAndBelowMenuItemClicked(int32 LodIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100693)

Комментарий исходника

```
Generate LOD sections menu handlers
```

<a id="sym-1100827"></a>

## FSkeletalMeshEditor::RegisterReimportContextMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 200 · prototype

```
void FSkeletalMeshEditor::RegisterReimportContextMenu(const FName InBaseMenuName,bool bWithDialog)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100680)

<a id="sym-1100828"></a>

## FSkeletalMeshEditor::GetSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 202 · prototype

```
TSharedPtr<FSkeletalMeshEditor> FSkeletalMeshEditor::GetSkeletalMeshEditor(const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100679)

<a id="sym-1100829"></a>

## FSkeletalMeshEditor::ExtendMenu

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 205 · prototype

```
void FSkeletalMeshEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100706)

<a id="sym-1100830"></a>

## FSkeletalMeshEditor::BakeMaterials

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 207 · prototype

```
void FSkeletalMeshEditor::BakeMaterials()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100711)

<a id="sym-1100831"></a>

## FSkeletalMeshEditor::ExtendToolbar

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 208 · prototype

```
void FSkeletalMeshEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100686)

<a id="sym-1100832"></a>

## FSkeletalMeshEditor::BindCommands

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 210 · prototype

```
void FSkeletalMeshEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100678)

<a id="sym-1100833"></a>

## FSkeletalMeshEditorNotifier::FSkeletalMeshEditorNotifier

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 269 · prototype

```
FSkeletalMeshEditorNotifier::FSkeletalMeshEditorNotifier(TSharedRef<FSkeletalMeshEditor> InEditor)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100759)

<a id="sym-1100834"></a>

## FSkeletalMeshEditorNotifier::HandleNotification

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 270 · prototype

```
void FSkeletalMeshEditorNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100760)

<a id="sym-1100835"></a>

## FSkeletalMeshEditorBinding::FSkeletalMeshEditorBinding

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 283 · prototype

```
FSkeletalMeshEditorBinding::FSkeletalMeshEditorBinding(TSharedRef<FSkeletalMeshEditor> InEditor)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100752)

<a id="sym-1100836"></a>

## FSkeletalMeshEditorBinding::GetNotifier

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 285 · prototype

```
TSharedPtr<ISkeletalMeshNotifier> FSkeletalMeshEditorBinding::GetNotifier()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100753)

<a id="sym-1100837"></a>

## FSkeletalMeshEditorBinding::GetNameFunction

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 286 · prototype

```
NameFunction FSkeletalMeshEditorBinding::GetNameFunction()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100754)

<a id="sym-1100838"></a>

## FSkeletalMeshEditorBinding::GetSelectedBones

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditor.h, строка 287 · prototype

```
TArray<FName> FSkeletalMeshEditorBinding::GetSelectedBones() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100756)

<a id="sym-1100839"></a>

## FSkeletalMeshEditorCommands::RegisterCommands

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorCommands.cpp, строка 11 · function

```
void FSkeletalMeshEditorCommands::RegisterCommands()
```

AST · строки 11–24

```
13 Вызывает UI_COMMAND(ReimportMesh, "Reimport Mesh", "Reimport the base mesh.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(ReimportMeshWithNewFile, "Reimport Mesh With New File", "Reimport the base mesh using a new source file.", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(ReimportAllMesh, "Reimport Mesh + LODs", "Reimport the base mesh and all the custom LODs.", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(ReimportAllMeshWithNewFile, "Reimport Mesh + LODs With New File", "Reimport the base mesh using a new source file and all the custom LODs (No new source file for LODs).", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ReimportWithDialog, "Reimport Mesh With Dialog", "Reimport the base mesh with dialog.", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(BakeMaterials, "Bake Out Materials", "Bake out Materials for given LOD(s).", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ResetBoneTransforms, "Reset Bone Transforms", "Reset selected bones transforms.", EUserInterfaceActionType::Button, FInputChord(EKeys::I, EModifierKey::Control) )
23 Вызывает UI_COMMAND(ResetAllBonesTransforms, "Reset All Bones Transforms", "Reset all bones transforms.", EUserInterfaceActionType::Button, FInputChord(EKeys::I, EModifierKey::Control | EModifierKey::Shift) )
```

<a id="sym-1100840"></a>

## FSkeletalMeshEditorCommands::FSkeletalMeshEditorCommands

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorCommands.h, строка 18 · function

```
FSkeletalMeshEditorCommands::FSkeletalMeshEditorCommands()
```

AST · строки 18–21

```
19 Инициализирует — : TCommands<FSkeletalMeshEditorCommands>(TEXT("SkeletalMeshEditor"), NSLOCTEXT("Contexts", "SkeletalMeshEditor", "Skeletal Mesh Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-1100841"></a>

## FSkeletalMeshEditorCommands::RegisterCommands

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorCommands.h, строка 23 · prototype

```
void FSkeletalMeshEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100839)

<a id="sym-1100842"></a>

## FSkeletalMeshEditorMode::FSkeletalMeshEditorMode

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.cpp, строка 20 · function

```
FSkeletalMeshEditorMode::FSkeletalMeshEditorMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<ISkeletonTree> InSkeletonTree,TSharedRef<IMorphTargetViewer> InMorphTargetViewer)
```

AST · строки 20–130

```
25 Инициализирует — : FApplicationMode(SkeletalMeshEditorModes::SkeletalMeshEditorMode)
27 Объявляет — FWorkflowAllowedTabSet& TabFactories = ApplicationModeTabFactories;
29 Объявляет — TSharedRef<FSkeletalMeshEditor> SkeletalMeshEditor = StaticCastSharedRef<FSkeletalMeshEditor>(InHostingApp);
31 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
32 Вызывает TabFactories.RegisterFactory(SkeletonEditorModule.CreateSkeletonTreeTabFactory(InHostingApp, InSkeletonTree))
34 Объявляет — FOnObjectsSelected OnObjectsSelected = FOnObjectsSelected::CreateSP(&SkeletalMeshEditor.Get(), &FSkeletalMeshEditor::HandleObjectsSelected);
36 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
37 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InHostingApp, FOnDetailsCreated::CreateSP(&SkeletalMeshEditor.Get(), &FSkeletalMeshEditor::HandleDetailsCreated)))
39 Объявляет — FPersonaViewportArgs ViewportArgs(SkeletalMeshEditor->GetPersonaToolkit()->GetPreviewScene());
40 Записывает в ViewportArgs.ContextName значение TEXT("SkeletalMeshEditor.Viewport")
41 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(SkeletalMeshEditor, &FSkeletalMeshEditor::HandleViewportCreated)
43 Вызывает PersonaModule.RegisterPersonaViewportTabFactories(TabFactories, InHostingApp, ViewportArgs)
45 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, SkeletalMeshEditor->GetPersonaToolkit()->GetPreviewScene()))
46 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAssetDetailsTabFactory(InHostingApp, FOnGetAsset::CreateSP(&SkeletalMeshEditor.Get(), &FSkeletalMeshEditor::HandleGetAsset), FOnDetailsCreated::CreateSP(&SkeletalMeshEditor.Get(), &FSkeletalMeshEditor::HandleMeshDetailsCreated)))
47 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateMorphTargetTabFactory(InHostingApp, InMorphTargetViewer))
48 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateCurveMetadataEditorTabFactory(InHostingApp, SkeletalMeshEditor->HandleGetAsset(), SkeletalMeshEditor->GetPersonaToolkit()->GetPreviewScene(), OnObjectsSelected))
49 Вызывает TabFactories.RegisterFactory(CreateMeshControllerMappingTabFactory(InHostingApp, Cast<USkeletalMesh> (SkeletalMeshEditor->HandleGetAsset()), SkeletalMeshEditor->OnPostUndo))
50 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimAssetFindReplaceTabFactory(InHostingApp, FAnimAssetFindReplaceConfig()))
51 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaToolboxTabFactory(SkeletalMeshEditor))
53 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_SkeletalMeshEditor_Layout_v5") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::ToolboxID, ETabState::OpenedTab) ->SetForegroundTab(FPersonaTabs::ToolboxID) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.6f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->SetHideTabWell(true) ->AddTab(SkeletalMeshEditorTabs::ViewportTab, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(SkeletalMeshEditorTabs::FindReplaceTab, ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(SkeletalMeshEditorTabs::SkeletonTreeTab, ETabState::OpenedTab) ->AddTab(SkeletalMeshEditorTabs::MorphTargetsTab, ETabState::OpenedTab) ->AddTab(SkeletalMeshEditorTabs::CurveMetadataTab, ETabState::OpenedTab) ->SetForegroundTab(SkeletalMeshEditorTabs::SkeletonTreeTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(SkeletalMeshEditorTabs::AssetDetailsTab, ETabState::OpenedTab) ->AddTab(SkeletalMeshEditorTabs::DetailsTab, ETabState::OpenedTab) ->AddTab(SkeletalMeshEditorTabs::AdvancedPreviewTab, ETabState::OpenedTab) ->SetForegroundTab(SkeletalMeshEditorTabs::AssetDetailsTab) ) ) ) )
120 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
121 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
122 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
124 Объявляет — ISkeletalMeshEditorModule* Module = &FModuleManager::LoadModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
125 Вызывает Module->OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
127 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
129 Вызывает SkeletalMeshEditor->RegisterModeToolbarIfUnregistered(GetModeName())
```

<a id="sym-1100843"></a>

## FSkeletalMeshEditorMode::RegisterTabFactories

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.cpp, строка 132 · function

```
void FSkeletalMeshEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 132–140

```
134 Если (TSharedPtr<FWorkflowCentricApplication> HostingApp = GetHost())
136   Объявляет — TSharedRef<FTabManager> TabManager = InTabManager.ToSharedRef();
137   Вызывает HostingApp->RegisterTabSpawners(TabManager)
138   Вызывает RegisterTabFactoriesWithAppAndManager(HostingApp.Get(), TabManager)
```

<a id="sym-1100844"></a>

## FSkeletalMeshEditorMode::CreateMeshControllerMappingTabFactory

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.cpp, строка 142 · function

```
TSharedRef<class FWorkflowTabFactory> FSkeletalMeshEditorMode::CreateMeshControllerMappingTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TWeakObjectPtr<class USkeletalMesh> & InEditingMesh,FSimpleMulticastDelegate & OnPostUndo) const
```

AST · строки 142–145

```
144 Возвращает MakeShareable(new FMeshControllerMappingTabSummoner(InHostingApp, InEditingMesh, OnPostUndo))
```

<a id="sym-1100845"></a>

## FMeshControllerMappingTabSummoner::FMeshControllerMappingTabSummoner

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.cpp, строка 151 · function

```
FMeshControllerMappingTabSummoner::FMeshControllerMappingTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TWeakObjectPtr<class USkeletalMesh> & InEditingMesh,FSimpleMulticastDelegate & InOnPostUndo)
```

AST · строки 151–164

```
152 Инициализирует — : FWorkflowTabFactory(ControlRigMappingWindowID, InHostingApp) , SkeletalMesh(InEditingMesh) , OnPostUndo(InOnPostUndo)
156 Записывает в TabLabel значение LOCTEXT("ControlRigMappingWindowTabTitle", "Control Rig")
157 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.ControlRigMappingWindow")
159 Вызывает EnableTabPadding()
160 Записывает в bIsSingleton значение true
162 Записывает в ViewMenuDescription значение LOCTEXT("ControlRigMappingWindowTabView", "Control Rig")
163 Записывает в ViewMenuTooltip значение LOCTEXT("ControlRigMappingWindowTabView_ToolTip", "Configure Animation Controller Settings")
```

<a id="sym-1100846"></a>

## FMeshControllerMappingTabSummoner::CreateTabBody

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.cpp, строка 166 · function

```
TSharedRef<SWidget> FMeshControllerMappingTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат SNew с аргументами SControlRigMappingWindow, SkeletalMesh, OnPostUndo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает SNew(SControlRigMappingWindow, SkeletalMesh, OnPostUndo)
```

<a id="sym-1100847"></a>

## FMeshControllerMappingTabSummoner::CreateTabToolTipWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.cpp, строка 171 · function

```
TSharedPtr<SToolTip> FMeshControllerMappingTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 171–174

```
173 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("ControlRigMappingWindowTooltip", "In this panel, you can add new animation controllers and configure settings"), NULL, TEXT("Shared/Editors/Persona"), TEXT("ControlRigMappingWindow"))
```

<a id="sym-1100848"></a>

## FSkeletalMeshEditorMode::FSkeletalMeshEditorMode

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 20 · prototype

```
FSkeletalMeshEditorMode::FSkeletalMeshEditorMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<class ISkeletonTree> InSkeletonTree,TSharedRef<class IMorphTargetViewer> InMorphTargetViewer)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100842)

<a id="sym-1100849"></a>

## FSkeletalMeshEditorMode::RegisterTabFactories

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 27 · prototype

```
void FSkeletalMeshEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100843)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1100850"></a>

## FSkeletalMeshEditorMode::CreateMeshControllerMappingTabFactory

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 31 · prototype

```
TSharedRef<class FWorkflowTabFactory> FSkeletalMeshEditorMode::CreateMeshControllerMappingTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TWeakObjectPtr<class USkeletalMesh> & InEditingMesh,FSimpleMulticastDelegate & OnPostUndo) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100844)

Комментарий исходника

```
Mesh interface class
```

<a id="sym-1100851"></a>

## FMeshPropertiesSummoner::FMeshPropertiesSummoner

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 36 · prototype

```
FMeshPropertiesSummoner::FMeshPropertiesSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,FOnGetAsset InOnGetAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1100852"></a>

## FMeshPropertiesSummoner::CreateTabBody

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 39 · prototype

```
TSharedRef<SWidget> FMeshPropertiesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1100853"></a>

## FMeshPropertiesSummoner::CreateTabToolTipWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 42 · function

```
TSharedPtr<SToolTip> FMeshPropertiesSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 42–45

```
44 Возвращает IDocumentation::Get()->CreateToolTip(NSLOCTEXT("MeshProperties", "MeshDetailsTooltip", "The Mesh Details tab lets you edit properties (materials etc) of the current Skeletal Mesh."), NULL, TEXT("Shared/Editors/Persona"), TEXT("MeshDetail_Window"))
```

<a id="sym-1100854"></a>

## FMeshControllerMappingTabSummoner::FMeshControllerMappingTabSummoner

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 58 · prototype

```
FMeshControllerMappingTabSummoner::FMeshControllerMappingTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TWeakObjectPtr<class USkeletalMesh> & InEditingMesh,FSimpleMulticastDelegate & InOnPostUndo)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100845)

<a id="sym-1100855"></a>

## FMeshControllerMappingTabSummoner::CreateTabBody

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 60 · prototype

```
TSharedRef<SWidget> FMeshControllerMappingTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100846)

<a id="sym-1100856"></a>

## FMeshControllerMappingTabSummoner::CreateTabToolTipWidget

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorMode.h, строка 63 · prototype

```
TSharedPtr<SToolTip> FMeshControllerMappingTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100847)

Комментарий исходника

```
Create a tooltip widget for the tab
```

<a id="sym-1100857"></a>

## USkeletalMeshEditorUISubsystem::Initialize

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 11 · function

```
void USkeletalMeshEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 11–15

```
13 Объявляет — ISkeletalMeshEditorModule& SkeletalMeshEditorModule = FModuleManager::GetModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
14 Вызывает SkeletalMeshEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &USkeletalMeshEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-1100858"></a>

## USkeletalMeshEditorUISubsystem::Deinitialize

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 17 · function

```
void USkeletalMeshEditorUISubsystem::Deinitialize()
```

AST · строки 17–21

```
19 Объявляет — ISkeletalMeshEditorModule& SkeletalMeshEditorModule = FModuleManager::GetModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
20 Вызывает SkeletalMeshEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-1100859"></a>

## USkeletalMeshEditorUISubsystem::RegisterLayoutExtensions

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 23 · function

```
void USkeletalMeshEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1100860"></a>

## FSkeletalMeshEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 27 · function

```
void FSkeletalMeshEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 27–38

```
29 Если (!Toolkit->IsAssetEditor())
31   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
32   Записывает в HostedToolkit значение Toolkit
33   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
34   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
35   Вызывает RegisterModeTabSpawners()
36   Вызывает OnToolkitHostReadyForUI.ExecuteIfBound()
```

<a id="sym-1100861"></a>

## FSkeletalMeshEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 40 · function

```
void FSkeletalMeshEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 40–46

```
42 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
44   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1100862"></a>

## FSkeletalMeshEditorModeUILayer::GetModeMenuCategory

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 48 · function

```
TSharedPtr<FWorkspaceItem> FSkeletalMeshEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 48–51

```
50 Возвращает SkeletalMeshEditorMenuCategory
```

<a id="sym-1100863"></a>

## FSkeletalMeshEditorModeUILayer::SetModeMenuCategory

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.cpp, строка 53 · function

```
void FSkeletalMeshEditorModeUILayer::SetModeMenuCategory(TSharedPtr<FWorkspaceItem> InMenuCategory)
```

Выполняет присваивание SkeletalMeshEditorMenuCategory из InMenuCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в SkeletalMeshEditorMenuCategory значение InMenuCategory
```

<a id="sym-1100864"></a>

## USkeletalMeshEditorUISubsystem::Initialize

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 18 · prototype

```
UE_API void USkeletalMeshEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100857)

<a id="sym-1100865"></a>

## USkeletalMeshEditorUISubsystem::Deinitialize

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 19 · prototype

```
UE_API void USkeletalMeshEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100858)

<a id="sym-1100866"></a>

## USkeletalMeshEditorUISubsystem::RegisterLayoutExtensions

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 20 · prototype

```
UE_API void USkeletalMeshEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100859)

<a id="sym-1100867"></a>

## FSkeletalMeshEditorModeUILayer::FSkeletalMeshEditorModeUILayer

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 28 · function

```
FSkeletalMeshEditorModeUILayer::FSkeletalMeshEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 28–28

```
28 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
28 Пустое тело функции.
```

<a id="sym-1100868"></a>

## FSkeletalMeshEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 29 · prototype

```
void FSkeletalMeshEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100860)

<a id="sym-1100869"></a>

## FSkeletalMeshEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 30 · prototype

```
void FSkeletalMeshEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100861)

<a id="sym-1100870"></a>

## FSkeletalMeshEditorModeUILayer::GetModeMenuCategory

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 32 · prototype

```
TSharedPtr<FWorkspaceItem> FSkeletalMeshEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100862)

<a id="sym-1100871"></a>

## FSkeletalMeshEditorModeUILayer::SetModeMenuCategory

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModeUILayer.h, строка 34 · prototype

```
void FSkeletalMeshEditorModeUILayer::SetModeMenuCategory(TSharedPtr<FWorkspaceItem> InMenuCategory)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100863)

<a id="sym-1100872"></a>

## FSkeletalMeshEditorModule::FSkeletalMeshEditorModule

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 14 · function

```
FSkeletalMeshEditorModule::FSkeletalMeshEditorModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1100873"></a>

## FSkeletalMeshEditorModule::StartupModule

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 19 · function

```
void FSkeletalMeshEditorModule::StartupModule()
```

AST · строки 19–23

```
21 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
22 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-1100874"></a>

## FSkeletalMeshEditorModule::ShutdownModule

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 26 · function

```
void FSkeletalMeshEditorModule::ShutdownModule()
```

AST · строки 26–30

```
28 Вызывает MenuExtensibilityManager.Reset()
29 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1100875"></a>

## FSkeletalMeshEditorModule::CreateSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 32 · function

```
TSharedRef<ISkeletalMeshEditor> FSkeletalMeshEditorModule::CreateSkeletalMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USkeletalMesh * InSkeletalMesh)
```

AST · строки 32–37

```
34 Объявляет — TSharedRef<FSkeletalMeshEditor> SkeletalMeshEditor(new FSkeletalMeshEditor());
35 Вызывает SkeletalMeshEditor->InitSkeletalMeshEditor(Mode, InitToolkitHost, InSkeletalMesh)
36 Возвращает SkeletalMeshEditor
```

<a id="sym-1100876"></a>

## FSkeletalMeshEditorModule::GetPostEditorInitDelegates

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 39 · function

```
TArray<FOnSkeletalMeshEditorInitialized> & FSkeletalMeshEditorModule::GetPostEditorInitDelegates()
```

Границы Ctags · строки 39–39

```
39 Возвращает SkeletalMeshEditorInitialized
```

<a id="sym-1100877"></a>

## FSkeletalMeshEditorModule::GetAllSkeletalMeshEditorToolbarExtenders

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 40 · function

```
TArray<FSkeletalMeshEditorToolbarExtender> & FSkeletalMeshEditorModule::GetAllSkeletalMeshEditorToolbarExtenders()
```

Границы Ctags · строки 40–40

```
40 Возвращает SkeletalMeshEditorToolbarExtenders
```

<a id="sym-1100878"></a>

## FSkeletalMeshEditorModule::GetMenuExtensibilityManager

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 43 · function

```
TSharedPtr<FExtensibilityManager> FSkeletalMeshEditorModule::GetMenuExtensibilityManager()
```

AST · строки 43–43

```
43 Возвращает MenuExtensibilityManager
```

<a id="sym-1100879"></a>

## FSkeletalMeshEditorModule::GetToolBarExtensibilityManager

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 44 · function

```
TSharedPtr<FExtensibilityManager> FSkeletalMeshEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 44–44

```
44 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1100880"></a>

## FSkeletalMeshEditorModule::OnRegisterLayoutExtensions

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 46 · function

```
FOnRegisterLayoutExtensions & FSkeletalMeshEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 46–46

```
46 Возвращает RegisterLayoutExtensions
```

<a id="sym-1100881"></a>

## IMPLEMENT_MODULE

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FSkeletalMeshEditorModule,SkeletalMeshEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1100882"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshEditorSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1100883"></a>

## USkeletalMeshEditorSubsystem::USkeletalMeshEditorSubsystem

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 39 · function

```
USkeletalMeshEditorSubsystem::USkeletalMeshEditorSubsystem()
```

AST · строки 39–43

```
40 Инициализирует — : UEditorSubsystem()
41 Пустое тело функции.
```

<a id="sym-1100884"></a>

## USkeletalMeshEditorSubsystem::RegenerateLOD

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 45 · function

```
bool USkeletalMeshEditorSubsystem::RegenerateLOD(USkeletalMesh * SkeletalMesh,int32 NewLODCount,bool bRegenerateEvenIfImported,bool bGenerateBaseLOD)
```

AST · строки 45–61

```
47 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
49 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
51   Возвращает false
54 Если (SkeletalMesh == nullptr)
56   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RegenerateLOD: The SkeletalMesh is null.")
57   Возвращает false
60 Возвращает FLODUtilities::RegenerateLOD(SkeletalMesh, GetTargetPlatformManagerRef().GetRunningTargetPlatform(), NewLODCount, bRegenerateEvenIfImported, bGenerateBaseLOD)
```

<a id="sym-1100885"></a>

## USkeletalMeshEditorSubsystem::GetNumVerts

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 64 · function

```
int32 USkeletalMeshEditorSubsystem::GetNumVerts(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

AST · строки 64–89

```
66 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
68 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
70   Возвращает 0
73 Если (SkeletalMesh == nullptr)
75   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetNumVerts: The SkeletalMesh is null.")
76   Возвращает 0
79 Если (SkeletalMesh->GetResourceForRendering() && SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0)
81   Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
82   Если (LodRenderData.IsValidIndex(LODIndex))
84     Возвращает LodRenderData[LODIndex].GetNumVertices()
88 Возвращает 0
```

<a id="sym-1100886"></a>

## USkeletalMeshEditorSubsystem::GetNumSections

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 91 · function

```
int32 USkeletalMeshEditorSubsystem::GetNumSections(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

AST · строки 91–116

```
93 Объявляет — TGuardValue<bool> UnattendedScriptGuard( GIsRunningUnattendedScript, true );
95 Если ( !EditorScriptingHelpers::CheckIfInEditorAndPIE() )
97   Возвращает INDEX_NONE
100 Если ( SkeletalMesh == nullptr )
102   Вызывает UE_LOGF( LogSkeletalMeshEditorSubsystem, Error, "GetNumSections: The SkeletalMesh is null." )
103   Возвращает INDEX_NONE
106 Если ( SkeletalMesh->GetResourceForRendering() && SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0 )
108   Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
109   Если ( LodRenderData.IsValidIndex( LODIndex ) )
111     Возвращает LodRenderData[ LODIndex ].RenderSections.Num()
115 Возвращает INDEX_NONE
```

<a id="sym-1100887"></a>

## USkeletalMeshEditorSubsystem::GetSectionRecomputeTangent

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 118 · function

```
bool USkeletalMeshEditorSubsystem::GetSectionRecomputeTangent(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,bool & bOutRecomputeTangent)
```

AST · строки 118–153

```
120 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
122 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
124   Возвращает false
127 Если (SkeletalMesh == nullptr)
129   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangent: The SkeletalMesh is null.")
130   Возвращает false
133 Если (!SkeletalMesh->GetResourceForRendering() || !(SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0))
135   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangent: The render data is null.")
136   Возвращает false
139 Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
140 Если (!LodRenderData.IsValidIndex(LODIndex))
142   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangent: The LOD index is invalid.")
143   Возвращает false
145 Если (!LodRenderData[LODIndex].RenderSections.IsValidIndex(SectionIndex))
147   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangent: The section index is invalid.")
148   Возвращает false
151 Записывает в bOutRecomputeTangent значение LodRenderData[LODIndex].RenderSections[SectionIndex].bRecomputeTangent
152 Возвращает true
```

<a id="sym-1100888"></a>

## USkeletalMeshEditorSubsystem::SetSectionRecomputeTangent

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 155 · function

```
bool USkeletalMeshEditorSubsystem::SetSectionRecomputeTangent(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const bool bRecomputeTangent)
```

AST · строки 155–204

```
157 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
159 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
161   Возвращает false
164 Если (SkeletalMesh == nullptr)
166   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangent: The SkeletalMesh is null.")
167   Возвращает false
170 Если (!SkeletalMesh->GetImportedModel())
172   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangent: The imported model is null.")
173   Возвращает false
176 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
178   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangent: The LOD index is invalid.")
179   Возвращает false
181 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
182 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
184   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangent: The section index is invalid.")
185   Возвращает false
191 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSectionRecomputeTangentTransactionName", "Set section recompute tangent"));
192 Вызывает SkeletalMesh->Modify()
193 Объявляет — const int32 OriginalSectionIndex = LODModel.Sections[SectionIndex].OriginalDataSectionIndex;
194 Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex);
195 Записывает в SectionUserData.bRecomputeTangent значение bRecomputeTangent
198 Вызывает SkeletalMesh->PostEditChange()
200 Объявляет — bool bNewValue = false;
201 Вызывает GetSectionRecomputeTangent(SkeletalMesh, LODIndex, SectionIndex, bNewValue)
202 Вызывает ensure(bNewValue == bRecomputeTangent)
203 Возвращает true
```

<a id="sym-1100889"></a>

## USkeletalMeshEditorSubsystem::GetSectionRecomputeTangentsVertexMaskChannel

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 206 · function

```
bool USkeletalMeshEditorSubsystem::GetSectionRecomputeTangentsVertexMaskChannel(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,uint8 & OutRecomputeTangentsVertexMaskChannel)
```

AST · строки 206–241

```
208 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
210 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
212   Возвращает false
215 Если (SkeletalMesh == nullptr)
217   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangentsVertexMaskChannel: The SkeletalMesh is null.")
218   Возвращает false
221 Если (!SkeletalMesh->GetResourceForRendering() || !(SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0))
223   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangentsVertexMaskChannel: The render data is null.")
224   Возвращает false
227 Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
228 Если (!LodRenderData.IsValidIndex(LODIndex))
230   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangentsVertexMaskChannel: The LOD index is invalid.")
231   Возвращает false
233 Если (!LodRenderData[LODIndex].RenderSections.IsValidIndex(SectionIndex))
235   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionRecomputeTangentsVertexMaskChannel: The section index is invalid.")
236   Возвращает false
239 Записывает в OutRecomputeTangentsVertexMaskChannel значение static_cast<uint8>(LodRenderData[LODIndex].RenderSections[SectionIndex].RecomputeTangentsVertexMaskChannel)
240 Возвращает true
```

<a id="sym-1100890"></a>

## USkeletalMeshEditorSubsystem::SetSectionRecomputeTangentsVertexMaskChannel

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 243 · function

```
bool USkeletalMeshEditorSubsystem::SetSectionRecomputeTangentsVertexMaskChannel(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const uint8 RecomputeTangentsVertexMaskChannel)
```

AST · строки 243–292

```
245 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
247 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
249   Возвращает false
252 Если (SkeletalMesh == nullptr)
254   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangentsVertexMaskChannel: The SkeletalMesh is null.")
255   Возвращает false
258 Если (!SkeletalMesh->GetImportedModel())
260   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangentsVertexMaskChannel: The imported model is null.")
261   Возвращает false
264 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
266   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangentsVertexMaskChannel: The LOD index is invalid.")
267   Возвращает false
269 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
270 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
272   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionRecomputeTangentsVertexMaskChannel: The section index is invalid.")
273   Возвращает false
278 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSectionRecomputeTangentsVertexMaskChannelTransactionName", "Set section recompute tangents vertex mask channel"));
279 Вызывает SkeletalMesh->Modify()
280 Объявляет — const int32 OriginalSectionIndex = LODModel.Sections[SectionIndex].OriginalDataSectionIndex;
281 Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex);
282 Записывает в SectionUserData.RecomputeTangentsVertexMaskChannel значение static_cast<ESkinVertexColorChannel>(RecomputeTangentsVertexMaskChannel)
285 Вызывает SkeletalMesh->PostEditChange()
287 Объявляет — uint8 NewValue;
288 Вызывает GetSectionRecomputeTangentsVertexMaskChannel(SkeletalMesh, LODIndex, SectionIndex, NewValue)
289 Вызывает ensure(NewValue == RecomputeTangentsVertexMaskChannel)
291 Возвращает true
```

<a id="sym-1100891"></a>

## USkeletalMeshEditorSubsystem::GetSectionCastShadow

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 294 · function

```
bool USkeletalMeshEditorSubsystem::GetSectionCastShadow(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,bool & bOutCastShadow)
```

AST · строки 294–329

```
296 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
298 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
300   Возвращает false
303 Если (SkeletalMesh == nullptr)
305   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionCastShadow: The SkeletalMesh is null.")
306   Возвращает false
309 Если (!SkeletalMesh->GetResourceForRendering() || !(SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0))
311   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionCastShadow: The render data is null.")
312   Возвращает false
315 Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
316 Если (!LodRenderData.IsValidIndex(LODIndex))
318   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionCastShadow: The LOD index is invalid.")
319   Возвращает false
321 Если (!LodRenderData[LODIndex].RenderSections.IsValidIndex(SectionIndex))
323   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionCastShadow: The section index is invalid.")
324   Возвращает false
327 Записывает в bOutCastShadow значение LodRenderData[LODIndex].RenderSections[SectionIndex].bCastShadow
328 Возвращает true
```

<a id="sym-1100892"></a>

## USkeletalMeshEditorSubsystem::SetSectionCastShadow

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 331 · function

```
bool USkeletalMeshEditorSubsystem::SetSectionCastShadow(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const bool bCastShadow)
```

AST · строки 331–380

```
333 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
335 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
337   Возвращает false
340 Если (SkeletalMesh == nullptr)
342   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionCastShadow: The SkeletalMesh is null.")
343   Возвращает false
346 Если (!SkeletalMesh->GetImportedModel())
348   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionCastShadow: The imported model is null.")
349   Возвращает false
352 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
354   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionCastShadow: The LOD index is invalid.")
355   Возвращает false
357 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
358 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
360   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionCastShadow: The section index is invalid.")
361   Возвращает false
366 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSectionCastShadowTransactionName", "Set section cast shadow"));
367 Вызывает SkeletalMesh->Modify()
368 Объявляет — const int32 OriginalSectionIndex = LODModel.Sections[SectionIndex].OriginalDataSectionIndex;
369 Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex);
370 Записывает в SectionUserData.bCastShadow значение bCastShadow
373 Вызывает SkeletalMesh->PostEditChange()
375 Объявляет — bool bNewValue = false;
376 Вызывает GetSectionCastShadow(SkeletalMesh, LODIndex, SectionIndex, bNewValue)
377 Вызывает ensure(bNewValue == bCastShadow)
379 Возвращает true
```

<a id="sym-1100893"></a>

## USkeletalMeshEditorSubsystem::GetSectionVisibleInRayTracing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 382 · function

```
bool USkeletalMeshEditorSubsystem::GetSectionVisibleInRayTracing(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,bool & bOutVisibleInRayTracing)
```

AST · строки 382–417

```
384 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
386 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
388   Возвращает false
391 Если (SkeletalMesh == nullptr)
393   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionVisibleInRayTracing: The SkeletalMesh is null.")
394   Возвращает false
397 Если (!SkeletalMesh->GetResourceForRendering() || !(SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0))
399   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionVisibleInRayTracing: The render data is null.")
400   Возвращает false
403 Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
404 Если (!LodRenderData.IsValidIndex(LODIndex))
406   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionVisibleInRayTracing: The LOD index is invalid.")
407   Возвращает false
409 Если (!LodRenderData[LODIndex].RenderSections.IsValidIndex(SectionIndex))
411   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetSectionVisibleInRayTracing: The section index is invalid.")
412   Возвращает false
415 Записывает в bOutVisibleInRayTracing значение LodRenderData[LODIndex].RenderSections[SectionIndex].bVisibleInRayTracing
416 Возвращает true
```

<a id="sym-1100894"></a>

## USkeletalMeshEditorSubsystem::SetSectionVisibleInRayTracing

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 419 · function

```
bool USkeletalMeshEditorSubsystem::SetSectionVisibleInRayTracing(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const bool bVisibleInRayTracing)
```

AST · строки 419–468

```
421 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
423 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
425   Возвращает false
428 Если (SkeletalMesh == nullptr)
430   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionVisibleInRayTracing: The SkeletalMesh is null.")
431   Возвращает false
434 Если (!SkeletalMesh->GetImportedModel())
436   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionVisibleInRayTracing: The imported model is null.")
437   Возвращает false
440 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
442   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionVisibleInRayTracing: The LOD index is invalid.")
443   Возвращает false
445 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
446 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
448   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetSectionVisibleInRayTracing: The section index is invalid.")
449   Возвращает false
454 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSectionVisibleInRayTracingTransactionName", "Set section visible in ray tracing"));
455 Вызывает SkeletalMesh->Modify()
456 Объявляет — const int32 OriginalSectionIndex = LODModel.Sections[SectionIndex].OriginalDataSectionIndex;
457 Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex);
458 Записывает в SectionUserData.bVisibleInRayTracing значение bVisibleInRayTracing
461 Вызывает SkeletalMesh->PostEditChange()
463 Объявляет — bool bNewValue = false;
464 Вызывает GetSectionVisibleInRayTracing(SkeletalMesh, LODIndex, SectionIndex, bNewValue)
465 Вызывает ensure(bNewValue == bVisibleInRayTracing)
467 Возвращает true
```

<a id="sym-1100895"></a>

## USkeletalMeshEditorSubsystem::GetMaterialSlotOverlayMaterial

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 470 · function

```
UMaterialInterface * USkeletalMeshEditorSubsystem::GetMaterialSlotOverlayMaterial(const USkeletalMesh * SkeletalMesh,const int32 SlotIndex)
```

AST · строки 470–492

```
472 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
474 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
476   Возвращает nullptr
479 Если (SkeletalMesh == nullptr)
481   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetMaterialSlotOverlayMaterial: The SkeletalMesh is null.")
482   Возвращает nullptr
485 Объявляет — const TArray<FSkeletalMaterial>& SkeletalMaterials = SkeletalMesh->GetMaterials();
486 Если (!SkeletalMaterials.IsValidIndex(SlotIndex))
488   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetMaterialSlotOverlayMaterial: Invalid skeletal mesh material slot index.")
489   Возвращает nullptr
491 Возвращает SkeletalMaterials[SlotIndex].OverlayMaterialInterface
```

<a id="sym-1100896"></a>

## USkeletalMeshEditorSubsystem::SetMaterialSlotOverlayMaterial

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 494 · function

```
bool USkeletalMeshEditorSubsystem::SetMaterialSlotOverlayMaterial(USkeletalMesh * SkeletalMesh,const int32 SlotIndex,UMaterialInterface * NewSectionOverlayMaterial)
```

AST · строки 494–528

```
496 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
498 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
500   Возвращает false
503 Если (SkeletalMesh == nullptr)
505   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetMaterialSlotOverlayMaterial: The SkeletalMesh is null.")
506   Возвращает false
509 Объявляет — TArray<FSkeletalMaterial>& SkeletalMaterials = SkeletalMesh->GetMaterials();
510 Если (!SkeletalMaterials.IsValidIndex(SlotIndex))
512   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetMaterialSlotOverlayMaterial: Invalid skeletal mesh material slot index.")
513   Возвращает false
518 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSectionOverlayMaterialTransactionName", "Set skeletal mesh section overlay material"));
519 Вызывает SkeletalMesh->Modify()
520 Записывает в SkeletalMaterials[SlotIndex] значение NewSectionOverlayMaterial
523 Вызывает SkeletalMesh->PostEditChange()
525 Объявляет — UMaterialInterface* MaterialValue = GetMaterialSlotOverlayMaterial(SkeletalMesh, SlotIndex);
526 Вызывает ensure(MaterialValue == NewSectionOverlayMaterial)
527 Возвращает true
```

<a id="sym-1100897"></a>

## USkeletalMeshEditorSubsystem::GetSkeletalMeshOverlayMaterial

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 530 · function

```
UMaterialInterface * USkeletalMeshEditorSubsystem::GetSkeletalMeshOverlayMaterial(const USkeletalMesh * SkeletalMesh)
```

AST · строки 530–537

```
532 Если (!SkeletalMesh)
534   Возвращает nullptr
536 Возвращает SkeletalMesh->GetOverlayMaterial()
```

<a id="sym-1100898"></a>

## USkeletalMeshEditorSubsystem::SetSkeletalMeshOverlayMaterial

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 539 · function

```
bool USkeletalMeshEditorSubsystem::SetSkeletalMeshOverlayMaterial(USkeletalMesh * SkeletalMesh,UMaterialInterface * NewOverlayMaterial)
```

AST · строки 539–557

```
541 Если (!SkeletalMesh)
543   Возвращает false
548 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSkeletalMeshOverlayMaterialTransactionName", "Set skeletal mesh overlay material"));
549 Вызывает SkeletalMesh->Modify()
550 Вызывает SkeletalMesh->SetOverlayMaterial(NewOverlayMaterial)
552 Вызывает SkeletalMesh->PostEditChange()
554 Объявляет — UMaterialInterface* MaterialValue = GetSkeletalMeshOverlayMaterial(SkeletalMesh);
555 Вызывает ensure(MaterialValue == NewOverlayMaterial)
556 Возвращает true
```

<a id="sym-1100899"></a>

## USkeletalMeshEditorSubsystem::GetLODMaterialSlot

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 559 · function

```
int32 USkeletalMeshEditorSubsystem::GetLODMaterialSlot(USkeletalMesh * SkeletalMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 559–605

```
561 Объявляет — TGuardValue<bool> UnattendedScriptGuard( GIsRunningUnattendedScript, true );
563 Если ( !EditorScriptingHelpers::CheckIfInEditorAndPIE() )
565   Возвращает INDEX_NONE
568 Если ( SkeletalMesh == nullptr )
570   Вызывает UE_LOGF( LogSkeletalMeshEditorSubsystem, Error, "GetLODMaterialSlot: The SkeletalMesh is null." )
571   Возвращает INDEX_NONE
574 Если ( SkeletalMesh->GetResourceForRendering() && SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() > 0 )
576   Объявляет — TIndirectArray<FSkeletalMeshLODRenderData>& LodRenderData = SkeletalMesh->GetResourceForRendering()->LODRenderData;
577   Если ( LodRenderData.IsValidIndex( LODIndex ) )
579     Объявляет — const TArray<FSkelMeshRenderSection>& Sections = LodRenderData[ LODIndex ].RenderSections;
580     Если ( Sections.IsValidIndex( SectionIndex ) )
582       Объявляет — int32 MaterialIndex = Sections[ SectionIndex ].MaterialIndex;
584       Объявляет — const FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo( LODIndex );
585       Если ( LODInfo && LODInfo->LODMaterialMap.IsValidIndex( SectionIndex ) )
588         Записывает в MaterialIndex значение LODInfo->LODMaterialMap[ SectionIndex ]
591       Возвращает MaterialIndex
593     Иначе
595       Вызывает UE_LOGF( LogSkeletalMeshEditorSubsystem, Error, "GetLODMaterialSlot: Invalid SectionIndex." )
598   Иначе
600     Вызывает UE_LOGF( LogSkeletalMeshEditorSubsystem, Error, "GetLODMaterialSlot: Invalid LODIndex." )
604 Возвращает INDEX_NONE
```

<a id="sym-1100900"></a>

## USkeletalMeshEditorSubsystem::RenameSocket

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 607 · function

```
bool USkeletalMeshEditorSubsystem::RenameSocket(USkeletalMesh * SkeletalMesh,FName OldName,FName NewName)
```

AST · строки 607–694

```
609 Если (SkeletalMesh == nullptr)
611   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RenameSocket: The SkeletalMesh is null.")
612   Возвращает false
615 Если (SkeletalMesh->GetSkeleton() == nullptr)
617   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RenameSocket: The SkeletalMesh's Skeleton is null.")
618   Возвращает false
621 Если (NewName == NAME_None)
623   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RenameSocket: The NewName is None.")
624   Возвращает false
627 Если (OldName == NewName)
629   Возвращает false
632 Объявляет — USkeletalMeshSocket* MeshSocket = SkeletalMesh->FindSocket(OldName);
633 Если (MeshSocket == nullptr)
635   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RenameSocket: The socket named '%ls' does not exist on the SkeletalMesh.", *OldName.ToString())
636   Возвращает false
639 Объявляет — USkeletalMeshSocket* SkeletonSocket = SkeletalMesh->GetSkeleton()->FindSocket(OldName);
642 Если (SkeletonSocket == MeshSocket)
644   Записывает в SkeletonSocket значение nullptr
647 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameSocket", "Rename Socket"));
648 Вызывает MeshSocket->SetFlags(RF_Transactional)
649 Вызывает MeshSocket->Modify()
650 Записывает в MeshSocket->SocketName значение NewName
652 Если (SkeletonSocket)
654   Вызывает SkeletonSocket->SetFlags(RF_Transactional)
655   Вызывает SkeletonSocket->Modify()
656   Записывает в SkeletonSocket->SocketName значение NewName
659 Объявляет — FPreviewAssetAttachContainer& PreviewAssetAttachContainer = SkeletalMesh->GetPreviewAttachedAssetContainer();
660 Объявляет — bool bMeshModified = false;
661 Цикл — for (int AttachedObjectIndex = 0; AttachedObjectIndex < PreviewAssetAttachContainer.Num(); ++AttachedObjectIndex)
663   Объявляет — FPreviewAttachedObjectPair& Pair = PreviewAssetAttachContainer[AttachedObjectIndex];
664   Если (Pair.AttachedTo == OldName)
668     Если (!bMeshModified)
670       Вызывает SkeletalMesh->Modify()
671       Записывает в bMeshModified значение true
673     Записывает в Pair.AttachedTo значение NewName
677 Объявляет — bool bSkeletonModified = false;
678 Цикл — for (int AttachedObjectIndex = 0; AttachedObjectIndex < SkeletalMesh->GetSkeleton()->PreviewAttachedAssetContainer.Num(); ++AttachedObjectIndex)
680   Объявляет — FPreviewAttachedObjectPair& Pair = SkeletalMesh->GetSkeleton()->PreviewAttachedAssetContainer[AttachedObjectIndex];
681   Если (Pair.AttachedTo == OldName)
684     Если (!bSkeletonModified)
686       Вызывает SkeletalMesh->GetSkeleton()->Modify()
687       Записывает в bSkeletonModified значение true
689     Записывает в Pair.AttachedTo значение NewName
693 Возвращает true
```

<a id="sym-1100901"></a>

## USkeletalMeshEditorSubsystem::RemoveSocket

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 696 · function

```
bool USkeletalMeshEditorSubsystem::RemoveSocket(USkeletalMesh * SkeletalMesh,FName SocketName)
```

AST · строки 696–790

```
698 Если (SkeletalMesh == nullptr)
700   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RemoveSocket: The SkeletalMesh is null.")
701   Возвращает false
704 Если (SkeletalMesh->GetSkeleton() == nullptr)
706   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RemoveSocket: The SkeletalMesh's Skeleton is null.")
707   Возвращает false
710 Если (SocketName == NAME_None)
712   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RemoveSocket: The SocketName is None.")
713   Возвращает false
716 Объявляет — USkeletalMeshSocket* FoundSocket = SkeletalMesh->FindSocket(SocketName);
717 Если (FoundSocket == nullptr)
719   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "RemoveSocket: The socket named '%ls' does not exist on the SkeletalMesh.", *SocketName.ToString())
720   Возвращает false
723 Объявляет — USkeletalMeshSocket* SkeletonSocket = SkeletalMesh->GetSkeleton()->FindSocket(SocketName);
725 Если (SkeletonSocket == FoundSocket)
727   Записывает в SkeletonSocket значение nullptr
730 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSocket", "Remove Socket"));
732 Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>>& MeshSocketList = SkeletalMesh->GetMeshOnlySocketList();
733 Если (MeshSocketList.Contains(FoundSocket))
735   Вызывает FoundSocket->SetFlags(RF_Transactional)
736   Вызывает FoundSocket->Modify()
737   Вызывает SkeletalMesh->Modify()
738   Вызывает MeshSocketList.Remove(FoundSocket)
740 Иначе
743   Вызывает FoundSocket->SetFlags(RF_Transactional)
744   Вызывает FoundSocket->Modify()
745   Вызывает SkeletalMesh->GetSkeleton()->Modify()
746   Вызывает SkeletalMesh->GetSkeleton()->Sockets.Remove(FoundSocket)
749 Если (SkeletonSocket != nullptr)
751   Вызывает SkeletonSocket->SetFlags(RF_Transactional)
752   Вызывает SkeletonSocket->Modify()
753   Вызывает SkeletalMesh->GetSkeleton()->Modify()
754   Вызывает SkeletalMesh->GetSkeleton()->Sockets.Remove(SkeletonSocket)
758 Объявляет — bool bMeshModified = false;
759 Объявляет — FPreviewAssetAttachContainer& MeshPreviewContainer = SkeletalMesh->GetPreviewAttachedAssetContainer();
760 Цикл — for (int32 Index = MeshPreviewContainer.Num() - 1; Index >= 0; --Index)
762   Если (MeshPreviewContainer[Index].AttachedTo == SocketName)
764     Если (!bMeshModified)
766       Вызывает SkeletalMesh->Modify()
767       Записывает в bMeshModified значение true
769     Вызывает MeshPreviewContainer.RemoveAtSwap(Index)
774 Объявляет — bool bSkeletonModified = false;
775 Объявляет — FPreviewAssetAttachContainer& SkeletonPreviewContainer = SkeletalMesh->GetSkeleton()->PreviewAttachedAssetContainer;
776 Цикл — for (int32 Index = SkeletonPreviewContainer.Num() - 1; Index >= 0; --Index)
778   Если (SkeletonPreviewContainer[Index].AttachedTo == SocketName)
780     Если (!bSkeletonModified)
782       Вызывает SkeletalMesh->GetSkeleton()->Modify()
783       Записывает в bSkeletonModified значение true
785     Вызывает SkeletonPreviewContainer.RemoveAtSwap(Index)
789 Возвращает true
```

<a id="sym-1100902"></a>

## USkeletalMeshEditorSubsystem::GetBoneParent

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 792 · function

```
FName USkeletalMeshEditorSubsystem::GetBoneParent(const USkeletalMesh * SkeletalMesh,FName BoneName)
```

AST · строки 792–815

```
794 Если (!SkeletalMesh)
796   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetBoneParent: The SkeletalMesh is null.")
797   Возвращает NAME_None
800 Объявляет — const FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
801 Объявляет — const int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
802 Если (BoneIndex == INDEX_NONE)
804   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetBoneParent: Bone '%ls' not found.", *BoneName.ToString())
805   Возвращает NAME_None
808 Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(BoneIndex);
809 Если (ParentIndex == INDEX_NONE)
811   Возвращает NAME_None
814 Возвращает RefSkel.GetBoneName(ParentIndex)
```

<a id="sym-1100903"></a>

## USkeletalMeshEditorSubsystem::GetBoneChildren

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 817 · function

```
TArray<FName> USkeletalMeshEditorSubsystem::GetBoneChildren(const USkeletalMesh * SkeletalMesh,FName BoneName)
```

AST · строки 817–845

```
819 Объявляет — TArray<FName> Children;
821 Если (!SkeletalMesh)
823   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetBoneChildren: The SkeletalMesh is null.")
824   Возвращает Children
827 Объявляет — const FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
828 Объявляет — const int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
829 Если (BoneIndex == INDEX_NONE)
831   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetBoneChildren: Bone '%ls' not found.", *BoneName.ToString())
832   Возвращает Children
835 Объявляет — const int32 NumBones = RefSkel.GetNum();
836 Цикл — for (int32 i = 0; i < NumBones; ++i)
838   Если (RefSkel.GetParentIndex(i) == BoneIndex)
840     Вызывает Children.Add(RefSkel.GetBoneName(i))
844 Возвращает Children
```

<a id="sym-1100904"></a>

## USkeletalMeshEditorSubsystem::GetLODCount

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 847 · function

```
int32 USkeletalMeshEditorSubsystem::GetLODCount(USkeletalMesh * SkeletalMesh)
```

AST · строки 847–856

```
849 Если (SkeletalMesh == nullptr)
851   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh GetLODCount: The SkeletalMesh is null.")
852   Возвращает INDEX_NONE
855 Возвращает SkeletalMesh->GetLODNum()
```

<a id="sym-1100905"></a>

## USkeletalMeshEditorSubsystem::ImportLOD

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 858 · function

```
int32 USkeletalMeshEditorSubsystem::ImportLOD(USkeletalMesh * BaseMesh,const int32 LODIndex,const FString & SourceFilename)
```

AST · строки 858–925

```
860 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
862 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
864   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ImportLOD: Cannot import or re-import when editor PIE is active.")
865   Возвращает INDEX_NONE
868 Если (BaseMesh == nullptr)
870   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ImportLOD: The SkeletalMesh is null.")
871   Возвращает INDEX_NONE
875 Если (BaseMesh->GetLODNum() < LODIndex)
877   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ImportLOD: Invalid LODIndex, the LOD index cannot be greater the the number of LOD, skeletal mesh cannot have hole in the LOD array.")
878   Возвращает INDEX_NONE
881 Объявляет — FString ResolveFilename = SourceFilename;
882 Объявляет — const bool bSourceFileExists = FPaths::FileExists(ResolveFilename);
883 Если (!bSourceFileExists)
885   Если (BaseMesh->IsValidLODIndex(LODIndex))
887     Записывает в ResolveFilename значение BaseMesh->GetLODInfo(LODIndex)->SourceImportFilename.IsEmpty() ? BaseMesh->GetLODInfo(LODIndex)->SourceImportFilename : UAssetImportData::ResolveImportFilename(BaseMesh->GetLODInfo(LODIndex)->SourceImportFilename, nullptr)
893 Если (!FPaths::FileExists(ResolveFilename))
895   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ImportLOD: Invalid source filename.")
896   Возвращает INDEX_NONE
900 Если (BaseMesh->IsValidLODIndex(LODIndex) //Only test valid LOD, this function can add LODs && BaseMesh->IsReductionActive(LODIndex) //We remove reduction settings only if they are active && BaseMesh->GetLODInfo(LODIndex) //this test is redundant (IsReductionActive test this), but to avoid static analysis && BaseMesh->GetLODInfo(LODIndex)->ReductionSettings.BaseLOD < LODIndex //We do not remove the reduction if the reduction is base on this LOD imported data && (!BaseMesh->GetLODSettings() || BaseMesh->GetLODSettings()->GetNumberOfSettings() < LODIndex))
907   Записывает в BaseMesh->GetLODInfo(LODIndex)->ReductionSettings.NumOfTrianglesPercentage значение 1.0f
908   Записывает в BaseMesh->GetLODInfo(LODIndex)->ReductionSettings.NumOfVertPercentage значение 1.0f
909   Записывает в BaseMesh->GetLODInfo(LODIndex)->ReductionSettings.MaxNumOfTrianglesPercentage значение MAX_uint32
910   Записывает в BaseMesh->GetLODInfo(LODIndex)->ReductionSettings.MaxNumOfVertsPercentage значение MAX_uint32
911   Записывает в BaseMesh->GetLODInfo(LODIndex)->ReductionSettings.TerminationCriterion значение SMTC_NumOfTriangles
913   Записывает в BaseMesh->GetLODInfo(LODIndex)->bHasBeenSimplified значение false
915 Объявляет — constexpr bool bAsyncFalse = false;
916 Если (!FbxMeshUtils::ImportSkeletalMeshLOD(BaseMesh, ResolveFilename, LODIndex, bAsyncFalse))
918   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ImportLOD: Cannot import mesh LOD.")
919   Возвращает INDEX_NONE
922 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostLODImport(BaseMesh, LODIndex)
924 Возвращает LODIndex
```

<a id="sym-1100906"></a>

## USkeletalMeshEditorSubsystem::RemoveLODs

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 927 · function

```
bool USkeletalMeshEditorSubsystem::RemoveLODs(USkeletalMesh * BaseMesh,const TArray<int32> ToRemoveLODs)
```

AST · строки 927–961

```
929 Объявляет — FSkeletalMeshUpdateContext UpdateContext;
930 Записывает в UpdateContext.SkeletalMesh значение BaseMesh
931 Объявляет — int32 OriginalLODNumber = BaseMesh->GetLODNum();
934 Объявляет — bool bMeshIsEdited = false;
935 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
936 Если (AssetEditorSubsystem->FindEditorForAsset(BaseMesh, false))
938   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(BaseMesh)
939   Записывает в bMeshIsEdited значение true
943 Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
945   Объявляет — USkeletalMeshComponent* SkelComp = *It;
946   Если (SkelComp->GetSkeletalMeshAsset() == BaseMesh)
948     Вызывает UpdateContext.AssociatedComponents.Add(SkelComp)
952 Вызывает FLODUtilities::RemoveLODs(UpdateContext, ToRemoveLODs)
954 Если (bMeshIsEdited)
956   Вызывает AssetEditorSubsystem->OpenEditorForAsset(BaseMesh)
959 Объявляет — int32 FinalLODNumber = BaseMesh->GetLODNum();
960 Возвращает (OriginalLODNumber - FinalLODNumber == ToRemoveLODs.Num())
```

<a id="sym-1100907"></a>

## USkeletalMeshEditorSubsystem::StripLODGeometry

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 963 · function

```
bool USkeletalMeshEditorSubsystem::StripLODGeometry(USkeletalMesh * SkeletalMesh,const int32 LODIndex,UTexture2D * TextureMask,const float Threshold)
```

Возвращает результат FLODUtilities::StripLODGeometry с аргументами SkeletalMesh, LODIndex, TextureMask, Threshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–966

```
965 Возвращает FLODUtilities::StripLODGeometry(SkeletalMesh, LODIndex, TextureMask, Threshold)
```

<a id="sym-1100908"></a>

## USkeletalMeshEditorSubsystem::ReimportAllCustomLODs

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 968 · function

```
bool USkeletalMeshEditorSubsystem::ReimportAllCustomLODs(USkeletalMesh * SkeletalMesh)
```

AST · строки 968–1006

```
970 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
972 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
974   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ReimportAllCustomLODs: Cannot import or re-import when editor PIE is active.")
975   Возвращает false
978 Если (SkeletalMesh == nullptr)
980   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ReimportAllCustomLODs: The SkeletalMesh is null.")
981   Возвращает false
984 Объявляет — bool bResult = true;
985 Объявляет — int32 LODNumber = SkeletalMesh->GetLODNum();
987 Цикл — for (int32 LODIndex = 1; LODIndex < LODNumber; ++LODIndex)
990   Если (SkeletalMesh->GetLODInfo(LODIndex)->bImportWithBaseMesh)
992     Переходит к следующей итерации — continue;
994   Если (SkeletalMesh->GetLODInfo(LODIndex)->bHasBeenSimplified)
996     Переходит к следующей итерации — continue;
999   Если (ImportLOD(SkeletalMesh, LODIndex, SkeletalMesh->GetLODInfo(LODIndex)->SourceImportFilename) != LODIndex)
1001     Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SkeletalMesh ReimportAllCustomLODs: Cannot re-import LOD %d.", LODIndex)
1002     Записывает в bResult значение false
1005 Возвращает bResult
```

<a id="sym-1100909"></a>

## USkeletalMeshEditorSubsystem::GetLodBuildSettings

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1008 · function

```
void USkeletalMeshEditorSubsystem::GetLodBuildSettings(const USkeletalMesh * SkeletalMesh,const int32 LodIndex,FSkeletalMeshBuildSettings & OutBuildOptions)
```

AST · строки 1008–1036

```
1010 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1012 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1014   Завершает вызов без значения
1017 Если (SkeletalMesh == nullptr)
1019   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetLodReductionSettings: The SkeletalMesh is null.")
1020   Завершает вызов без значения
1024 Если (LodIndex < 0 || SkeletalMesh->GetLODNum() <= LodIndex)
1026   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetLodReductionSettings: Invalid LOD index.")
1027   Завершает вызов без значения
1030 Объявляет — const FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LodIndex);
1032 Вызывает check(LODInfo)
1035 Записывает в OutBuildOptions значение LODInfo->BuildSettings
```

<a id="sym-1100910"></a>

## USkeletalMeshEditorSubsystem::SetLodBuildSettings

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1038 · function

```
void USkeletalMeshEditorSubsystem::SetLodBuildSettings(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const FSkeletalMeshBuildSettings & BuildOptions)
```

AST · строки 1038–1086

```
1040 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1042 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1044   Завершает вызов без значения
1047 Если (SkeletalMesh == nullptr)
1049   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetLodReductionSettings: The SkeletalMesh is null.")
1050   Завершает вызов без значения
1054 Если (LodIndex < 0 || SkeletalMesh->GetLODNum() <= LodIndex)
1056   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "GetLodReductionSettings: Invalid LOD index.")
1057   Завершает вызов без значения
1060 Объявляет — FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LodIndex);
1062 Вызывает check(LODInfo)
1065 Объявляет — bool bSkeletalMeshIsEdited = false;
1066 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1067 Если (AssetEditorSubsystem->FindEditorForAsset(SkeletalMesh, false))
1069   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(SkeletalMesh)
1070   Записывает в bSkeletalMeshIsEdited значение true
1075 Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(SkeletalMesh);
1076 Вызывает SkeletalMesh->Modify()
1079 Записывает в LODInfo->BuildSettings значение BuildOptions
1082 Если (bSkeletalMeshIsEdited)
1084   Вызывает AssetEditorSubsystem->OpenEditorForAsset(SkeletalMesh)
```

<a id="sym-1100911"></a>

## USkeletalMeshEditorSubsystem::CreatePhysicsAsset

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1088 · function

```
UPhysicsAsset * USkeletalMeshEditorSubsystem::CreatePhysicsAsset(USkeletalMesh * SkeletalMesh,bool bSetToMesh,int32 LodIndex)
```

AST · строки 1088–1141

```
1090 Если (!SkeletalMesh)
1092   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "CreatePhysicsAsset failed: The SkeletalMesh is null.")
1093   Возвращает nullptr
1096 Объявляет — FString ObjectName = FString::Printf(TEXT("%s_PhysicsAsset"), *SkeletalMesh->GetName());
1097 Объявляет — FString PackageName = SkeletalMesh->GetOutermost()->GetName();
1099 Объявляет — FString ParentPath = FString::Printf(TEXT("%s/%s"), *FPackageName::GetLongPackagePath(*PackageName), *ObjectName);
1100 Объявляет — UObject* Package = CreatePackage(*ParentPath);
1103 Объявляет — UObject* Object = LoadObject<UObject>(Package, *ObjectName, nullptr, LOAD_NoWarn | LOAD_Quiet, nullptr);
1106 Если ((Object != nullptr) && (Object->GetClass() != UPhysicsAsset::StaticClass()))
1108   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "CreatePhysicsAsset failed: An object that is not a Physics Asset already exists with the name %ls.", *ObjectName)
1109   Возвращает nullptr
1112 Если (Object == nullptr)
1114   Записывает в Object значение NewObject<UPhysicsAsset>(Package, *ObjectName, RF_Public | RF_Standalone)
1116   Вызывает FAssetRegistryModule::AssetCreated(Object)
1119 Объявляет — UPhysicsAsset* NewPhysicsAsset = Cast<UPhysicsAsset>(Object);
1120 Если (NewPhysicsAsset)
1122   Вызывает NewPhysicsAsset->MarkPackageDirty()
1124   Объявляет — FPhysAssetCreateParams NewBodyData;
1125   Записывает в NewBodyData.LodIndex значение LodIndex
1126   Объявляет — FText CreationErrorMessage;
1127   Объявляет — bool bSuccess = FPhysicsAssetUtils::CreateFromSkeletalMesh(NewPhysicsAsset, SkeletalMesh, NewBodyData, CreationErrorMessage, bSetToMesh);
1128   Если (!bSuccess)
1130     Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "CreatePhysicsAsset failed: Couldn't create PhysicsAsset for the SkeletalMesh.")
1131     Вызывает ObjectTools::DeleteObjects({ NewPhysicsAsset }, false)
1132     Возвращает nullptr
1134   Иначе
1136     Вызывает RefreshSkelMeshOnPhysicsAssetChange(SkeletalMesh)
1140 Возвращает NewPhysicsAsset
```

<a id="sym-1100912"></a>

## USkeletalMeshEditorSubsystem::IsPhysicsAssetCompatible

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1143 · function

```
bool USkeletalMeshEditorSubsystem::IsPhysicsAssetCompatible(USkeletalMesh * TargetMesh,UPhysicsAsset * PhysicsAsset)
```

AST · строки 1143–1205

```
1145 Если (!TargetMesh)
1147   Возвращает false
1151 Если (PhysicsAsset)
1153   Объявляет — const FReferenceSkeleton& RefSkel = TargetMesh->GetRefSkeleton();
1156   Перебор — for (USkeletalBodySetup* Setup : PhysicsAsset->SkeletalBodySetups)
1158     Если (RefSkel.FindBoneIndex(Setup->BoneName) == INDEX_NONE)
1160       Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "IsPhysicsAssetCompatible failed: bone %ls is not present for skeletal mesh %ls", *Setup->BoneName.ToString(), *TargetMesh->GetName())
1166       Возвращает false
1171   Перебор — for (UPhysicsConstraintTemplate* Constraint : PhysicsAsset->ConstraintSetup)
1173     Объявляет — int32 ConstraintBoneIndices[2] = { RefSkel.FindBoneIndex(Constraint->DefaultInstance.ConstraintBone1), RefSkel.FindBoneIndex(Constraint->DefaultInstance.ConstraintBone2) };
1180     Если (ConstraintBoneIndices[0] == INDEX_NONE)
1182       Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "IsPhysicsAssetCompatible failed: bone %ls is not present for skeletal mesh %ls", *Constraint->DefaultInstance.ConstraintBone1.ToString(), *TargetMesh->GetName())
1188       Возвращает false
1191     Если (ConstraintBoneIndices[1] == INDEX_NONE)
1193       Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "IsPhysicsAssetCompatible failed: bone %ls is not present for skeletal mesh %ls", *Constraint->DefaultInstance.ConstraintBone2.ToString(), *TargetMesh->GetName())
1199       Возвращает false
1204 Возвращает true
```

<a id="sym-1100913"></a>

## USkeletalMeshEditorSubsystem::AssignPhysicsAsset

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1207 · function

```
bool USkeletalMeshEditorSubsystem::AssignPhysicsAsset(USkeletalMesh * TargetMesh,UPhysicsAsset * PhysicsAsset)
```

AST · строки 1207–1224

```
1209 Если (!IsPhysicsAssetCompatible(TargetMesh, PhysicsAsset))
1211   Возвращает false
1215 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSkeletalMeshPhysicsAsset", "Set skeletal mesh physics asset"));
1216 Вызывает TargetMesh->Modify()
1217 Вызывает TargetMesh->SetPhysicsAsset(PhysicsAsset)
1221 Вызывает RefreshSkelMeshOnPhysicsAssetChange(TargetMesh)
1223 Возвращает true
```

<a id="sym-1100914"></a>

## USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1226 · function

```
bool USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine(USkeletalMesh * SkeletalMesh,const TArray<FString> & OptionalNames)
```

AST · строки 1226–1289

```
1228 Объявляет — TArray<FString> MorphTargetNames = SkeletalMesh->K2_GetAllMorphTargetNames();
1229 Объявляет — TArray<FString> ToSetGeneratedByEngineMorphTargetNames;
1230 Если (OptionalNames.IsEmpty())
1232   Записывает в ToSetGeneratedByEngineMorphTargetNames значение MorphTargetNames
1234 Иначе
1236   Перебор — for (const FString& OptionalMorphTargetName : OptionalNames)
1238     Если (MorphTargetNames.Contains(OptionalMorphTargetName))
1240       Вызывает ToSetGeneratedByEngineMorphTargetNames.Add(OptionalMorphTargetName)
1245 Если (ToSetGeneratedByEngineMorphTargetNames.IsEmpty())
1247   Возвращает false
1249 Объявляет — bool bPreEditChangeCalled = false;
1250 Объявляет — auto DoPreEditChange = [&SkeletalMesh, &bPreEditChangeCalled]() { if (!bPreEditChangeCalled) { bPreEditChangeCalled = true; SkeletalMesh->PreEditChange(nullptr); } };
1258 Объявляет — const int32 LodCount = SkeletalMesh->GetLODNum();
1259 Цикл — for (int32 LodIndex = 0; LodIndex < LodCount; ++LodIndex)
1261   Объявляет — FSkeletalMeshLODInfo* LodInfo = SkeletalMesh->GetLODInfo(LodIndex);
1262   Если (LodInfo)
1264     Перебор — for (const FString& MorphTargetNameStr : ToSetGeneratedByEngineMorphTargetNames)
1266       Объявляет — constexpr bool bGeneratedByEngineTrue = true;
1267       Если (LodInfo->ImportedMorphTargetSourceFilename.Contains(MorphTargetNameStr))
1269         Объявляет — FMorphTargetImportedSourceFileInfo& MorphTargetImportedSourceFileInfo = LodInfo->ImportedMorphTargetSourceFilename.FindChecked(MorphTargetNameStr);
1270         Если (!MorphTargetImportedSourceFileInfo.IsGeneratedByEngine())
1272           Вызывает DoPreEditChange()
1273           Вызывает MorphTargetImportedSourceFileInfo.SetGeneratedByEngine(bGeneratedByEngineTrue)
1276       Иначе
1278         Вызывает DoPreEditChange()
1279         Вызывает LodInfo->ImportedMorphTargetSourceFilename.FindOrAdd(MorphTargetNameStr).SetGeneratedByEngine(bGeneratedByEngineTrue)
1284 Если (bPreEditChangeCalled)
1286   Вызывает SkeletalMesh->PostEditChange()
1288 Возвращает bPreEditChangeCalled
```

<a id="sym-1100915"></a>

## USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine::__anon7b7916e60102

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1251 · function

```
USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine::__anon7b7916e60102()
```

Лямбда AST · строки 1251–1257

```
1250 Захват лямбды — [&SkeletalMesh, &bPreEditChangeCalled]
1252 Если (!bPreEditChangeCalled)
1254   Записывает в bPreEditChangeCalled значение true
1255   Вызывает SkeletalMesh->PreEditChange(nullptr)
```

<a id="sym-1100916"></a>

## USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1291 · function

```
void USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh(const TArray<FString> & OptionalNames,const TArray<FName> & OptionalPaths)
```

AST · строки 1291–1328

```
1293 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1294 Объявляет — TArray<FAssetData> AssetDatas;
1295 Объявляет — FARFilter Filter;
1297 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
1298 Записывает в Filter.bRecursiveClasses значение false
1299 Если (!OptionalPaths.IsEmpty())
1301   Записывает в Filter.bRecursivePaths значение true
1302   Записывает в Filter.PackagePaths значение OptionalPaths
1303   Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
1305 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetDatas)
1307 Объявляет — const int32 AssetCount = AssetDatas.Num();
1308 Объявляет — FText ProgressText = FText::Format(LOCTEXT("SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh_SlowTask", "Iterating {0} skeletalmeshes..."), FText::AsNumber(AssetCount));
1309 Объявляет — FScopedSlowTask Progress(AssetCount, ProgressText);
1310 Вызывает Progress.MakeDialog(true)
1311 Объявляет — int32 ModifiedSkeletalMeshCount = 0;
1312 Перебор — for (const FAssetData& SkeletalMeshAsset : AssetDatas)
1315   Если (Progress.ShouldCancel())
1317     Выходит из ближайшего цикла или switch — break;
1320   Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(SkeletalMeshAsset.GetAsset());
1321   Если (SetMorphTargetsToGeneratedByEngine(SkeletalMesh, OptionalNames))
1323     Операция — ModifiedSkeletalMeshCount++
1324     Записывает в ProgressText значение FText::Format(LOCTEXT("SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh_SlowTask_modified", "Iterating {0} skeletalmeshes... modified count {1}"), FText::AsNumber(AssetCount), FText::AsNumber(ModifiedSkeletalMeshCount))
1326   Вызывает Progress.EnterProgressFrame(1, ProgressText)
```

<a id="sym-1100917"></a>

## USkeletalMeshEditorSubsystem::GetMorphTargetsGeneratedByEngine

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1330 · function

```
void USkeletalMeshEditorSubsystem::GetMorphTargetsGeneratedByEngine(USkeletalMesh * TargetMesh,TArray<FName> & OutNames)
```

AST · строки 1330–1343

```
1332 Объявляет — constexpr int32 LodIndex = 0;
1333 Если (FSkeletalMeshLODInfo* LodInfo = TargetMesh->GetLODInfo(LodIndex))
1335   Перебор — for (const TPair<FString, FMorphTargetImportedSourceFileInfo>& Info : LodInfo->ImportedMorphTargetSourceFilename)
1337     Если (Info.Value.IsGeneratedByEngine())
1339       Вызывает OutNames.Add(*(Info.Key))
```

<a id="sym-1100918"></a>

## USkeletalMeshEditorSubsystem::SetAllowCPUAccess

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1345 · function

```
void USkeletalMeshEditorSubsystem::SetAllowCPUAccess(USkeletalMesh * TargetMesh,bool bAllowCPUAccess)
```

AST · строки 1345–1368

```
1347 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1349 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1351   Завершает вызов без значения
1354 Если (TargetMesh == nullptr)
1356   Вызывает UE_LOGF(LogSkeletalMeshEditorSubsystem, Error, "SetAllowCPUAccess: The SkeletalMesh is null.")
1357   Завершает вызов без значения
1360 Вызывает TargetMesh->Modify()
1362 Цикл — for (int32 i=0; i < TargetMesh->GetLODNum(); ++i)
1364   Записывает в TargetMesh->GetLODInfo(i)->bAllowCPUAccess значение bAllowCPUAccess
1367 Вызывает TargetMesh->PostEditChange()
```

<a id="sym-1100919"></a>

## USkeletalMeshEditorSubsystem::GetSkeletonCurveMetaDataNames

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1370 · function

```
void USkeletalMeshEditorSubsystem::GetSkeletonCurveMetaDataNames(const USkeleton * TargetSkeleton,TArray<FName> & OutNames,ESkelSubSysQueryCurvesMetatdataNamesFilter Filter)
```

AST · строки 1370–1403

```
1372 Если (!TargetSkeleton)
1374   Завершает вызов без значения
1376 Вызывает TargetSkeleton->ForEachCurveMetaData([&OutNames, &Filter](FName CurveName, const FCurveMetaData& CurveMetaData) { switch(Filter) { case ESkelSubSysQueryCurvesMetatdataNamesFilter::All: { OutNames.Add(CurveName); break; } case ESkelSubSysQueryCurvesMetatdataNamesFilter::MorphTargetOnly: { if (CurveMetaData.Type.bMorphtarget) { OutNames.Add(CurveName); } break; } case ESkelSubSysQueryCurvesMetatdataNamesFilter::MaterialOnly: { if (CurveMetaData.Type.bMaterial) { OutNames.Add(CurveName); } break; } } })
```

<a id="sym-1100920"></a>

## USkeletalMeshEditorSubsystem::GetSkeletonCurveMetaDataNames::__anon7b7916e60202

Source/Editor/SkeletalMeshEditor/Private/SkeletalMeshEditorSubsystem.cpp, строка 1377 · function

```
USkeletalMeshEditorSubsystem::GetSkeletonCurveMetaDataNames::__anon7b7916e60202(FName CurveName, const FCurveMetaData& CurveMetaData)
```

Лямбда AST · строки 1377–1402

```
1376 Захват лямбды — [&OutNames, &Filter]
1378 Выбор ветви — switch(Filter)
1380   Ветка ESkelSubSysQueryCurvesMetatdataNamesFilter::All
1382     Вызывает OutNames.Add(CurveName)
1383     Выходит из ближайшего цикла или switch — break;
1385   Ветка ESkelSubSysQueryCurvesMetatdataNamesFilter::MorphTargetOnly
1387     Если (CurveMetaData.Type.bMorphtarget)
1389       Вызывает OutNames.Add(CurveName)
1391     Выходит из ближайшего цикла или switch — break;
1393   Ветка ESkelSubSysQueryCurvesMetatdataNamesFilter::MaterialOnly
1395     Если (CurveMetaData.Type.bMaterial)
1397       Вызывает OutNames.Add(CurveName)
1399     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1100921"></a>

## ISkeletalMeshEditor::GetBinding

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditor.h, строка 14 · prototype

```
TSharedPtr<ISkeletalMeshEditorBinding> ISkeletalMeshEditor::GetBinding()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100922"></a>

## ISkeletalMeshEditor::OnPreSaveAsset

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditor.h, строка 15 · prototype

```
FSimpleMulticastDelegate & ISkeletalMeshEditor::OnPreSaveAsset()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100923"></a>

## ISkeletalMeshEditor::OnPreSaveAssetAs

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditor.h, строка 16 · prototype

```
FSimpleMulticastDelegate & ISkeletalMeshEditor::OnPreSaveAssetAs()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100924"></a>

## ISkeletalMeshEditor::GetResetBoneTransformsCommand

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditor.h, строка 18 · prototype

```
TSharedPtr<FUICommandInfo> ISkeletalMeshEditor::GetResetBoneTransformsCommand()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100925"></a>

## ISkeletalMeshEditor::GetResetAllBonesTransformsCommand

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditor.h, строка 19 · prototype

```
TSharedPtr<FUICommandInfo> ISkeletalMeshEditor::GetResetAllBonesTransformsCommand()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100926"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1100927"></a>

## ISkeletalMeshEditorModule::CreateSkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 18 · prototype

```
TSharedRef<ISkeletalMeshEditor> ISkeletalMeshEditorModule::CreateSkeletalMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,class USkeletalMesh * InSkeletalMesh)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100928"></a>

## ISkeletalMeshEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 21 · prototype

```
ISkeletalMeshEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FSkeletalMeshEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<ISkeletalMeshEditor>)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FSkeletalMeshEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<ISkeletalMeshEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1100929"></a>

## ISkeletalMeshEditorModule::GetAllSkeletalMeshEditorToolbarExtenders

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 22 · prototype

```
TArray<FSkeletalMeshEditorToolbarExtender> & ISkeletalMeshEditorModule::GetAllSkeletalMeshEditorToolbarExtenders()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100930"></a>

## ISkeletalMeshEditorModule::DECLARE_DELEGATE_OneParam

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 25 · prototype

```
ISkeletalMeshEditorModule::DECLARE_DELEGATE_OneParam(FOnSkeletalMeshEditorInitialized,TWeakPtr<ISkeletalMeshEditor>)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSkeletalMeshEditorInitialized,TWeakPtr<ISkeletalMeshEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1100931"></a>

## ISkeletalMeshEditorModule::GetPostEditorInitDelegates

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 26 · prototype

```
TArray<FOnSkeletalMeshEditorInitialized> & ISkeletalMeshEditorModule::GetPostEditorInitDelegates()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100932"></a>

## ISkeletalMeshEditorModule::DECLARE_EVENT_OneParam

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 29 · prototype

```
ISkeletalMeshEditorModule::DECLARE_EVENT_OneParam(FExampleCharacterFXEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 29–29

```
Объявляет событие. Аргументы объявления — (FExampleCharacterFXEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1100933"></a>

## ISkeletalMeshEditorModule::OnRegisterLayoutExtensions

Source/Editor/SkeletalMeshEditor/Public/ISkeletalMeshEditorModule.h, строка 30 · prototype

```
FOnRegisterLayoutExtensions & ISkeletalMeshEditorModule::OnRegisterLayoutExtensions()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1100934"></a>

## FSkeletalMeshClothingSystemUtilities::AssignClothingToSection

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshClothingSystemUtilities.h, строка 17 · prototype

```
UE_API bool FSkeletalMeshClothingSystemUtilities::AssignClothingToSection(USkeletalMesh * SkeletalMesh,UClothingAssetBase * ClothingAsset,int32 SkeletalMeshLodIndex,int32 SkeletalMeshSection,int32 ClothingLodIndex,FString * ErrorMessage)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100656)

Комментарий исходника

```
Assign a clothing asset to a skeletal mesh section. Returns success.
```

<a id="sym-1100935"></a>

## FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshClothingSystemUtilities.h, строка 20 · prototype

```
UE_API bool FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection(USkeletalMesh * SkeletalMesh,int32 SkeletalMeshLodIndex,int32 SkeletalMeshSection,FString * ErrorMessage)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100658)

Комментарий исходника

```
Remove the clothing from a skeletal mesh section. Returns success.
```

<a id="sym-1100936"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshEditorSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1100937"></a>

## USkeletalMeshEditorSubsystem::USkeletalMeshEditorSubsystem

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 44 · prototype

```
UE_API USkeletalMeshEditorSubsystem::USkeletalMeshEditorSubsystem()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100883)

<a id="sym-1100938"></a>

## USkeletalMeshEditorSubsystem::RegenerateLOD

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 57 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::RegenerateLOD(USkeletalMesh * SkeletalMesh,int32 NewLODCount=0,bool bRegenerateEvenIfImported=false,bool bGenerateBaseLOD=false)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100884)

Комментарий исходника

```
Regenerate LODs of the mesh

@param SkeletalMesh	The mesh that will regenerate LOD
@param NewLODCount	Set valid value (>0) if you want to change LOD count.
					Otherwise, it will use the current LOD and regenerate
@param bRegenerateEvenIfImported	If this is true, it only regenerate even if this LOD was imported before
								If false, it will regenerate for only previously auto generated ones
@param bGenerateBaseLOD If this is true and there is some reduction data, the base LOD will be reduce according to the settings
@return	true if succeed. If mesh reduction is not available this will return false.
```

<a id="sym-1100939"></a>

## USkeletalMeshEditorSubsystem::GetNumVerts

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 66 · prototype

```
UE_API int32 USkeletalMeshEditorSubsystem::GetNumVerts(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100885)

Комментарий исходника

```
Get number of mesh vertices for an LOD of a Skeletal Mesh

@param SkeletalMesh		Mesh to get number of vertices from.
@param LODIndex			Index of the mesh LOD.
@return Number of vertices. Returns 0 if invalid mesh or LOD index.
```

<a id="sym-1100940"></a>

## USkeletalMeshEditorSubsystem::GetNumSections

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 75 · prototype

```
UE_API int32 USkeletalMeshEditorSubsystem::GetNumSections(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100886)

Комментарий исходника

```
Get number of sections for a LOD of a Skeletal Mesh

@param SkeletalMesh		Mesh to get number of vertices from.
@param LODIndex			Index of the mesh LOD.
@return Number of sections. Returns INDEX_NONE if invalid mesh or LOD index.
```

<a id="sym-1100941"></a>

## USkeletalMeshEditorSubsystem::GetSectionRecomputeTangent

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 86 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::GetSectionRecomputeTangent(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,bool & bOutRecomputeTangent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100887)

Комментарий исходника

```
Get bRecomputeTangent from a section of a LOD of a Skeletal Mesh

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param bOutRecomputeTangent	The function will set the bRecomputeTangent used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100942"></a>

## USkeletalMeshEditorSubsystem::SetSectionRecomputeTangent

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 97 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetSectionRecomputeTangent(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const bool bRecomputeTangent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100888)

Комментарий исходника

```
Set bRecomputeTangent for a section of a LOD of a Skeletal Mesh.

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param bRecomputeTangent	The function will set the bRecomputeTangent used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100943"></a>

## USkeletalMeshEditorSubsystem::GetSectionRecomputeTangentsVertexMaskChannel

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 108 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::GetSectionRecomputeTangentsVertexMaskChannel(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,uint8 & OutRecomputeTangentsVertexMaskChannel)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100889)

Комментарий исходника

```
Get RecomputeTangentsVertexMaskChannel from a section of a LOD of a Skeletal Mesh

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param OutRecomputeTangentsVertexMaskChannel	The function will set the RecomputeTangentsVertexMaskChannel used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100944"></a>

## USkeletalMeshEditorSubsystem::SetSectionRecomputeTangentsVertexMaskChannel

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 119 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetSectionRecomputeTangentsVertexMaskChannel(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const uint8 RecomputeTangentsVertexMaskChannel)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100890)

Комментарий исходника

```
Set RecomputeTangentsVertexMaskChannel for a section of a LOD of a Skeletal Mesh.

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param RecomputeTangentsVertexMaskChannel	The function will set the RecomputeTangentsVertexMaskChannel used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100945"></a>

## USkeletalMeshEditorSubsystem::GetSectionCastShadow

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 130 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::GetSectionCastShadow(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,bool & bOutCastShadow)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100891)

Комментарий исходника

```
Get bCastShadow from a section of a LOD of a Skeletal Mesh

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param bOutCastShadow	The function will set the bCastShadow used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100946"></a>

## USkeletalMeshEditorSubsystem::SetSectionCastShadow

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 141 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetSectionCastShadow(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const bool bCastShadow)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100892)

Комментарий исходника

```
Set bCastShadow for a section of a LOD of a Skeletal Mesh.

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param bCastShadow	The function will set the bCastShadow used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100947"></a>

## USkeletalMeshEditorSubsystem::GetSectionVisibleInRayTracing

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 152 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::GetSectionVisibleInRayTracing(const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,bool & bOutVisibleInRayTracing)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100893)

Комментарий исходника

```
Get bVisibleInRayTracing from a section of a LOD of a Skeletal Mesh

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param bOutVisibleInRayTracing	The function will set the bVisibleInRayTracing used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100948"></a>

## USkeletalMeshEditorSubsystem::SetSectionVisibleInRayTracing

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 163 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetSectionVisibleInRayTracing(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const int32 SectionIndex,const bool bVisibleInRayTracing)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100894)

Комментарий исходника

```
Set bVisibleInRayTracing for a section of a LOD of a Skeletal Mesh.

@param SkeletalMesh			Mesh to get number of vertices from.
@param LodIndex				Index of the mesh LOD.
@param SectionIndex			Index of the LOD section.
@param bVisibleInRayTracing	The function will set the bVisibleInRayTracing used by the section
@return false if invalid mesh or LOD index or section index.
```

<a id="sym-1100949"></a>

## USkeletalMeshEditorSubsystem::GetMaterialSlotOverlayMaterial

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 172 · prototype

```
UE_API UMaterialInterface * USkeletalMeshEditorSubsystem::GetMaterialSlotOverlayMaterial(const USkeletalMesh * SkeletalMesh,const int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100895)

Комментарий исходника

```
Get the overlay material for a material slot in a Skeletal Mesh.

@param SkeletalMesh			Mesh to get material overlay from.
@param SlotIndex				Index of the skeletal mesh material slot.
@return the material interface or null if there is no overlay material.
```

<a id="sym-1100950"></a>

## USkeletalMeshEditorSubsystem::SetMaterialSlotOverlayMaterial

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 182 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetMaterialSlotOverlayMaterial(USkeletalMesh * SkeletalMesh,const int32 SlotIndex,UMaterialInterface * NewSectionOverlayMaterial)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100896)

Комментарий исходника

```
Set the overlay material for a material slot in a Skeletal Mesh.

@param SkeletalMesh			Mesh to set material overlay to.
@param SlotIndex				Index of the skeletal mesh material slot.
@param NewSectionOverlayMaterial	The function will set the OverlayMaterial used by the slot
@return false if invalid mesh or material slot index is invalid.
```

<a id="sym-1100951"></a>

## USkeletalMeshEditorSubsystem::GetSkeletalMeshOverlayMaterial

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 190 · prototype

```
UE_API UMaterialInterface * USkeletalMeshEditorSubsystem::GetSkeletalMeshOverlayMaterial(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100897)

Комментарий исходника

```
Get the overlay material for a Skeletal Mesh.

@param SkeletalMesh			Mesh to get the material overlay from.
@return the material interface or null if there is no material.
```

<a id="sym-1100952"></a>

## USkeletalMeshEditorSubsystem::SetSkeletalMeshOverlayMaterial

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 199 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetSkeletalMeshOverlayMaterial(USkeletalMesh * SkeletalMesh,UMaterialInterface * NewOverlayMaterial)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100898)

Комментарий исходника

```
Set the overlay material for a Skeletal Mesh.

@param SkeletalMesh					Mesh to set material overlay to.
@param NewOverlayMaterial		the OverlayMaterial we set for the skeletal mesh
@return false if invalid mesh.
```

<a id="sym-1100953"></a>

## USkeletalMeshEditorSubsystem::GetLODMaterialSlot

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 209 · prototype

```
UE_API int32 USkeletalMeshEditorSubsystem::GetLODMaterialSlot(USkeletalMesh * SkeletalMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100899)

Комментарий исходника

```
Gets the material slot used for a specific LOD section.
@param	SkeletalMesh		SkeletalMesh to get the material index from.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
@return  MaterialSlotIndex	Index of the material slot used by the section or INDEX_NONE in case of error.
```

<a id="sym-1100954"></a>

## USkeletalMeshEditorSubsystem::RenameSocket

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 218 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::RenameSocket(USkeletalMesh * SkeletalMesh,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100900)

Комментарий исходника

```
Rename a socket within a skeleton
@param SkeletalMesh	The mesh inside which we are renaming a socket
@param OldName       The old name of the socket
@param NewName		The new name of the socket
@return true if the renaming succeeded.
```

<a id="sym-1100955"></a>

## USkeletalMeshEditorSubsystem::RemoveSocket

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 226 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::RemoveSocket(USkeletalMesh * SkeletalMesh,FName SocketName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100901)

Комментарий исходника

```
Remove a socket from a skeletal mesh
@param SkeletalMesh	The mesh from which we are removing a socket
@param SocketName    The name of the socket to remove
@return true if the removal succeeded.
```

<a id="sym-1100956"></a>

## USkeletalMeshEditorSubsystem::GetBoneParent

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 234 · prototype

```
UE_API FName USkeletalMeshEditorSubsystem::GetBoneParent(const USkeletalMesh * SkeletalMesh,FName BoneName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100902)

Комментарий исходника

```
Get the parent bone name of a bone in a skeletal mesh.
@param SkeletalMesh  The mesh to query.
@param BoneName      The name of the bone to query.
@return The name of the parent bone, or NAME_None if the bone is the root or does not exist.
```

<a id="sym-1100957"></a>

## USkeletalMeshEditorSubsystem::GetBoneChildren

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 242 · prototype

```
UE_API TArray<FName> USkeletalMeshEditorSubsystem::GetBoneChildren(const USkeletalMesh * SkeletalMesh,FName BoneName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100903)

Комментарий исходника

```
Get the direct children of a bone in a skeletal mesh.
@param SkeletalMesh  The mesh to query.
@param BoneName      The name of the bone to query.
@return An array of bone names that are direct children of the given bone.
```

<a id="sym-1100958"></a>

## USkeletalMeshEditorSubsystem::GetLODCount

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 252 · prototype

```
UE_API int32 USkeletalMeshEditorSubsystem::GetLODCount(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100904)

Комментарий исходника

```
Retrieve the number of LOD contain in the specified skeletal mesh.

@param SkeletalMesh: The static mesh we import or re-import a LOD.

@return The LOD number.
```

<a id="sym-1100959"></a>

## USkeletalMeshEditorSubsystem::ImportLOD

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 264 · prototype

```
UE_API int32 USkeletalMeshEditorSubsystem::ImportLOD(USkeletalMesh * BaseMesh,const int32 LODIndex,const FString & SourceFilename)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100905)

Комментарий исходника

```
Import or re-import a LOD into the specified base mesh. If the LOD do not exist it will import it and add it to the base static mesh. If the LOD already exist it will re-import the specified LOD.

@param BaseSkeletalMesh: The static mesh we import or re-import a LOD.
@param LODIndex: The index of the LOD to import or re-import. Valid value should be between 0 and the base skeletal mesh LOD number. Invalid value will return INDEX_NONE
@param SourceFilename: The fbx source filename. If we are re-importing an existing LOD, it can be empty in this case it will use the last import file. Otherwise it must be an existing fbx file.

@return The index of the LOD that was imported or re-imported. Will return INDEX_NONE if anything goes bad.
```

<a id="sym-1100960"></a>

## USkeletalMeshEditorSubsystem::RemoveLODs

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 275 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::RemoveLODs(USkeletalMesh * BaseMesh,const TArray<int32> ToRemoveLODs)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100906)

Комментарий исходника

```
Remove all the specified LODs. This function will remove all the valid LODs in the list.
Valid LOD is any LOD greater then 0 that exist in the skeletalmesh. We cannot remove the base LOD 0.

@param SkeletalMesh	The mesh inside which we are renaming a socket
@param ToRemoveLODs	The LODs we need to remove
@return true if the successfully remove all the LODs. False otherwise, but evedn if it return false it
will have removed all valid LODs.
```

<a id="sym-1100961"></a>

## USkeletalMeshEditorSubsystem::StripLODGeometry

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 287 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::StripLODGeometry(USkeletalMesh * SkeletalMesh,const int32 LODIndex,UTexture2D * TextureMask,const float Threshold)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100907)

Комментарий исходника

```
This function will strip all triangle in the specified LOD that don't have any UV area pointing on a black pixel in the TextureMask.
We use the UVChannel 0 to find the pixels in the texture.

@Param SkeletalMesh: The skeletalmesh we want to optimize
@Param LODIndex: The LOD we want to optimize
@Param TextureMask: The texture containing the stripping mask. non black pixel strip triangle, black pixel keep them.
@Param Threshold: The threshold we want when comparing the texture value with zero.
```

<a id="sym-1100962"></a>

## USkeletalMeshEditorSubsystem::ReimportAllCustomLODs

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 297 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::ReimportAllCustomLODs(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100908)

Комментарий исходника

```
Re-import the specified skeletal mesh and all the custom LODs.

@param SkeletalMesh: is the skeletal mesh we import or re-import a LOD.

@return true if re-import works, false otherwise see log for explanation.
```

<a id="sym-1100963"></a>

## USkeletalMeshEditorSubsystem::GetLodBuildSettings

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 306 · prototype

```
UE_API void USkeletalMeshEditorSubsystem::GetLodBuildSettings(const USkeletalMesh * SkeletalMesh,const int32 LodIndex,FSkeletalMeshBuildSettings & OutBuildOptions)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100909)

Комментарий исходника

```
Copy the build options with the specified LOD build settings.
@param SkeletalMesh - Mesh to process.
@param LodIndex - The LOD we get the reduction settings.
@param OutBuildOptions - The build settings where we copy the build options.
```

<a id="sym-1100964"></a>

## USkeletalMeshEditorSubsystem::SetLodBuildSettings

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 315 · prototype

```
UE_API void USkeletalMeshEditorSubsystem::SetLodBuildSettings(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const FSkeletalMeshBuildSettings & BuildOptions)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100910)

Комментарий исходника

```
Set the LOD build options for the specified LOD index.
@param SkeletalMesh - Mesh to process.
@param LodIndex - The LOD we will apply the build settings.
@param BuildOptions - The build settings we want to apply to the LOD.
```

<a id="sym-1100965"></a>

## USkeletalMeshEditorSubsystem::CreatePhysicsAsset

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 325 · prototype

```
UE_API UPhysicsAsset * USkeletalMeshEditorSubsystem::CreatePhysicsAsset(USkeletalMesh * SkeletalMesh,bool bSetToMesh=true,int32 LodIndex=0)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100911)

Комментарий исходника

```
This function creates a PhysicsAsset for the given SkeletalMesh with the same settings as if it were created through FBX import

@Param SkeletalMesh: The SkeletalMesh we want to create the PhysicsAsset for
@Param bSetToMesh: If true the created physics asset will be used by the skeletal mesh.
@Param LodIndex: Use the specified LOD to create the physics asset.
```

<a id="sym-1100966"></a>

## USkeletalMeshEditorSubsystem::IsPhysicsAssetCompatible

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 336 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::IsPhysicsAssetCompatible(USkeletalMesh * TargetMesh,UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100912)

Комментарий исходника

```
Checks whether a physics asset is compatible with the given SkeletalMesh

@param TargetMesh The mesh to test for compatibility
@param PhysicsAsset The PhysicsAsset to test for compatibility

@return Whether the physics asset is compatible with the target SkeletalMesh
```

<a id="sym-1100967"></a>

## USkeletalMeshEditorSubsystem::AssignPhysicsAsset

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 349 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::AssignPhysicsAsset(USkeletalMesh * TargetMesh,UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100913)

Комментарий исходника

```
Assigns a PhysicsAsset to the given SkeletalMesh if it is compatible. Passing
nullptr / None as the physics asset will always succeed and will clear the
physics asset assignment for the target SkeletalMesh

@param TargetMesh The mesh to attempt to assign the PhysicsAsset to
@param PhysicsAsset The physics asset to assign to the provided mesh (or nullptr/None)

@return Whether the physics asset was successfully assigned to the mesh
```

<a id="sym-1100968"></a>

## USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 359 · prototype

```
UE_API bool USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine(USkeletalMesh * TargetMesh,const TArray<FString> & OptionalNames)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100914)

Комментарий исходника

```
Set morph targets has generated by engine.

@param TargetMesh The mesh to convert morph targets to generated by engine.
@param OptionalNames The names of morph targets to convert. If the array is empty all morph will be converted.
@return Return true if the target mesh was modified, false otherwise.
```

<a id="sym-1100969"></a>

## USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 368 · prototype

```
UE_API void USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh(const TArray<FString> & OptionalNames,const TArray<FName> & OptionalPaths)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100916)

Комментарий исходника

```
Set morph targets has generated by engine for all skeletalmesh in the content.

@param OptionalNames The names of morph targets to convert. If the array is empty all morph will be converted.
@param OptionalPaths The paths list use to filter the research of the skeletal meshes. If the array is empty we will find all skeletal meshes.
```

<a id="sym-1100970"></a>

## USkeletalMeshEditorSubsystem::GetMorphTargetsGeneratedByEngine

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 377 · prototype

```
UE_API void USkeletalMeshEditorSubsystem::GetMorphTargetsGeneratedByEngine(USkeletalMesh * TargetMesh,TArray<FName> & OutNames)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100917)

Комментарий исходника

```
Get morph targets marked as generated by engine.

@param TargetMesh The mesh to get morph targets.
@param OutNames - Receive the names of morph targets marked as generated by engine
```

<a id="sym-1100971"></a>

## USkeletalMeshEditorSubsystem::SetAllowCPUAccess

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 381 · prototype

```
UE_API void USkeletalMeshEditorSubsystem::SetAllowCPUAccess(USkeletalMesh * TargetMesh,bool bAllowCPUAccess)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100918)

Комментарий исходника

```
Sets Skeletal Mesh Flag bAllowCPUAccess on all LOD levels.
```

<a id="sym-1100972"></a>

## USkeletalMeshEditorSubsystem::GetSkeletonCurveMetaDataNames

Source/Editor/SkeletalMeshEditor/Public/SkeletalMeshEditorSubsystem.h, строка 390 · prototype

```
UE_API void USkeletalMeshEditorSubsystem::GetSkeletonCurveMetaDataNames(const USkeleton * TargetSkeleton,TArray<FName> & OutNames,ESkelSubSysQueryCurvesMetatdataNamesFilter Filter)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100919)

Комментарий исходника

```
Retrieve all curve metadata name from the skeleton.

@param TargetSkeleton The skeleton we query the data from.
@param OutNames - Receive all the name of the curves that has metadata in the skeleton.
```

<a id="sym-1100973"></a>

## UBoneProxy::UBoneProxy

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 17 · function

```
UBoneProxy::UBoneProxy()
```

AST · строки 17–28

```
18 Инициализирует — : bLocalLocation(true) , bLocalRotation(true) , bLocalScale(true) , PreviousLocation(FVector::ZeroVector) , PreviousRotation(FRotator::ZeroRotator) , PreviousScale(FVector::ZeroVector) , bManipulating(false) , bIsTickable(false) , bIsTransformEditable(true)
27 Пустое тело функции.
```

<a id="sym-1100974"></a>

## GetWorldSpaceBoneTransform

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 30 · function

```
FTransform GetWorldSpaceBoneTransform(const FReferenceSkeleton & ReferenceSkeleton,const int32 BoneIndex)
```

AST · строки 30–50

```
32 Объявляет — const TArray<FTransform>& BonePoses = ReferenceSkeleton.GetRefBonePose();
34 Если (BonePoses.IsValidIndex(BoneIndex))
36   Объявляет — FTransform WorldSpacePose = BonePoses[BoneIndex];
38   Объявляет — int32 ParentIndex = ReferenceSkeleton.GetParentIndex(BoneIndex);
40   Цикл с условием — while(ParentIndex != INDEX_NONE)
42     Записывает в WorldSpacePose значение WorldSpacePose * BonePoses[ParentIndex]
43     Записывает в ParentIndex значение ReferenceSkeleton.GetParentIndex(ParentIndex)
46   Возвращает WorldSpacePose
49 Возвращает FTransform::Identity
```

<a id="sym-1100975"></a>

## UBoneProxy::Tick

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 52 · function

```
void UBoneProxy::Tick(float DeltaTime)
```

AST · строки 52–161

```
54 Если (!bManipulating)
56   Если (UDebugSkelMeshComponent* Component = SkelMeshComponent.Get())
58     Если (Component->GetSkeletalMeshAsset() && Component->GetSkeletalMeshAsset()->IsCompiling())
61       Завершает вызов без значения
64     Если (Component->GetSkeletalMeshAsset())
66       Объявляет — TArray<FTransform> LocalBoneTransforms = Component->GetBoneSpaceTransforms();
68       Объявляет — const int32 BoneIndex = Component->GetBoneIndex(BoneName);
69       Если (LocalBoneTransforms.IsValidIndex(BoneIndex))
71         Объявляет — const FTransform& LocalTransform = LocalBoneTransforms[BoneIndex];
72         Объявляет — const FTransform BoneTransform = Component->GetBoneTransform(BoneIndex);
74         Если (bLocalLocation)
76           Записывает в Location значение LocalTransform.GetLocation()
78         Иначе
80           Записывает в Location значение BoneTransform.GetLocation()
83         Если (bLocalRotation)
85           Записывает в Rotation значение LocalTransform.GetRotation().Rotator()
87         Иначе
89           Записывает в Rotation значение BoneTransform.GetRotation().Rotator()
92         Если (bLocalScale)
94           Записывает в Scale значение LocalTransform.GetScale3D()
96         Иначе
98           Записывает в Scale значение BoneTransform.GetScale3D()
101         Объявляет — const FTransform ReferenceTransform = Component->GetSkeletalMeshAsset()->GetRefSkeleton().GetRefBonePose()[BoneIndex];
102         Записывает в ReferenceLocation значение ReferenceTransform.GetLocation()
103         Записывает в ReferenceRotation значение ReferenceTransform.GetRotation().Rotator()
104         Записывает в ReferenceScale значение ReferenceTransform.GetScale3D()
111       Объявляет — const FTransform MeshRelativeTransform = Component->GetRelativeTransform();
112       Записывает в MeshLocation значение MeshRelativeTransform.GetLocation()
113       Записывает в MeshRotation значение MeshRelativeTransform.GetRotation().Rotator()
114       Записывает в MeshScale значение MeshRelativeTransform.GetScale3D()
116     Иначе
116       Если (const TSharedPtr<IPersonaPreviewScene> PreviewScene = WeakPreviewScene.Pin())
118         Если (USkeleton* Skeleton = PreviewScene->GetPersonaToolkit()->GetSkeleton())
120           Объявляет — const int32 BoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(BoneName);
121           Если (BoneIndex != INDEX_NONE)
123             Объявляет — const FTransform& ReferenceTransform = Skeleton->GetReferenceSkeleton().GetRefBonePose()[BoneIndex];
124             Объявляет — const FTransform WorldReferenceTransform = GetWorldSpaceBoneTransform(Skeleton->GetReferenceSkeleton(), BoneIndex);
126             Если (bLocalLocation)
128               Записывает в Location значение ReferenceTransform.GetLocation()
130             Иначе
132               Записывает в Location значение WorldReferenceTransform.GetLocation()
135             Если (bLocalRotation)
137               Записывает в Rotation значение ReferenceTransform.GetRotation().Rotator()
139             Иначе
141               Записывает в Rotation значение WorldReferenceTransform.GetRotation().Rotator()
144             Если (bLocalScale)
146               Записывает в Scale значение ReferenceTransform.GetScale3D()
148             Иначе
150               Записывает в Scale значение WorldReferenceTransform.GetScale3D()
153             Записывает в ReferenceLocation значение ReferenceTransform.GetLocation()
154             Записывает в ReferenceRotation значение ReferenceTransform.GetRotation().Rotator()
155             Записывает в ReferenceScale значение ReferenceTransform.GetScale3D()
```

<a id="sym-1100976"></a>

## UBoneProxy::IsTickable

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 163 · function

```
bool UBoneProxy::IsTickable() const
```

AST · строки 163–166

```
165 Возвращает bIsTickable
```

<a id="sym-1100977"></a>

## UBoneProxy::GetStatId

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 168 · function

```
TStatId UBoneProxy::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UBoneProxy, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UBoneProxy, STATGROUP_Tickables)
```

<a id="sym-1100978"></a>

## UBoneProxy::GetNumericValue

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 173 · function

```
TOptional<FVector::FReal> UBoneProxy::GetNumericValue(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,ETransformType TransformType) const
```

AST · строки 173–211

```
179 Объявляет — const FVector* LocationPtr = &Location;
180 Объявляет — const FRotator* RotationPtr = &Rotation;
181 Объявляет — const FVector* ScalePtr = &Scale;
183 Выбор ветви — switch(TransformType)
185   Ветка TransformType_Bone
187     Выходит из ближайшего цикла или switch — break;
188   Ветка TransformType_Reference
190     Записывает в LocationPtr значение &ReferenceLocation
191     Записывает в RotationPtr значение &ReferenceRotation
192     Записывает в ScalePtr значение &ReferenceScale
193     Выходит из ближайшего цикла или switch — break;
195   Ветка TransformType_Mesh
197     Записывает в LocationPtr значение &MeshLocation
198     Записывает в RotationPtr значение &MeshRotation
199     Записывает в ScalePtr значение &MeshScale
200     Выходит из ближайшего цикла или switch — break;
204 Объявляет — const FEulerTransform Transform(*RotationPtr, *LocationPtr, *ScalePtr);
205 Возвращает SAdvancedTransformInputBox<FEulerTransform>::GetNumericValueFromTransform( Transform, Component, Representation, SubComponent )
```

<a id="sym-1100979"></a>

## UBoneProxy::GetMultiNumericValue

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 213 · function

```
TOptional<FVector::FReal> UBoneProxy::GetMultiNumericValue(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,ETransformType TransformType,TArrayView<UBoneProxy * > BoneProxies)
```

AST · строки 213–240

```
220 Объявляет — TOptional<FVector::FReal> FirstValue = BoneProxies[0]->GetNumericValue(Component, Representation, SubComponent, TransformType);
221 Если (!FirstValue.IsSet())
223   Возвращает FirstValue
226 Цикл — for(int32 Index=1;Index<BoneProxies.Num();Index++)
228   Объявляет — TOptional<FVector::FReal> Value = BoneProxies[Index]->GetNumericValue(Component, Representation, SubComponent, TransformType);
229   Если (!Value.IsSet())
231     Возвращает Value
233   Если (!FMath::IsNearlyEqual(FirstValue.GetValue(), Value.GetValue()))
235     Возвращает TOptional<FVector::FReal>()
239 Возвращает FirstValue
```

<a id="sym-1100980"></a>

## UBoneProxy::OnNumericValueChanged

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 242 · function

```
void UBoneProxy::OnNumericValueChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ETransformType TransformType)
```

AST · строки 242–343

```
249 Если (TransformType != TransformType_Bone || !bIsTransformEditable)
251   Завершает вызов без значения
254 Выбор ветви — switch(Component)
256   Ветка ESlateTransformComponent::Location
258     Вызывает OnPreEditChange(GET_MEMBER_NAME_CHECKED(UBoneProxy, Location))
260     Выбор ветви — switch(SubComponent)
262       Ветка ESlateTransformSubComponent::X
264         Записывает в Location.X значение Value
265         Выходит из ближайшего цикла или switch — break;
267       Ветка ESlateTransformSubComponent::Y
269         Записывает в Location.Y значение Value
270         Выходит из ближайшего цикла или switch — break;
272       Ветка ESlateTransformSubComponent::Z
274         Записывает в Location.Z значение Value
275         Выходит из ближайшего цикла или switch — break;
277       Ветка default
278         Вызывает checkNoEntry()
281     Вызывает OnPostEditChangeProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, Location))
282     Выходит из ближайшего цикла или switch — break;
284   Ветка ESlateTransformComponent::Rotation
286     Вызывает OnPreEditChange(GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation))
288     Выбор ветви — switch(SubComponent)
290       Ветка ESlateTransformSubComponent::Roll
292         Записывает в Rotation.Roll значение Value
293         Выходит из ближайшего цикла или switch — break;
295       Ветка ESlateTransformSubComponent::Pitch
297         Записывает в Rotation.Pitch значение Value
298         Выходит из ближайшего цикла или switch — break;
300       Ветка ESlateTransformSubComponent::Yaw
302         Записывает в Rotation.Yaw значение Value
303         Выходит из ближайшего цикла или switch — break;
305       Ветка default
306         Вызывает checkNoEntry()
309     Вызывает OnPostEditChangeProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation))
310     Выходит из ближайшего цикла или switch — break;
312   Ветка ESlateTransformComponent::Scale
314     Вызывает OnPreEditChange(GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale))
316     Выбор ветви — switch(SubComponent)
318       Ветка ESlateTransformSubComponent::X
320         Записывает в Scale.X значение Value
321         Выходит из ближайшего цикла или switch — break;
323       Ветка ESlateTransformSubComponent::Y
325         Записывает в Scale.Y значение Value
326         Выходит из ближайшего цикла или switch — break;
328       Ветка ESlateTransformSubComponent::Z
330         Записывает в Scale.Z значение Value
331         Выходит из ближайшего цикла или switch — break;
333       Ветка default
334         Вызывает checkNoEntry()
337     Вызывает OnPostEditChangeProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale))
338     Выходит из ближайшего цикла или switch — break;
340   Ветка default
341     Вызывает checkNoEntry()
```

<a id="sym-1100981"></a>

## UBoneProxy::OnSliderMovementStateChanged

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 346 · function

```
void UBoneProxy::OnSliderMovementStateChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ESliderMovementState SliderMovementState,TArrayView<UBoneProxy * > BoneProxies)
```

AST · строки 346–371

```
358 Если (SliderMovementState == ESliderMovementState::Begin)
360   Вызывает BeginSetValueTransaction(Component, BoneProxies)
362 Иначе
364   Вызывает EndTransaction()
367 Перебор — for(UBoneProxy* BoneProxy : BoneProxies)
369   Записывает в BoneProxy->bManipulating значение SliderMovementState == ESliderMovementState::Begin
```

<a id="sym-1100982"></a>

## UBoneProxy::OnMultiNumericValueChanged

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 374 · function

```
void UBoneProxy::OnMultiNumericValueChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ETextCommit::Type InCommitType,bool bInTransactional,ETransformType TransformType,TArrayView<UBoneProxy * > BoneProxies)
```

AST · строки 374–415

```
384 Если (TransformType != TransformType_Bone)
386   Завершает вызов без значения
391 Объявляет — bool bInSliderMovement = false;
392 Перебор — for(UBoneProxy* BoneProxy : BoneProxies)
394   Если (BoneProxy->bManipulating)
396     Записывает в bInSliderMovement значение true
397     Выходит из ближайшего цикла или switch — break;
401 Если (bInTransactional && !bInSliderMovement)
403   Вызывает BeginSetValueTransaction(Component, BoneProxies)
406 Перебор — for(UBoneProxy* BoneProxy : BoneProxies)
408   Вызывает BoneProxy->OnNumericValueChanged(Component, Representation, SubComponent, Value, TransformType)
411 Если (bInTransactional && !bInSliderMovement)
413   Вызывает EndTransaction()
```

<a id="sym-1100983"></a>

## UBoneProxy::DiffersFromDefault

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 417 · function

```
bool UBoneProxy::DiffersFromDefault(ESlateTransformComponent::Type Component,ETransformType TransformType) const
```

AST · строки 417–444

```
419 Если (TransformType == TransformType_Bone && bIsTransformEditable)
421   Выбор ветви — switch(Component)
423     Ветка ESlateTransformComponent::Location
425       Возвращает !Location.Equals(ReferenceLocation)
427     Ветка ESlateTransformComponent::Rotation
429       Возвращает !Rotation.Equals(ReferenceRotation)
431     Ветка ESlateTransformComponent::Scale
433       Возвращает !Scale.Equals(ReferenceScale)
435     Ветка default
437       Возвращает DiffersFromDefault(ESlateTransformComponent::Location, TransformType) || DiffersFromDefault(ESlateTransformComponent::Rotation, TransformType) || DiffersFromDefault(ESlateTransformComponent::Scale, TransformType)
443 Возвращает false
```

<a id="sym-1100984"></a>

## UBoneProxy::ResetToDefault

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 447 · function

```
void UBoneProxy::ResetToDefault(ESlateTransformComponent::Type InComponent,ETransformType TransformType)
```

AST · строки 447–499

```
449 Если (TransformType == TransformType_Bone && bIsTransformEditable)
451   Если (const UDebugSkelMeshComponent* Component = SkelMeshComponent.Get())
453     Если (Component->PreviewInstance && Component->AnimScriptInstance == Component->PreviewInstance)
455       Объявляет — const int32 BoneIndex = Component->GetBoneIndex(BoneName);
456       Если (BoneIndex != INDEX_NONE && BoneIndex < Component->GetNumComponentSpaceTransforms())
458         Вызывает Component->PreviewInstance->SetFlags(RF_Transactional)
459         Вызывает Component->PreviewInstance->Modify()
461         Объявляет — FAnimNode_ModifyBone& ModifyBone = Component->PreviewInstance->ModifyBone(BoneName);
463         Выбор ветви — switch(InComponent)
465           Ветка ESlateTransformComponent::Location
467             Записывает в ModifyBone.Translation значение FVector::ZeroVector
468             Выходит из ближайшего цикла или switch — break;
470           Ветка ESlateTransformComponent::Rotation
472             Записывает в ModifyBone.Rotation значение FRotator::ZeroRotator
473             Выходит из ближайшего цикла или switch — break;
475           Ветка ESlateTransformComponent::Scale
477             Записывает в ModifyBone.Scale значение FVector::OneVector
478             Выходит из ближайшего цикла или switch — break;
480           Ветка default
482             Записывает в ModifyBone.Translation значение FVector::ZeroVector
483             Записывает в ModifyBone.Rotation значение FRotator::ZeroRotator
484             Записывает в ModifyBone.Scale значение FVector::OneVector
485             Выходит из ближайшего цикла или switch — break;
489         Если (ModifyBone.Translation.Equals(FVector::ZeroVector) && ModifyBone.Rotation.Equals(FRotator::ZeroRotator) && ModifyBone.Scale.Equals(FVector::OneVector))
493           Вызывает Component->PreviewInstance->RemoveBoneModification(BoneName)
```

<a id="sym-1100985"></a>

## UBoneProxy::BeginSetValueTransaction

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 501 · function

```
void UBoneProxy::BeginSetValueTransaction(ESlateTransformComponent::Type InComponent,TArrayView<UBoneProxy * > BoneProxies)
```

AST · строки 501–532

```
503 Объявляет — FText TransactionScopeText;
504 Выбор ветви — switch (InComponent)
506   Ветка ESlateTransformComponent::Location
507     Записывает в TransactionScopeText значение LOCTEXT("SetLocation", "Set Location")
508     Выходит из ближайшего цикла или switch — break;
509   Ветка ESlateTransformComponent::Rotation
510     Записывает в TransactionScopeText значение LOCTEXT("SetRotation", "Set Rotation")
511     Выходит из ближайшего цикла или switch — break;
512   Ветка ESlateTransformComponent::Scale
513     Записывает в TransactionScopeText значение LOCTEXT("SetScale", "Set Scale")
514     Выходит из ближайшего цикла или switch — break;
515   Ветка default
516     Вызывает checkNoEntry()
519 Вызывает GEditor->BeginTransaction(TransactionScopeText)
521 Перебор — for (UBoneProxy* BoneProxy: BoneProxies)
523   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
525     Если (Component->PreviewInstance && Component->AnimScriptInstance == Component->PreviewInstance)
527       Вызывает Component->PreviewInstance->SetFlags(RF_Transactional)
528       Вызывает Component->PreviewInstance->Modify()
```

<a id="sym-1100986"></a>

## UBoneProxy::EndTransaction

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 534 · function

```
void UBoneProxy::EndTransaction()
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает GEditor->EndTransaction()
```

<a id="sym-1100987"></a>

## UBoneProxy::PreEditChange

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 539 · function

```
void UBoneProxy::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

AST · строки 539–559

```
541 Если (UDebugSkelMeshComponent* Component = SkelMeshComponent.Get())
543   Если (Component->PreviewInstance && Component->AnimScriptInstance == Component->PreviewInstance)
545     Если (PropertyAboutToChange.GetActiveMemberNode()->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UBoneProxy, Location))
547       Записывает в PreviousLocation значение Location
549     Иначе
549       Если (PropertyAboutToChange.GetActiveMemberNode()->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation))
551         Записывает в PreviousRotation значение Rotation
553       Иначе
553         Если (PropertyAboutToChange.GetActiveMemberNode()->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale))
555           Записывает в PreviousScale значение Scale
```

<a id="sym-1100988"></a>

## UBoneProxy::PostEditChangeProperty

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 561 · function

```
void UBoneProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 561–629

```
563 Если (PropertyChangedEvent.Property != nullptr)
565   Если (UDebugSkelMeshComponent* Component = SkelMeshComponent.Get())
567     Если (Component->PreviewInstance && Component->AnimScriptInstance == Component->PreviewInstance)
569       Объявляет — int32 BoneIndex = Component->GetBoneIndex(BoneName);
570       Если (BoneIndex != INDEX_NONE && BoneIndex < Component->GetNumComponentSpaceTransforms())
572         Объявляет — FTransform BoneTransform = Component->GetBoneTransform(BoneIndex);
573         Объявляет — FMatrix BoneLocalCoordSystem = Component->GetBoneTransform(BoneIndex).ToMatrixNoScale().RemoveTranslation();
574         Объявляет — FAnimNode_ModifyBone& ModifyBone = Component->PreviewInstance->ModifyBone(BoneName);
575         Объявляет — FTransform ModifyBoneTransform(ModifyBone.Rotation, ModifyBone.Translation, ModifyBone.Scale);
576         Объявляет — FTransform BaseTransform = BoneTransform.GetRelativeTransformReverse(ModifyBoneTransform);
578         Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UBoneProxy, Location))
580           Объявляет — FVector Delta = (Location - PreviousLocation);
581           Если (!Delta.IsNearlyZero())
583             Если (bLocalLocation)
585               Записывает в Delta значение BoneLocalCoordSystem.TransformPosition(Delta)
588             Объявляет — FVector BoneSpaceDelta = BaseTransform.TransformVector(Delta);
589             Обновляет ModifyBone.Translation операцией += с BoneSpaceDelta
592         Иначе
592           Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation))
594             Объявляет — FRotator Delta = (Rotation - PreviousRotation);
595             Если (!Delta.IsNearlyZero())
597               Если (bLocalRotation)
600                 Записывает в Delta значение (BoneLocalCoordSystem.Inverse() * FRotationMatrix(Delta) * BoneLocalCoordSystem).Rotator()
603               Объявляет — FVector RotAxis;
604               Объявляет — float RotAngle;
605               Вызывает Delta.Quaternion().ToAxisAndAngle(RotAxis, RotAngle)
607               Объявляет — FVector4 BoneSpaceAxis = BaseTransform.TransformVectorNoScale(RotAxis);
610               Объявляет — FQuat NewDeltaQuat(BoneSpaceAxis, RotAngle);
611               Вызывает NewDeltaQuat.Normalize()
613               Объявляет — FRotator NewRotation = (ModifyBoneTransform * FTransform(NewDeltaQuat)).Rotator();
614               Записывает в ModifyBone.Rotation значение NewRotation
617           Иначе
617             Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale))
619               Объявляет — FVector Delta = (Scale - PreviousScale);
620               Если (!Delta.IsNearlyZero())
622                 Обновляет ModifyBone.Scale операцией += с Delta
```

<a id="sym-1100989"></a>

## UBoneProxy::OnPreEditChange

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 631 · function

```
void UBoneProxy::OnPreEditChange(FName PropertyName)
```

AST · строки 631–638

```
633 Объявляет — FEditPropertyChain PropertyChain;
634 Объявляет — FProperty* Property = FindFProperty<FProperty>(GetClass(), PropertyName);
635 Вызывает PropertyChain.AddHead(Property)
636 Вызывает PropertyChain.SetActiveMemberPropertyNode(Property)
637 Вызывает PreEditChange(PropertyChain)
```

<a id="sym-1100990"></a>

## UBoneProxy::OnPostEditChangeProperty

Source/Editor/SkeletonEditor/Private/BoneProxy.cpp, строка 640 · function

```
void UBoneProxy::OnPostEditChangeProperty(FName PropertyName)
```

AST · строки 640–645

```
642 Объявляет — FProperty* Property = FindFProperty<FProperty>(GetClass(), PropertyName);
643 Объявляет — FPropertyChangedEvent ChangedEvent(Property, bManipulating ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
644 Вызывает PostEditChangeProperty(ChangedEvent)
```

<a id="sym-1100991"></a>

## GetTransformFieldText

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 34 · function

```
FText GetTransformFieldText(bool * bValuePtr,FText Label)
```

AST · строки 34–37

```
36 Возвращает *bValuePtr ? FText::Format(LOCTEXT("Local", "Local {0}"), Label) : FText::Format(LOCTEXT("World", "World {0}"), Label)
```

<a id="sym-1100992"></a>

## OnSetRelativeTransform

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 39 · function

```
void OnSetRelativeTransform(bool * bValuePtr)
```

AST · строки 39–42

```
41 Записывает в *bValuePtr значение true
```

<a id="sym-1100993"></a>

## OnSetWorldTransform

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 44 · function

```
void OnSetWorldTransform(bool * bValuePtr)
```

AST · строки 44–47

```
46 Записывает в *bValuePtr значение false
```

<a id="sym-1100994"></a>

## IsRelativeTransformChecked

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 49 · function

```
bool IsRelativeTransformChecked(bool * bValuePtr)
```

AST · строки 49–52

```
51 Возвращает *bValuePtr
```

<a id="sym-1100995"></a>

## IsWorldTransformChecked

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 54 · function

```
bool IsWorldTransformChecked(bool * bValuePtr)
```

AST · строки 54–57

```
56 Возвращает !*bValuePtr
```

<a id="sym-1100996"></a>

## BuildTransformFieldLabel

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 59 · function

```
TSharedRef<SWidget> BuildTransformFieldLabel(bool * bValuePtr,const FText & Label,bool bMultiSelected)
```

AST · строки 59–134

```
61 Если (bMultiSelected)
63   Возвращает SNew(STextBlock) .Text(Label) .Font(IDetailLayoutBuilder::GetDetailFont())
67 Иначе
69   Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr);
71   Объявляет — FUIAction SetRelativeLocationAction ( FExecuteAction::CreateStatic(&OnSetRelativeTransform, bValuePtr), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsRelativeTransformChecked, bValuePtr) );
78   Объявляет — FUIAction SetWorldLocationAction ( FExecuteAction::CreateStatic(&OnSetWorldTransform, bValuePtr), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsWorldTransformChecked, bValuePtr) );
85   Вызывает MenuBuilder.BeginSection( TEXT("TransformType"), FText::Format( LOCTEXT("TransformType", "{0} Type"), Label ) )
87   Вызывает MenuBuilder.AddMenuEntry ( FText::Format( LOCTEXT( "LocalLabel", "Local"), Label ), FText::Format( LOCTEXT( "LocalLabel_ToolTip", "{0} is relative to its parent"), Label ), FSlateIcon(), SetRelativeLocationAction, NAME_None, EUserInterfaceActionType::RadioButton )
97   Вызывает MenuBuilder.AddMenuEntry ( FText::Format( LOCTEXT( "WorldLabel", "World"), Label ), FText::Format( LOCTEXT( "WorldLabel_ToolTip", "{0} is relative to the world"), Label ), FSlateIcon(), SetWorldLocationAction, NAME_None, EUserInterfaceActionType::RadioButton )
107   Вызывает MenuBuilder.EndSection()
109   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SComboButton) .ContentPadding( 0.f ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ForegroundColor( FSlateColor::UseForeground() ) .MenuContent() [ MenuBuilder.MakeWidget() ] .ButtonContent() [ SNew( SBox ) .Padding( FMargin( 0.0f, 0.0f, 2.0f, 0.0f ) ) [ SNew(STextBlock) .Text_Static(&GetTransformFieldText, bValuePtr, Label) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-1100997"></a>

## __anondeb0a0b60111::FBoneProxyDetailsErrorPipe::FBoneProxyDetailsErrorPipe

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 145 · function

```
__anondeb0a0b60111::FBoneProxyDetailsErrorPipe::FBoneProxyDetailsErrorPipe()
```

AST · строки 145–149

```
146 Инициализирует — : FOutputDevice() , NumErrors(0)
148 Пустое тело функции.
```

<a id="sym-1100998"></a>

## __anondeb0a0b60111::FBoneProxyDetailsErrorPipe::Serialize

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 151 · function

```
void __anondeb0a0b60111::FBoneProxyDetailsErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 151–154

```
153 Операция — NumErrors++
```

<a id="sym-1100999"></a>

## __anondeb0a0b60111::GetDataFromContent

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 158 · function

```
bool __anondeb0a0b60111::GetDataFromContent(const FString & Content,DataType & OutData)
```

AST · строки 158–164

```
160 Объявляет — FBoneProxyDetailsErrorPipe ErrorPipe;
161 Объявляет — static UScriptStruct* DataStruct = TBaseStructure<DataType>::Get();
162 Вызывает DataStruct->ImportText(*Content, &OutData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
163 Возвращает (ErrorPipe.NumErrors == 0)
```

<a id="sym-1101000"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 168 · function

```
void FBoneProxyDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 168–503

```
170 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
171 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
173 Вызывает BoneProxies.Empty()
174 Вызывает Algo::TransformIf(Objects, BoneProxies, [](TWeakObjectPtr<UObject> InItem) { return InItem.IsValid() && InItem.Get()->IsA<UBoneProxy>(); }, [](TWeakObjectPtr<UObject> InItem) { return CastChecked<UBoneProxy>(InItem.Get()); })
175 Объявляет — TArrayView<UBoneProxy*> BoneProxiesView(BoneProxies);
177 Объявляет — UBoneProxy* FirstBoneProxy = CastChecked<UBoneProxy>(Objects[0].Get());
179 Объявляет — bool bIsEditingEnabled = true;
180 Если (UDebugSkelMeshComponent* Component = FirstBoneProxy->SkelMeshComponent.Get())
182   Записывает в bIsEditingEnabled значение (Component->AnimScriptInstance == Component->PreviewInstance)
185 Если (bIsEditingEnabled)
187   Объявляет — bool bHasEditable = false;
188   Перебор — for (const UBoneProxy* BoneProxy : BoneProxies)
190     Если (BoneProxy->bIsTransformEditable)
192       Записывает в bHasEditable значение true
193       Выходит из ближайшего цикла или switch — break;
196   Записывает в bIsEditingEnabled значение bHasEditable
199 Вызывает DetailBuilder.HideCategory(TEXT("Transform"))
200 Вызывает DetailBuilder.HideCategory(TEXT("Reference Transform"))
201 Вызывает DetailBuilder.HideCategory(TEXT("Mesh Relative Transform"))
202 Вызывает DetailBuilder.EditCategory(TEXT("Bone")).SetSortOrder(1)
204 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("Transforms"));
205 Вызывает CategoryBuilder.SetSortOrder(2)
207 Объявляет — const TArray<FText> ButtonLabels = { LOCTEXT("BoneTransform", "Bone"), LOCTEXT("ReferenceTransform", "Reference"), LOCTEXT("MeshTransform", "Mesh Relative") };
213 Объявляет — const TArray<FText> ButtonTooltips = { LOCTEXT("BoneTransformTooltip", "The transform of the bone"), LOCTEXT("ReferenceTransformTooltip", "The reference transform of a bone (original)"), LOCTEXT("MeshTransformTooltip", "The relative transform of the mesh") };
220 Объявляет — const TArray<UBoneProxy::ETransformType> TransformTypes = { UBoneProxy::TransformType_Bone, UBoneProxy::TransformType_Reference, UBoneProxy::TransformType_Mesh };
226 Объявляет — static TAttribute<TArray<UBoneProxy::ETransformType>> VisibleTransform = TransformTypes;
228 Объявляет — TSharedPtr<SSegmentedControl<UBoneProxy::ETransformType>> TransformChoiceWidget = SSegmentedControl<UBoneProxy::ETransformType>::Create( TransformTypes, ButtonLabels, ButtonTooltips, VisibleTransform );
237 Объявляет — static TSharedRef<TArray<UBoneProxy::ETransformType>> VisibleTransforms = MakeShareable(new TArray<UBoneProxy::ETransformType>({ UBoneProxy::TransformType_Bone, UBoneProxy::TransformType_Reference, UBoneProxy::TransformType_Mesh}));
243 Операция — CategoryBuilder.AddCustomRow(FText::FromString(TEXT("TransformType"))) .ValueContent() .MinDesiredWidth(375.f) .MaxDesiredWidth(375.f) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ TransformChoiceWidget.ToSharedRef() ] ]
259 Объявляет — SAdvancedTransformInputBox<FEulerTransform>::FArguments TransformWidgetArgs = SAdvancedTransformInputBox<FEulerTransform>::FArguments() .DisplayRelativeWorld(true) .AllowEditRotationRepresentation(false) .DisplayScaleLock(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .UseQuaternionForRotation(false) .OnGetIsComponentRelative_Lambda( [BoneProxiesView](ESlateTransformComponent::Type InComponent) { switch(InComponent) { case ESlateTransformComponent::Location: return BoneProxiesView[0]->bLocalLocation; case ESlateTransformComponent::Rotation: return BoneProxiesView[0]->bLocalRotation; case ESlateTransformComponent::Scale: return BoneProxiesView[0]->bLocalScale; } return true; }) .OnIsComponentRelativeChanged_Lambda( [BoneProxiesView](ESlateTransformComponent::Type InComponent, bool bIsRelative) { for(UBoneProxy* BoneProxy : BoneProxiesView) { switch(InComponent) { case ESlateTransformComponent::Location: { BoneProxy->bLocalLocation = bIsRelative; break; } case ESlateTransformComponent::Rotation: { BoneProxy->bLocalRotation = bIsRelative; break; } case ESlateTransformComponent::Scale: { BoneProxy->bLocalScale = bIsRelative; break; } } } });
305 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
306 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, Location)))
307 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation)))
308 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale)))
309 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, ReferenceLocation)))
310 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, ReferenceRotation)))
311 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, ReferenceScale)))
312 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, MeshLocation)))
313 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, MeshRotation)))
314 Вызывает Properties.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBoneProxy, MeshScale)))
316 Объявляет — int32 PropertyIndex = 0;
317 Цикл — for(int32 TransformIndex=0;TransformIndex<3;TransformIndex++)
320   Объявляет — const UBoneProxy::ETransformType TransformType = (UBoneProxy::ETransformType)TransformIndex;
321   Записывает в bIsEditingEnabled значение TransformType == UBoneProxy::TransformType_Bone ? bIsEditingEnabled : false
323   Вызывает TransformWidgetArgs .IsEnabled(bIsEditingEnabled) .DisplayRelativeWorld(bIsEditingEnabled) .DisplayScaleLock(bIsEditingEnabled) .OnGetNumericValue_Static(&UBoneProxy::GetMultiNumericValue, TransformType, BoneProxiesView) .OnCopyToClipboard_Lambda([TransformType, BoneProxiesView](ESlateTransformComponent::Type InComponent) { if(BoneProxiesView.Num() == 0) { return; } if(TransformType == UBoneProxy::TransformType_Bone) { FString Content; UBoneProxy* BoneProxy = BoneProxiesView[0]; switch(InComponent) { case ESlateTransformComponent::Location: { const FVector Data = BoneProxy->Location; TBaseStructure<FVector>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr); break; } case ESlateTransformComponent::Rotation: { const FRotator Data = BoneProxy->Rotation; TBaseStructure<FRotator>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr); break; } case ESlateTransformComponent::Scale: { const FVector Data = BoneProxy->Scale; TBaseStructure<FVector>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr); break; } case ESlateTransformComponent::Max: default: { const FEulerTransform Data(BoneProxy->Location, BoneProxy->Rotation, BoneProxy->Scale); TBaseStructure<FEulerTransform>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr); break; } } if(!Content.IsEmpty()) { FPlatformApplicationMisc::ClipboardCopy(*Content); } } }) .OnPasteFromClipboard_Lambda([TransformType, BoneProxiesView](ESlateTransformComponent::Type InComponent) { FString Content; FPlatformApplicationMisc::ClipboardPaste(Content); if(Content.IsEmpty() || TransformType != UBoneProxy::TransformType_Bone) { return; } FScopedTransaction Transaction(LOCTEXT("PasteTransform", "Paste Transform")); static const FName LocationPropertyName = GET_MEMBER_NAME_CHECKED(UBoneProxy, Location); static const FName RotationPropertyName = GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation); static const FName ScalePropertyName = GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale); for (UBoneProxy* BoneProxy : BoneProxiesView) { if (!BoneProxy->bIsTransformEditable) { continue; // Skip non editable bones } if (const UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get()) { Component->PreviewInstance->SetFlags(RF_Transactional); Component->PreviewInstance->Modify(); switch(InComponent) { case ESlateTransformComponent::Location: { FVector Data = BoneProxy->Location; if (GetDataFromContent(Content, Data)) { BoneProxy->OnPreEditChange(LocationPropertyName); BoneProxy->Location = Data; BoneProxy->OnPostEditChangeProperty(LocationPropertyName); } break; } case ESlateTransformComponent::Rotation: { FRotator Data = BoneProxy->Rotation; if (GetDataFromContent(Content, Data)) { BoneProxy->OnPreEditChange(RotationPropertyName); BoneProxy->Rotation = Data; BoneProxy->OnPostEditChangeProperty(RotationPropertyName); } break; } case ESlateTransformComponent::Scale: { FVector Data = BoneProxy->Scale; if (GetDataFromContent(Content, Data)) { BoneProxy->OnPreEditChange(ScalePropertyName); BoneProxy->Scale = Data; BoneProxy->OnPostEditChangeProperty(ScalePropertyName); } break; } case ESlateTransformComponent::Max: default: { FEulerTransform Data = FEulerTransform::Identity; if (GetDataFromContent(Content, Data)) { BoneProxy->OnPreEditChange(LocationPropertyName); BoneProxy->Location = Data.GetLocation(); BoneProxy->OnPostEditChangeProperty(LocationPropertyName); BoneProxy->OnPreEditChange(RotationPropertyName); BoneProxy->Rotation = Data.Rotator(); BoneProxy->OnPostEditChangeProperty(RotationPropertyName); BoneProxy->OnPreEditChange(ScalePropertyName); BoneProxy->Scale = Data.GetScale3D(); BoneProxy->OnPostEditChangeProperty(ScalePropertyName); } break; } } } } }) .DiffersFromDefault_Lambda([TransformType, BoneProxiesView](ESlateTransformComponent::Type InComponent) -> bool { for(UBoneProxy* BoneProxy : BoneProxiesView) { if(BoneProxy->DiffersFromDefault(InComponent, TransformType)) { return true; } } return false; }) .OnResetToDefault_Lambda([TransformType, BoneProxiesView](ESlateTransformComponent::Type InComponent) { FScopedTransaction Transaction(LOCTEXT("ResetToDefault", "Reset to Default")); for(UBoneProxy* BoneProxy : BoneProxiesView) { BoneProxy->ResetToDefault(InComponent, TransformType); } })
482   Вызывает TransformWidgetArgs.Visibility_Lambda([TransformChoiceWidget, TransformType]() -> EVisibility { return TransformChoiceWidget->HasValue(TransformType) ? EVisibility::Visible : EVisibility::Collapsed; })
487   Если (bIsEditingEnabled)
489     Объявляет — constexpr bool bNonTransactional = false;
490     Объявляет — constexpr bool bTransactional = true;
491     Вызывает TransformWidgetArgs.OnBeginSliderMovement_Static(&UBoneProxy::OnSliderMovementStateChanged, 0.0, UBoneProxy::ESliderMovementState::Begin, BoneProxiesView)
492     Вызывает TransformWidgetArgs.OnEndSliderMovement_Static(&UBoneProxy::OnSliderMovementStateChanged, UBoneProxy::ESliderMovementState::End, BoneProxiesView)
493     Вызывает TransformWidgetArgs.OnNumericValueChanged_Static(&UBoneProxy::OnMultiNumericValueChanged, ETextCommit::Default, bNonTransactional, TransformType, BoneProxiesView)
494     Вызывает TransformWidgetArgs.OnNumericValueCommitted_Static (&UBoneProxy::OnMultiNumericValueChanged, bTransactional, TransformType, BoneProxiesView)
497   Вызывает SAdvancedTransformInputBox<FEulerTransform>::ConstructGroupedTransformRows( CategoryBuilder, ButtonLabels[TransformIndex], ButtonTooltips[TransformIndex], TransformWidgetArgs)
```

