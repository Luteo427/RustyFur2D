# Записи 1142001–1143000

[По модулям](README.md) · [Предыдущий том](symbols-1142.md) · [Следующий том](symbols-1144.md)

<a id="sym-1142001"></a>

## SWorldPartitionViewportWidget::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/SWorldPartitionViewportWidget.h, строка 12 · function

```
SWorldPartitionViewportWidget::SLATE_BEGIN_ARGS(SWorldPartitionViewportWidget)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1142002"></a>

## SWorldPartitionViewportWidget::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/SWorldPartitionViewportWidget.h, строка 13 · prototype

```
SWorldPartitionViewportWidget::SLATE_ARGUMENT(bool,Clickable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1142003"></a>

## SWorldPartitionViewportWidget::~SWorldPartitionViewportWidget

Source/Editor/UnrealEd/Public/SWorldPartitionViewportWidget.h, строка 17 · prototype

```
SWorldPartitionViewportWidget::~SWorldPartitionViewportWidget()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132805)

<a id="sym-1142004"></a>

## SWorldPartitionViewportWidget::GetVisibility

Source/Editor/UnrealEd/Public/SWorldPartitionViewportWidget.h, строка 19 · prototype

```
EVisibility SWorldPartitionViewportWidget::GetVisibility(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132806)

<a id="sym-1142005"></a>

## FScopedTransaction::FScopedTransaction

Source/Editor/UnrealEd/Public/ScopedTransaction.h, строка 21 · prototype

```
UE_NODISCARD_CTOR FScopedTransaction::FScopedTransaction(const TCHAR * TransactionContext,const FText & SessionName,UObject * PrimaryObject,const bool bShouldActuallyTransact=true)
```

Комментарий исходника

```
Construct an FScopedTransaction with full context 
@param TransactionContext		The context for this transaction, ie editor module or producing system
@param SessionName				The description of this transaction, ie what is occurring
@param PrimaryObject				The main object being edited (if known)
@param bShouldActuallyTransact	If false the transaction is ignored. Good for creating optional transactions based on condition
```

<a id="sym-1142006"></a>

## FScopedTransaction::FScopedTransaction

Source/Editor/UnrealEd/Public/ScopedTransaction.h, строка 28 · prototype

```
UE_NODISCARD_CTOR FScopedTransaction::FScopedTransaction(const FText & SessionName,const bool bShouldActuallyTransact=true)
```

Комментарий исходника

```
Construct an FScopedTransaction with minimal context 
@param SessionName				The description of this transaction, ie what is occurring
@param bShouldActuallyTransact	If false the transaction is ignored. Good for creating optional transactions based on condition
```

<a id="sym-1142007"></a>

## FScopedTransaction::~FScopedTransaction

Source/Editor/UnrealEd/Public/ScopedTransaction.h, строка 29 · prototype

```
FScopedTransaction::~FScopedTransaction()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132810)

Комментарий исходника

```
Construct an FScopedTransaction with minimal context 
@param SessionName				The description of this transaction, ie what is occurring
@param bShouldActuallyTransact	If false the transaction is ignored. Good for creating optional transactions based on condition
```

<a id="sym-1142008"></a>

## FScopedTransaction::Cancel

Source/Editor/UnrealEd/Public/ScopedTransaction.h, строка 34 · prototype

```
void FScopedTransaction::Cancel()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132811)

Комментарий исходника

```
Cancels the transaction.  Reentrant.
```

<a id="sym-1142009"></a>

## FScopedTransaction::IsOutstanding

Source/Editor/UnrealEd/Public/ScopedTransaction.h, строка 39 · prototype

```
bool FScopedTransaction::IsOutstanding() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132812)

Комментарий исходника

```
@return	true if the transaction is still outstanding (that is, has not been canceled).
```

<a id="sym-1142010"></a>

## FScopedTransaction::Construct

Source/Editor/UnrealEd/Public/ScopedTransaction.h, строка 43 · prototype

```
void FScopedTransaction::Construct(const TCHAR * TransactionContext,const FText & SessionName,UObject * PrimaryObject,const bool bShouldActuallyTransact=true)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132809)

Комментарий исходника

```
Helper method to share construction of the transaction
```

<a id="sym-1142011"></a>

## USelection::CreateObjectSelection

Source/Editor/UnrealEd/Public/Selection.h, строка 48 · prototype

```
USelection * USelection::CreateObjectSelection(UObject * InOuter=GetTransientPackage (),FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132823)

<a id="sym-1142012"></a>

## USelection::CreateActorSelection

Source/Editor/UnrealEd/Public/Selection.h, строка 49 · prototype

```
USelection * USelection::CreateActorSelection(UObject * InOuter=GetTransientPackage (),FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132824)

<a id="sym-1142013"></a>

## USelection::CreateComponentSelection

Source/Editor/UnrealEd/Public/Selection.h, строка 50 · prototype

```
USelection * USelection::CreateComponentSelection(UObject * InOuter=GetTransientPackage (),FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132825)

<a id="sym-1142014"></a>

## USelection::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/Selection.h, строка 53 · prototype

```
USelection::DECLARE_EVENT_OneParam(USelection,FOnSelectionChanged,UObject *)
```

Явное объявление · строки 53–53

```
Объявляет событие. Аргументы объявления — (USelection,FOnSelectionChanged,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1142015"></a>

## USelection::DECLARE_EVENT_ThreeParams

Source/Editor/UnrealEd/Public/Selection.h, строка 56 · prototype

```
USelection::DECLARE_EVENT_ThreeParams(USelection,FOnSelectionElementSelectionPtrChanged,USelection *,UTypedElementSelectionSet *,UTypedElementSelectionSet *)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (USelection,FOnSelectionElementSelectionPtrChanged,USelection *,UTypedElementSelectionSet *,UTypedElementSelectionSet *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1142016"></a>

## USelection::SetElementSelectionSet

Source/Editor/UnrealEd/Public/Selection.h, строка 71 · prototype

```
void USelection::SetElementSelectionSet(UTypedElementSelectionSet * InElementSelectionSet)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132827)

Комментарий исходника

```
Set the element selection set instance for this selection set.
@note Also sets the element list instance.
```

<a id="sym-1142017"></a>

## USelection::GetElementSelectionSet

Source/Editor/UnrealEd/Public/Selection.h, строка 76 · prototype

```
UTypedElementSelectionSet * USelection::GetElementSelectionSet() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132828)

Комментарий исходника

```
Get the element selection set instance for this selection set, if any.
```

<a id="sym-1142018"></a>

## USelection::Num

Source/Editor/UnrealEd/Public/Selection.h, строка 86 · prototype

```
int32 USelection::Num() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132829)

Комментарий исходника

```
Returns the number of objects in the selection set.  This function is used by clients in
conjunction with op::() to iterate over selected objects.  Note that some of these objects
may be NULL, and so clients should use CountSelections() to get the true number of
non-NULL selected objects.

@return		Number of objects in the selection set.
```

<a id="sym-1142019"></a>

## USelection::GetSelectedObject

Source/Editor/UnrealEd/Public/Selection.h, строка 91 · prototype

```
UObject * USelection::GetSelectedObject(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132830)

Комментарий исходника

```
@return	The Index'th selected objects.  May be NULL.
```

<a id="sym-1142020"></a>

## USelection::BeginBatchSelectOperation

Source/Editor/UnrealEd/Public/Selection.h, строка 96 · prototype

```
void USelection::BeginBatchSelectOperation()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132831)

Комментарий исходника

```
Call before beginning selection operations
```

<a id="sym-1142021"></a>

## USelection::EndBatchSelectOperation

Source/Editor/UnrealEd/Public/Selection.h, строка 102 · prototype

```
void USelection::EndBatchSelectOperation(bool bNotify=true)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132832)

Комментарий исходника

```
Should be called when selection operations are complete.  If all selection operations are complete, notifies all listeners
that the selection has been changed.
```

<a id="sym-1142022"></a>

## USelection::IsBatchSelecting

Source/Editor/UnrealEd/Public/Selection.h, строка 107 · prototype

```
bool USelection::IsBatchSelecting() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132833)

Комментарий исходника

```
@return	Returns whether or not the selection object is currently in the middle of a batch select block.
```

<a id="sym-1142023"></a>

## USelection::Select

Source/Editor/UnrealEd/Public/Selection.h, строка 114 · prototype

```
void USelection::Select(UObject * InObject)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132837)

Комментарий исходника

```
Selects the specified object.

@param	InObject	The object to select/deselect.  Must be non-NULL.
```

<a id="sym-1142024"></a>

## USelection::Deselect

Source/Editor/UnrealEd/Public/Selection.h, строка 121 · prototype

```
void USelection::Deselect(UObject * InObject)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132838)

Комментарий исходника

```
Deselects the specified object.

@param	InObject	The object to deselect.  Must be non-NULL.
```

<a id="sym-1142025"></a>

## USelection::Select

Source/Editor/UnrealEd/Public/Selection.h, строка 129 · prototype

```
void USelection::Select(UObject * InObject,bool bSelect)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132839)

Комментарий исходника

```
Selects or deselects the specified object, depending on the value of the bSelect flag.

@param	InObject	The object to select/deselect.  Must be non-NULL.
@param	bSelect		true selects the object, false deselects.
```

<a id="sym-1142026"></a>

## USelection::ToggleSelect

Source/Editor/UnrealEd/Public/Selection.h, строка 136 · prototype

```
void USelection::ToggleSelect(UObject * InObject)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132840)

Комментарий исходника

```
Toggles the selection state of the specified object.

@param	InObject	The object to select/deselect.  Must be non-NULL.
```

<a id="sym-1142027"></a>

## USelection::DeselectAll

Source/Editor/UnrealEd/Public/Selection.h, строка 143 · prototype

```
void USelection::DeselectAll(UClass * InClass=NULL)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132841)

Комментарий исходника

```
Deselects all objects of the specified class, if no class is specified it deselects all objects.

@param	InClass		The type of object to deselect.  Can be NULL.
```

<a id="sym-1142028"></a>

## USelection::ForceBatchDirty

Source/Editor/UnrealEd/Public/Selection.h, строка 148 · prototype

```
void USelection::ForceBatchDirty()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132842)

Комментарий исходника

```
If batch selection is active, sets flag indicating something actually changed.
```

<a id="sym-1142029"></a>

## USelection::NoteSelectionChanged

Source/Editor/UnrealEd/Public/Selection.h, строка 153 · prototype

```
void USelection::NoteSelectionChanged()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132843)

Комментарий исходника

```
Manually invoke a selection changed notification for this set.
```

<a id="sym-1142030"></a>

## USelection::NoteUnknownSelectionChanged

Source/Editor/UnrealEd/Public/Selection.h, строка 159 · prototype

```
void USelection::NoteUnknownSelectionChanged()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132844)

Комментарий исходника

```
Manually invoke a selection changed notification for no specific set.
@note Legacy BSP code only!
```

<a id="sym-1142031"></a>

## USelection::GetTop

Source/Editor/UnrealEd/Public/Selection.h, строка 169 · function

```
UObject * USelection::GetTop(const UClass * InClass,const UClass * RequiredInterface=nullptr,bool bArchetypesOnly=false)
```

AST · строки 169–202

```
171 Вызывает check( InClass )
172 Цикл — for( int32 i=0; i<Num(); ++i )
174   Объявляет — UObject* SelectedObject = GetSelectedObject(i);
175   Если (SelectedObject)
178     Если ( bArchetypesOnly && !SelectedObject->HasAnyFlags(RF_ArchetypeObject) )
180       Переходит к следующей итерации — continue;
183     Если ( InClass->HasAnyClassFlags(CLASS_Interface) )
186       Если ( SelectedObject->GetClass()->ImplementsInterface(InClass) )
188         Возвращает SelectedObject
191     Иначе
191       Если ( SelectedObject->IsA(InClass) )
194         Если ( !RequiredInterface || SelectedObject->GetClass()->ImplementsInterface(RequiredInterface) )
196           Возвращает SelectedObject
201 Возвращает nullptr
```

<a id="sym-1142032"></a>

## USelection::GetBottom

Source/Editor/UnrealEd/Public/Selection.h, строка 210 · function

```
UObject * USelection::GetBottom(const UClass * InClass)
```

AST · строки 210–222

```
212 Вызывает check( InClass )
213 Цикл — for( int32 i = Num()-1 ; i > -1 ; --i )
215   Объявляет — UObject* SelectedObject = GetSelectedObject(i);
216   Если ( SelectedObject && SelectedObject->IsA(InClass) )
218     Возвращает SelectedObject
221 Возвращает nullptr
```

<a id="sym-1142033"></a>

## USelection::GetTop

Source/Editor/UnrealEd/Public/Selection.h, строка 229 · function

```
T * USelection::GetTop()
```

AST · строки 229–233

```
231 Объявляет — UObject* Selected = GetTop(T::StaticClass());
232 Возвращает Selected ? CastChecked<T>(Selected) : nullptr
```

<a id="sym-1142034"></a>

## USelection::GetBottom

Source/Editor/UnrealEd/Public/Selection.h, строка 240 · function

```
T * USelection::GetBottom()
```

AST · строки 240–244

```
242 Объявляет — UObject* Selected = GetBottom(T::StaticClass());
243 Возвращает Selected ? CastChecked<T>(Selected) : nullptr
```

<a id="sym-1142035"></a>

## USelection::IsSelected

Source/Editor/UnrealEd/Public/Selection.h, строка 252 · prototype

```
bool USelection::IsSelected(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132845)

Комментарий исходника

```
Returns true if the specified object is non-NULL and selected.

@param	InObject	The object to query.  Can be NULL.
@return				true if the object is selected, or false if InObject is unselected or NULL.
```

<a id="sym-1142036"></a>

## USelection::CountSelections

Source/Editor/UnrealEd/Public/Selection.h, строка 261 · function

```
int32 USelection::CountSelections(bool bIgnorePendingKill=false)
```

AST · строки 261–264

```
263 Возвращает CountSelections(T::StaticClass(), bIgnorePendingKill)
```

<a id="sym-1142037"></a>

## USelection::CountSelections

Source/Editor/UnrealEd/Public/Selection.h, строка 269 · function

```
int32 USelection::CountSelections(UClass * ClassToCount,bool bIgnorePendingKill=false)
```

AST · строки 269–281

```
271 Объявляет — int32 Count = 0;
272 Цикл — for( int32 i=0; i<Num(); ++i )
274   Объявляет — UObject* SelectedObject = GetSelectedObject(i);
275   Если ( SelectedObject && SelectedObject->IsA(ClassToCount) && !(bIgnorePendingKill && !IsValidChecked(SelectedObject)) )
277     Операция — ++Count
280 Возвращает Count
```

<a id="sym-1142038"></a>

## USelection::IsClassSelected

Source/Editor/UnrealEd/Public/Selection.h, строка 283 · prototype

```
bool USelection::IsClassSelected(UClass * Class) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132846)

<a id="sym-1142039"></a>

## USelection::Serialize

Source/Editor/UnrealEd/Public/Selection.h, строка 286 · prototype

```
void USelection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132847)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1142040"></a>

## USelection::Modify

Source/Editor/UnrealEd/Public/Selection.h, строка 287 · prototype

```
bool USelection::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132848)

<a id="sym-1142041"></a>

## USelection::GetSelectedObjects

Source/Editor/UnrealEd/Public/Selection.h, строка 298 · function

```
int32 USelection::GetSelectedObjects(TArray<T * > & OutSelectedObjects)
```

AST · строки 298–310

```
300 Вызывает OutSelectedObjects.Empty(Num())
301 Цикл — for (int32 Idx = 0; Idx < Num(); ++Idx)
303   Объявляет — UObject* SelectedObject = GetSelectedObject(Idx);
304   Если (SelectedObject && SelectedObject->IsA(T::StaticClass()))
306     Вызывает OutSelectedObjects.Add((T*)SelectedObject)
309 Возвращает OutSelectedObjects.Num()
```

<a id="sym-1142042"></a>

## USelection::GetSelectedObjects

Source/Editor/UnrealEd/Public/Selection.h, строка 312 · function

```
int32 USelection::GetSelectedObjects(TArray<TWeakObjectPtr<UObject>> & OutSelectedObjects)
```

AST · строки 312–324

```
314 Вызывает OutSelectedObjects.Empty(Num())
315 Цикл — for (int32 Idx = 0; Idx < Num(); ++Idx)
317   Объявляет — UObject* SelectedObject = GetSelectedObject(Idx);
318   Если (SelectedObject)
320     Вызывает OutSelectedObjects.Add(SelectedObject)
323 Возвращает OutSelectedObjects.Num()
```

<a id="sym-1142043"></a>

## USelection::GetSelectedObjects

Source/Editor/UnrealEd/Public/Selection.h, строка 326 · function

```
int32 USelection::GetSelectedObjects(UClass * FilterClass,TArray<UObject * > & OutSelectedObjects)
```

AST · строки 326–338

```
328 Вызывает OutSelectedObjects.Empty(Num())
329 Цикл — for (int32 Idx = 0; Idx < Num(); ++Idx)
331   Объявляет — UObject* SelectedObject = GetSelectedObject(Idx);
332   Если (SelectedObject && SelectedObject->IsA(FilterClass))
334     Вызывает OutSelectedObjects.Add(SelectedObject)
337 Возвращает OutSelectedObjects.Num()
```

<a id="sym-1142044"></a>

## USelection::Initialize

Source/Editor/UnrealEd/Public/Selection.h, строка 342 · prototype

```
void USelection::Initialize(TSharedRef<ISelectionElementBridge> && InSelectionElementBridge)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132826)

Комментарий исходника

```
Initializes the selection set with its typed element bridge
```

<a id="sym-1142045"></a>

## USelection::IsValidObjectToSelect

Source/Editor/UnrealEd/Public/Selection.h, строка 344 · prototype

```
bool USelection::IsValidObjectToSelect(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132834)

<a id="sym-1142046"></a>

## USelection::GetObjectForElementHandle

Source/Editor/UnrealEd/Public/Selection.h, строка 345 · prototype

```
UObject * USelection::GetObjectForElementHandle(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132835)

<a id="sym-1142047"></a>

## USelection::OnElementListSyncEvent

Source/Editor/UnrealEd/Public/Selection.h, строка 347 · prototype

```
void USelection::OnElementListSyncEvent(const FTypedElementList & InElementList,FTypedElementList::FLegacySync::ESyncType InSyncType,const FTypedElementHandle & InElementHandle,bool bIsWithinBatchOperation)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132836)

<a id="sym-1142048"></a>

## USelection::IsSelected

Source/Editor/UnrealEd/Public/Selection.h, строка 359 · function

```
bool USelection::IsSelected() const
```

Возвращает результат UObject::IsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает UObject::IsSelected()
```

<a id="sym-1142049"></a>

## FGenericSelectionFilter::IsObjectValid

Source/Editor/UnrealEd/Public/Selection.h, строка 370 · function

```
bool FGenericSelectionFilter::IsObjectValid(const UObject * InObject) const
```

Результат определяет оператор != для левого операнда InObject и правого операнда nullptr.

AST · строки 370–373

```
372 Возвращает InObject != nullptr
```

<a id="sym-1142050"></a>

## TSelectionIterator::TSelectionIterator

Source/Editor/UnrealEd/Public/Selection.h, строка 384 · function

```
TSelectionIterator::TSelectionIterator(USelection & InSelection)
```

AST · строки 384–389

```
385 Инициализирует — : Selection( InSelection ) , Filter( SelectionFilter() )
388 Вызывает Reset()
```

<a id="sym-1142051"></a>

## TSelectionIterator::operator ++

Source/Editor/UnrealEd/Public/Selection.h, строка 392 · function

```
void TSelectionIterator::operator ++()
```

AST · строки 392–410

```
394 Цикл с условием — while ( true )
396   Операция — ++Index
399   Если ( !IsIndexValid() )
401     Завершает вызов без значения
405   Если ( IsObjectValid() )
407     Завершает вызов без значения
```

<a id="sym-1142052"></a>

## TSelectionIterator::operator *

Source/Editor/UnrealEd/Public/Selection.h, строка 413 · function

```
UObject * TSelectionIterator::operator *() const
```

Возвращает результат GetCurrentObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает GetCurrentObject()
```

<a id="sym-1142053"></a>

## TSelectionIterator::operator ->

Source/Editor/UnrealEd/Public/Selection.h, строка 419 · function

```
UObject * TSelectionIterator::operator ->() const
```

Возвращает результат GetCurrentObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает GetCurrentObject()
```

<a id="sym-1142054"></a>

## TSelectionIterator::operator bool

Source/Editor/UnrealEd/Public/Selection.h, строка 425 · function

```
TSelectionIterator::operator bool() const
```

Возвращает результат IsIndexValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 425–428

```
427 Возвращает IsIndexValid()
```

<a id="sym-1142055"></a>

## TSelectionIterator::Reset

Source/Editor/UnrealEd/Public/Selection.h, строка 431 · function

```
void TSelectionIterator::Reset()
```

AST · строки 431–435

```
433 Записывает в Index значение -1
434 Операция — ++( *this )
```

<a id="sym-1142056"></a>

## TSelectionIterator::GetIndex

Source/Editor/UnrealEd/Public/Selection.h, строка 438 · function

```
int32 TSelectionIterator::GetIndex() const
```

AST · строки 438–441

```
440 Возвращает Index
```

<a id="sym-1142057"></a>

## TSelectionIterator::GetCurrentObject

Source/Editor/UnrealEd/Public/Selection.h, строка 444 · function

```
UObject * TSelectionIterator::GetCurrentObject() const
```

Возвращает результат Selection.GetSelectedObject с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает Selection.GetSelectedObject(Index)
```

<a id="sym-1142058"></a>

## TSelectionIterator::IsObjectValid

Source/Editor/UnrealEd/Public/Selection.h, строка 449 · function

```
bool TSelectionIterator::IsObjectValid() const
```

AST · строки 449–452

```
451 Возвращает Filter.IsObjectValid( GetCurrentObject() )
```

<a id="sym-1142059"></a>

## TSelectionIterator::IsIndexValid

Source/Editor/UnrealEd/Public/Selection.h, строка 454 · function

```
bool TSelectionIterator::IsIndexValid() const
```

AST · строки 454–457

```
456 Возвращает Index >= 0 && Index < Selection.Num()
```

<a id="sym-1142060"></a>

## FSelectionIterator::FSelectionIterator

Source/Editor/UnrealEd/Public/Selection.h, строка 468 · function

```
FSelectionIterator::FSelectionIterator(USelection & InSelection)
```

AST · строки 468–470

```
469 Инициализирует — : TSelectionIterator<FGenericSelectionFilter>( InSelection )
470 Пустое тело функции.
```

<a id="sym-1142061"></a>

## FSelectedEditableComponentFilter::IsObjectValid

Source/Editor/UnrealEd/Public/Selection.h, строка 477 · function

```
bool FSelectedEditableComponentFilter::IsObjectValid(const UObject * Object) const
```

AST · строки 477–484

```
479 Если (const UActorComponent* Comp = Cast<UActorComponent>( Object ))
481   Возвращает Comp->IsEditableWhenInherited()
483 Возвращает false
```

<a id="sym-1142062"></a>

## FSelectedEditableComponentIterator::FSelectedEditableComponentIterator

Source/Editor/UnrealEd/Public/Selection.h, строка 493 · function

```
FSelectedEditableComponentIterator::FSelectedEditableComponentIterator(USelection & InSelection)
```

AST · строки 493–495

```
494 Инициализирует — : TSelectionIterator<FSelectedEditableComponentFilter>(InSelection)
495 Пустое тело функции.
```

<a id="sym-1142063"></a>

## FDeselectedActorsEvent::FDeselectedActorsEvent

Source/Editor/UnrealEd/Public/Selection.h, строка 501 · function

```
FDeselectedActorsEvent::FDeselectedActorsEvent(const TArray<AActor * > & InDeselectedActors)
```

AST · строки 501–503

```
502 Инициализирует — : DeselectedActors(InDeselectedActors)
503 Пустое тело функции.
```

<a id="sym-1142064"></a>

## FDeselectedActorsEvent::~FDeselectedActorsEvent

Source/Editor/UnrealEd/Public/Selection.h, строка 505 · prototype

```
FDeselectedActorsEvent::~FDeselectedActorsEvent()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132849)

<a id="sym-1142065"></a>

## FDefaultCookedFilePackageWriter::FDefaultCookedFilePackageWriter

Source/Editor/UnrealEd/Public/Serialization/DefaultCookedFilePackageWriter.h, строка 17 · prototype

```
FDefaultCookedFilePackageWriter::FDefaultCookedFilePackageWriter(const FString & InBaseFilename)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132850)

<a id="sym-1142066"></a>

## FDefaultCookedFilePackageWriter::WritePackageData

Source/Editor/UnrealEd/Public/Serialization/DefaultCookedFilePackageWriter.h, строка 19 · prototype

```
void FDefaultCookedFilePackageWriter::WritePackageData(const IPackageWriter::FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132851)

<a id="sym-1142067"></a>

## FDefaultCookedFilePackageWriter::WriteBulkData

Source/Editor/UnrealEd/Public/Serialization/DefaultCookedFilePackageWriter.h, строка 20 · prototype

```
void FDefaultCookedFilePackageWriter::WriteBulkData(const IPackageWriter::FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132852)

<a id="sym-1142068"></a>

## FDefaultCookedFilePackageWriter::CommitPackageInternal

Source/Editor/UnrealEd/Public/Serialization/DefaultCookedFilePackageWriter.h, строка 23 · prototype

```
void FDefaultCookedFilePackageWriter::CommitPackageInternal(FPackageWriterRecords::FPackage && BaseRecord,const FCommitPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132853)

<a id="sym-1142069"></a>

## FDefaultCookedFilePackageWriter::ConstructRecord

Source/Editor/UnrealEd/Public/Serialization/DefaultCookedFilePackageWriter.h, строка 25 · prototype

```
FPackageWriterRecords::FPackage * FDefaultCookedFilePackageWriter::ConstructRecord()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132854)

<a id="sym-1142070"></a>

## FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 33 · prototype

```
FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters(FRecord & InRecord,const IPackageWriter::FCommitPackageInfo & InInfo,TMap<FName,TRefCountPtr<FPackageHashes>> * InAllPackageHashes,FCriticalSection * InPackageHashesLock,bool bInProvidePerPackageResult)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132855)

<a id="sym-1142071"></a>

## FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 39 · prototype

```
FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters(FRecord & InRecord,const IPackageWriter::FCommitPackageInfo & InInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132856)

<a id="sym-1142072"></a>

## FFilePackageWriterUtil::WritePackage

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 43 · prototype

```
void FFilePackageWriterUtil::WritePackage(FWritePackageParameters & Parameters)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132857)

<a id="sym-1142073"></a>

## FFilePackageWriterUtil::AsyncSave

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 63 · prototype

```
void FFilePackageWriterUtil::AsyncSave(FWritePackageParameters & Parameters)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132858)

<a id="sym-1142074"></a>

## FFilePackageWriterUtil::CollectForSavePackageData

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 64 · prototype

```
void FFilePackageWriterUtil::CollectForSavePackageData(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132859)

<a id="sym-1142075"></a>

## FFilePackageWriterUtil::CollectForSaveBulkData

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 65 · prototype

```
void FFilePackageWriterUtil::CollectForSaveBulkData(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132860)

<a id="sym-1142076"></a>

## FFilePackageWriterUtil::CollectForSaveLinkerAdditionalDataRecords

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 66 · prototype

```
void FFilePackageWriterUtil::CollectForSaveLinkerAdditionalDataRecords(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132861)

<a id="sym-1142077"></a>

## FFilePackageWriterUtil::CollectForSaveAdditionalFileRecords

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 67 · prototype

```
void FFilePackageWriterUtil::CollectForSaveAdditionalFileRecords(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132862)

<a id="sym-1142078"></a>

## FFilePackageWriterUtil::CollectForSaveExportsFooter

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 68 · prototype

```
void FFilePackageWriterUtil::CollectForSaveExportsFooter(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132863)

<a id="sym-1142079"></a>

## FFilePackageWriterUtil::CollectForSaveExportsPackageTrailer

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 69 · prototype

```
void FFilePackageWriterUtil::CollectForSaveExportsPackageTrailer(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132864)

<a id="sym-1142080"></a>

## FFilePackageWriterUtil::CollectForSaveExportsBuffers

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 70 · prototype

```
void FFilePackageWriterUtil::CollectForSaveExportsBuffers(FRecord & Record,FCommitContext & Context)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132865)

<a id="sym-1142081"></a>

## FFilePackageWriterUtil::AsyncSaveOutputFiles

Source/Editor/UnrealEd/Public/Serialization/FilePackageWriterUtil.h, строка 71 · prototype

```
void FFilePackageWriterUtil::AsyncSaveOutputFiles(FCommitContext & Context,TMap<FName,TRefCountPtr<FPackageHashes>> * AllPackageHashes,FCriticalSection * PackageHashesLock,bool bProvidePerPackageResult)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132866)

<a id="sym-1142082"></a>

## UBlueprintEditorProjectSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Settings/BlueprintEditorProjectSettings.h, строка 109 · prototype

```
void UBlueprintEditorProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132869)

Комментарий исходника

```
UObject interface
```

<a id="sym-1142083"></a>

## UEditorProjectAppearanceSettings::UEditorProjectAppearanceSettings

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 62 · prototype

```
UEditorProjectAppearanceSettings::UEditorProjectAppearanceSettings(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132900)

<a id="sym-1142084"></a>

## UEditorProjectAppearanceSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 66 · prototype

```
void UEditorProjectAppearanceSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132901)

Комментарий исходника

```
Called when a property on this object is changed
```

<a id="sym-1142085"></a>

## UEditorProjectAppearanceSettings::PostInitProperties

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 67 · prototype

```
void UEditorProjectAppearanceSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132903)

<a id="sym-1142086"></a>

## FMode2DLayer::FMode2DLayer

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 138 · function

```
GENERATED_USTRUCT_BODY () FMode2DLayer::FMode2DLayer()
```

AST · строки 138–141

```
139 Инициализирует — : Name(TEXT("Default")) , Depth(0)
141 Пустое тело функции.
```

<a id="sym-1142087"></a>

## FMode2DLayer::FMode2DLayer

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 143 · function

```
FMode2DLayer::FMode2DLayer(FString InName,float InDepth)
```

AST · строки 143–146

```
144 Инициализирует — : Name(InName) , Depth(InDepth)
146 Пустое тело функции.
```

<a id="sym-1142088"></a>

## ULevelEditor2DSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 192 · prototype

```
void ULevelEditor2DSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132905)

Комментарий исходника

```
UObject interface
```

<a id="sym-1142089"></a>

## ULevelEditorProjectSettings::ULevelEditorProjectSettings

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 212 · prototype

```
ULevelEditorProjectSettings::ULevelEditorProjectSettings(const class FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132907)

<a id="sym-1142090"></a>

## ULevelEditorProjectSettings::PostInitProperties

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 214 · prototype

```
void ULevelEditorProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132908)

Комментарий исходника

```
UObject interface
```

<a id="sym-1142091"></a>

## ULevelEditorProjectSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 215 · prototype

```
void ULevelEditorProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132909)

<a id="sym-1142092"></a>

## UEditorPerformanceProjectSettings::ExportResolutionValuesToConsoleVariables

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 263 · prototype

```
void UEditorPerformanceProjectSettings::ExportResolutionValuesToConsoleVariables()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132913)

<a id="sym-1142093"></a>

## UEditorPerformanceProjectSettings::PostInitProperties

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 267 · prototype

```
void UEditorPerformanceProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132911)

Комментарий исходника

```
UObject interface
```

<a id="sym-1142094"></a>

## UEditorPerformanceProjectSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 268 · prototype

```
void UEditorPerformanceProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132912)

<a id="sym-1142095"></a>

## UDDCProjectSettings::UDDCProjectSettings

Source/Editor/UnrealEd/Public/Settings/EditorProjectSettings.h, строка 302 · function

```
UDDCProjectSettings::UDDCProjectSettings()
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1142096"></a>

## FRecentProjectFile::FRecentProjectFile

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 35 · function

```
FRecentProjectFile::FRecentProjectFile()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1142097"></a>

## FRecentProjectFile::FRecentProjectFile

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 38 · function

```
FRecentProjectFile::FRecentProjectFile(const FString & InProjectName,FDateTime InLastOpenTime)
```

AST · строки 38–41

```
39 Инициализирует — : ProjectName(InProjectName) , LastOpenTime(InLastOpenTime)
41 Пустое тело функции.
```

<a id="sym-1142098"></a>

## FRecentProjectFile::operator ==

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 43 · function

```
bool FRecentProjectFile::operator ==(const FRecentProjectFile & Other) const
```

Результат определяет оператор == для левого операнда ProjectName и правого операнда Other.ProjectName.

AST · строки 43–46

```
45 Возвращает ProjectName == Other.ProjectName
```

<a id="sym-1142099"></a>

## FRecentProjectFile::operator ==

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 48 · function

```
bool FRecentProjectFile::operator ==(const FString & OtherProjectName) const
```

Результат определяет оператор == для левого операнда ProjectName и правого операнда OtherProjectName.

AST · строки 48–51

```
50 Возвращает ProjectName == OtherProjectName
```

<a id="sym-1142100"></a>

## UEditorSettings::OnMostRecentProjectSettingChanged

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 131 · function

```
FOnMostRecentProjectSettingChanged & UEditorSettings::OnMostRecentProjectSettingChanged()
```

Границы Ctags · строки 131–131

```
131 Возвращает OnMostRecentProjectSettingChangedDelegate
```

<a id="sym-1142101"></a>

## UEditorSettings::LoadScalabilityBenchmark

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 166 · prototype

```
void UEditorSettings::LoadScalabilityBenchmark()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132918)

Комментарий исходника

```
Load the engine scalability benchmark results. Performs a benchmark if not yet valid.
```

<a id="sym-1142102"></a>

## UEditorSettings::AutoApplyScalabilityBenchmark

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 169 · prototype

```
void UEditorSettings::AutoApplyScalabilityBenchmark()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132919)

Комментарий исходника

```
Auto detects and applies the scalability benchmark
```

<a id="sym-1142103"></a>

## UEditorSettings::IsScalabilityBenchmarkValid

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 172 · prototype

```
bool UEditorSettings::IsScalabilityBenchmarkValid() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132920)

Комментарий исходника

```
@return true if the scalability benchmark is valid
```

<a id="sym-1142104"></a>

## UEditorSettings::CanEditChange

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 175 · prototype

```
bool UEditorSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132916)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1142105"></a>

## UEditorSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Settings/EditorSettings.h, строка 176 · prototype

```
void UEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132917)

<a id="sym-1142106"></a>

## FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 12 · function

```
FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1142107"></a>

## FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 13 · prototype

```
FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings(float Speed)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132991)

<a id="sym-1142108"></a>

## FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 14 · prototype

```
FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings(float Speed,float Min,float Max)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132992)

<a id="sym-1142109"></a>

## FEditorViewportCameraSpeedSettings::FromUIRange

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 18 · prototype

```
FEditorViewportCameraSpeedSettings FEditorViewportCameraSpeedSettings::FromUIRange(float Speed,float UIMin,float UIMax)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132993)

Комментарий исходника

```
Provides a speed range where the min & max allow for the specified UI Min and Max.
```

<a id="sym-1142110"></a>

## FEditorViewportCameraSpeedSettings::GetCurrentSpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 20 · prototype

```
float FEditorViewportCameraSpeedSettings::GetCurrentSpeed() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132994)

<a id="sym-1142111"></a>

## FEditorViewportCameraSpeedSettings::SetCurrentSpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 21 · prototype

```
void FEditorViewportCameraSpeedSettings::SetCurrentSpeed(float NewSpeed)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132995)

<a id="sym-1142112"></a>

## FEditorViewportCameraSpeedSettings::GetAbsoluteMinSpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 23 · prototype

```
float FEditorViewportCameraSpeedSettings::GetAbsoluteMinSpeed() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132996)

<a id="sym-1142113"></a>

## FEditorViewportCameraSpeedSettings::GetAbsoluteMaxSpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 24 · prototype

```
float FEditorViewportCameraSpeedSettings::GetAbsoluteMaxSpeed() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132998)

<a id="sym-1142114"></a>

## FEditorViewportCameraSpeedSettings::GetMinUISpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 26 · prototype

```
float FEditorViewportCameraSpeedSettings::GetMinUISpeed() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132997)

<a id="sym-1142115"></a>

## FEditorViewportCameraSpeedSettings::GetMaxUISpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 27 · prototype

```
float FEditorViewportCameraSpeedSettings::GetMaxUISpeed() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132999)

<a id="sym-1142116"></a>

## FEditorViewportCameraSpeedSettings::SetAbsoluteSpeedRange

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 33 · prototype

```
void FEditorViewportCameraSpeedSettings::SetAbsoluteSpeedRange(float NewMinSpeed,float NewMaxSpeed)
```

[Разбор связанной реализации](symbols-1133.md#sym-1133000)

Комментарий исходника

```
Sets the minimum & maximum speed.
Adjusts the current speed & UI speed range as necessary.
```

<a id="sym-1142117"></a>

## FEditorViewportCameraSpeedSettings::SetUISpeedRange

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 39 · prototype

```
void FEditorViewportCameraSpeedSettings::SetUISpeedRange(float NewMinSpeed,float NewMaxSpeed)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133001)

Комментарий исходника

```
Sets the minimum & maximum UI speed.
Constrained by the current Min & Max.
```

<a id="sym-1142118"></a>

## FEditorViewportCameraSpeedSettings::GetRelativeSpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 42 · prototype

```
float FEditorViewportCameraSpeedSettings::GetRelativeSpeed() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133002)

Комментарий исходника

```
Get the camera speed relative to the min & max, ranging from 0..1
```

<a id="sym-1142119"></a>

## FEditorViewportCameraSpeedSettings::SetRelativeSpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 45 · prototype

```
void FEditorViewportCameraSpeedSettings::SetRelativeSpeed(float RelativeSpeed)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133003)

Комментарий исходника

```
Set the camera speed with a 0..1 value relative to the min & max
```

<a id="sym-1142120"></a>

## FEditorViewportCameraSpeedSettings::GetRelativeUISpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 48 · prototype

```
float FEditorViewportCameraSpeedSettings::GetRelativeUISpeed() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133004)

Комментарий исходника

```
Get the camera speed relative to the min & max, ranging from 0..1
```

<a id="sym-1142121"></a>

## FEditorViewportCameraSpeedSettings::SetRelativeUISpeed

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 51 · prototype

```
void FEditorViewportCameraSpeedSettings::SetRelativeUISpeed(float RelativeUISpeed)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133005)

Комментарий исходника

```
Set the camera speed with a 0..1 value relative to the min & max
```

<a id="sym-1142122"></a>

## FEditorViewportCameraSpeedSettings::GetLowSpeedWarningThreshold

Source/Editor/UnrealEd/Public/Settings/EditorViewportSettings.h, строка 54 · prototype

```
float FEditorViewportCameraSpeedSettings::GetLowSpeedWarningThreshold() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133006)

Комментарий исходника

```
Get the threshold used to warn the user about low camera speed
```

<a id="sym-1142123"></a>

## FShaderStatsFunctions::GatherShaderAnalytics

Source/Editor/UnrealEd/Public/ShaderStats.h, строка 12 · prototype

```
void FShaderStatsFunctions::GatherShaderAnalytics(TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133178)

<a id="sym-1142124"></a>

## FShaderStatsFunctions::WriteShaderStats

Source/Editor/UnrealEd/Public/ShaderStats.h, строка 13 · prototype

```
void FShaderStatsFunctions::WriteShaderStats()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133179)

<a id="sym-1142125"></a>

## FSheetData::GetRowCount

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 170 · prototype

```
int32 FSheetData::GetRowCount() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133195)

<a id="sym-1142126"></a>

## FSheetData::GetStringForCell

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 173 · prototype

```
FString & FSheetData::GetStringForCell(const int32 Column,const int32 Row)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133196)

Комментарий исходника

```
Gets the string representing the cell at the given row and column, adding cells if necessary to do so
```

<a id="sym-1142127"></a>

## FSheetData::GetObjectRowCount

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 176 · prototype

```
int32 FSheetData::GetObjectRowCount(const int32 StartingColumn,const int32 StartingRow,const int32 MaxRows)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133197)

Комментарий исходника

```
Get the number of rows used by an object in the sheet data at the given starting column and row
```

<a id="sym-1142128"></a>

## FSheetData::FillFromSheet

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 179 · prototype

```
bool FSheetData::FillFromSheet(const FString & InSheetText,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133198)

Комментарий исходника

```
Fill the sheet data based on data copied from a spreadsheet
```

<a id="sym-1142129"></a>

## USheetSerializationSubSystem::Get

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 212 · prototype

```
USheetSerializationSubSystem * USheetSerializationSubSystem::Get()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133199)

Комментарий исходника

```
Gets the singleton
```

<a id="sym-1142130"></a>

## USheetSerializationSubSystem::Initialize

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 214 · prototype

```
void USheetSerializationSubSystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133200)

<a id="sym-1142131"></a>

## USheetSerializationSubSystem::Deinitialize

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 215 · prototype

```
void USheetSerializationSubSystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133201)

<a id="sym-1142132"></a>

## USheetSerializationSubSystem::RegisterHeaderGetter

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 218 · prototype

```
void USheetSerializationSubSystem::RegisterHeaderGetter(const FString & PropertyClassName,const FFillHeadersFromProperty & GetHeaderFromProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133202)

Комментарий исходника

```
Register the function to get column headers from the given property class
```

<a id="sym-1142133"></a>

## USheetSerializationSubSystem::RegisterCellGetter

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 221 · prototype

```
void USheetSerializationSubSystem::RegisterCellGetter(const FString & PropertyClassName,const FFillCellsFromProperty & GetCellsFromProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133203)

Комментарий исходника

```
Register the function to get cell values from the given property class
```

<a id="sym-1142134"></a>

## USheetSerializationSubSystem::RegisterPropertySetter

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 224 · prototype

```
void USheetSerializationSubSystem::RegisterPropertySetter(const FString & PropertyClassName,const FSetPropertyFromCells & SetPropertyFromCells)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133204)

Комментарий исходника

```
Register the function to set the value of the given property class from cell values
```

<a id="sym-1142135"></a>

## USheetSerializationSubSystem::UnregisterHeaderGetter

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 227 · prototype

```
void USheetSerializationSubSystem::UnregisterHeaderGetter(const FString & PropertyClassName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133205)

Комментарий исходника

```
Unregister the function to get column headers from the given property class
```

<a id="sym-1142136"></a>

## USheetSerializationSubSystem::UnregisterCellGetter

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 230 · prototype

```
void USheetSerializationSubSystem::UnregisterCellGetter(const FString & PropertyClassName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133206)

Комментарий исходника

```
Unregister the function to get cell values from the given property class
```

<a id="sym-1142137"></a>

## USheetSerializationSubSystem::UnregisterPropertySetter

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 233 · prototype

```
void USheetSerializationSubSystem::UnregisterPropertySetter(const FString & PropertyClassName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133207)

Комментарий исходника

```
Unregister the function to set the value of the given property class from cell values
```

<a id="sym-1142138"></a>

## USheetSerializationSubSystem::ExportForSheet

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 237 · prototype

```
FString USheetSerializationSubSystem::ExportForSheet(TArray<FDataTableRowData> & Rows,UDataTable * DataTable,const bool IncludeHeaders=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133208)

Комментарий исходника

```
Serialize the specified rows from the given data table into a format able to be pasted into a spreadsheet, optionally including headers
```

<a id="sym-1142139"></a>

## USheetSerializationSubSystem::ImportFromSheet

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 240 · prototype

```
bool USheetSerializationSubSystem::ImportFromSheet(const FString & SheetText,UDataTable * DataTable,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133209)

Комментарий исходника

```
Deserialize clipboard text from a spreadsheet into the given data table, replacing all of its contents with that from the spreadsheet
```

<a id="sym-1142140"></a>

## USheetSerializationSubSystem::ImportRowFromSheet

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 244 · prototype

```
bool USheetSerializationSubSystem::ImportRowFromSheet(const FString & SheetText,UDataTable * DataTable,FName & OutRowName,uint8 * RowPtr,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133210)

Комментарий исходника

```
Deserialize clipboard text from a spreadsheet into a single row of the given data table, replacing the row's contents with that from the spreadsheet
Does not change the row's name, but outputs the new desired row name so that it may be changed separately.
```

<a id="sym-1142141"></a>

## USheetSerializationSubSystem::EscapeIfNecessary

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 248 · prototype

```
FString & USheetSerializationSubSystem::EscapeIfNecessary(FString & CellData,bool * OutModified=nullptr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133211)

Комментарий исходника

```
Escape the cell data for proper spreadsheet formatting
```

<a id="sym-1142142"></a>

## USheetSerializationSubSystem::UnEscapeIfNecessary

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 251 · prototype

```
FString & USheetSerializationSubSystem::UnEscapeIfNecessary(FString & CellData,bool * OutModified=nullptr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133212)

Комментарий исходника

```
Unescape the cell data coming from a spreadsheet
```

<a id="sym-1142143"></a>

## USheetSerializationSubSystem::FillHeadersFromStruct

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 255 · prototype

```
int32 USheetSerializationSubSystem::FillHeadersFromStruct(FSheetData & SheetData,const UStruct * InStruct,const FString * ParentName=nullptr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133213)

Комментарий исходника

```
Fill headers into the sheet data for the given struct, returning the number of columns used
```

<a id="sym-1142144"></a>

## USheetSerializationSubSystem::FillHeadersFromProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 258 · prototype

```
int32 USheetSerializationSubSystem::FillHeadersFromProperty(FSheetData & SheetData,const FProperty * InProperty,const FProperty * ParentProperty,const FString * ParentName=nullptr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133214)

Комментарий исходника

```
Fill headers into the sheet data for the given property, returning the number of columns used
```

<a id="sym-1142145"></a>

## USheetSerializationSubSystem::FillCellsFromObject

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 262 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromObject(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const UStruct * RowStruct)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133215)

Комментарий исходника

```
Fill cell values into the sheet data for the given object, returning the number of rows used
```

<a id="sym-1142146"></a>

## USheetSerializationSubSystem::FillCellsFromProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 265 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromProperty(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133216)

Комментарий исходника

```
Fill cell values into the sheet data for the given property, returning the number of rows used
```

<a id="sym-1142147"></a>

## USheetSerializationSubSystem::SetObjectFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 269 · prototype

```
void USheetSerializationSubSystem::SetObjectFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const UStruct * RowStruct)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133217)

Комментарий исходника

```
Sets the value for the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142148"></a>

## USheetSerializationSubSystem::SetPropertyFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 272 · prototype

```
void USheetSerializationSubSystem::SetPropertyFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133218)

Комментарий исходника

```
Sets the value for the property of the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142149"></a>

## USheetSerializationSubSystem::FillHeadersFromStructProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 276 · prototype

```
int32 USheetSerializationSubSystem::FillHeadersFromStructProperty(FSheetData & SheetData,const FProperty * InProperty,const FString & DefaultPropName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133219)

Комментарий исходника

```
Fill headers into the sheet data for the given FStructProperty, returning the number of columns used
```

<a id="sym-1142150"></a>

## USheetSerializationSubSystem::FillHeadersFromArrayProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 279 · prototype

```
int32 USheetSerializationSubSystem::FillHeadersFromArrayProperty(FSheetData & SheetData,const FProperty * InProperty,const FString & DefaultPropName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133220)

Комментарий исходника

```
Fill headers into the sheet data for the given FArrayProperty, returning the number of columns used
```

<a id="sym-1142151"></a>

## USheetSerializationSubSystem::FillHeadersFromSetProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 282 · prototype

```
int32 USheetSerializationSubSystem::FillHeadersFromSetProperty(FSheetData & SheetData,const FProperty * InProperty,const FString & DefaultPropName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133221)

Комментарий исходника

```
Fill headers into the sheet data for the given FSetProperty, returning the number of columns used
```

<a id="sym-1142152"></a>

## USheetSerializationSubSystem::FillHeadersFromMapProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 285 · prototype

```
int32 USheetSerializationSubSystem::FillHeadersFromMapProperty(FSheetData & SheetData,const FProperty * InProperty,const FString & DefaultPropName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133222)

Комментарий исходника

```
Fill headers into the sheet data for the given FMapProperty, returning the number of columns used
```

<a id="sym-1142153"></a>

## USheetSerializationSubSystem::FillCellsFromStructProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 289 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromStructProperty(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133223)

Комментарий исходника

```
Fill cell values into the sheet data for the given FStructProperty, returning the number of rows used
```

<a id="sym-1142154"></a>

## USheetSerializationSubSystem::FillCellsFromArrayProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 292 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromArrayProperty(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133224)

Комментарий исходника

```
Fill cell values into the sheet data for the given FArrayProperty, returning the number of rows used
```

<a id="sym-1142155"></a>

## USheetSerializationSubSystem::FillCellsFromSetProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 295 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromSetProperty(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133225)

Комментарий исходника

```
Fill cell values into the sheet data for the given FSetProperty, returning the number of rows used
```

<a id="sym-1142156"></a>

## USheetSerializationSubSystem::FillCellsFromMapProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 298 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromMapProperty(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133226)

Комментарий исходника

```
Fill cell values into the sheet data for the given FMapProperty, returning the number of rows used
```

<a id="sym-1142157"></a>

## USheetSerializationSubSystem::FillCellsFromStringProperty

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 301 · prototype

```
int32 USheetSerializationSubSystem::FillCellsFromStringProperty(FSheetData & SheetData,const FIntPoint StartingPosition,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133227)

Комментарий исходника

```
Fill cell values into the sheet data for the given FStrProperty, returning the number of rows used
```

<a id="sym-1142158"></a>

## USheetSerializationSubSystem::SetStructPropertyFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 305 · prototype

```
void USheetSerializationSubSystem::SetStructPropertyFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133228)

Комментарий исходника

```
Sets the value for the FStructProperty of the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142159"></a>

## USheetSerializationSubSystem::SetArrayPropertyFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 308 · prototype

```
void USheetSerializationSubSystem::SetArrayPropertyFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133229)

Комментарий исходника

```
Sets the value for the FArrayProperty of the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142160"></a>

## USheetSerializationSubSystem::SetSetPropertyFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 311 · prototype

```
void USheetSerializationSubSystem::SetSetPropertyFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133230)

Комментарий исходника

```
Sets the value for the FSetProperty of the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142161"></a>

## USheetSerializationSubSystem::SetMapPropertyFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 314 · prototype

```
void USheetSerializationSubSystem::SetMapPropertyFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133231)

Комментарий исходника

```
Sets the value for the FMapProperty of the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142162"></a>

## USheetSerializationSubSystem::SetStringPropertyFromCells

Source/Editor/UnrealEd/Public/SheetSerialization.h, строка 317 · prototype

```
void USheetSerializationSubSystem::SetStringPropertyFromCells(FSheetData & SheetData,const FIntPoint StartingPosition,int32 ObjectRowCount,void * InObject,UObject * Parent,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133232)

Комментарий исходника

```
Sets the value for the FStrProperty of the object based on cells from the sheet data at the given starting position
```

<a id="sym-1142163"></a>

## FSkinWeightsUtilities::ImportAlternateSkinWeight

Source/Editor/UnrealEd/Public/SkinWeightsUtilities.h, строка 30 · prototype

```
bool FSkinWeightsUtilities::ImportAlternateSkinWeight(USkeletalMesh * SkeletalMesh,const FString & Path,int32 TargetLODIndex,const FName & ProfileName,const bool bIsReimport)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133270)

Комментарий исходника

```
This function import a new set of skin weights for a specified LOD. Return true if the weights are successfully updates.
If it return false, nothing in the skeletal skin weights was modified.

@param SkeletalMesh - The skeletal mesh to operate on.
@param Path - The file path to import the weight from
@Param TargetLODIndex - The LODIndex to imp[ort the skin weight
@Param ProfileName - The name of the profile to associate the imported skin weight
@param bReregisterComponent - if true the component using the skeletal mesh will all be re register.
```

<a id="sym-1142164"></a>

## FSkinWeightsUtilities::ReimportAlternateSkinWeight

Source/Editor/UnrealEd/Public/SkinWeightsUtilities.h, строка 40 · prototype

```
bool FSkinWeightsUtilities::ReimportAlternateSkinWeight(USkeletalMesh * SkeletalMesh,int32 TargetLODIndex)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133274)

Комментарий исходника

```
This function reimport all skin weights profile for a specified LOD. Return true if the weights are successfully updates.
If it return false, nothing in the skeletal skin weights was modified.

@param SkeletalMesh - The skeletal mesh to operate on.
@Param TargetLODIndex - The LODIndex to imp[ort the skin weight
@param bReregisterComponent - if true the component using the skeletal mesh will all be re register.
```

<a id="sym-1142165"></a>

## FSkinWeightsUtilities::RemoveSkinnedWeightProfileData

Source/Editor/UnrealEd/Public/SkinWeightsUtilities.h, строка 42 · prototype

```
bool FSkinWeightsUtilities::RemoveSkinnedWeightProfileData(USkeletalMesh * SkeletalMesh,const FName & ProfileName,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133275)

<a id="sym-1142166"></a>

## FSkinWeightsUtilities::PickSkinWeightPath

Source/Editor/UnrealEd/Public/SkinWeightsUtilities.h, строка 47 · prototype

```
FString FSkinWeightsUtilities::PickSkinWeightPath(int32 LODIndex,USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133276)

Комментарий исходника

```
Ask user a file path for a particular LOD
```

<a id="sym-1142167"></a>

## FSkinWeightsUtilities::FSkinWeightsUtilities

Source/Editor/UnrealEd/Public/SkinWeightsUtilities.h, строка 49 · function

```
FSkinWeightsUtilities::FSkinWeightsUtilities()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1142168"></a>

## FSnappingUtils::IsSnappingActive

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 19 · prototype

```
bool FSnappingUtils::IsSnappingActive()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133331)

Комментарий исходника

```
@return true if any snapping is active and should be applied
```

<a id="sym-1142169"></a>

## FSnappingUtils::IsSnapToGridEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 24 · prototype

```
bool FSnappingUtils::IsSnapToGridEnabled()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133332)

Комментарий исходника

```
@return true if snapping (translation) to the grid is enabled
```

<a id="sym-1142170"></a>

## FSnappingUtils::IsTranslationSnappingEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 29 · prototype

```
bool FSnappingUtils::IsTranslationSnappingEnabled(const bool bInRequireSnappingActive=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133333)

Комментарий исходника

```
@return true if *any* snapping that affects translation is enabled
```

<a id="sym-1142171"></a>

## FSnappingUtils::IsRotationSnapEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 34 · prototype

```
bool FSnappingUtils::IsRotationSnapEnabled()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133334)

Комментарий исходника

```
@return true if orientation snapping to angular grid is enabled
```

<a id="sym-1142172"></a>

## FSnappingUtils::IsRotationSnappingEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 39 · prototype

```
bool FSnappingUtils::IsRotationSnappingEnabled(const bool bInRequireSnappingActive=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133335)

Комментарий исходника

```
@return true if *any* snapping that affects orientation is enabled
```

<a id="sym-1142173"></a>

## FSnappingUtils::IsScaleSnapEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 44 · prototype

```
bool FSnappingUtils::IsScaleSnapEnabled()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133336)

Комментарий исходника

```
@return true if scale snapping to grid is enabled
```

<a id="sym-1142174"></a>

## FSnappingUtils::IsScaleSnappingEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 49 · prototype

```
bool FSnappingUtils::IsScaleSnappingEnabled(const bool bInRequireSnappingActive=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133337)

Комментарий исходника

```
@return true if *any* snapping that affects scale is enabled
```

<a id="sym-1142175"></a>

## FSnappingUtils::IsSnapToActorEnabled

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 54 · prototype

```
bool FSnappingUtils::IsSnapToActorEnabled()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133338)

Комментарий исходника

```
@return true if snapping actors to other actors is enabled
```

<a id="sym-1142176"></a>

## FSnappingUtils::EnableActorSnap

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 57 · prototype

```
void FSnappingUtils::EnableActorSnap(bool bEnable)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133339)

Комментарий исходника

```
Set user setting for actor snap.
```

<a id="sym-1142177"></a>

## FSnappingUtils::GetActorSnapDistance

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 60 · prototype

```
float FSnappingUtils::GetActorSnapDistance(bool bScalar=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133340)

Комментарий исходника

```
Access user setting for distance. Fractional 0.0->100.0
```

<a id="sym-1142178"></a>

## FSnappingUtils::SetActorSnapDistance

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 63 · prototype

```
void FSnappingUtils::SetActorSnapDistance(float Distance)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133341)

Комментарий исходника

```
Set user setting for distance. Fractional 0.0->100.0
```

<a id="sym-1142179"></a>

## FSnappingUtils::SnapActorsToNearestActor

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 71 · prototype

```
bool FSnappingUtils::SnapActorsToNearestActor(FVector & DragDelta,FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133342)

Комментарий исходника

```
Attempts to snap the selected actors to the nearest other actor

@param DragDelta			The current world space drag amount
@param ViewportClient	The viewport client the user is dragging in
```

<a id="sym-1142180"></a>

## FSnappingUtils::GetDeltaToNearestActor

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 80 · prototype

```
TOptional<FVector> FSnappingUtils::GetDeltaToNearestActor(FVector & DragDelta,const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133343)

Комментарий исходника

```
Attempts to snap the selected actors to the nearest other actor

@param DragDelta			The current world space drag amount
@param InWorld			The world the user is dragging in
@return the location delta to the nearest actor, if any
```

<a id="sym-1142181"></a>

## FSnappingUtils::SnapDraggedActorsToNearestVertex

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 89 · prototype

```
bool FSnappingUtils::SnapDraggedActorsToNearestVertex(FVector & DragDelta,FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133344)

Комментарий исходника

```
Snaps actors to the nearest vertex on another actor

@param DragDelta			The current world space drag amount that will be modified to account for snapping to a vertex
@param ViewportClient	The viewport client the user is dragging in
@return true if anything was snapped
```

<a id="sym-1142182"></a>

## FSnappingUtils::SnapDragLocationToNearestVertex

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 99 · prototype

```
bool FSnappingUtils::SnapDragLocationToNearestVertex(const FVector & BaseLocation,FVector & DragDelta,FEditorViewportClient * ViewportClient,bool bIsPivot=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133345)

Комментарий исходника

```
Snaps a delta drag movement to the nearest vertex

@param BaseLocation		Location that should be snapped before any drag is applied
@param DragDelta			Delta drag movement that should be snapped.  This value will be updated such that BaseLocation+DragDelta is the nearest snapped verted
@param ViewportClient	The viewport client being dragged in.
@return true if anything was snapped
```

<a id="sym-1142183"></a>

## FSnappingUtils::SnapLocationToNearestVertex

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 110 · prototype

```
bool FSnappingUtils::SnapLocationToNearestVertex(FVector & Location,const FVector2D & MouseLocation,FEditorViewportClient * ViewportClient,FVector & OutVertexNormal,bool bDrawVertHelpers,const TSet<TWeakObjectPtr<class AActor>> & ActorsToIgnore)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133346)

Комментарий исходника

```
Snaps a location to the nearest vertex

@param Location			The location to snap
@param MouseLocation		The current 2d mouse location.  Vertices closer to the mouse are favored
@param ViewportClient	The viewport client being used
@param OutVertexNormal	The normal at the closest vertex
@return true if anything was snapped
```

<a id="sym-1142184"></a>

## FSnappingUtils::SnapLocationToNearestVertex

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 112 · prototype

```
bool FSnappingUtils::SnapLocationToNearestVertex(FVector & Location,const FVector2D & MouseLocation,FLevelEditorViewportClient * ViewportClient,FVector & OutVertexNormal,bool bDrawVertHelpers)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133347)

<a id="sym-1142185"></a>

## FSnappingUtils::SnapScale

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 120 · prototype

```
void FSnappingUtils::SnapScale(FVector & Point,const FVector & GridBase)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133349)

Комментарий исходника

```
Snaps a scale value to the scale grid

@param Point	The point to snap.  This value will be modified to account for snapping
@param GridBase	Base grid offset
```

<a id="sym-1142186"></a>

## FSnappingUtils::AdjustPercentageBasedScale

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 128 · prototype

```
void FSnappingUtils::AdjustPercentageBasedScale(FVector & InOutScale)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133350)

Комментарий исходника

```
Adjusts the given scale value for percentage based scaling, if enabled
The input should be 0-100, and the output will be adjusted to be 0-1

@param InOutScale	The scale value to adjust
```

<a id="sym-1142187"></a>

## FSnappingUtils::SnapPointToGrid

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 136 · prototype

```
void FSnappingUtils::SnapPointToGrid(FVector & Point,const FVector & GridBase)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133351)

Комментарий исходника

```
Snaps a point value to the positional grid

@param Point	The point to snap.  This value will be modified to account for snapping
@param GridBase	Base grid offset
```

<a id="sym-1142188"></a>

## FSnappingUtils::SnapRotatorToGrid

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 143 · prototype

```
void FSnappingUtils::SnapRotatorToGrid(FRotator & Rotation)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133352)

Комментарий исходника

```
Snaps a rotator to the rotational grid

@param Rotation	The rotator to snap.  This value will be modified to account for snapping
```

<a id="sym-1142189"></a>

## FSnappingUtils::SnapToBSPVertex

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 145 · prototype

```
bool FSnappingUtils::SnapToBSPVertex(FVector & Location,FVector GridBase,FRotator & Rotation)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133353)

<a id="sym-1142190"></a>

## FSnappingUtils::ClearSnappingHelpers

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 152 · prototype

```
void FSnappingUtils::ClearSnappingHelpers(bool bClearImmediately=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133354)

Комментарий исходника

```
Clears all vertices being drawn to help a user snap

@param bClearImmediatley	true to clear helpers without fading them out
```

<a id="sym-1142191"></a>

## FSnappingUtils::DrawSnappingHelpers

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 160 · prototype

```
void FSnappingUtils::DrawSnappingHelpers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133355)

Комментарий исходника

```
Draws snapping helpers 

@param View	The current view of the scene
@param PDI	Drawing interface
```

<a id="sym-1142192"></a>

## FSnappingUtils::InitEditorSnappingTools

Source/Editor/UnrealEd/Public/SnappingUtils.h, строка 165 · prototype

```
void FSnappingUtils::InitEditorSnappingTools()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133356)

Комментарий исходника

```
Initialize the snapping system
```

<a id="sym-1142193"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSelectionDetails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1142194"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnIDEInstallerDownloadComplete,bool)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnIDEInstallerDownloadComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1142195"></a>

## FSourceFileDatabase::FSourceFileDatabase

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 22 · prototype

```
FSourceFileDatabase::FSourceFileDatabase()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133366)

Комментарий исходника

```
Constructs database
```

<a id="sym-1142196"></a>

## FSourceFileDatabase::~FSourceFileDatabase

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 25 · prototype

```
FSourceFileDatabase::~FSourceFileDatabase()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133367)

Комментарий исходника

```
Destructs database
```

<a id="sym-1142197"></a>

## FSourceFileDatabase::GetModuleNames

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 28 · function

```
const TArray<FString> & FSourceFileDatabase::GetModuleNames() const
```

Границы Ctags · строки 28–28

```
28 Возвращает ModuleNames
```

<a id="sym-1142198"></a>

## FSourceFileDatabase::GetDisallowedHeaderNames

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 31 · function

```
const TSet<FString> & FSourceFileDatabase::GetDisallowedHeaderNames() const
```

Границы Ctags · строки 31–31

```
31 Возвращает DisallowedHeaderNames
```

<a id="sym-1142199"></a>

## FSourceFileDatabase::UpdateIfNeeded

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 34 · prototype

```
void FSourceFileDatabase::UpdateIfNeeded()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133368)

Комментарий исходника

```
Update the list of known modules and disallowed header names if they've become stale
```

<a id="sym-1142200"></a>

## FSourceFileDatabase::FindRootFilesRecursive

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 39 · prototype

```
void FSourceFileDatabase::FindRootFilesRecursive(TArray<FString> & FileNames,const FString & BaseDirectory,const FString & Wildcard)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133372)

Комментарий исходника

```
Return array of filenames matching the given wildcard, recursing into subdirectories if no results are yielded from the base directory
```

<a id="sym-1142201"></a>

## FSourceFileDatabase::OnNewModuleAdded

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 42 · prototype

```
void FSourceFileDatabase::OnNewModuleAdded(FName InModuleName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133373)

Комментарий исходника

```
Called when a new .Build.cs file is added to the current project
```

<a id="sym-1142202"></a>

## ISourceCodeNavigationHandler::~ISourceCodeNavigationHandler

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 58 · prototype

```
ISourceCodeNavigationHandler::~ISourceCodeNavigationHandler()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1142203"></a>

## ISourceCodeNavigationHandler::CanNavigateToClass

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 66 · function

```
bool ISourceCodeNavigationHandler::CanNavigateToClass(const UClass * InClass)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1142204"></a>

## ISourceCodeNavigationHandler::NavigateToClass

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 74 · function

```
bool ISourceCodeNavigationHandler::NavigateToClass(const UClass * InClass)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-1142205"></a>

## ISourceCodeNavigationHandler::CanNavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 82 · function

```
bool ISourceCodeNavigationHandler::CanNavigateToStruct(const UScriptStruct * InStruct)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1142206"></a>

## ISourceCodeNavigationHandler::NavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 90 · function

```
bool ISourceCodeNavigationHandler::NavigateToStruct(const UScriptStruct * InStruct)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1142207"></a>

## ISourceCodeNavigationHandler::CanNavigateToFunction

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 98 · function

```
bool ISourceCodeNavigationHandler::CanNavigateToFunction(const UFunction * InFunction)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1142208"></a>

## ISourceCodeNavigationHandler::NavigateToFunction

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 106 · function

```
bool ISourceCodeNavigationHandler::NavigateToFunction(const UFunction * InFunction)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1142209"></a>

## ISourceCodeNavigationHandler::CanNavigateToProperty

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 114 · function

```
bool ISourceCodeNavigationHandler::CanNavigateToProperty(const FProperty * InProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-1142210"></a>

## ISourceCodeNavigationHandler::NavigateToProperty

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 122 · function

```
bool ISourceCodeNavigationHandler::NavigateToProperty(const FProperty * InProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-1142211"></a>

## ISourceCodeNavigationHandler::CanNavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 130 · function

```
bool ISourceCodeNavigationHandler::CanNavigateToStruct(const UStruct * InStruct)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–130

```
130 Возвращает false
```

<a id="sym-1142212"></a>

## ISourceCodeNavigationHandler::NavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 138 · function

```
bool ISourceCodeNavigationHandler::NavigateToStruct(const UStruct * InStruct)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1142213"></a>

## FSourceCodeNavigation::Initialize

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 186 · prototype

```
void FSourceCodeNavigation::Initialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133396)

Комментарий исходника

```
Initializes FSourceCodeNavigation static class
```

<a id="sym-1142214"></a>

## FSourceCodeNavigation::GetSourceFileDatabase

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 191 · prototype

```
const FSourceFileDatabase & FSourceCodeNavigation::GetSourceFileDatabase()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133400)

Комментарий исходника

```
Retrieves the SourceFileDatabase instance
```

<a id="sym-1142215"></a>

## FSourceCodeNavigation::NavigateToFunctionSourceAsync

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 200 · prototype

```
void FSourceCodeNavigation::NavigateToFunctionSourceAsync(const FString & FunctionSymbolName,const FString & FunctionModuleName,const bool bIgnoreLineNumber)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133401)

Комментарий исходника

```
Asynchronously locates the source file and line for a specific function in a specific module and navigates an external editing to that source line

@param	FunctionSymbolName	The function to navigate tool (e.g. "MyClass::MyFunction")
@param	FunctionModuleName	The module to search for this function's symbols (e.g. "GameName-Win64-Debug")
@param	bIgnoreLineNumber	True if we should just open the file and not go to a specific line number
```

<a id="sym-1142216"></a>

## FSourceCodeNavigation::GatherFunctionsForActors

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 222 · prototype

```
void FSourceCodeNavigation::GatherFunctionsForActors(TArray<AActor * > & Actors,const EGatherMode::Type GatherMode,TArray<FEditCodeMenuClass> & Classes)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133407)

Комментарий исходника

```
Finds all of the functions in classes for the specified list of actors

@param	Actors			List of actors to gather functions for
@param	GatherMode		Whether to gather all classes and functions, or only classes
@param	Classes	(Out)	Sorted list of function symbols organized by class for actor classes
```

<a id="sym-1142217"></a>

## FSourceCodeNavigation::NavigateToFunctionAsync

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 227 · prototype

```
bool FSourceCodeNavigation::NavigateToFunctionAsync(UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133411)

Комментарий исходника

```
Deprecated, use NavigateToFunction
```

<a id="sym-1142218"></a>

## FSourceCodeNavigation::CanNavigateToClass

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 235 · prototype

```
bool FSourceCodeNavigation::CanNavigateToClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133415)

Комментарий исходника

```
Determines whether it is possible to navigate to the UClass in the IDE

@param	InClass			UClass to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142219"></a>

## FSourceCodeNavigation::NavigateToClass

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 243 · prototype

```
bool FSourceCodeNavigation::NavigateToClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133416)

Комментарий исходника

```
Navigates asynchronously to the UClass in the IDE

@param	InClass			UClass to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142220"></a>

## FSourceCodeNavigation::CanNavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 251 · prototype

```
bool FSourceCodeNavigation::CanNavigateToStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133417)

Комментарий исходника

```
Determines whether it is possible to navigate to the UScriptStruct in the IDE

@param	InStruct		UScriptStruct to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142221"></a>

## FSourceCodeNavigation::NavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 259 · prototype

```
bool FSourceCodeNavigation::NavigateToStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133418)

Комментарий исходника

```
Navigates asynchronously to the UScriptStruct in the IDE

@param	InStruct		UScriptStruct to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142222"></a>

## FSourceCodeNavigation::CanNavigateToFunction

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 267 · prototype

```
bool FSourceCodeNavigation::CanNavigateToFunction(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133419)

Комментарий исходника

```
Determines whether it is possible to navigate to the UFunction in the IDE

@param	InFunction		UFunction to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142223"></a>

## FSourceCodeNavigation::NavigateToFunction

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 275 · prototype

```
bool FSourceCodeNavigation::NavigateToFunction(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133420)

Комментарий исходника

```
Navigates asynchronously to the UFunction in IDE

@param	InFunction		UFunction to navigate to in source code
@return					Whether the navigation was successful or not
```

<a id="sym-1142224"></a>

## FSourceCodeNavigation::CanNavigateToProperty

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 283 · prototype

```
bool FSourceCodeNavigation::CanNavigateToProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133421)

Комментарий исходника

```
Determines whether it is possible to navigate to the FProperty in the IDE

@param	InProperty		FProperty to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142225"></a>

## FSourceCodeNavigation::NavigateToProperty

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 291 · prototype

```
bool FSourceCodeNavigation::NavigateToProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133422)

Комментарий исходника

```
Navigates asynchronously to the FProperty in the IDE

@param	InProperty		FProperty to navigate to in source code
@return					Whether the navigation was successful or not
```

<a id="sym-1142226"></a>

## FSourceCodeNavigation::CanNavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 299 · prototype

```
bool FSourceCodeNavigation::CanNavigateToStruct(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133423)

Комментарий исходника

```
Determines whether it is possible to navigate to the UStruct in the IDE

@param	InStruct		UStruct to navigate to in source code
@return					Whether the navigation is likely to be successful or not
```

<a id="sym-1142227"></a>

## FSourceCodeNavigation::NavigateToStruct

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 307 · prototype

```
bool FSourceCodeNavigation::NavigateToStruct(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133424)

Комментарий исходника

```
Navigates asynchronously to the UStruct in the IDE

@param	InStruct		UStruct to navigate to in source code
@return					Whether the navigation was successful or not
```

<a id="sym-1142228"></a>

## FSourceCodeNavigation::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 310 · prototype

```
FSourceCodeNavigation::DECLARE_MULTICAST_DELEGATE(FOnSymbolQueryFinished)
```

Явное объявление · строки 310–310

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSymbolQueryFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142229"></a>

## FSourceCodeNavigation::AccessOnSymbolQueryFinished

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 313 · prototype

```
FOnSymbolQueryFinished & FSourceCodeNavigation::AccessOnSymbolQueryFinished()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133426)

Комментарий исходника

```
Call this to access the multi-cast delegate that you can register a callback with
```

<a id="sym-1142230"></a>

## FSourceCodeNavigation::GetSuggestedSourceCodeIDE

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 316 · prototype

```
FText FSourceCodeNavigation::GetSuggestedSourceCodeIDE(bool bShortIDEName=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133428)

Комментарий исходника

```
Returns the name of the suggested IDE, based on platform
```

<a id="sym-1142231"></a>

## FSourceCodeNavigation::GetSelectedSourceCodeIDE

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 319 · prototype

```
FText FSourceCodeNavigation::GetSelectedSourceCodeIDE()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133427)

Комментарий исходника

```
Returns the name of the selected IDE
```

<a id="sym-1142232"></a>

## FSourceCodeNavigation::GetOpenSourceCodeIDEIcon

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 322 · prototype

```
FSlateIcon FSourceCodeNavigation::GetOpenSourceCodeIDEIcon()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133429)

Комментарий исходника

```
Returns the IDE specific representative icon to open source code
```

<a id="sym-1142233"></a>

## FSourceCodeNavigation::GetRefreshSourceCodeIDEIcon

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 325 · prototype

```
FSlateIcon FSourceCodeNavigation::GetRefreshSourceCodeIDEIcon()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133430)

Комментарий исходника

```
Returns the IDE specific representative icon to refresh source code
```

<a id="sym-1142234"></a>

## FSourceCodeNavigation::GetSuggestedSourceCodeIDEDownloadURL

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 328 · prototype

```
FString FSourceCodeNavigation::GetSuggestedSourceCodeIDEDownloadURL()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133431)

Комментарий исходника

```
Returns the url to the location where the suggested IDE can be downloaded
```

<a id="sym-1142235"></a>

## FSourceCodeNavigation::GetCanDirectlyInstallSourceCodeIDE

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 331 · prototype

```
bool FSourceCodeNavigation::GetCanDirectlyInstallSourceCodeIDE()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133432)

Комментарий исходника

```
Returns whether the suggested source code IDE for the current platform can be installed directly (vs. requiring that the user download it manually)
```

<a id="sym-1142236"></a>

## FSourceCodeNavigation::DownloadAndInstallSuggestedIDE

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 334 · prototype

```
void FSourceCodeNavigation::DownloadAndInstallSuggestedIDE(FOnIDEInstallerDownloadComplete OnDownloadComplete)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133433)

Комментарий исходника

```
Downloads and installs the suggested IDE (currently only works for Windows)
```

<a id="sym-1142237"></a>

## FSourceCodeNavigation::RefreshCompilerAvailability

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 337 · prototype

```
void FSourceCodeNavigation::RefreshCompilerAvailability()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133434)

Комментарий исходника

```
Refresh the state of compiler availability.  Don't call unless you know you might be doing something to cause that.
```

<a id="sym-1142238"></a>

## FSourceCodeNavigation::IsCompilerAvailable

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 340 · function

```
bool FSourceCodeNavigation::IsCompilerAvailable()
```

AST · строки 340–340

```
340 Возвращает bCachedIsCompilerAvailable
```

<a id="sym-1142239"></a>

## FSourceCodeNavigation::FindModulePath

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 343 · prototype

```
bool FSourceCodeNavigation::FindModulePath(const FString & InModuleName,FString & OutModulePath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133447)

Комментарий исходника

```
Finds the base directory for a given module name. Does not rely on symbols; finds matching .build.cs files.
```

<a id="sym-1142240"></a>

## FSourceCodeNavigation::FindModulePath

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 346 · prototype

```
bool FSourceCodeNavigation::FindModulePath(const UPackage * InModulePackage,FString & OutModulePath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133448)

Комментарий исходника

```
Finds the base directory for a given module. Does not rely on symbols; finds matching .build.cs files.
```

<a id="sym-1142241"></a>

## FSourceCodeNavigation::FindClassHeaderPath

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 349 · prototype

```
bool FSourceCodeNavigation::FindClassHeaderPath(const UField * InField,FString & OutClassHeaderPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133449)

Комментарий исходника

```
Finds the path to a given class header. Does not rely on symbols; finds matching .build.cs files.
```

<a id="sym-1142242"></a>

## FSourceCodeNavigation::FindClassSourcePath

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 352 · prototype

```
bool FSourceCodeNavigation::FindClassSourcePath(const UField * InField,FString & OutClassSourcePath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133450)

Комментарий исходника

```
Finds the path to a given class source. Does not rely on symbols; finds matching .build.cs files.
```

<a id="sym-1142243"></a>

## FSourceCodeNavigation::OpenSourceFile

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 355 · prototype

```
bool FSourceCodeNavigation::OpenSourceFile(const FString & AbsoluteSourcePath,int32 LineNumber=0,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133435)

Комментарий исходника

```
Opens a single source file
```

<a id="sym-1142244"></a>

## FSourceCodeNavigation::OpenSourceFiles

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 358 · prototype

```
bool FSourceCodeNavigation::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133436)

Комментарий исходника

```
Opens a multiple source files
```

<a id="sym-1142245"></a>

## FSourceCodeNavigation::OpenSourceFileAsync

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 361 · prototype

```
void FSourceCodeNavigation::OpenSourceFileAsync(const FString & AbsoluteSourcePath,int32 LineNumber=0,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133437)

Комментарий исходника

```
Opens a single source file asynchronously, showing a notification while the IDE loads.
```

<a id="sym-1142246"></a>

## FSourceCodeNavigation::OpenSourceFilesAsync

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 364 · prototype

```
void FSourceCodeNavigation::OpenSourceFilesAsync(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133439)

Комментарий исходника

```
Opens multiple source files asynchronously, showing a notification while the IDE loads.
```

<a id="sym-1142247"></a>

## FSourceCodeNavigation::AddSourceFiles

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 367 · prototype

```
bool FSourceCodeNavigation::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133441)

Комментарий исходника

```
Add multiple source files to the current solution/project/workspace
```

<a id="sym-1142248"></a>

## FSourceCodeNavigation::OpenModuleSolution

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 370 · prototype

```
bool FSourceCodeNavigation::OpenModuleSolution()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133442)

Комментарий исходника

```
Open the current source code solution
```

<a id="sym-1142249"></a>

## FSourceCodeNavigation::OpenProjectSolution

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 373 · prototype

```
bool FSourceCodeNavigation::OpenProjectSolution(const FString & InProjectPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133443)

Комментарий исходника

```
Open the source code solution for the project at the given location
```

<a id="sym-1142250"></a>

## FSourceCodeNavigation::DoesModuleSolutionExist

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 376 · prototype

```
bool FSourceCodeNavigation::DoesModuleSolutionExist()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133444)

Комментарий исходника

```
Query if the current source code solution exists
```

<a id="sym-1142251"></a>

## FSourceCodeNavigation::FindClassModuleName

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 379 · prototype

```
bool FSourceCodeNavigation::FindClassModuleName(UClass * InClass,FString & ModuleName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133425)

Комментарий исходника

```
Attempt to locate fully qualified class module name
```

<a id="sym-1142252"></a>

## FSourceCodeNavigation::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 382 · prototype

```
FSourceCodeNavigation::DECLARE_MULTICAST_DELEGATE(FOnCompilerNotFound)
```

Явное объявление · строки 382–382

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCompilerNotFound). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142253"></a>

## FSourceCodeNavigation::AccessOnCompilerNotFound

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 385 · prototype

```
FOnCompilerNotFound & FSourceCodeNavigation::AccessOnCompilerNotFound()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133445)

Комментарий исходника

```
Call this to access the multi-cast delegate that you can register a callback with
```

<a id="sym-1142254"></a>

## FSourceCodeNavigation::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 388 · prototype

```
FSourceCodeNavigation::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewModuleAdded,FName)
```

Явное объявление · строки 388–388

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewModuleAdded,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1142255"></a>

## FSourceCodeNavigation::AccessOnNewModuleAdded

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 391 · prototype

```
FOnNewModuleAdded & FSourceCodeNavigation::AccessOnNewModuleAdded()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133446)

Комментарий исходника

```
Call this to access the multi-cast delegate that you can register a callback with
```

<a id="sym-1142256"></a>

## FSourceCodeNavigation::AddNavigationHandler

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 394 · prototype

```
void FSourceCodeNavigation::AddNavigationHandler(ISourceCodeNavigationHandler * Handler)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133412)

Комментарий исходника

```
Add a navigation handler
```

<a id="sym-1142257"></a>

## FSourceCodeNavigation::RemoveNavigationHandler

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 397 · prototype

```
void FSourceCodeNavigation::RemoveNavigationHandler(ISourceCodeNavigationHandler * Handler)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133413)

Комментарий исходника

```
Remove a navigation handler
```

<a id="sym-1142258"></a>

## FSourceCodeNavigation::SetPreferredAccessor

Source/Editor/UnrealEd/Public/SourceCodeNavigation.h, строка 400 · prototype

```
void FSourceCodeNavigation::SetPreferredAccessor(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133414)

Комментарий исходника

```
Set a new preferred accessor and refresh compiler status
```

<a id="sym-1142259"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnActorEditorContextSubsystemChanged)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorEditorContextSubsystemChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142260"></a>

## UActorEditorContextSubsystem::Get

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 26 · prototype

```
UActorEditorContextSubsystem * UActorEditorContextSubsystem::Get()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133595)

<a id="sym-1142261"></a>

## UActorEditorContextSubsystem::Initialize

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 28 · prototype

```
void UActorEditorContextSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133596)

<a id="sym-1142262"></a>

## UActorEditorContextSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 29 · prototype

```
void UActorEditorContextSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133597)

<a id="sym-1142263"></a>

## UActorEditorContextSubsystem::RegisterClient

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 31 · prototype

```
void UActorEditorContextSubsystem::RegisterClient(IActorEditorContextClient * Client)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133600)

<a id="sym-1142264"></a>

## UActorEditorContextSubsystem::UnregisterClient

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 32 · prototype

```
void UActorEditorContextSubsystem::UnregisterClient(IActorEditorContextClient * Client)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133601)

<a id="sym-1142265"></a>

## UActorEditorContextSubsystem::ResetContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 33 · prototype

```
void UActorEditorContextSubsystem::ResetContext()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133603)

<a id="sym-1142266"></a>

## UActorEditorContextSubsystem::ResetContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 34 · prototype

```
void UActorEditorContextSubsystem::ResetContext(IActorEditorContextClient * Client)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133604)

<a id="sym-1142267"></a>

## UActorEditorContextSubsystem::PushContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 35 · prototype

```
void UActorEditorContextSubsystem::PushContext(bool bDuplicateContext=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133605)

<a id="sym-1142268"></a>

## UActorEditorContextSubsystem::PopContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 36 · prototype

```
void UActorEditorContextSubsystem::PopContext()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133606)

<a id="sym-1142269"></a>

## UActorEditorContextSubsystem::InitializeContextFromActor

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 37 · prototype

```
void UActorEditorContextSubsystem::InitializeContextFromActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133607)

<a id="sym-1142270"></a>

## UActorEditorContextSubsystem::CaptureContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 38 · prototype

```
void UActorEditorContextSubsystem::CaptureContext(UActorEditorContextStateCollection * InStateCollection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133608)

<a id="sym-1142271"></a>

## UActorEditorContextSubsystem::RestoreContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 39 · prototype

```
void UActorEditorContextSubsystem::RestoreContext(const UActorEditorContextStateCollection * InStateCollection) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133609)

<a id="sym-1142272"></a>

## UActorEditorContextSubsystem::GetDisplayableClients

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 40 · prototype

```
TArray<IActorEditorContextClient * > UActorEditorContextSubsystem::GetDisplayableClients() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133610)

<a id="sym-1142273"></a>

## UActorEditorContextSubsystem::OnActorEditorContextSubsystemChanged

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 41 · function

```
FOnActorEditorContextSubsystemChanged & UActorEditorContextSubsystem::OnActorEditorContextSubsystemChanged()
```

Границы Ctags · строки 41–41

```
41 Возвращает ActorEditorContextSubsystemChanged
```

<a id="sym-1142274"></a>

## UActorEditorContextSubsystem::GetWorld

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 45 · prototype

```
UWorld * UActorEditorContextSubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133611)

<a id="sym-1142275"></a>

## UActorEditorContextSubsystem::OnActorEditorContextClientChanged

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 46 · prototype

```
void UActorEditorContextSubsystem::OnActorEditorContextClientChanged(IActorEditorContextClient * Client)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133612)

<a id="sym-1142276"></a>

## UActorEditorContextSubsystem::ApplyContext

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 47 · prototype

```
void UActorEditorContextSubsystem::ApplyContext(AActor * InActor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133602)

<a id="sym-1142277"></a>

## UActorEditorContextSubsystem::OnPasteActorsBegin

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 49 · prototype

```
void UActorEditorContextSubsystem::OnPasteActorsBegin()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133598)

<a id="sym-1142278"></a>

## UActorEditorContextSubsystem::OnPasteActorsEnd

Source/Editor/UnrealEd/Public/Subsystems/ActorEditorContextSubsystem.h, строка 50 · prototype

```
void UActorEditorContextSubsystem::OnPasteActorsEnd(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133599)

<a id="sym-1142279"></a>

## IAssetEditorInstance::GetEditorName

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 59 · prototype

```
FName IAssetEditorInstance::GetEditorName() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142280"></a>

## IAssetEditorInstance::FocusWindow

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 60 · prototype

```
void IAssetEditorInstance::FocusWindow(UObject * ObjectToFocusOn=nullptr)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142281"></a>

## IAssetEditorInstance::CloseWindow

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 63 · function

```
bool IAssetEditorInstance::CloseWindow()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1142282"></a>

## IAssetEditorInstance::CloseWindow

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 65 · function

```
bool IAssetEditorInstance::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

AST с фрагментами · строки 65–70

```
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CloseWindow();
69 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1142283"></a>

## IAssetEditorInstance::IncludeAssetInRestoreOpenAssetsPrompt

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 74 · function

```
bool IAssetEditorInstance::IncludeAssetInRestoreOpenAssetsPrompt() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1142284"></a>

## IAssetEditorInstance::IncludeAssetInRestoreOpenAssetsPrompt

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 76 · function

```
bool IAssetEditorInstance::IncludeAssetInRestoreOpenAssetsPrompt(UObject * Asset) const
```

AST с фрагментами · строки 76–81

```
78 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IncludeAssetInRestoreOpenAssetsPrompt();
80 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1142285"></a>

## IAssetEditorInstance::IsPrimaryEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 83 · prototype

```
bool IAssetEditorInstance::IsPrimaryEditor() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142286"></a>

## IAssetEditorInstance::InvokeTab

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 84 · prototype

```
void IAssetEditorInstance::InvokeTab(const struct FTabId & TabId)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142287"></a>

## IAssetEditorInstance::GetToolbarTabId

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 86 · function

```
FName IAssetEditorInstance::GetToolbarTabId() const
```

AST · строки 86–86

```
86 Возвращает NAME_None
```

<a id="sym-1142288"></a>

## IAssetEditorInstance::GetEditingAssetTypeName

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 87 · function

```
FName IAssetEditorInstance::GetEditingAssetTypeName() const
```

AST · строки 87–87

```
87 Возвращает NAME_None
```

<a id="sym-1142289"></a>

## IAssetEditorInstance::GetAssociatedTabManager

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 88 · prototype

```
TSharedPtr<class FTabManager> IAssetEditorInstance::GetAssociatedTabManager()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142290"></a>

## IAssetEditorInstance::GetLastActivationTime

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 89 · prototype

```
double IAssetEditorInstance::GetLastActivationTime()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142291"></a>

## IAssetEditorInstance::RemoveEditingAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 90 · prototype

```
void IAssetEditorInstance::RemoveEditingAsset(UObject * Asset)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142292"></a>

## IAssetEditorInstance::GetOpenMethod

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 91 · function

```
EAssetOpenMethod IAssetEditorInstance::GetOpenMethod() const
```

AST · строки 91–91

```
91 Возвращает EAssetOpenMethod::Edit
```

<a id="sym-1142293"></a>

## IAssetEditorInstance::~IAssetEditorInstance

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 95 · prototype

```
IAssetEditorInstance::~IAssetEditorInstance()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1142294"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 105 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAssetEditorOpenDebugObject,UObject *)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FAssetEditorOpenDebugObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1142295"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 106 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAssetEditorOpenDebugObjectDynamic,UObject *,DebugObject)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FAssetEditorOpenDebugObjectDynamic,UObject *,DebugObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1142296"></a>

## UAssetEditorSubsystem::UAssetEditorSubsystem

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 117 · prototype

```
UAssetEditorSubsystem::UAssetEditorSubsystem()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133614)

<a id="sym-1142297"></a>

## UAssetEditorSubsystem::Initialize

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 119 · prototype

```
void UAssetEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133615)

<a id="sym-1142298"></a>

## UAssetEditorSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 120 · prototype

```
void UAssetEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133616)

<a id="sym-1142299"></a>

## UAssetEditorSubsystem::IsAssetEditable

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 122 · prototype

```
bool UAssetEditorSubsystem::IsAssetEditable(const UObject * Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133638)

<a id="sym-1142300"></a>

## UAssetEditorSubsystem::OpenEditorForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 125 · prototype

```
void UAssetEditorSubsystem::OpenEditorForAsset(const FString & AssetPathName,const EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133652)

Комментарий исходника

```
Opens an asset by path
```

<a id="sym-1142301"></a>

## UAssetEditorSubsystem::OpenEditorForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 126 · prototype

```
void UAssetEditorSubsystem::OpenEditorForAsset(const FSoftObjectPath & AssetPath,const EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133651)

<a id="sym-1142302"></a>

## UAssetEditorSubsystem::OpenEditorForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 132 · prototype

```
bool UAssetEditorSubsystem::OpenEditorForAsset(UObject * Asset,const EToolkitMode::Type ToolkitMode=EToolkitMode::Standalone,TSharedPtr<IToolkitHost> OpenedFromLevelEditor=TSharedPtr<IToolkitHost> (),const bool bShowProgressWindow=true,EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133639)

Комментарий исходника

```
Tries to open an editor for the specified asset.  Returns true if the asset is open in an editor.
If the file is already open in an editor, it will not create another editor window but instead bring it to front
```

<a id="sym-1142303"></a>

## UAssetEditorSubsystem::OpenEditorForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 135 · function

```
bool UAssetEditorSubsystem::OpenEditorForAsset(TObjectPtr<ObjectType> Asset,const EToolkitMode::Type ToolkitMode=EToolkitMode::Standalone,TSharedPtr<IToolkitHost> OpenedFromLevelEditor=TSharedPtr<IToolkitHost> (),const bool bShowProgressWindow=true)
```

AST · строки 135–138

```
137 Возвращает OpenEditorForAsset(ToRawPtr(Asset), ToolkitMode, OpenedFromLevelEditor, bShowProgressWindow)
```

<a id="sym-1142304"></a>

## UAssetEditorSubsystem::OpenEditorForAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 146 · prototype

```
bool UAssetEditorSubsystem::OpenEditorForAssets(const TArray<UObject * > & Assets,const EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133644)

Комментарий исходника

```
Tries to open an editor for all of the specified assets.
If any of the assets are already open, it will not create a new editor for them.
If all assets are of the same type, the supporting AssetTypeAction (if it exists) is responsible for the details of how to handle opening multiple assets at once.
```

<a id="sym-1142305"></a>

## UAssetEditorSubsystem::OpenEditorForAssets_Advanced

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 147 · prototype

```
bool UAssetEditorSubsystem::OpenEditorForAssets_Advanced(const TArray<UObject * > & InAssets,const EToolkitMode::Type ToolkitMode=EToolkitMode::Standalone,TSharedPtr<IToolkitHost> OpenedFromLevelEditor=TSharedPtr<IToolkitHost> (),const EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133640)

<a id="sym-1142306"></a>

## UAssetEditorSubsystem::OpenEditorsForAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 150 · prototype

```
void UAssetEditorSubsystem::OpenEditorsForAssets(const TArray<FString> & AssetsToOpen,const EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133686)

Комментарий исходника

```
Opens editors for the supplied assets (via OpenEditorForAsset)
```

<a id="sym-1142307"></a>

## UAssetEditorSubsystem::OpenEditorsForAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 151 · prototype

```
void UAssetEditorSubsystem::OpenEditorsForAssets(const TArray<FName> & AssetsToOpen,const EAssetTypeActivationOpenedMethod OpenedMethod=EAssetTypeActivationOpenedMethod::Edit)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133687)

<a id="sym-1142308"></a>

## UAssetEditorSubsystem::OpenEditorsForAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 152 · prototype

```
void UAssetEditorSubsystem::OpenEditorsForAssets(const TArray<FSoftObjectPath> & AssetsToOpen)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133685)

<a id="sym-1142309"></a>

## UAssetEditorSubsystem::CanOpenEditorForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 155 · prototype

```
bool UAssetEditorSubsystem::CanOpenEditorForAsset(UObject * Asset,const EAssetTypeActivationOpenedMethod OpenedMethod,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133688)

Комментарий исходника

```
Check whether the given asset can be opened in the given open method
```

<a id="sym-1142310"></a>

## UAssetEditorSubsystem::FindEditorForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 160 · prototype

```
IAssetEditorInstance * UAssetEditorSubsystem::FindEditorForAsset(UObject * Asset,bool bFocusIfOpen)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133623)

Комментарий исходника

```
Returns the primary editor if one is already open for the specified asset.
If there is one open and bFocusIfOpen is true, that editor will be brought to the foreground and focused if possible.
```

<a id="sym-1142311"></a>

## UAssetEditorSubsystem::FindEditorsForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 163 · prototype

```
TArray<IAssetEditorInstance * > UAssetEditorSubsystem::FindEditorsForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133625)

Комментарий исходника

```
Returns all editors currently opened for the specified asset
```

<a id="sym-1142312"></a>

## UAssetEditorSubsystem::FindEditorsForAssetAndSubObjects

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 166 · prototype

```
TArray<IAssetEditorInstance * > UAssetEditorSubsystem::FindEditorsForAssetAndSubObjects(UObject * Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133626)

Комментарий исходника

```
Returns all editors currently opened for the specified asset or any of its subobjects
```

<a id="sym-1142313"></a>

## UAssetEditorSubsystem::CloseAllEditorsForAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 170 · prototype

```
int32 UAssetEditorSubsystem::CloseAllEditorsForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133627)

Комментарий исходника

```
Close all active editors for the supplied asset and return the number of asset editors that were closed
```

<a id="sym-1142314"></a>

## UAssetEditorSubsystem::CloseOtherEditors

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 173 · prototype

```
void UAssetEditorSubsystem::CloseOtherEditors(UObject * Asset,IAssetEditorInstance * OnlyEditor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133629)

Комментарий исходника

```
Close any editor which is not this one
```

<a id="sym-1142315"></a>

## UAssetEditorSubsystem::RemoveAssetFromAllEditors

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 176 · prototype

```
void UAssetEditorSubsystem::RemoveAssetFromAllEditors(UObject * Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133628)

Комментарий исходника

```
Remove given asset from all open editors
```

<a id="sym-1142316"></a>

## UAssetEditorSubsystem::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 182 · prototype

```
UAssetEditorSubsystem::DECLARE_EVENT_TwoParams(UAssetEditorSubsystem,FAssetEditorRequestCloseEvent,UObject *,EAssetEditorCloseReason)
```

Явное объявление · строки 182–182

```
Объявляет событие. Аргументы объявления — (UAssetEditorSubsystem,FAssetEditorRequestCloseEvent,UObject *,EAssetEditorCloseReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1142317"></a>

## UAssetEditorSubsystem::OnAssetEditorRequestClose

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 183 · function

```
FAssetEditorRequestCloseEvent & UAssetEditorSubsystem::OnAssetEditorRequestClose()
```

Границы Ctags · строки 183–183

```
183 Возвращает AssetEditorRequestCloseEvent
```

<a id="sym-1142318"></a>

## UAssetEditorSubsystem::GetAllEditedAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 186 · prototype

```
TArray<UObject * > UAssetEditorSubsystem::GetAllEditedAssets()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133630)

Комментарий исходника

```
Get all assets currently being tracked with open editors
```

<a id="sym-1142319"></a>

## UAssetEditorSubsystem::GetAllOpenEditors

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 189 · prototype

```
TArray<IAssetEditorInstance * > UAssetEditorSubsystem::GetAllOpenEditors() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133631)

Комментарий исходника

```
Returns all editors that are currently alive
```

<a id="sym-1142320"></a>

## UAssetEditorSubsystem::NotifyAssetOpened

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 192 · prototype

```
void UAssetEditorSubsystem::NotifyAssetOpened(UObject * Asset,IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133633)

Комментарий исходника

```
Notify the asset editor manager that an asset was opened
```

<a id="sym-1142321"></a>

## UAssetEditorSubsystem::NotifyAssetsOpened

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 193 · prototype

```
void UAssetEditorSubsystem::NotifyAssetsOpened(const TArray<UObject * > & Assets,IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133634)

<a id="sym-1142322"></a>

## UAssetEditorSubsystem::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 196 · prototype

```
UAssetEditorSubsystem::DECLARE_EVENT_TwoParams(UAssetEditorSubsystem,FOnAssetOpenedInEditorEvent,UObject *,IAssetEditorInstance *)
```

Явное объявление · строки 196–196

```
Объявляет событие. Аргументы объявления — (UAssetEditorSubsystem,FOnAssetOpenedInEditorEvent,UObject *,IAssetEditorInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1142323"></a>

## UAssetEditorSubsystem::OnAssetOpenedInEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 197 · function

```
FOnAssetOpenedInEditorEvent & UAssetEditorSubsystem::OnAssetOpenedInEditor()
```

Границы Ctags · строки 197–197

```
197 Возвращает AssetOpenedInEditorEvent
```

<a id="sym-1142324"></a>

## UAssetEditorSubsystem::NotifyEditorOpeningPreWidgets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 200 · prototype

```
void UAssetEditorSubsystem::NotifyEditorOpeningPreWidgets(const TArray<UObject * > & Assets,IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133632)

Комментарий исходника

```
Notify the asset editor manager that an asset editor is being opened and before widgets are constructed
```

<a id="sym-1142325"></a>

## UAssetEditorSubsystem::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 203 · prototype

```
UAssetEditorSubsystem::DECLARE_EVENT_TwoParams(UAssetEditorSubsystem,FOnAssetsOpenedInEditorEvent,const TArray<UObject * > &,IAssetEditorInstance *)
```

Явное объявление · строки 203–203

```
Объявляет событие. Аргументы объявления — (UAssetEditorSubsystem,FOnAssetsOpenedInEditorEvent,const TArray<UObject * > &,IAssetEditorInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1142326"></a>

## UAssetEditorSubsystem::OnEditorOpeningPreWidgets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 204 · function

```
FOnAssetsOpenedInEditorEvent & UAssetEditorSubsystem::OnEditorOpeningPreWidgets()
```

Границы Ctags · строки 204–204

```
204 Возвращает EditorOpeningPreWidgetsEvent
```

<a id="sym-1142327"></a>

## UAssetEditorSubsystem::NotifyAssetClosed

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 207 · prototype

```
void UAssetEditorSubsystem::NotifyAssetClosed(UObject * Asset,IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133635)

Комментарий исходника

```
Notify the asset editor manager that an asset editor is done editing an asset
```

<a id="sym-1142328"></a>

## UAssetEditorSubsystem::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 210 · prototype

```
UAssetEditorSubsystem::DECLARE_EVENT_TwoParams(UAssetEditorSubsystem,FOnAssetClosedInEditorEvent,UObject *,IAssetEditorInstance *)
```

Явное объявление · строки 210–210

```
Объявляет событие. Аргументы объявления — (UAssetEditorSubsystem,FOnAssetClosedInEditorEvent,UObject *,IAssetEditorInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1142329"></a>

## UAssetEditorSubsystem::OnAssetClosedInEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 211 · function

```
FOnAssetClosedInEditorEvent & UAssetEditorSubsystem::OnAssetClosedInEditor()
```

Границы Ctags · строки 211–211

```
211 Возвращает AssetClosedInEditorEvent
```

<a id="sym-1142330"></a>

## UAssetEditorSubsystem::NotifyEditorClosed

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 214 · prototype

```
void UAssetEditorSubsystem::NotifyEditorClosed(IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133636)

Комментарий исходника

```
Notify the asset editor manager that an asset was closed
```

<a id="sym-1142331"></a>

## UAssetEditorSubsystem::CloseAllAssetEditors

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 217 · prototype

```
bool UAssetEditorSubsystem::CloseAllAssetEditors()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133637)

Комментарий исходника

```
Close all open asset editors
```

<a id="sym-1142332"></a>

## UAssetEditorSubsystem::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 220 · prototype

```
UAssetEditorSubsystem::DECLARE_EVENT_OneParam(UAssetEditorSubsystem,FAssetEditorRequestOpenEvent,UObject *)
```

Явное объявление · строки 220–220

```
Объявляет событие. Аргументы объявления — (UAssetEditorSubsystem,FAssetEditorRequestOpenEvent,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1142333"></a>

## UAssetEditorSubsystem::OnAssetEditorRequestedOpen

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 221 · function

```
FAssetEditorRequestOpenEvent & UAssetEditorSubsystem::OnAssetEditorRequestedOpen()
```

Границы Ctags · строки 221–221

```
221 Возвращает AssetEditorRequestOpenEvent
```

<a id="sym-1142334"></a>

## UAssetEditorSubsystem::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 224 · prototype

```
UAssetEditorSubsystem::DECLARE_EVENT_OneParam(UAssetEditorSubsystem,FAssetEditorOpenEvent,UObject *)
```

Явное объявление · строки 224–224

```
Объявляет событие. Аргументы объявления — (UAssetEditorSubsystem,FAssetEditorOpenEvent,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1142335"></a>

## UAssetEditorSubsystem::OnAssetEditorOpened

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 225 · function

```
FAssetEditorOpenEvent & UAssetEditorSubsystem::OnAssetEditorOpened()
```

Границы Ctags · строки 225–225

```
225 Возвращает AssetEditorOpenedEvent
```

<a id="sym-1142336"></a>

## UAssetEditorSubsystem::RequestRestorePreviouslyOpenAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 228 · prototype

```
void UAssetEditorSubsystem::RequestRestorePreviouslyOpenAssets()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133654)

Комментарий исходника

```
Request notification to restore the assets that were previously open when the editor was last closed
```

<a id="sym-1142337"></a>

## UAssetEditorSubsystem::RegisterUAssetEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 230 · prototype

```
void UAssetEditorSubsystem::RegisterUAssetEditor(UAssetEditor * NewAssetEditor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133659)

<a id="sym-1142338"></a>

## UAssetEditorSubsystem::UnregisterUAssetEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 231 · prototype

```
void UAssetEditorSubsystem::UnregisterUAssetEditor(UAssetEditor * RemovedAssetEditor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133660)

<a id="sym-1142339"></a>

## UAssetEditorSubsystem::OpenDebugObjectInEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 238 · prototype

```
bool UAssetEditorSubsystem::OpenDebugObjectInEditor(UObject * DebugObject)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133642)

Комментарий исходника

```
Attempts to open a debug object in an already-open asset editor. Will not open the asset editor responsible for this
type of object, only cause the editor to debug the specified object.
Returns true if an asset editor accepted the debug object.
```

<a id="sym-1142340"></a>

## UAssetEditorSubsystem::GetDebugObjectDelegateForClass

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 243 · prototype

```
FAssetEditorOpenDebugObject * UAssetEditorSubsystem::GetDebugObjectDelegateForClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133643)

Комментарий исходника

```
Returns the debug object delegate for a specific class.
```

<a id="sym-1142341"></a>

## UAssetEditorSubsystem::CreateEditorModeWithToolsOwner

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 252 · prototype

```
UEdMode * UAssetEditorSubsystem::CreateEditorModeWithToolsOwner(FEditorModeID ModeID,FEditorModeTools & Owner)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133655)

Комментарий исходника

```
Creates a scriptable editor mode based on ID name, which will be owned by the given Owner, if that name exists in the map of editor modes found at system startup.
@param ModeID	ID of the mode to create.
@param Owner		The tools ownership context that the mode should be created under.

@return 			A pointer to the created UEdMode or nullptr, if the given ModeID does not exist in the set of known modes.
```

<a id="sym-1142342"></a>

## UAssetEditorSubsystem::FindEditorModeInfo

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 261 · prototype

```
bool UAssetEditorSubsystem::FindEditorModeInfo(const FEditorModeID & InModeID,FEditorModeInfo & OutModeInfo) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133656)

Комментарий исходника

```
Returns information about an editor mode, based on the given ID.
@param ModeID		ID of the editor mode.
@param OutModeInfo	The out struct where the mode information should be stored.

@return 				True if OutModeInfo was filled out successfully, otherwise false.
```

<a id="sym-1142343"></a>

## UAssetEditorSubsystem::GetEditorModeInfoOrderedByPriority

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 268 · prototype

```
TArray<FEditorModeInfo> UAssetEditorSubsystem::GetEditorModeInfoOrderedByPriority() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133657)

Комментарий исходника

```
Creates an array of all known FEditorModeInfos, sorted by their priority, from greatest to least.

@return 			The sorted array of FEditorModeInfos.
```

<a id="sym-1142344"></a>

## UAssetEditorSubsystem::OnEditorModesChanged

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 273 · prototype

```
FRegisteredModesChangedEvent & UAssetEditorSubsystem::OnEditorModesChanged()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133661)

Комментарий исходника

```
Event that is triggered whenever a mode is registered or unregistered
```

<a id="sym-1142345"></a>

## UAssetEditorSubsystem::OnEditorModeRegistered

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 278 · prototype

```
FOnModeRegistered & UAssetEditorSubsystem::OnEditorModeRegistered()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133662)

Комментарий исходника

```
Event that is triggered whenever a mode is registered
```

<a id="sym-1142346"></a>

## UAssetEditorSubsystem::OnEditorModeUnregistered

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 283 · prototype

```
FOnModeUnregistered & UAssetEditorSubsystem::OnEditorModeUnregistered()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133663)

Комментарий исходника

```
Event that is triggered whenever a mode is unregistered
```

<a id="sym-1142347"></a>

## UAssetEditorSubsystem::GetAllowedEditorModes

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 286 · prototype

```
FNamePermissionList & UAssetEditorSubsystem::GetAllowedEditorModes()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133692)

Комментарий исходника

```
Get the permission list that controls which editor modes are exposed
```

<a id="sym-1142348"></a>

## UAssetEditorSubsystem::CreateRecentAssetsMenuForEditor

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 289 · prototype

```
void UAssetEditorSubsystem::CreateRecentAssetsMenuForEditor(const IAssetEditorInstance * InAssetEditorInstance,FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133680)

Комментарий исходника

```
Fill in the given section with the recent assets for the given asset editor instance
```

<a id="sym-1142349"></a>

## UAssetEditorSubsystem::GetRecentlyOpenedAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 291 · function

```
FMainMRUFavoritesList * UAssetEditorSubsystem::GetRecentlyOpenedAssets() const
```

Возвращает результат RecentAssetsList.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает RecentAssetsList.Get()
```

<a id="sym-1142350"></a>

## UAssetEditorSubsystem::HandleRequestOpenAssetMessage

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 299 · prototype

```
void UAssetEditorSubsystem::HandleRequestOpenAssetMessage(const FAssetEditorRequestOpenAsset & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133649)

Комментарий исходника

```
Handles FAssetEditorRequestOpenAsset messages.
```

<a id="sym-1142351"></a>

## UAssetEditorSubsystem::HandleTicker

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 302 · prototype

```
bool UAssetEditorSubsystem::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133653)

Комментарий исходника

```
Handles ticks from the ticker.
```

<a id="sym-1142352"></a>

## UAssetEditorSubsystem::SpawnRestorePreviouslyOpenAssetsNotification

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 305 · prototype

```
void UAssetEditorSubsystem::SpawnRestorePreviouslyOpenAssetsNotification(const bool bCleanShutdown,const TArray<FString> & AssetsToOpen)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133669)

Комментарий исходника

```
Spawn a notification asking the user if they want to restore their previously open assets
```

<a id="sym-1142353"></a>

## UAssetEditorSubsystem::OnConfirmRestorePreviouslyOpenAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 308 · prototype

```
void UAssetEditorSubsystem::OnConfirmRestorePreviouslyOpenAssets(TArray<FString> AssetsToOpen)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133672)

Комментарий исходника

```
Handler for when the "Restore Now" button is clicked on the RestorePreviouslyOpenAssets notification
```

<a id="sym-1142354"></a>

## UAssetEditorSubsystem::OnCancelRestorePreviouslyOpenAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 311 · prototype

```
void UAssetEditorSubsystem::OnCancelRestorePreviouslyOpenAssets()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133673)

Комментарий исходника

```
Handler for when the "Don't Restore" button is clicked on the RestorePreviouslyOpenAssets notification
```

<a id="sym-1142355"></a>

## UAssetEditorSubsystem::RegisterLevelEditorMenuExtensions

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 314 · prototype

```
void UAssetEditorSubsystem::RegisterLevelEditorMenuExtensions()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133678)

Комментарий исходника

```
Register extensions to the Level Editor "File" Menu
```

<a id="sym-1142356"></a>

## UAssetEditorSubsystem::CreateRecentAssetsMenu

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 321 · prototype

```
void UAssetEditorSubsystem::CreateRecentAssetsMenu(UToolMenu * InMenu,const FName InAssetEditorName=FName ())
```

[Разбор связанной реализации](symbols-1134.md#sym-1133676)

Комментарий исходника

```
Fill in the given menu with entries from the recent assets list, clicking on which will open up the asset
@param InMenu The menu to fill in
@param InAssetEditorName If provided, only assets in the list that were opened in this asset editor will be added to the menu
```

<a id="sym-1142357"></a>

## UAssetEditorSubsystem::OnAssetRemoved

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 323 · prototype

```
void UAssetEditorSubsystem::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133620)

<a id="sym-1142358"></a>

## UAssetEditorSubsystem::OnAssetRenamed

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 325 · prototype

```
void UAssetEditorSubsystem::OnAssetRenamed(const FAssetData & AssetData,const FString & AssetOldName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133621)

<a id="sym-1142359"></a>

## UAssetEditorSubsystem::SaveOpenAssetEditors

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 333 · prototype

```
void UAssetEditorSubsystem::SaveOpenAssetEditors(const bool bOnShutdown)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133682)

<a id="sym-1142360"></a>

## UAssetEditorSubsystem::SaveOpenAssetEditors

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 341 · prototype

```
void UAssetEditorSubsystem::SaveOpenAssetEditors(const bool bOnShutdown,const bool bCancelIfDebugger)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133683)

Комментарий исходника

```
Saves a list of open asset editors so they can be restored on editor restart.
@param bOnShutdown If true, this is handled as if the engine is shutting down right now.
@param bCancelIfDebugger If true, don't save a list of assets to restore if we are running under a debugger.
```

<a id="sym-1142361"></a>

## UAssetEditorSubsystem::RestorePreviouslyOpenAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 344 · prototype

```
void UAssetEditorSubsystem::RestorePreviouslyOpenAssets()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133664)

Комментарий исходника

```
Restore the assets that were previously open when the editor was last closed.
```

<a id="sym-1142362"></a>

## UAssetEditorSubsystem::SetAutoRestoreAndDisableSaving

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 348 · prototype

```
void UAssetEditorSubsystem::SetAutoRestoreAndDisableSaving(const bool bInAutoRestoreAndDisableSaving)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133665)

Комментарий исходника

```
Sets bAutoRestoreAndDisableSaving and sets bRequestRestorePreviouslyOpenAssets to false to avoid running RestorePreviouslyOpenAssets() twice.
```

<a id="sym-1142363"></a>

## UAssetEditorSubsystem::SetAutoRestoreAndDisableSavingOverride

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 351 · prototype

```
void UAssetEditorSubsystem::SetAutoRestoreAndDisableSavingOverride(TOptional<bool> bInAutoRestoreAndDisableSaving)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133666)

Комментарий исходника

```
Set/Unset the bAutoRestoreAndDisableSaving override, along with setting bRequestRestorePreviouslyOpenAssets to false to avoid running RestorePreviouslyOpenAssets() twice
```

<a id="sym-1142364"></a>

## UAssetEditorSubsystem::GetAutoRestoreAndDisableSavingOverride

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 354 · prototype

```
TOptional<bool> UAssetEditorSubsystem::GetAutoRestoreAndDisableSavingOverride() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133667)

Комментарий исходника

```
Get the current value of bAutoRestoreAndDisableSaving
```

<a id="sym-1142365"></a>

## UAssetEditorSubsystem::SetRecentAssetsFilter

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 356 · prototype

```
void UAssetEditorSubsystem::SetRecentAssetsFilter(const FMainMRUFavoritesList::FDoesMRUFavoritesItemPassFilter & InFilter)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133668)

<a id="sym-1142366"></a>

## UAssetEditorSubsystem::GetAssetBeingOpenedMethod

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 362 · prototype

```
TOptional<EAssetOpenMethod> UAssetEditorSubsystem::GetAssetBeingOpenedMethod(TObjectPtr<UObject> Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133645)

Комментарий исходника

```
These functions are used by the Asset Editor Toolkit to query the method in which the given assets are being opened
 These are only valid when the asset is in the process of being opened, i.e while we are in OpenEditorForAsset.
 After which, you should query the asset editor itself to get the open method
```

<a id="sym-1142367"></a>

## UAssetEditorSubsystem::GetAssetsBeingOpenedMethod

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 363 · prototype

```
TOptional<EAssetOpenMethod> UAssetEditorSubsystem::GetAssetsBeingOpenedMethod(TArray<TObjectPtr<UObject>> Assets)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133646)

<a id="sym-1142368"></a>

## UAssetEditorSubsystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 368 · prototype

```
UAssetEditorSubsystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FReadOnlyAssetFilter,const FString &)
```

Явное объявление · строки 368–368

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FReadOnlyAssetFilter,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1142369"></a>

## UAssetEditorSubsystem::AddReadOnlyAssetFilter

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 369 · prototype

```
void UAssetEditorSubsystem::AddReadOnlyAssetFilter(const FName & Owner,const FReadOnlyAssetFilter & ReadOnlyAssetFilter)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133647)

<a id="sym-1142370"></a>

## UAssetEditorSubsystem::RemoveReadOnlyAssetFilter

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 370 · prototype

```
void UAssetEditorSubsystem::RemoveReadOnlyAssetFilter(const FName & Owner)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133648)

<a id="sym-1142371"></a>

## UAssetEditorSubsystem::HandlePackageReloaded

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 375 · prototype

```
void UAssetEditorSubsystem::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133684)

Комментарий исходника

```
Handles a package being reloaded
```

<a id="sym-1142372"></a>

## UAssetEditorSubsystem::OnEditorClose

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 378 · prototype

```
void UAssetEditorSubsystem::OnEditorClose()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133622)

Комментарий исходника

```
Callback for when the Editor closes, before Slate shuts down all the windows.
```

<a id="sym-1142373"></a>

## UAssetEditorSubsystem::RegisterEditorModes

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 380 · prototype

```
void UAssetEditorSubsystem::RegisterEditorModes()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133689)

<a id="sym-1142374"></a>

## UAssetEditorSubsystem::UnregisterEditorModes

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 381 · prototype

```
void UAssetEditorSubsystem::UnregisterEditorModes()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133690)

<a id="sym-1142375"></a>

## UAssetEditorSubsystem::OnSMInstanceElementsEnabled

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 382 · prototype

```
void UAssetEditorSubsystem::OnSMInstanceElementsEnabled()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133691)

<a id="sym-1142376"></a>

## UAssetEditorSubsystem::IsEditorModeAllowed

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 384 · prototype

```
bool UAssetEditorSubsystem::IsEditorModeAllowed(const FName ModeId) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133693)

<a id="sym-1142377"></a>

## UAssetEditorSubsystem::InitializeRecentAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 386 · prototype

```
void UAssetEditorSubsystem::InitializeRecentAssets()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133617)

<a id="sym-1142378"></a>

## UAssetEditorSubsystem::SaveRecentAssets

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 387 · prototype

```
void UAssetEditorSubsystem::SaveRecentAssets(const bool bOnShutdown=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133618)

<a id="sym-1142379"></a>

## UAssetEditorSubsystem::CullRecentAssetEditorsMap

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 388 · prototype

```
void UAssetEditorSubsystem::CullRecentAssetEditorsMap()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133619)

<a id="sym-1142380"></a>

## UAssetEditorSubsystem::ShouldShowRecentAsset

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 390 · prototype

```
bool UAssetEditorSubsystem::ShouldShowRecentAsset(const FString & AssetName,int32 RecentAssetIndex,const FName & InAssetEditorName) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133674)

<a id="sym-1142381"></a>

## UAssetEditorSubsystem::ShouldShowRecentAssetsMenu

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 391 · prototype

```
bool UAssetEditorSubsystem::ShouldShowRecentAssetsMenu(const FName & InAssetEditorName) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133675)

<a id="sym-1142382"></a>

## UAssetEditorSubsystem::FindOrLoadAssetForOpening

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 393 · prototype

```
UObject * UAssetEditorSubsystem::FindOrLoadAssetForOpening(const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133650)

<a id="sym-1142383"></a>

## UAssetEditorSubsystem::FAssetEditorAnalyticInfo::FAssetEditorAnalyticInfo

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 410 · function

```
UAssetEditorSubsystem::FAssetEditorAnalyticInfo::FAssetEditorAnalyticInfo()
```

AST · строки 410–414

```
411 Инициализирует — : SumDuration(0) , NumTimesOpened(0)
413 Пустое тело функции.
```

<a id="sym-1142384"></a>

## UAssetEditorSubsystem::FAssetEntry::FAssetEntry

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 425 · function

```
UAssetEditorSubsystem::FAssetEntry::FAssetEntry(UObject * InRawPtr)
```

AST · строки 425–429

```
426 Инициализирует — : RawPtr(InRawPtr) , ObjectPtr(InRawPtr)
428 Пустое тело функции.
```

<a id="sym-1142385"></a>

## UAssetEditorSubsystem::FAssetEntry::operator ==

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 434 · function

```
bool UAssetEditorSubsystem::FAssetEntry::operator ==(const FAssetEntry & Other) const
```

Результат определяет оператор == для левого операнда RawPtr и правого операнда Other.RawPtr.

AST · строки 434–434

```
434 Возвращает RawPtr == Other.RawPtr
```

<a id="sym-1142386"></a>

## UAssetEditorSubsystem::GetTypeHash

Source/Editor/UnrealEd/Public/Subsystems/AssetEditorSubsystem.h, строка 436 · function

```
uint32 UAssetEditorSubsystem::GetTypeHash(const FAssetEntry & AssetEntry)
```

Возвращает результат GetTypeHash с аргументами AssetEntry.RawPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает GetTypeHash(AssetEntry.RawPtr)
```

<a id="sym-1142387"></a>

## UBrowseToAssetOverrideSubsystem::Get

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 24 · prototype

```
UBrowseToAssetOverrideSubsystem * UBrowseToAssetOverrideSubsystem::Get()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133694)

<a id="sym-1142388"></a>

## UBrowseToAssetOverrideSubsystem::HasBrowseToAssetOverride

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 30 · prototype

```
bool UBrowseToAssetOverrideSubsystem::HasBrowseToAssetOverride(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133695)

Комментарий исходника

```
Given an object, see if it has a "browse to asset" override.
@return Returns true if there is an override.
```

<a id="sym-1142389"></a>

## UBrowseToAssetOverrideSubsystem::TryGetBrowseToAssetOverride

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 36 · prototype

```
bool UBrowseToAssetOverrideSubsystem::TryGetBrowseToAssetOverride(const UObject * Object,FTopLevelAssetPath & OutAssetPath) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133696)

Комментарий исходника

```
Given an object, see if it has a "browse to asset" override.
@return Returns true if there is an override.
```

<a id="sym-1142390"></a>

## UBrowseToAssetOverrideSubsystem::TryGetBrowseToAssetOverride

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 42 · prototype

```
bool UBrowseToAssetOverrideSubsystem::TryGetBrowseToAssetOverride(const UObject * Object,FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133697)

Комментарий исходника

```
Given an object, see if it has a "browse to asset" override.
@return Returns true if there is an override.
```

<a id="sym-1142391"></a>

## UBrowseToAssetOverrideSubsystem::GetBrowseToAssetOverride

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 49 · prototype

```
FName UBrowseToAssetOverrideSubsystem::GetBrowseToAssetOverride(const UObject * Object)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133698)

Комментарий исходника

```
Given an object, see if it has a "browse to asset" package name override.
@return The package name of override, or None if there is no override.
```

<a id="sym-1142392"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 55 · prototype

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass(const FTopLevelAssetPath & Class,FGetBrowseToAssetOverrideDelegate && Callback)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133699)

Комментарий исходника

```
Register a per-class override for the "browse to asset" resolution.
@note Callback should return a valid top level asset path if there is an override.
```

<a id="sym-1142393"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 58 · function

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass(FGetBrowseToAssetOverrideDelegate && Callback)
```

AST · строки 58–61

```
60 Вызывает RegisterBrowseToAssetOverrideForClass(ClassType::StaticClass()->GetClassPathName(), MoveTemp(Callback))
```

<a id="sym-1142394"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 68 · prototype

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass(const FTopLevelAssetPath & Class,FBrowseToAssetOverrideDelegate && Callback)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133700)

Комментарий исходника

```
Register a per-class override for the "browse to asset" resolution.
@note Callback should return a package name, or None if there is no override.
```

<a id="sym-1142395"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 72 · function

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForClass(FBrowseToAssetOverrideDelegate && Callback)
```

AST · строки 72–75

```
74 Вызывает RegisterBrowseToAssetOverrideForClass(ClassType::StaticClass()->GetClassPathName(), MoveTemp(Callback))
```

<a id="sym-1142396"></a>

## UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForClass

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 80 · prototype

```
void UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForClass(const FTopLevelAssetPath & Class)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133702)

Комментарий исходника

```
Unregister a per-class override for the "browse to asset" resolution.
```

<a id="sym-1142397"></a>

## UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForClass

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 83 · function

```
void UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForClass()
```

AST · строки 83–86

```
85 Вызывает UnregisterBrowseToAssetOverrideForClass(ClassType::StaticClass()->GetClassPathName())
```

<a id="sym-1142398"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 92 · prototype

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface(const FTopLevelAssetPath & Interface,FGetBrowseToAssetOverrideDelegate && Callback)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133703)

Комментарий исходника

```
Register a per-interface override for the "browse to asset" resolution.
@note Callback should return a valid top level asset path if there is an override.
```

<a id="sym-1142399"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 95 · function

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface(FGetBrowseToAssetOverrideDelegate && Callback)
```

AST · строки 95–98

```
97 Вызывает RegisterBrowseToAssetOverrideForInterface(InterfaceType::UClassType::StaticClass()->GetClassPathName(), MoveTemp(Callback))
```

<a id="sym-1142400"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 105 · prototype

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface(const FTopLevelAssetPath & Interface,FBrowseToAssetOverrideDelegate && Callback)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133704)

Комментарий исходника

```
Register a per-interface override for the "browse to asset" resolution.
@note Callback should return a package name, or None if there is no override.
```

<a id="sym-1142401"></a>

## UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 109 · function

```
void UBrowseToAssetOverrideSubsystem::RegisterBrowseToAssetOverrideForInterface(FBrowseToAssetOverrideDelegate && Callback)
```

AST · строки 109–112

```
111 Вызывает RegisterBrowseToAssetOverrideForInterface(InterfaceType::UClassType::StaticClass()->GetClassPathName(), MoveTemp(Callback))
```

<a id="sym-1142402"></a>

## UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForInterface

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 117 · prototype

```
void UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForInterface(const FTopLevelAssetPath & Interface)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133706)

Комментарий исходника

```
Unregister a per-interface override for the "browse to asset" resolution.
```

<a id="sym-1142403"></a>

## UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForInterface

Source/Editor/UnrealEd/Public/Subsystems/BrowseToAssetOverrideSubsystem.h, строка 120 · function

```
void UBrowseToAssetOverrideSubsystem::UnregisterBrowseToAssetOverrideForInterface()
```

AST · строки 120–123

```
122 Вызывает UnregisterBrowseToAssetOverrideForInterface(InterfaceType::UClassType::StaticClass()->GetClassPathName())
```

<a id="sym-1142404"></a>

## UBrushEditingSubsystem::UBrushEditingSubsystem

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 22 · prototype

```
UBrushEditingSubsystem::UBrushEditingSubsystem()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133707)

<a id="sym-1142405"></a>

## UBrushEditingSubsystem::ProcessClickOnBrushGeometry

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 25 · function

```
bool UBrushEditingSubsystem::ProcessClickOnBrushGeometry(FLevelEditorViewportClient * ViewportClient,HHitProxy * InHitProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1142406"></a>

## UBrushEditingSubsystem::ProcessClickOnBrushGeometry

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 26 · function

```
bool UBrushEditingSubsystem::ProcessClickOnBrushGeometry(FEditorViewportClient * ViewportClient,HHitProxy * InHitProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1142407"></a>

## UBrushEditingSubsystem::UpdateGeometryFromSelectedBrushes

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 29 · function

```
void UBrushEditingSubsystem::UpdateGeometryFromSelectedBrushes()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1142408"></a>

## UBrushEditingSubsystem::UpdateGeometryFromBrush

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 30 · function

```
void UBrushEditingSubsystem::UpdateGeometryFromBrush(ABrush * Brush)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1142409"></a>

## UBrushEditingSubsystem::IsGeometryEditorModeActive

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 32 · function

```
bool UBrushEditingSubsystem::IsGeometryEditorModeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1142410"></a>

## UBrushEditingSubsystem::DeselectAllEditingGeometry

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 34 · function

```
void UBrushEditingSubsystem::DeselectAllEditingGeometry()
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1142411"></a>

## UBrushEditingSubsystem::HandleActorDelete

Source/Editor/UnrealEd/Public/Subsystems/BrushEditingSubsystem.h, строка 36 · function

```
bool UBrushEditingSubsystem::HandleActorDelete()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1142412"></a>

## UCollectionManagerScriptingSubsystem::GetCollectionContainers

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 57 · prototype

```
UE_API TArray<FCollectionScriptingContainerSource> UCollectionManagerScriptingSubsystem::GetCollectionContainers()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133715)

Комментарий исходника

```
Gets all available collection containers.

@return Array of all collection containers.
```

<a id="sym-1142413"></a>

## UCollectionManagerScriptingSubsystem::CreateCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 70 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::CreateCollection(const FCollectionScriptingContainerSource Container,const FName Collection,const ECollectionScriptingShareType ShareType,FCollectionScriptingRef & OutNewCollection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133717)

Комментарий исходника

```
Create a new collection with the given name and share type in the provided collection container.

@param Container The container the collection should be created in. "None" defaults to the base game's container.
@param Collection Name to give to the collection.
@param ShareType Whether the collection should be local, private, or shared?
@param OutNewCollection The newly created collection.

@return True if the collection was created, false otherwise (see the output log for details on error).
```

<a id="sym-1142414"></a>

## UCollectionManagerScriptingSubsystem::CreateOrEmptyCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 83 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::CreateOrEmptyCollection(const FCollectionScriptingContainerSource Container,const FName Collection,const ECollectionScriptingShareType ShareType,FCollectionScriptingRef & OutNewOrEmptyCollection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133718)

Комментарий исходника

```
Create a new collection with the given name and share type in the provided collection container if it doesn't already exist, or empty the existing collection if it does.

@param Container The container the collection should be created or found in. "None" defaults to the base game's container.
@param Collection Name of the collection to create or empty.
@param ShareType Whether the collection should be local, private, or shared?
@param OutNewOrEmptyCollection The collection that was created or emptied.

@return True if the collection was created or emptied, false otherwise (see the output log for details on error).
```

<a id="sym-1142415"></a>

## UCollectionManagerScriptingSubsystem::GetCollections

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 94 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetCollections(const FCollectionScriptingContainerSource Container,TArray<FCollectionScriptingRef> & OutCollections)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133719)

Комментарий исходника

```
Get all available collections in the specified container.

@param Container The container to retrieve collections from. "None" defaults to the base game's container.
@param OutCollections The collections found in the container.

@return True if OutCollections contains at least one collection, false otherwise (see the output log for details on error).
```

<a id="sym-1142416"></a>

## UCollectionManagerScriptingSubsystem::DestroyCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 104 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::DestroyCollection(const FCollectionScriptingRef & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133721)

Комментарий исходника

```
Destroy the given collection.

@param Collection The collection to destroy.

@return True if the collection was destroyed, false otherwise (see the output log for details on error).
```

<a id="sym-1142417"></a>

## UCollectionManagerScriptingSubsystem::RenameCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 116 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RenameCollection(const FCollectionScriptingRef & Collection,const FName NewName,const ECollectionScriptingShareType NewShareType)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133722)

Комментарий исходника

```
Rename the given collection.

@param Collection The collection to rename.
@param NewName New name to give to the collection.
@param NewShareType New share type to give to the collection (local, private, or shared).

@return True if the collection was renamed, false otherwise (see the output log for details on error).
```

<a id="sym-1142418"></a>

## UCollectionManagerScriptingSubsystem::ReparentCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 127 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::ReparentCollection(const FCollectionScriptingRef & Collection,const FCollectionScriptingRef NewParentCollection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133723)

Комментарий исходника

```
Re-parent the given collection.

@param Collection The collection to re-parent.
@param NewParentCollection The new parent collection, or "None" to have the collection become a root collection.

@return True if the collection was re-parented, false otherwise (see the output log for details on error).
```

<a id="sym-1142419"></a>

## UCollectionManagerScriptingSubsystem::EmptyCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 137 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::EmptyCollection(const FCollectionScriptingRef & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133724)

Комментарий исходника

```
Remove all assets from the given collection.

@param Collection The collection to modify.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142420"></a>

## UCollectionManagerScriptingSubsystem::AddAssetToCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 148 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::AddAssetToCollection(const FCollectionScriptingRef & Collection,const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133725)

Комментарий исходника

```
Add the given asset to the given collection.

@param Collection The collection to modify. Will be created if it does not exist.
@param AssetPath Asset to add (its path name, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142421"></a>

## UCollectionManagerScriptingSubsystem::AddAssetDataToCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 159 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::AddAssetDataToCollection(const FCollectionScriptingRef & Collection,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133726)

Комментарий исходника

```
Add the given asset to the given collection.

@param Collection The collection to modify. Will be created if it does not exist.
@param AssetData Asset to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142422"></a>

## UCollectionManagerScriptingSubsystem::AddAssetPtrToCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 170 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::AddAssetPtrToCollection(const FCollectionScriptingRef & Collection,const UObject * AssetPtr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133727)

Комментарий исходника

```
Add the given asset to the given collection.

@param Collection The collection to modify. Will be created if it does not exist.
@param AssetPtr Asset to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142423"></a>

## UCollectionManagerScriptingSubsystem::AddAssetsToCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 181 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::AddAssetsToCollection(const FCollectionScriptingRef & Collection,const TArray<FSoftObjectPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133728)

Комментарий исходника

```
Add the given assets to the given collection.

@param Collection The collection to modify. Will be created if it does not exist.
@param AssetPaths Assets to add (their paths, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142424"></a>

## UCollectionManagerScriptingSubsystem::AddAssetDatasToCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 192 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::AddAssetDatasToCollection(const FCollectionScriptingRef & Collection,const TArray<FAssetData> & AssetDatas)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133729)

Комментарий исходника

```
Add the given assets to the given collection.

@param Collection The collection to modify. Will be created if it does not exist.
@param AssetDatas Assets to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142425"></a>

## UCollectionManagerScriptingSubsystem::AddAssetPtrsToCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 203 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::AddAssetPtrsToCollection(const FCollectionScriptingRef & Collection,const TArray<UObject * > & AssetPtrs)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133731)

Комментарий исходника

```
Add the given assets to the given collection.

@param Collection The collection to modify. Will be created if it does not exist.
@param AssetPtrs Assets to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142426"></a>

## UCollectionManagerScriptingSubsystem::RemoveAssetFromCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 214 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RemoveAssetFromCollection(const FCollectionScriptingRef & Collection,const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133733)

Комментарий исходника

```
Remove the given asset from the given collection.

@param Collection The collection to modify.
@param AssetPath Asset to remove (its path, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142427"></a>

## UCollectionManagerScriptingSubsystem::RemoveAssetDataFromCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 225 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RemoveAssetDataFromCollection(const FCollectionScriptingRef & Collection,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133734)

Комментарий исходника

```
Remove the given asset from the given collection.

@param Collection The collection to modify.
@param AssetData Asset to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142428"></a>

## UCollectionManagerScriptingSubsystem::RemoveAssetPtrFromCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 236 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RemoveAssetPtrFromCollection(const FCollectionScriptingRef & Collection,const UObject * AssetPtr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133735)

Комментарий исходника

```
Remove the given asset from the given collection.

@param Collection The collection to modify.
@param AssetPtr Asset to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142429"></a>

## UCollectionManagerScriptingSubsystem::RemoveAssetsFromCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 247 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RemoveAssetsFromCollection(const FCollectionScriptingRef & Collection,const TArray<FSoftObjectPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133736)

Комментарий исходника

```
Remove the given assets from the given collection.

@param Collection The collection to modify.
@param AssetPaths Assets to remove (their paths, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142430"></a>

## UCollectionManagerScriptingSubsystem::RemoveAssetDatasFromCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 258 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RemoveAssetDatasFromCollection(const FCollectionScriptingRef & Collection,const TArray<FAssetData> & AssetDatas)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133737)

Комментарий исходника

```
Remove the given assets from the given collection.

@param Collection The collection to modify.
@param AssetDatas Assets to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142431"></a>

## UCollectionManagerScriptingSubsystem::RemoveAssetPtrsFromCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 269 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::RemoveAssetPtrsFromCollection(const FCollectionScriptingRef & Collection,const TArray<UObject * > & AssetPtrs)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133739)

Комментарий исходника

```
Remove the given assets from the given collection.

@param Collection The collection to modify.
@param AssetPtrs Assets to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-1142432"></a>

## UCollectionManagerScriptingSubsystem::CollectionExists

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 281 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::CollectionExists(const FCollectionScriptingContainerSource Container,const FName Collection,const ECollectionScriptingShareType ShareType)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133741)

Комментарий исходника

```
Check whether the given collection exists in the given container (matching both name and share type).

@param Container The container to search. "None" defaults to the base game's container.
@param Collection The name of the collection to look for.
@param ShareType The share type of the collection to look for.

@return True if the collection exists, false otherwise (if false is due to an error, see the output log for details).
```

<a id="sym-1142433"></a>

## UCollectionManagerScriptingSubsystem::GetCollectionsByName

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 293 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetCollectionsByName(const FCollectionScriptingContainerSource Container,const FName Collection,TArray<FCollectionScriptingRef> & OutCollections)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133742)

Комментарий исходника

```
Gets the given collections in the given container (matching only by name).

@param Container The container to search. "None" defaults to the base game's container.
@param Collection The collection to look for.
@param OutCollections The collections found.

@return True if OutCollections contains at least one collection, false otherwise (see the output log for details on error).
```

<a id="sym-1142434"></a>

## UCollectionManagerScriptingSubsystem::GetAssetsInCollection

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 304 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetAssetsInCollection(const FCollectionScriptingRef & Collection,TArray<FAssetData> & OutAssets)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133744)

Комментарий исходника

```
Get the assets in the given collection.

@param Collection The collection from which to retrieve assets.
@param OutAssets The assets found in the collection.

@return True if the collection exists, false otherwise (see the output log for details on error).
```

<a id="sym-1142435"></a>

## UCollectionManagerScriptingSubsystem::GetCollectionColor

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 315 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetCollectionColor(const FCollectionScriptingRef & Collection,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133745)

Комментарий исходника

```
Get the color of the given collection.

@param Collection The collection to get the color of.
@param OutColor The collection's color.

@return True if the collection exists and has a color set, false otherwise (see the output log for details on error).
```

<a id="sym-1142436"></a>

## UCollectionManagerScriptingSubsystem::SetCollectionColor

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 326 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::SetCollectionColor(const FCollectionScriptingRef & Collection,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133746)

Комментарий исходника

```
Set the color of the given collection.

@param Collection The collection to set the color of.
@param Color The new collection color.

@return True if the collection exists and the color was set, false otherwise (see the output log for details on error).
```

<a id="sym-1142437"></a>

## UCollectionManagerScriptingSubsystem::ClearCollectionColor

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 336 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::ClearCollectionColor(const FCollectionScriptingRef & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133747)

Комментарий исходника

```
Clear the color of the given collection.

@param Collection The collection to clear the color of.

@return True if the collection exists and the color was cleared, false otherwise (see the output log for details on error).
```

<a id="sym-1142438"></a>

## UCollectionManagerScriptingSubsystem::GetCollectionsContainingAsset

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 348 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetCollectionsContainingAsset(const FCollectionScriptingContainerSource Container,const FSoftObjectPath & AssetPath,TArray<FCollectionScriptingRef> & OutCollections)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133749)

Комментарий исходника

```
Get the collections in the specified container that contain the given asset.

@param Container Container to search for collections containing the given asset. "None" defaults to the base game's container.
@param AssetPath Asset to test (its path name, eg) /Game/MyFolder/MyAsset.MyAsset).
@param OutCollections Array of the collections that contain the asset.

@return True if the container exists, false otherwise (see the output log for details on error).
```

<a id="sym-1142439"></a>

## UCollectionManagerScriptingSubsystem::GetCollectionsContainingAssetData

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 360 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetCollectionsContainingAssetData(const FCollectionScriptingContainerSource Container,const FAssetData & AssetData,TArray<FCollectionScriptingRef> & OutCollections)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133750)

Комментарий исходника

```
Get the collections in the specified container that contain the given asset.

@param Container Container to search for collections containing the given asset. "None" defaults to the base game's container.
@param AssetData Asset to test.
@param OutCollections Array of the collections that contain the asset.

@return True if the container exists, false otherwise (see the output log for details on error).
```

<a id="sym-1142440"></a>

## UCollectionManagerScriptingSubsystem::GetCollectionsContainingAssetPtr

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 372 · prototype

```
UE_API bool UCollectionManagerScriptingSubsystem::GetCollectionsContainingAssetPtr(const FCollectionScriptingContainerSource Container,const UObject * AssetPtr,TArray<FCollectionScriptingRef> & OutCollections)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133751)

Комментарий исходника

```
Get the collections in the specified container that contain the given asset.

@param Container Container to search for collections containing the given asset. "None" defaults to the base game's container.
@param AssetPtr Asset to test.
@param OutCollections Array of the collections that contain the asset.

@return True if the container exists, false otherwise (see the output log for details on error).
```

<a id="sym-1142441"></a>

## UCollectionManagerScriptingSubsystem::GetBaseGameCollectionContainer

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 380 · prototype

```
UE_API FCollectionScriptingContainerSource UCollectionManagerScriptingSubsystem::GetBaseGameCollectionContainer() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133752)

Комментарий исходника

```
Get the collection container for the base game.

@return The collection container for the base game.
```

<a id="sym-1142442"></a>

## UCollectionManagerScriptingSubsystem::SyncBrowserToCollections

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 389 · prototype

```
UE_API void UCollectionManagerScriptingSubsystem::SyncBrowserToCollections(const TArray<FCollectionScriptingRef> & Collections)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133753)

Комментарий исходника

```
Selects the collections in the most recently used Content Browser (summoning one if necessary)
This is an asynchronous operation that can take a couple of frames to resolve the request

@param Collections The list of collections to sync to in the Content Browser
```

<a id="sym-1142443"></a>

## UCollectionManagerScriptingSubsystem::SetCollectionColor

Source/Editor/UnrealEd/Public/Subsystems/CollectionManagerScriptingSubsystem.h, строка 392 · prototype

```
bool UCollectionManagerScriptingSubsystem::SetCollectionColor(const FCollectionScriptingRef & Collection,const TOptional<FLinearColor> & Color)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133748)

<a id="sym-1142444"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnEditNewActorsDropped,const TArray<UObject * > &,DroppedObjects,const TArray<AActor * > &,DroppedActors)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditNewActorsDropped,const TArray<UObject * > &,DroppedObjects,const TArray<AActor * > &,DroppedActors). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1142445"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnEditNewActorsPlaced,UObject *,ObjToUse,const TArray<AActor * > &,PlacedActors)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditNewActorsPlaced,UObject *,ObjToUse,const TArray<AActor * > &,PlacedActors). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1142446"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnEditCutActorsBegin)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCutActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142447"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 24 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnEditCutActorsEnd)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCutActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142448"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnEditCopyActorsBegin)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCopyActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142449"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 28 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnEditCopyActorsEnd)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCopyActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142450"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 30 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnEditPasteActorsBegin)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditPasteActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142451"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 32 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnEditPasteActorsEnd)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditPasteActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142452"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnDuplicateActorsBegin)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDuplicateActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142453"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 36 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnDuplicateActorsEnd)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDuplicateActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142454"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnDeleteActorsBegin)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142455"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 40 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnDeleteActorsEnd)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142456"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 42 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnActorLabelChanged,AActor *,Actor)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorLabelChanged,AActor *,Actor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1142457"></a>

## UEditorActorSubsystem::Initialize

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 55 · prototype

```
void UEditorActorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133757)

<a id="sym-1142458"></a>

## UEditorActorSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 56 · prototype

```
void UEditorActorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133758)

<a id="sym-1142459"></a>

## UEditorActorSubsystem::DuplicateActor

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 111 · prototype

```
AActor * UEditorActorSubsystem::DuplicateActor(AActor * ActorToDuplicate,UWorld * ToWorld=nullptr,FVector Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133816)

Комментарий исходника

```
Duplicate an actor from the world editor.
@param	ActorToDuplicate	Actor to duplicate.
@param	ToWorld				World to place the duplicated actor in.
@param	Offset				Translation to offset duplicated actor by.
@return	The duplicated actor, or none if it didn't succeed
```

<a id="sym-1142460"></a>

## UEditorActorSubsystem::DuplicateActor

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 112 · prototype

```
AActor * UEditorActorSubsystem::DuplicateActor(AActor * ActorToDuplicate,UWorld * ToWorld,FVector Offset,const FActorDuplicateParameters & DuplicateParams)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133817)

<a id="sym-1142461"></a>

## UEditorActorSubsystem::DuplicateActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 122 · prototype

```
TArray<AActor * > UEditorActorSubsystem::DuplicateActors(const TArray<AActor * > & ActorsToDuplicate,UWorld * ToWorld=nullptr,FVector Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133818)

Комментарий исходника

```
Duplicate actors from the world editor.
@param	ActorsToDuplicate	Actors to duplicate.
@param	ToWorld				World to place the duplicated actors in.
* @param	Offset				Translation to offset duplicated actors by.
@return	The duplicated actors, or empty if it didn't succeed
```

<a id="sym-1142462"></a>

## UEditorActorSubsystem::DuplicateActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 123 · prototype

```
TArray<AActor * > UEditorActorSubsystem::DuplicateActors(const TArray<AActor * > & ActorsToDuplicate,UWorld * ToWorld,FVector Offset,const FActorDuplicateParameters & DuplicateParams)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133819)

<a id="sym-1142463"></a>

## UEditorActorSubsystem::DuplicateSelectedActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 130 · prototype

```
void UEditorActorSubsystem::DuplicateSelectedActors(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133772)

Комментарий исходника

```
Duplicate all the selected actors in the given world
@param	InWorld 	The world the actors are selected in.
```

<a id="sym-1142464"></a>

## UEditorActorSubsystem::DeleteSelectedActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 137 · prototype

```
void UEditorActorSubsystem::DeleteSelectedActors(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133773)

Комментарий исходника

```
Delete all the selected actors in the given world
@param	InWorld 	The world the actors are selected in.
```

<a id="sym-1142465"></a>

## UEditorActorSubsystem::InvertSelection

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 144 · prototype

```
void UEditorActorSubsystem::InvertSelection(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133774)

Комментарий исходника

```
Invert the selection in the given world
@param	InWorld 	The world the selection is in.
```

<a id="sym-1142466"></a>

## UEditorActorSubsystem::SelectAll

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 151 · prototype

```
void UEditorActorSubsystem::SelectAll(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133775)

Комментарий исходника

```
Select all actors and BSP models in the given world, except those which are hidden
 @param	InWorld 	The world the actors are to be selected in.
```

<a id="sym-1142467"></a>

## UEditorActorSubsystem::SelectAllChildren

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 159 · prototype

```
void UEditorActorSubsystem::SelectAllChildren(bool bRecurseChildren)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133776)

Комментарий исходника

```
Select all children actors of the current selection.

@param   bRecurseChildren	True to recurse through all descendants of the children
```

<a id="sym-1142468"></a>

## UEditorActorSubsystem::GetAllLevelActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 166 · prototype

```
TArray<class AActor * > UEditorActorSubsystem::GetAllLevelActors()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133777)

Комментарий исходника

```
Find all loaded Actors in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@return	List of found Actors
```

<a id="sym-1142469"></a>

## UEditorActorSubsystem::GetAllLevelActorsComponents

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 173 · prototype

```
TArray<class UActorComponent * > UEditorActorSubsystem::GetAllLevelActorsComponents()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133778)

Комментарий исходника

```
Find all loaded ActorComponent own by an actor in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@return	List of found ActorComponent
```

<a id="sym-1142470"></a>

## UEditorActorSubsystem::GetSelectedLevelActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 181 · prototype

```
TArray<class AActor * > UEditorActorSubsystem::GetSelectedLevelActors()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133779)

Комментарий исходника

```
Find all loaded Actors that are selected in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@param	ActorClass	Actor Class to find.
@return	List of found Actors
```

<a id="sym-1142471"></a>

## UEditorActorSubsystem::SetSelectedLevelActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 188 · prototype

```
void UEditorActorSubsystem::SetSelectedLevelActors(const TArray<class AActor * > & ActorsToSelect)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133780)

Комментарий исходника

```
Clear the current world editor selection and select the provided actors. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@param	ActorsToSelect	Actor that should be selected in the world editor.
```

<a id="sym-1142472"></a>

## UEditorActorSubsystem::ClearActorSelectionSet

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 192 · prototype

```
void UEditorActorSubsystem::ClearActorSelectionSet()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133781)

Комментарий исходника

```
Remove all actors from the selection set
```

<a id="sym-1142473"></a>

## UEditorActorSubsystem::SelectNothing

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 196 · prototype

```
void UEditorActorSubsystem::SelectNothing()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133782)

Комментарий исходника

```
Selects nothing in the editor (another way to clear the selection)
```

<a id="sym-1142474"></a>

## UEditorActorSubsystem::SetActorSelectionState

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 200 · prototype

```
void UEditorActorSubsystem::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133783)

Комментарий исходника

```
Set the selection state for the selected actor
```

<a id="sym-1142475"></a>

## UEditorActorSubsystem::GetActorReference

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 208 · prototype

```
AActor * UEditorActorSubsystem::GetActorReference(FString PathToActor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133784)

Комментарий исходника

```
Attempts to find the actor specified by PathToActor in the current editor world
@param	PathToActor	The path to the actor (e.g. PersistentLevel.PlayerStart)
@return	A reference to the actor, or none if it wasn't found
```

<a id="sym-1142476"></a>

## UEditorActorSubsystem::SpawnActorFromObject

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 218 · prototype

```
AActor * UEditorActorSubsystem::SpawnActorFromObject(class UObject * ObjectToUse,FVector Location,FRotator Rotation=FRotator::ZeroRotator,bool bTransient=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133785)

Комментарий исходника

```
Create an actor and place it in the world editor. The Actor can be created from a Factory, Archetype, Blueprint, Class or an Asset.
The actor will be created in the current level and will be selected.
@param	ObjectToUse		Asset to attempt to use for an actor to place.
@param	Location		Location of the new actor.
@return	The created actor.
```

<a id="sym-1142477"></a>

## UEditorActorSubsystem::SpawnActorFromClass

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 228 · prototype

```
AActor * UEditorActorSubsystem::SpawnActorFromClass(TSubclassOf<class AActor> ActorClass,FVector Location,FRotator Rotation=FRotator::ZeroRotator,bool bTransient=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133786)

Комментарий исходника

```
Create an actor and place it in the world editor. Can be created from a Blueprint or a Class.
The actor will be created in the current level and will be selected.
@param	ActorClass		Asset to attempt to use for an actor to place.
@param	Location		Location of the new actor.
@return	The created actor.
```

<a id="sym-1142478"></a>

## UEditorActorSubsystem::DestroyActor

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 236 · prototype

```
bool UEditorActorSubsystem::DestroyActor(AActor * ActorToDestroy)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133787)

Комментарий исходника

```
Destroy the actor from the world editor. Notify the Editor that the actor got destroyed.
@param	ActorToDestroy	Actor to destroy.
@return	True if the operation succeeds.
```

<a id="sym-1142479"></a>

## UEditorActorSubsystem::DestroyActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 244 · prototype

```
bool UEditorActorSubsystem::DestroyActors(const TArray<AActor * > & ActorsToDestroy)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133788)

Комментарий исходника

```
Destroy the actors from the world editor. Notify the Editor that the actor got destroyed.
@param	ActorsToDestroy		Actors to destroy.
@return	True if the operation succeeds.
```

<a id="sym-1142480"></a>

## UEditorActorSubsystem::ConvertActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 253 · prototype

```
TArray<class AActor * > UEditorActorSubsystem::ConvertActors(const TArray<class AActor * > & Actors,TSubclassOf<class AActor> ActorClass,const FString & StaticMeshPackagePath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133789)

Комментарий исходника

```
Replace in the level all Actors provided with a new actor of type ActorClass. Destroy all Actors provided.
@param	Actors					List of Actors to replace.
@param	ActorClass				Class/Blueprint of the new actor that will be spawn.
@param	StaticMeshPackagePath	If the list contains Brushes and it is requested to change them to StaticMesh, StaticMeshPackagePath is the package path to where the StaticMesh will be created. ie. /Game/MyFolder/
```

<a id="sym-1142481"></a>

## UEditorActorSubsystem::ConvertLightActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 264 · prototype

```
void UEditorActorSubsystem::ConvertLightActors(UClass * InConvertToClass)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133799)

Комментарий исходника

```
Converts passed in light actors into new actors of another type.
Note: This replaces the old actor with the new actor.
Most properties of the old actor that can be copied are copied to the new actor during this process.
Properties that can be copied are ones found in a common superclass between the actor to convert and the new
class. Common light component properties between the two classes are also copied

@param	InConvertToClass	The light class we are going to convert to.
```

<a id="sym-1142482"></a>

## UEditorActorSubsystem::ConvertBrushesToStaticMesh

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 275 · prototype

```
AActor * UEditorActorSubsystem::ConvertBrushesToStaticMesh(const FString & InStaticMeshPackageName,TArray<ABrush * > & InBrushesToConvert,const FVector & InPivotLocation)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133800)

Комментарий исходника

```
Converts passed in brushes into a single static mesh actor.
Note: This replaces all the brushes with a single actor. This actor will not be attached to anything unless a single brush was converted.

@param	InStaticMeshPackageName		The name to save the brushes to.
@param	InBrushesToConvert			A list of brushes being converted.

@return							Returns the newly created actor with the newly created static mesh.
```

<a id="sym-1142483"></a>

## UEditorActorSubsystem::DoConvertActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 295 · prototype

```
void UEditorActorSubsystem::DoConvertActors(const TArray<AActor * > & InActorsToConvert,UClass * InConvertToClass,const TSet<FString> & InComponentsToConsider,bool bInUseSpecialCases,const FString & InStaticMeshPackageName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133801)

Комментарий исходника

```
Converts passed in actors into new actors of the specified type.
Note: This replaces the old actors with brand new actors while attempting to preserve as many properties as
possible. Properties of the actors components are also attempted to be copied for any component names supplied in
the third parameter. If a component name is specified, it is only copied if a component of the specified name
exists in the source and destination actors, as well as in the class default object of the class of the source
actor, and that all three of those components share a common base class. This approach is used instead of simply
accepting component classes to copy because some actors could potentially have multiple of the same component
type.

@param	InActorsToConvert				Array of actors which should be converted to the new class type
@param	InConvertToClass				Class to convert the provided actors to
@param	InComponentsToConsider		Names of components to consider for property copying as well
@param	bInUseSpecialCases			If true, looks for classes that can be handled by hardcoded conversions
@param	InStaticMeshPackageName		The name to save the brushes to.
```

<a id="sym-1142484"></a>

## UEditorActorSubsystem::ConvertActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 312 · prototype

```
void UEditorActorSubsystem::ConvertActors(const TArray<AActor * > & InActorsToConvert,UClass * InConvertToClass,const TSet<FString> & InComponentsToConsider,bool bInUseSpecialCases=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133802)

Комментарий исходника

```
Sets up for a potentially deferred ConvertActors call, based on if any brushes are being converted to a static
mesh. If one (or more) are being converted, the user will need to put in a package before the process continues.

@param	InActorsToConvert			Array of actors which should be converted to the new class type
@param	InConvertToClass			Class to convert the provided actors to
@param	InComponentsToConsider	Names of components to consider for property copying as well
@param	bInUseSpecialCases		If true, looks for classes that can be handled by hardcoded conversions
```

<a id="sym-1142485"></a>

## UEditorActorSubsystem::ConvertSelectedBrushesToVolumes

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 324 · prototype

```
void UEditorActorSubsystem::ConvertSelectedBrushesToVolumes(UClass * InVolumeClass)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133803)

Комментарий исходника

```
Function to convert selected brushes into volumes of the provided class.

@param	InVolumeClass	Class of volume that selected brushes should be converted into
```

<a id="sym-1142486"></a>

## UEditorActorSubsystem::ConvertActorsFromClass

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 332 · prototype

```
void UEditorActorSubsystem::ConvertActorsFromClass(const UClass * InFromClass,UClass * InToClass)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133813)

Комментарий исходника

```
Called to convert actors of one class type to another

@param InFromClass The class converting from
@param InToClass	The class converting to
```

<a id="sym-1142487"></a>

## UEditorActorSubsystem::ReplaceSelectedActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 340 · prototype

```
void UEditorActorSubsystem::ReplaceSelectedActors(UActorFactory * InFactory,const FAssetData & InAssetData,bool bInCopySourceProperties=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133814)

Комментарий исходника

```
Replaces the selected Actors with the same number of a different kind of Actor using the specified factory to spawn the new Actors
note that only Location, Rotation, Drawscale, Drawscale3D, Tag, and Group are copied from the old Actors

@param InFactory - the Factory to use to create Actors
```

<a id="sym-1142488"></a>

## UEditorActorSubsystem::ReplaceActors

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 353 · prototype

```
void UEditorActorSubsystem::ReplaceActors(UActorFactory * InFactory,const FAssetData & InAssetData,const TArray<AActor * > & InActorsToReplace,TArray<AActor * > * InOutNewActors=nullptr,bool bInCopySourceProperties=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133815)

Комментарий исходника

```
Replaces specified Actors with the same number of a different kind of Actor using the specified factory to spawn the new Actors
note that only Location, Rotation, Drawscale, Drawscale3D, Tag, and Group are copied from the old Actors

@param InFactory - the Factory to use to create Actors
@param InAssetData - the asset to feed the Factory
@param InActorsToReplace - Actors to replace
@param InOutNewActors - Actors that were created
```

<a id="sym-1142489"></a>

## UEditorActorSubsystem::SetActorTransform

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 366 · prototype

```
bool UEditorActorSubsystem::SetActorTransform(AActor * InActor,const FTransform & InWorldTransform)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133820)

Комментарий исходника

```
Sets the world transform of the given actor, if possible.
@returns false if the world transform could not be set.
```

<a id="sym-1142490"></a>

## UEditorActorSubsystem::SetComponentTransform

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 373 · prototype

```
bool UEditorActorSubsystem::SetComponentTransform(USceneComponent * InSceneComponent,const FTransform & InWorldTransform)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133821)

Комментарий исходника

```
Sets the world transform of the given component, if possible.
@returns false if the world transform could not be set.
```

<a id="sym-1142491"></a>

## UEditorActorSubsystem::BroadcastEditNewActorsDropped

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 378 · prototype

```
void UEditorActorSubsystem::BroadcastEditNewActorsDropped(const TArray<UObject * > & DroppedObjects,const TArray<AActor * > & DroppedActors)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133759)

Комментарий исходника

```
To fire before an Actor is Dropped
```

<a id="sym-1142492"></a>

## UEditorActorSubsystem::BroadcastEditNewActorsPlaced

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 381 · prototype

```
void UEditorActorSubsystem::BroadcastEditNewActorsPlaced(UObject * ObjToUse,const TArray<AActor * > & PlacedActors)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133760)

Комментарий исходника

```
To fire before an Actor is Placed
```

<a id="sym-1142493"></a>

## UEditorActorSubsystem::BroadcastEditCutActorsBegin

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 384 · prototype

```
void UEditorActorSubsystem::BroadcastEditCutActorsBegin()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133761)

Комментарий исходника

```
To fire before an Actor is Cut
```

<a id="sym-1142494"></a>

## UEditorActorSubsystem::BroadcastEditCutActorsEnd

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 387 · prototype

```
void UEditorActorSubsystem::BroadcastEditCutActorsEnd()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133762)

Комментарий исходника

```
To fire after an Actor is Cut
```

<a id="sym-1142495"></a>

## UEditorActorSubsystem::BroadcastEditCopyActorsBegin

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 390 · prototype

```
void UEditorActorSubsystem::BroadcastEditCopyActorsBegin()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133763)

Комментарий исходника

```
To fire before an Actor is Copied
```

<a id="sym-1142496"></a>

## UEditorActorSubsystem::BroadcastEditCopyActorsEnd

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 393 · prototype

```
void UEditorActorSubsystem::BroadcastEditCopyActorsEnd()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133764)

Комментарий исходника

```
To fire after an Actor is Copied
```

<a id="sym-1142497"></a>

## UEditorActorSubsystem::BroadcastEditPasteActorsBegin

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 396 · prototype

```
void UEditorActorSubsystem::BroadcastEditPasteActorsBegin()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133765)

Комментарий исходника

```
To fire before an Actor is Pasted
```

<a id="sym-1142498"></a>

## UEditorActorSubsystem::BroadcastEditPasteActorsEnd

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 399 · prototype

```
void UEditorActorSubsystem::BroadcastEditPasteActorsEnd()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133766)

Комментарий исходника

```
To fire after an Actor is Pasted
```

<a id="sym-1142499"></a>

## UEditorActorSubsystem::BroadcastDuplicateActorsBegin

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 402 · prototype

```
void UEditorActorSubsystem::BroadcastDuplicateActorsBegin()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133767)

Комментарий исходника

```
To fire before an Actor is duplicated
```

<a id="sym-1142500"></a>

## UEditorActorSubsystem::BroadcastDuplicateActorsEnd

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 405 · prototype

```
void UEditorActorSubsystem::BroadcastDuplicateActorsEnd()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133768)

Комментарий исходника

```
To fire after an Actor is duplicated
```

<a id="sym-1142501"></a>

## UEditorActorSubsystem::BroadcastDeleteActorsBegin

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 408 · prototype

```
void UEditorActorSubsystem::BroadcastDeleteActorsBegin()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133769)

Комментарий исходника

```
To fire before an Actor is Deleted
```

<a id="sym-1142502"></a>

## UEditorActorSubsystem::BroadcastDeleteActorsEnd

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 411 · prototype

```
void UEditorActorSubsystem::BroadcastDeleteActorsEnd()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133770)

Комментарий исходника

```
To fire after an Actor is Deleted
```

<a id="sym-1142503"></a>

## UEditorActorSubsystem::BroadcastActorLabelChanged

Source/Editor/UnrealEd/Public/Subsystems/EditorActorSubsystem.h, строка 414 · prototype

```
void UEditorActorSubsystem::BroadcastActorLabelChanged(AActor * Actor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133771)

Комментарий исходника

```
To fire after an Actor has changed label
```

<a id="sym-1142504"></a>

## UEditorAssetSubsystem::UEditorAssetSubsystem

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 44 · prototype

```
UEditorAssetSubsystem::UEditorAssetSubsystem()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133839)

<a id="sym-1142505"></a>

## UEditorAssetSubsystem::Initialize

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 45 · prototype

```
void UEditorAssetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133840)

<a id="sym-1142506"></a>

## UEditorAssetSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 46 · prototype

```
void UEditorAssetSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133841)

<a id="sym-1142507"></a>

## UEditorAssetSubsystem::LoadAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 54 · prototype

```
UObject * UEditorAssetSubsystem::LoadAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133842)

Комментарий исходника

```
Load an asset. It will verify if the object is already loaded and only load it if it's necessary.
@param	AssetPath		Asset Path of the asset to load
@return	Found or loaded asset.
```

<a id="sym-1142508"></a>

## UEditorAssetSubsystem::LoadBlueprintClass

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 62 · prototype

```
UClass * UEditorAssetSubsystem::LoadBlueprintClass(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133843)

Комментарий исходника

```
Load a Blueprint asset and return its generated class. It will verify if the object is already loaded and only load it if it's necessary.
@param	AssetPath		Asset Path of the Blueprint asset.
@return	Found or loaded class.
```

<a id="sym-1142509"></a>

## UEditorAssetSubsystem::GetPathNameForLoadedAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 71 · prototype

```
FString UEditorAssetSubsystem::GetPathNameForLoadedAsset(UObject * LoadedAsset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133844)

Комментарий исходника

```
Return a valid AssetPath for a loaded asset.
Similar to GetPathName(). The format will be: /Game/MyFolder/MyAsset.MyAsset
@param	LoadedAsset		The loaded asset to get the path of.
@return	If valid, the asset Path of the loaded asset.
```

<a id="sym-1142510"></a>

## UEditorAssetSubsystem::FindAssetData

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 79 · prototype

```
FAssetData UEditorAssetSubsystem::FindAssetData(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133845)

Комментарий исходника

```
Return the AssetData for the Asset that can then be used with AssetRegistryHelpers.
@param	AssetPath	Asset Path to retrieve data from.
@return	The AssetData found.
```

<a id="sym-1142511"></a>

## UEditorAssetSubsystem::DoesAssetExist

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 87 · prototype

```
bool UEditorAssetSubsystem::DoesAssetExist(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133846)

Комментарий исходника

```
Check if an asset exists in the Asset Registry.
@param	AssetPath		Asset Path to check for existence.
@return	True if the asset exists and is valid.
```

<a id="sym-1142512"></a>

## UEditorAssetSubsystem::DoAssetsExist

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 95 · prototype

```
bool UEditorAssetSubsystem::DoAssetsExist(const TArray<FString> & AssetPaths)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133847)

Комментарий исходника

```
Check if assets exist in the Asset Registry.
@param	AssetPaths		Asset Paths of the assets to check for existence.
@return	True if all assets exist and are valid.
```

<a id="sym-1142513"></a>

## UEditorAssetSubsystem::FindPackageReferencersForAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 108 · prototype

```
TArray<FString> UEditorAssetSubsystem::FindPackageReferencersForAsset(const FString & AssetPath,bool bLoadAssetsToConfirm=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133848)

Комментарий исходника

```
Find Package Referencers for an asset. Only Soft and Hard dependencies will be looked for.
Soft are dependencies which don't need to be loaded for the object to be used.
Hard are dependencies which are required for correct usage of the source asset and must be loaded at the same time.
Other references may exist. The asset may be currently used in memory by another asset, by the editor or by code.
Package dependencies are cached with the asset. False positives can happen until all the assets are loaded and re-saved.
@param	AssetPath				Asset Path of the asset that we are looking for.
@param	bLoadAssetsToConfirm	Whether the asset and any potential referencers will be loaded to confirm the dependencies.
@return	The package paths of the referencers.
```

<a id="sym-1142514"></a>

## UEditorAssetSubsystem::ConsolidateAssets

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 122 · prototype

```
bool UEditorAssetSubsystem::ConsolidateAssets(UObject * AssetToConsolidateTo,const TArray<UObject * > & AssetsToConsolidate)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133849)

Комментарий исходника

```
Consolidates assets by replacing all references/uses of the provided AssetsToConsolidate with references to AssetToConsolidateTo.
This is useful when you want all references of assets to be replaced by a single asset.
The function first attempts to directly replace all relevant references located within objects that are already loaded and in memory.
Next, it deletes the AssetsToConsolidate, leaving behind object redirectors to AssetToConsolidateTo.
@param	AssetToConsolidateTo	Asset to which all references of the AssetsToConsolidate will instead refer to after this operation completes.
@param	AssetsToConsolidate		All references to these assets will be modified to reference AssetToConsolidateTo instead.
@note	The AssetsToConsolidate are DELETED by this function.
@note	Modified objects will be saved if the operation succeeds.
@return	True if the operation succeeds.
```

<a id="sym-1142515"></a>

## UEditorAssetSubsystem::DeleteLoadedAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 133 · prototype

```
bool UEditorAssetSubsystem::DeleteLoadedAsset(UObject * AssetToDelete)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133850)

Комментарий исходника

```
Delete an asset that is already loaded.
This is a Force Delete. It does not check if the asset has references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the file as deleted.
@param	AssetToDelete			Asset to delete.
@return	True if the operation succeeds.
```

<a id="sym-1142516"></a>

## UEditorAssetSubsystem::DeleteLoadedAssets

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 144 · prototype

```
bool UEditorAssetSubsystem::DeleteLoadedAssets(const TArray<UObject * > & AssetsToDelete)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133851)

Комментарий исходника

```
Delete assets that are already loaded.
This is a Force Delete. It does not check if the assets have references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the files as deleted.
@param	AssetsToDelete			Loaded assets to delete.
@return	True if the operation succeeds.
```

<a id="sym-1142517"></a>

## UEditorAssetSubsystem::DeleteAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 155 · prototype

```
bool UEditorAssetSubsystem::DeleteAsset(const FString & AssetPathToDelete)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133852)

Комментарий исходника

```
Delete the package an asset is in. All objects in the package will be deleted.
This is a Force Delete. It does not check if the asset has references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the file as deleted. The Asset will be loaded before being deleted.
@param	AssetPathToDelete		Asset Path of the asset to delete.
@return	True if the operation succeeds.
```

<a id="sym-1142518"></a>

## UEditorAssetSubsystem::DeleteDirectory

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 167 · prototype

```
bool UEditorAssetSubsystem::DeleteDirectory(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133853)

Комментарий исходника

```
Delete the packages inside a directory. If the directory is then empty, delete the directory.
This is a Force Delete. It does not check if the assets have references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the file as deleted. Assets will be loaded before being deleted.
The search is always recursive. It will try to delete the sub folders.
@param	DirectoryPath		Directory that will be marked for deletion and deleted.
@return	True if the operation succeeds.
```

<a id="sym-1142519"></a>

## UEditorAssetSubsystem::DuplicateLoadedAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 176 · prototype

```
UObject * UEditorAssetSubsystem::DuplicateLoadedAsset(UObject * SourceAsset,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133855)

Комментарий исходника

```
Duplicate an asset that is already loaded. Will try to checkout the file.
@param	SourceAsset				Asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the duplicated asset.
@return	The duplicated object if the operation succeeds
```

<a id="sym-1142520"></a>

## UEditorAssetSubsystem::DuplicateAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 185 · prototype

```
UObject * UEditorAssetSubsystem::DuplicateAsset(const FString & SourceAssetPath,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133856)

Комментарий исходника

```
Duplicate an asset. Will try to checkout the file. The Asset will be loaded before being duplicated.
@param	SourceAssetPath			Asset Path of the asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the duplicated asset.
@return	The duplicated object if the operation succeeds.
```

<a id="sym-1142521"></a>

## UEditorAssetSubsystem::DuplicateDirectory

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 195 · prototype

```
bool UEditorAssetSubsystem::DuplicateDirectory(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133857)

Комментарий исходника

```
Duplicate a directory and the assets in it.
Will try to checkout the files. The Assets will be loaded before being duplicated.
@param	SourceDirectoryPath			Directory of the assets that we want to duplicate from.
@param	DestinationDirectoryPath	Directory of the duplicated asset.
@return	The duplicated object if the operation succeeds.
```

<a id="sym-1142522"></a>

## UEditorAssetSubsystem::RenameLoadedAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 205 · prototype

```
bool UEditorAssetSubsystem::RenameLoadedAsset(UObject * SourceAsset,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133859)

Комментарий исходника

```
Rename an asset that is already loaded. Equivalent to a Move operation.
Will try to checkout the file.
@param	SourceAsset				Asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the duplicated asset.
@return	True if the operation succeeds.
```

<a id="sym-1142523"></a>

## UEditorAssetSubsystem::RenameAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 215 · prototype

```
bool UEditorAssetSubsystem::RenameAsset(const FString & SourceAssetPath,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133860)

Комментарий исходника

```
Rename an asset. Equivalent to a Move operation.
Will try to checkout the file. The Asset will be loaded before being renamed.
@param	SourceAssetPath			Asset Path of the asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the renamed asset.
@return	True if the operation succeeds.
```

<a id="sym-1142524"></a>

## UEditorAssetSubsystem::RenameDirectory

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 225 · prototype

```
bool UEditorAssetSubsystem::RenameDirectory(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133861)

Комментарий исходника

```
Rename a directory. Equivalent to a Move operation moving all contained assets.
Will try to checkout the files. The Assets will be loaded before being renamed.
@param	SourceDirectoryPath			Directory of the assets that we want to rename from.
@param	DestinationDirectoryPath	Directory of the renamed asset.
@return	True if the operation succeeds.
```

<a id="sym-1142525"></a>

## UEditorAssetSubsystem::SetDirtyFlag

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 234 · prototype

```
bool UEditorAssetSubsystem::SetDirtyFlag(UObject * Object,const bool bDirtyState)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133862)

Комментарий исходника

```
Set the package dirty flag for an asset
@param	Object			Object we want to set the package dirty state.
@param	bDirtyState		The dirty state, true mean the asset package need to be save.
@return	True if the operation succeeds.
```

<a id="sym-1142526"></a>

## UEditorAssetSubsystem::CheckoutLoadedAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 242 · prototype

```
bool UEditorAssetSubsystem::CheckoutLoadedAsset(UObject * AssetToCheckout)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133864)

Комментарий исходника

```
Checkout the asset corresponding to an object.
@param	AssetToCheckout		Asset to checkout.
@return	True if the operation succeeds.
```

<a id="sym-1142527"></a>

## UEditorAssetSubsystem::CheckoutLoadedAssets

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 250 · prototype

```
bool UEditorAssetSubsystem::CheckoutLoadedAssets(const TArray<UObject * > & AssetsToCheckout)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133865)

Комментарий исходника

```
Checkout the assets.
@param	AssetsToCheckout		Assets to checkout.
@return	True if the operation succeeds.
```

<a id="sym-1142528"></a>

## UEditorAssetSubsystem::CheckoutAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 258 · prototype

```
bool UEditorAssetSubsystem::CheckoutAsset(const FString & AssetToCheckout)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133866)

Комментарий исходника

```
Checkout an asset.
@param	AssetToCheckout		Asset Path of the asset that we want to checkout.
@return	True if the operation succeeds.
```

<a id="sym-1142529"></a>

## UEditorAssetSubsystem::CheckoutDirectory

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 268 · prototype

```
bool UEditorAssetSubsystem::CheckoutDirectory(const FString & DirectoryPath,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133867)

Комментарий исходника

```
Checkout all assets in a directory. It will load the assets if needed.
All objects that are in the directory will be checked out. Assets will be loaded before being checked out.
@param	DirectoryPath		Directory of the assets to be checked out.
@param	bRecursive			If the AssetPath is a folder, the search will be recursive and will checkout the assets in the sub folders.
@return	True if the operation succeeds.
```

<a id="sym-1142530"></a>

## UEditorAssetSubsystem::SaveLoadedAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 277 · prototype

```
bool UEditorAssetSubsystem::SaveLoadedAsset(UObject * AssetToSave,bool bOnlyIfIsDirty=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133868)

Комментарий исходника

```
Save the package the asset lives in. All objects that live in the package will be saved. Will try to checkout the file.
@param	AssetToSave			Asset that we want to save.
@param	bOnlyIfIsDirty		Only checkout asset that are dirty.
@return	True if the operation succeeds.
```

<a id="sym-1142531"></a>

## UEditorAssetSubsystem::SaveLoadedAssets

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 286 · prototype

```
bool UEditorAssetSubsystem::SaveLoadedAssets(const TArray<UObject * > & AssetsToSave,bool bOnlyIfIsDirty=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133869)

Комментарий исходника

```
Save the packages the assets live in. All objects that live in the packages will be saved. Will try to checkout the files.
@param	AssetsToSave		Assets that we want to save.
@param	bOnlyIfIsDirty		Only checkout asset that are dirty.
@return	True if the operation succeeds.
```

<a id="sym-1142532"></a>

## UEditorAssetSubsystem::SaveAsset

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 296 · prototype

```
bool UEditorAssetSubsystem::SaveAsset(const FString & AssetToSave,bool bOnlyIfIsDirty=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133870)

Комментарий исходника

```
Save the packages the assets live in. All objects that live in the package will be saved.
Will try to checkout the file first. The Asset will be loaded before being saved.
@param	AssetToSave		Asset Path of the asset that we want to save.
@param	bOnlyIfIsDirty		Only checkout/save the asset if it's dirty.
@return	True if the operation succeeds.
```

<a id="sym-1142533"></a>

## UEditorAssetSubsystem::GetAssetFilenameLengthForCooking

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 300 · prototype

```
int32 UEditorAssetSubsystem::GetAssetFilenameLengthForCooking(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133871)

Комментарий исходника

```
Returns the length of the computed cooked package name and path
```

<a id="sym-1142534"></a>

## UEditorAssetSubsystem::GetLoadedAssetFilenameLengthForCooking

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 304 · prototype

```
int32 UEditorAssetSubsystem::GetLoadedAssetFilenameLengthForCooking(const UObject * Asset)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133872)

Комментарий исходника

```
Returns the length of the computed cooked package name and path
```

<a id="sym-1142535"></a>

## UEditorAssetSubsystem::SaveDirectory

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 315 · prototype

```
bool UEditorAssetSubsystem::SaveDirectory(const FString & DirectoryPath,bool bOnlyIfIsDirty=true,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133873)

Комментарий исходника

```
Save the packages the assets live in inside the directory. All objects that are in the directory will be saved.
Will try to checkout the file first. Assets will be loaded before being saved.
@param	DirectoryPath		Directory that will be checked out and saved.
@param	bOnlyIfIsDirty		Only checkout asset that are dirty.
@param	bRecursive			The search will be recursive and it will save the asset in the sub folders.
@return	True if the operation succeeds.
```

<a id="sym-1142536"></a>

## UEditorAssetSubsystem::DoesDirectoryExist

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 323 · prototype

```
bool UEditorAssetSubsystem::DoesDirectoryExist(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133874)

Комментарий исходника

```
Check if a directory exists.
@param	DirectoryPath		Long Path Name of the directory.
@return	True if it does exist and it is valid.
```

<a id="sym-1142537"></a>

## UEditorAssetSubsystem::DoesDirectoryContainAssets

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 331 · prototype

```
bool UEditorAssetSubsystem::DoesDirectoryContainAssets(const FString & DirectoryPath,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133875)

Комментарий исходника

```
Check if a directory contains any assets.
@param	DirectoryPath		Long Path Name of the directory.
@return	True if there is any assets.
```

<a id="sym-1142538"></a>

## UEditorAssetSubsystem::MakeDirectory

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 339 · prototype

```
bool UEditorAssetSubsystem::MakeDirectory(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133876)

Комментарий исходника

```
Create a directory on disk.
@param	DirectoryPath		Long Path Name of the directory.
@return	True if the operation succeeds.
```

<a id="sym-1142539"></a>

## UEditorAssetSubsystem::ListAssets

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 349 · prototype

```
TArray<FString> UEditorAssetSubsystem::ListAssets(const FString & DirectoryPath,bool bRecursive=true,bool bIncludeFolder=false)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133877)

Комментарий исходника

```
Return the list of all the assets found in the DirectoryPath.
@param	DirectoryPath		Directory path of the asset we want the list from.
@param	bRecursive			The search will be recursive and will look in sub folders.
@param	bIncludeFolder		The result will include folders name.
@return	The list of assets found.
```

<a id="sym-1142540"></a>

## UEditorAssetSubsystem::ListAssetsByTagValue

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 358 · prototype

```
TArray<FString> UEditorAssetSubsystem::ListAssetsByTagValue(FName TagName,const FString & TagValue)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133878)

Комментарий исходника

```
Return the list of all the assets that have the pair of Tag/Value.
@param TagName	The tag associated with the assets requested.
@param TagValue	The value associated with the assets requested.
@return	The list of assets found.
```

<a id="sym-1142541"></a>

## UEditorAssetSubsystem::GetTagValues

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 366 · prototype

```
TMap<FName,FString> UEditorAssetSubsystem::GetTagValues(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133879)

Комментарий исходника

```
Gets all TagValues (from Asset Registry) associated with an (unloaded) asset as strings value.
@param	AssetPath		Asset Path we are trying to find.
@return	The list of all TagNames & TagValues.
```

<a id="sym-1142542"></a>

## UEditorAssetSubsystem::GetMetadataTagValues

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 374 · prototype

```
TMap<FName,FString> UEditorAssetSubsystem::GetMetadataTagValues(UObject * Object)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133880)

Комментарий исходника

```
Get all tags/values of a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@return	The list of all Tags and Values.
```

<a id="sym-1142543"></a>

## UEditorAssetSubsystem::GetMetadataTag

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 383 · prototype

```
FString UEditorAssetSubsystem::GetMetadataTag(UObject * Object,FName Tag)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133881)

Комментарий исходника

```
Get the value associated with the given tag of a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@param	Tag			The tag to find in the metadata.
@return	The string value associated with the tag.
```

<a id="sym-1142544"></a>

## UEditorAssetSubsystem::SetMetadataTag

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 392 · prototype

```
void UEditorAssetSubsystem::SetMetadataTag(UObject * Object,FName Tag,const FString & Value)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133882)

Комментарий исходника

```
Set the value associated with a given tag of a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@param	Tag			The tag to set in the metadata.
@param	Value		The string value to associate with the tag.
```

<a id="sym-1142545"></a>

## UEditorAssetSubsystem::RemoveMetadataTag

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 400 · prototype

```
void UEditorAssetSubsystem::RemoveMetadataTag(UObject * Object,FName Tag)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133883)

Комментарий исходника

```
Remove the given tag from a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@param	Tag			The tag to remove from the metadata.
```

<a id="sym-1142546"></a>

## UEditorAssetSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 408 · prototype

```
UEditorAssetSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnExtractAssetFromFile,const TArray<FString> & Files,TArray<FAssetData> & AssetDataArray)
```

Явное объявление · строки 408–408

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtractAssetFromFile,const TArray<FString> & Files,TArray<FAssetData> & AssetDataArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1142547"></a>

## UEditorAssetSubsystem::DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 413 · prototype

```
UEditorAssetSubsystem::DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnExtractAssetFromFileDynamic,const TArray<FString> &,Files,TArray<FAssetData> &,AssetDataArray)
```

Явное объявление · строки 413–413

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtractAssetFromFileDynamic,const TArray<FString> &,Files,TArray<FAssetData> &,AssetDataArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1142548"></a>

## UEditorAssetSubsystem::AddOnExtractAssetFromFile

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 420 · prototype

```
void UEditorAssetSubsystem::AddOnExtractAssetFromFile(FOnExtractAssetFromFileDynamic Delegate)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133884)

Комментарий исходника

```
Call this to add a callback to extract an asset from a file,
for example from a drag and drop operation.
```

<a id="sym-1142549"></a>

## UEditorAssetSubsystem::RemoveOnExtractAssetFromFile

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 426 · prototype

```
void UEditorAssetSubsystem::RemoveOnExtractAssetFromFile(FOnExtractAssetFromFileDynamic Delegate)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133885)

Комментарий исходника

```
Call this to remove a callback added with AddOnExtractAssetFromFile.
```

<a id="sym-1142550"></a>

## UEditorAssetSubsystem::GetOnExtractAssetFromFile

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 435 · function

```
FOnExtractAssetFromFile & UEditorAssetSubsystem::GetOnExtractAssetFromFile()
```

Границы Ctags · строки 435–435

```
435 Возвращает OnExtractAssetFromFile
```

<a id="sym-1142551"></a>

## UEditorAssetSubsystem::GetAllAssetsByMetaDataTags

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 444 · prototype

```
TArray<FAssetData> UEditorAssetSubsystem::GetAllAssetsByMetaDataTags(const TSet<FName> & RequiredTags,const TSet<UClass * > & AllowedClasses)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133887)

Комментарий исходника

```
Gets all assets which have the given tags.

@params RequiredTags The tags the assets should have
@params AllowedClasses The class types the contained assets should have
```

<a id="sym-1142552"></a>

## UEditorAssetSubsystem::SortByMetaData

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 457 · prototype

```
bool UEditorAssetSubsystem::SortByMetaData(TArray<FAssetData> & Assets,FName MetaDataTag,EEditorAssetMetaDataSortType MetaDataType,EEditorAssetSortOrder SortOrder)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133888)

Комментарий исходника

```
Sorts the assets based on their meta data's type.
Supported types: FString, int, float, FDateTime.

@param Assets The assets to sort
@param MetaDataTag The on which the sort is based
@param MetaDataType The meta data type of MetaDataTag
@param SortOrder Whether to sort ascending or descending
@return Whether the data was sorted, e.g. false if not all assets have the MetaDataTag.
```

<a id="sym-1142553"></a>

## UEditorAssetSubsystem::CallOnExtractAssetFromFileDynamicArray

Source/Editor/UnrealEd/Public/Subsystems/EditorAssetSubsystem.h, строка 465 · prototype

```
void UEditorAssetSubsystem::CallOnExtractAssetFromFileDynamicArray(const TArray<FString> & Files,TArray<FAssetData> & InAssetDataArray)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133886)

Комментарий исходника

```
Calls all the delegates in OnExtractAssetFromFileDynamicArray when OnExtractAssetFromFile
is broadcast.
```

<a id="sym-1142554"></a>

## UEditorSubsystemBlueprintLibrary::GetEditorSubsystem

Source/Editor/UnrealEd/Public/Subsystems/EditorSubsystemBlueprintLibrary.h, строка 20 · prototype

```
UEditorSubsystem * UEditorSubsystemBlueprintLibrary::GetEditorSubsystem(TSubclassOf<UEditorSubsystem> Class)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133892)

Комментарий исходника

```
Get a Local Player Subsystem from the Local Player associated with the provided context
```

<a id="sym-1142555"></a>

## UEditorSubsystemBlueprintLibrary::GetPreviewPlatformOptions

Source/Editor/UnrealEd/Public/Subsystems/EditorSubsystemBlueprintLibrary.h, строка 23 · prototype

```
TArray<FName> UEditorSubsystemBlueprintLibrary::GetPreviewPlatformOptions() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133894)

<a id="sym-1142556"></a>

## UEditorSubsystemBlueprintLibrary::TogglePreviewPlatform

Source/Editor/UnrealEd/Public/Subsystems/EditorSubsystemBlueprintLibrary.h, строка 29 · prototype

```
void UEditorSubsystemBlueprintLibrary::TogglePreviewPlatform()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133895)

Комментарий исходника

```
Toggle the Preview Platform.
```

<a id="sym-1142557"></a>

## UEditorSubsystemBlueprintLibrary::SetPreviewPlatform

Source/Editor/UnrealEd/Public/Subsystems/EditorSubsystemBlueprintLibrary.h, строка 35 · prototype

```
void UEditorSubsystemBlueprintLibrary::SetPreviewPlatform(FName PreviewShaderPlatformName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133896)

Комментарий исходника

```
Sets the Preview Platform
```

<a id="sym-1142558"></a>

## UEditorSubsystemBlueprintLibrary::GetPreviewPlatformName

Source/Editor/UnrealEd/Public/Subsystems/EditorSubsystemBlueprintLibrary.h, строка 41 · prototype

```
FName UEditorSubsystemBlueprintLibrary::GetPreviewPlatformName()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133898)

Комментарий исходника

```
Gets the Preview Platform Name
```

<a id="sym-1142559"></a>

## UEditorSubsystemBlueprintLibrary::DisablePreviewPlatform

Source/Editor/UnrealEd/Public/Subsystems/EditorSubsystemBlueprintLibrary.h, строка 47 · prototype

```
void UEditorSubsystemBlueprintLibrary::DisablePreviewPlatform()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133899)

Комментарий исходника

```
Disable the Preview Platform.
```

<a id="sym-1142560"></a>

## IImportSubsystemTask::~IImportSubsystemTask

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 22 · prototype

```
IImportSubsystemTask::~IImportSubsystemTask()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1142561"></a>

## IImportSubsystemTask::Run

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 24 · prototype

```
void IImportSubsystemTask::Run()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142562"></a>

## UImportSubsystem::UImportSubsystem

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 38 · prototype

```
UImportSubsystem::UImportSubsystem()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133902)

<a id="sym-1142563"></a>

## UImportSubsystem::Initialize

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 40 · prototype

```
void UImportSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133903)

<a id="sym-1142564"></a>

## UImportSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 41 · prototype

```
void UImportSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133906)

<a id="sym-1142565"></a>

## UImportSubsystem::ImportNextTick

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 44 · prototype

```
void UImportSubsystem::ImportNextTick(const TArray<FString> & Files,const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133907)

Комментарий исходника

```
Import files next tick
```

<a id="sym-1142566"></a>

## UImportSubsystem::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 47 · prototype

```
UImportSubsystem::DECLARE_MULTICAST_DELEGATE_FiveParams(FOnAssetPreImport,UFactory *,UClass *,UObject *,const FName &,const TCHAR *)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPreImport,UFactory *,UClass *,UObject *,const FName &,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1142567"></a>

## UImportSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 49 · prototype

```
UImportSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetPostImport,UFactory *,UObject *)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPostImport,UFactory *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1142568"></a>

## UImportSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 51 · prototype

```
UImportSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetReimport,UObject *)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetReimport,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1142569"></a>

## UImportSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 53 · prototype

```
UImportSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetPostLODImport,UObject *,int32)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPostLODImport,UObject *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1142570"></a>

## UImportSubsystem::BroadcastAssetPreImport

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 56 · prototype

```
void UImportSubsystem::BroadcastAssetPreImport(UFactory * InFactory,UClass * InClass,UObject * InParent,const FName & Name,const TCHAR * Type)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133909)

Комментарий исходника

```
Broadcast AssetPreImport, do not broadcast with OnAssetPostImport directly.
```

<a id="sym-1142571"></a>

## UImportSubsystem::BroadcastAssetPostImport

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 58 · prototype

```
void UImportSubsystem::BroadcastAssetPostImport(UFactory * InFactory,UObject * InCreatedObject)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133910)

Комментарий исходника

```
Broadcast AssetPostImport, do not broadcast with OnAssetPostImport directly.
```

<a id="sym-1142572"></a>

## UImportSubsystem::BroadcastAssetReimport

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 60 · prototype

```
void UImportSubsystem::BroadcastAssetReimport(UObject * InCreatedObject)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133911)

Комментарий исходника

```
Broadcast AssetReimport, do not broadcast with OnAssetReimport directly.
```

<a id="sym-1142573"></a>

## UImportSubsystem::BroadcastAssetPostLODImport

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 62 · prototype

```
void UImportSubsystem::BroadcastAssetPostLODImport(UObject * InObject,int32 inLODIndex)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133912)

Комментарий исходника

```
Broadcast AssetPostLODImport, do not broadcast with OnAssetPostLODImport directly.
```

<a id="sym-1142574"></a>

## UImportSubsystem::InterchangeBroadcastAssetPostImport

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 72 · prototype

```
void UImportSubsystem::InterchangeBroadcastAssetPostImport(UObject * InCreatedObject)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133913)

<a id="sym-1142575"></a>

## UImportSubsystem::InterchangeBroadcastAssetPostReimport

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 73 · prototype

```
void UImportSubsystem::InterchangeBroadcastAssetPostReimport(UObject * InCreatedObject)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133914)

<a id="sym-1142576"></a>

## UImportSubsystem::HandleNextTick

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 76 · prototype

```
void UImportSubsystem::HandleNextTick()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133908)

Комментарий исходника

```
Run deferred logic waiting to be run next tick
```

<a id="sym-1142577"></a>

## UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 79 · prototype

```
UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnAssetPreImport_Dyn,UFactory *,InFactory,UClass *,InClass,UObject *,InParent,const FName &,Name,const FString,Type)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPreImport_Dyn,UFactory *,InFactory,UClass *,InClass,UObject *,InParent,const FName &,Name,const FString,Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1142578"></a>

## UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 81 · prototype

```
UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAssetPostImport_Dyn,UFactory *,InFactory,UObject *,InCreatedObject)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPostImport_Dyn,UFactory *,InFactory,UObject *,InCreatedObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1142579"></a>

## UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 83 · prototype

```
UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAssetReimport_Dyn,UObject *,InCreatedObject)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetReimport_Dyn,UObject *,InCreatedObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1142580"></a>

## UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Subsystems/ImportSubsystem.h, строка 85 · prototype

```
UImportSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAssetPostLODImport_Dyn,UObject *,InObject,int32,InLODIndex)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPostLODImport_Dyn,UObject *,InObject,int32,InLODIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1142581"></a>

## UMaterialShaderValueTypeSubsystem::GetOrCreate

Source/Editor/UnrealEd/Public/Subsystems/MaterialShaderValueTypeSubsystem.h, строка 23 · prototype

```
UMaterialShaderValueTypeObject * UMaterialShaderValueTypeSubsystem::GetOrCreate(UE::Shader::EValueType InType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131156)

Комментарий исходника

```
Get or create the flyweight for a given EValueType.
```

<a id="sym-1142582"></a>

## FPanelExtensionFactory::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 34 · prototype

```
FPanelExtensionFactory::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FCreateExtensionWidget,FWeakObjectPtr)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FCreateExtensionWidget,FWeakObjectPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1142583"></a>

## FPanelExtensionFactory::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 38 · prototype

```
FPanelExtensionFactory::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FGenericCreateWidget,const TArray<UObject * > &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGenericCreateWidget,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1142584"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 49 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1142585"></a>

## SExtensionPanel::~SExtensionPanel

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 55 · prototype

```
UE_API SExtensionPanel::~SExtensionPanel()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133916)

<a id="sym-1142586"></a>

## SExtensionPanel::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 57 · function

```
SExtensionPanel::SLATE_BEGIN_ARGS(SExtensionPanel)
```

AST · строки 57–63

```
58 Инициализирует — : _ExtensionPanelID() , _DefaultWidget() , _ExtensionContext() , _WindowZoneOverride()
62 Пустое тело функции.
```

<a id="sym-1142587"></a>

## SExtensionPanel::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 66 · prototype

```
SExtensionPanel::SLATE_ATTRIBUTE(FName,ExtensionPanelID)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The ID to identify this Extension point
```

<a id="sym-1142588"></a>

## SExtensionPanel::GetExtensionContext

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 79 · function

```
UObject * SExtensionPanel::GetExtensionContext() const
```

Возвращает результат ExtensionContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает ExtensionContext.Get()
```

<a id="sym-1142589"></a>

## SExtensionPanel::GetWindowZoneOverride

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 84 · function

```
EWindowZone::Type SExtensionPanel::GetWindowZoneOverride() const
```

Возвращает результат WindowZoneOverride.Get с аргументами EWindowZone::Unspecified. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает WindowZoneOverride.Get(EWindowZone::Unspecified)
```

<a id="sym-1142590"></a>

## SExtensionPanel::RebuildWidget

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 90 · prototype

```
UE_API void SExtensionPanel::RebuildWidget()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133918)

<a id="sym-1142591"></a>

## UPanelExtensionSubsystem::UPanelExtensionSubsystem

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 108 · prototype

```
UPanelExtensionSubsystem::UPanelExtensionSubsystem()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133919)

<a id="sym-1142592"></a>

## UPanelExtensionSubsystem::Initialize

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 110 · prototype

```
void UPanelExtensionSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133920)

<a id="sym-1142593"></a>

## UPanelExtensionSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 111 · prototype

```
void UPanelExtensionSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133921)

<a id="sym-1142594"></a>

## UPanelExtensionSubsystem::RegisterPanelFactory

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 113 · prototype

```
void UPanelExtensionSubsystem::RegisterPanelFactory(FName ExtensionPanelID,const FPanelExtensionFactory & InPanelExtensionFactory)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133922)

<a id="sym-1142595"></a>

## UPanelExtensionSubsystem::UnregisterPanelFactory

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 114 · prototype

```
void UPanelExtensionSubsystem::UnregisterPanelFactory(FName Identifier,FName ExtensionPanelID=NAME_None)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133924)

<a id="sym-1142596"></a>

## UPanelExtensionSubsystem::IsPanelFactoryRegistered

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 115 · prototype

```
bool UPanelExtensionSubsystem::IsPanelFactoryRegistered(FName Identifier,FName ExtensionPanelID=NAME_None) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133926)

<a id="sym-1142597"></a>

## UPanelExtensionSubsystem::MarkDeprecatedExtension

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 117 · prototype

```
void UPanelExtensionSubsystem::MarkDeprecatedExtension(FName ExtensionID,const FText & Message)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133928)

<a id="sym-1142598"></a>

## UPanelExtensionSubsystem::CreateWidget

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 121 · prototype

```
TSharedRef<SWidget> UPanelExtensionSubsystem::CreateWidget(FName ExtensionPanelID,FWeakObjectPtr ExtensionContext)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133929)

<a id="sym-1142599"></a>

## UPanelExtensionSubsystem::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 123 · prototype

```
UPanelExtensionSubsystem::DECLARE_MULTICAST_DELEGATE(FPanelFactoryRegistryChanged)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FPanelFactoryRegistryChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1142600"></a>

## UPanelExtensionSubsystem::OnPanelFactoryRegistryChanged

Source/Editor/UnrealEd/Public/Subsystems/PanelExtensionSubsystem.h, строка 124 · prototype

```
FPanelFactoryRegistryChanged & UPanelExtensionSubsystem::OnPanelFactoryRegistryChanged(FName ExtensionPanelID)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133930)

<a id="sym-1142601"></a>

## UE::PropertyVisibility::ConsiderPropertyForOverriddenState

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 15 · prototype

```
bool UE::PropertyVisibility::ConsiderPropertyForOverriddenState(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133931)

<a id="sym-1142602"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldHidePropertyDelegate,const FProperty *)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldHidePropertyDelegate,const FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1142603"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldHideDetailsPanelPropertyDelegate,const IPropertyHandle &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldHideDetailsPanelPropertyDelegate,const IPropertyHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1142604"></a>

## UPropertyVisibilityOverrideSubsystem::Get

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 30 · prototype

```
UPropertyVisibilityOverrideSubsystem * UPropertyVisibilityOverrideSubsystem::Get()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133932)

<a id="sym-1142605"></a>

## UPropertyVisibilityOverrideSubsystem::ShouldCreateSubsystem

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 32 · function

```
bool UPropertyVisibilityOverrideSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1142606"></a>

## UPropertyVisibilityOverrideSubsystem::RegisterShouldHidePropertyDelegate

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 34 · prototype

```
void UPropertyVisibilityOverrideSubsystem::RegisterShouldHidePropertyDelegate(const FName & DelegateName,const FShouldHidePropertyDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133933)

<a id="sym-1142607"></a>

## UPropertyVisibilityOverrideSubsystem::UnregisterShouldHidePropertyDelegate

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 35 · prototype

```
void UPropertyVisibilityOverrideSubsystem::UnregisterShouldHidePropertyDelegate(const FName & DelegateName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133934)

<a id="sym-1142608"></a>

## UPropertyVisibilityOverrideSubsystem::ShouldHideProperty

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 37 · prototype

```
bool UPropertyVisibilityOverrideSubsystem::ShouldHideProperty(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133935)

<a id="sym-1142609"></a>

## UPropertyVisibilityOverrideSubsystem::RegisterShouldHideDetailsPanelPropertyDelegate

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 39 · prototype

```
void UPropertyVisibilityOverrideSubsystem::RegisterShouldHideDetailsPanelPropertyDelegate(const FName & DelegateName,const FShouldHideDetailsPanelPropertyDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133936)

<a id="sym-1142610"></a>

## UPropertyVisibilityOverrideSubsystem::UnregisterShouldHideDetailsPanelPropertyDelegate

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 40 · prototype

```
void UPropertyVisibilityOverrideSubsystem::UnregisterShouldHideDetailsPanelPropertyDelegate(const FName & DelegateName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133937)

<a id="sym-1142611"></a>

## UPropertyVisibilityOverrideSubsystem::ShouldHidePropertyForDetailsPanel

Source/Editor/UnrealEd/Public/Subsystems/PropertyVisibilityOverrideSubsystem.h, строка 47 · prototype

```
bool UPropertyVisibilityOverrideSubsystem::ShouldHidePropertyForDetailsPanel(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133938)

Комментарий исходника

```
Details-panel-specific visibility check.
Only call from the details panel where FScopedPushContext ensures valid TLS context.
Returns true if any registered delegate says the property should be hidden.
```

<a id="sym-1142612"></a>

## UUnrealEditorSubsystem::GetLevelViewportCameraInfo

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 32 · prototype

```
bool UUnrealEditorSubsystem::GetLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133941)

Комментарий исходника

```
Gets information about the camera position for the primary level editor viewport.  In non-editor builds, these will be zeroed
In the UnrealEd module instead of Level Editor as it uses FLevelEditorViewportClient which is in this module

@param	CameraLocation	(out) Current location of the level editing viewport camera, or zero if none found
@param	CameraRotation	(out) Current rotation of the level editing viewport camera, or zero if none found
@return	Whether or not we were able to get a camera for a level editing viewport
```

<a id="sym-1142613"></a>

## UUnrealEditorSubsystem::SetLevelViewportCameraInfo

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 42 · prototype

```
void UUnrealEditorSubsystem::SetLevelViewportCameraInfo(FVector CameraLocation,FRotator CameraRotation)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133942)

Комментарий исходника

```
Sets information about the camera position for the primary level editor viewport.
In the UnrealEd module instead of Level Editor as it uses FLevelEditorViewportClient which is in this module

@param	CameraLocation	Location the camera will be moved to.
@param	CameraRotation	Rotation the camera will be set to.
```

<a id="sym-1142614"></a>

## UUnrealEditorSubsystem::GetEditorWorld

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 49 · prototype

```
UWorld * UUnrealEditorSubsystem::GetEditorWorld()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133943)

Комментарий исходника

```
Find the World in the world editor. It can then be used as WorldContext by other libraries like GameplayStatics.
@return	The World used by the world editor.
```

<a id="sym-1142615"></a>

## UUnrealEditorSubsystem::GetGameWorld

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 52 · prototype

```
UWorld * UUnrealEditorSubsystem::GetGameWorld()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133944)

<a id="sym-1142616"></a>

## UUnrealEditorSubsystem::ScreenToWorld

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 62 · prototype

```
bool UUnrealEditorSubsystem::ScreenToWorld(const FVector2D & ScreenPosition,FVector & WorldPosition,FVector & WorldDirection) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133945)

Комментарий исходника

```
Transforms the given 2D screen space coordinate into a 3D world-space point and direction using the primary level editor viewport.	 
@param ScreenPosition	2D screen space to deproject. (in pixels)
@param WorldPosition		(out) Corresponding 3D position in world space.
@param WorldDirection	(out) World space direction vector away from the camera at the given 2d point.
@return					True if the position was able to be projected. False otherwise.
```

<a id="sym-1142617"></a>

## UUnrealEditorSubsystem::WorldToScreen

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 71 · prototype

```
bool UUnrealEditorSubsystem::WorldToScreen(const FVector & WorldPosition,FVector2D & ScreenPosition) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133946)

Комментарий исходника

```
Transforms the given 3D world-space point into a its 2D screen space coordinate using the primary level editor viewport.	 
@param WorldPosition		World position to project.
@param ScreenPosition	(out) Corresponding 2D position in screen space (in pixels)	 
@return					True if the position was able to be projected. False otherwise.
```

<a id="sym-1142618"></a>

## UUnrealEditorSubsystem::GetLevelViewportSize

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 79 · prototype

```
bool UUnrealEditorSubsystem::GetLevelViewportSize(FIntPoint & Size) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133947)

Комментарий исходника

```
Returns the size of the primary level editor viewport.
@param Size	(out)	The dimensions of the viewport (in pixels).
@return				True if there is a primary level editor viewport.
```

<a id="sym-1142619"></a>

## UUnrealEditorSubsystem::GetViewportClient

Source/Editor/UnrealEd/Public/Subsystems/UnrealEditorSubsystem.h, строка 83 · prototype

```
FLevelEditorViewportClient * UUnrealEditorSubsystem::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133948)

<a id="sym-1142620"></a>

## FAutomationEditorCommonUtils::CreateNewMap

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 28 · prototype

```
UWorld * FAutomationEditorCommonUtils::CreateNewMap()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133984)

Комментарий исходника

```
Creates a new map for editing.  Also clears editor tools that could cause issues when changing maps

@return - The UWorld for the new map
```

<a id="sym-1142621"></a>

## FAutomationEditorCommonUtils::CreateScopedEditorWorld

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 38 · prototype

```
TUniquePtr<FScopedEditorWorld> FAutomationEditorCommonUtils::CreateScopedEditorWorld(const FString & TemplateNameOrPath,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType=EWorldType::Editor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133985)

Комментарий исходника

```
Creates an editor world based on a specified template type or path.

@param TemplateNameOrPath		The type of template to create (Basic, OpenWorld, ...).
@param InInitializationValues	Configuration settings for the world initialization.
@param InWorldType				The type of world to create (default: EWorldType::Editor).
@return							A unique pointer to the created FScopedEditorWorld, or nullptr if the template is not found.
```

<a id="sym-1142622"></a>

## FAutomationEditorCommonUtils::ImportAssetUsingFactory

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 48 · prototype

```
UObject * FAutomationEditorCommonUtils::ImportAssetUsingFactory(UFactory * ImportFactory,const FString & ObjectName,const FString & PackageName,const FString & ImportPath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133986)

Комментарий исходника

```
Imports an object using a given factory

@param ImportFactory - The factory to use to import the object
@param ObjectName - The name of the object to create
@param PackagePath - The full path of the package file to create
@param ImportPath - The path to the object to import
```

<a id="sym-1142623"></a>

## FAutomationEditorCommonUtils::NullReferencesToObject

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 55 · prototype

```
void FAutomationEditorCommonUtils::NullReferencesToObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133987)

Комментарий исходника

```
Nulls out references to a given object

@param InObject - Object to null references to
```

<a id="sym-1142624"></a>

## FAutomationEditorCommonUtils::GetFactoryClassForType

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 62 · prototype

```
UClass * FAutomationEditorCommonUtils::GetFactoryClassForType(const FString & AssetExtension)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133988)

Комментарий исходника

```
gets a factory class based off an asset file extension

@param AssetExtension - The file extension to use to find a supporting UFactory
```

<a id="sym-1142625"></a>

## FAutomationEditorCommonUtils::ApplyCustomFactorySetting

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 71 · prototype

```
void FAutomationEditorCommonUtils::ApplyCustomFactorySetting(UObject * InObject,TArray<FString> & PropertyChain,const FString & Value)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133989)

Комментарий исходника

```
Applies settings to an object by finding UProperties by name and calling ImportText

@param InObject - The object to search for matching properties
@param PropertyChain - The list FProperty names recursively to search through
@param Value - The value to import on the found property
```

<a id="sym-1142626"></a>

## FAutomationEditorCommonUtils::ApplyCustomFactorySettings

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 79 · prototype

```
void FAutomationEditorCommonUtils::ApplyCustomFactorySettings(UFactory * InFactory,const TArray<FImportFactorySettingValues> & FactorySettings)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133990)

Комментарий исходника

```
Applies the custom factory settings

@param InFactory - The factory to apply custom settings to
@param FactorySettings - An array of custom settings to apply to the factory
```

<a id="sym-1142627"></a>

## FAutomationEditorCommonUtils::WriteToTextFile

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 90 · prototype

```
void FAutomationEditorCommonUtils::WriteToTextFile(const FString & InTestName,const FString & InTestItem,const FString & InFileName,const double & InEntry,const FString & Delimiter)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133991)

Комментарий исходника

```
Writes a number to a text file.

@param InTestName - is the folder that has the same name as the test. (For Example: "Performance").
@param InItemBeingTested - is the name for the thing that is being tested. (For Example: "MapName").
@param InFileName - is the name of the file with an extension
@param InEntry - is the double-precision number that is expected to be written to the file.
@param Delimiter - is the delimiter to be used. TEXT(",")
```

<a id="sym-1142628"></a>

## FAutomationEditorCommonUtils::TotalFromFloatArray

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 98 · prototype

```
float FAutomationEditorCommonUtils::TotalFromFloatArray(const TArray<float> & InFloatArray,bool bisAveragedInstead)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133992)

Комментарий исходника

```
Returns the sum of the numbers available in an array of float.

@param InFloatArray - is the name of the array intended to be used.
@param bisAveragedInstead - will return the average of the available numbers instead of the sum.
```

<a id="sym-1142629"></a>

## FAutomationEditorCommonUtils::LargestValueInFloatArray

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 105 · prototype

```
float FAutomationEditorCommonUtils::LargestValueInFloatArray(const TArray<float> & InFloatArray)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133993)

Комментарий исходника

```
Returns the largest value from an array of float numbers.

@param InFloatArray - is the name of the array intended to be used.
```

<a id="sym-1142630"></a>

## FAutomationEditorCommonUtils::CreateArrayFromFile

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 113 · prototype

```
void FAutomationEditorCommonUtils::CreateArrayFromFile(const FString & InFileLocation,TArray<FString> & OutArray)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133994)

Комментарий исходника

```
Returns the contents of a text file as an array of FString.

@param InFileLocation - is the location of the file.
@param OutArray - The name of the array that will store the data.
```

<a id="sym-1142631"></a>

## FAutomationEditorCommonUtils::IsArchiveWriteable

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 121 · prototype

```
bool FAutomationEditorCommonUtils::IsArchiveWriteable(const FString & InFilePath,const FArchive * InArchiveName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133995)

Комментарий исходника

```
Returns true if the archive/file can be written to otherwise false.

@param InFilePath - is the location of the file.
@param InArchiveName - is the name of the archive to be used.
```

<a id="sym-1142632"></a>

## FAutomationEditorCommonUtils::GetLaunchOnDeviceID

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 130 · prototype

```
void FAutomationEditorCommonUtils::GetLaunchOnDeviceID(FString & OutDeviceID,const FString & InMapName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133996)

Комментарий исходника

```
Returns the first DeviceID 'Platform@Device'
Searches the automation preferences for the platform to use.

@param OutDeviceID - The variable that will hold the device ID.
@param InMapName - The map name to check against in the automation preferences.
```

<a id="sym-1142633"></a>

## FAutomationEditorCommonUtils::GetLaunchOnDeviceID

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 140 · prototype

```
void FAutomationEditorCommonUtils::GetLaunchOnDeviceID(FString & OutDeviceID,const FString & InMapName,const FString & InDeviceName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133997)

Комментарий исходника

```
Returns the DeviceID 'Platform@Device'
Searches the automation preferences for the platform to use.

@param OutDeviceID - The variable that will hold the device ID.
@param InMapName - The map name to check against in the automation preferences.
@param InDeviceName - Device Name
```

<a id="sym-1142634"></a>

## FAutomationEditorCommonUtils::SetOrthoViewportView

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 148 · prototype

```
bool FAutomationEditorCommonUtils::SetOrthoViewportView(const FVector & ViewLocation,const FRotator & ViewRotation)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133998)

Комментарий исходника

```
Sets the first found ortho viewport camera to the desired location and rotation.

@param ViewLocation - Desired location for the viewport view.
@param ViewRotation - Desired rotation of the viewport view.
```

<a id="sym-1142635"></a>

## FAutomationEditorCommonUtils::SetPlaySessionStartToActiveViewport

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 155 · prototype

```
bool FAutomationEditorCommonUtils::SetPlaySessionStartToActiveViewport(FRequestPlaySessionParams & OutParams)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133999)

Комментарий исходника

```
Set Play Session parameters to Active Viewport location

@param OutParams - FRequestPlaySessionParams object to set
```

<a id="sym-1142636"></a>

## FAutomationEditorCommonUtils::ConvertPackagePathToAssetPath

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 162 · prototype

```
FString FAutomationEditorCommonUtils::ConvertPackagePathToAssetPath(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-1134.md#sym-1134000)

Комментарий исходника

```
Converts a package path to an asset path

@param PackagePath - The package path to convert
```

<a id="sym-1142637"></a>

## FAutomationEditorCommonUtils::GetAssetDataFromPackagePath

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 169 · prototype

```
FAssetData FAutomationEditorCommonUtils::GetAssetDataFromPackagePath(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134001)

Комментарий исходника

```
Gets the asset data from a package path

@param PackagePath - The package path used to look up the asset data
```

<a id="sym-1142638"></a>

## FAutomationEditorCommonUtils::LoadMap

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 176 · prototype

```
void FAutomationEditorCommonUtils::LoadMap(const FString & MapName)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134004)

Комментарий исходника

```
Loads the map specified by an automation test

@param MapName - Map to load
```

<a id="sym-1142639"></a>

## FAutomationEditorCommonUtils::RunPIE

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 181 · prototype

```
void FAutomationEditorCommonUtils::RunPIE(float PIEDuration=3.f)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134005)

Комментарий исходника

```
Run PIE
```

<a id="sym-1142640"></a>

## FAutomationEditorCommonUtils::CollectTestsByClass

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 187 · prototype

```
void FAutomationEditorCommonUtils::CollectTestsByClass(UClass * Class,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134002)

Комментарий исходника

```
Generates a list of assets from the ENGINE and the GAME by a specific type.
This is to be used by the GetTest() function.
```

<a id="sym-1142641"></a>

## FAutomationEditorCommonUtils::CollectGameContentTestsByClass

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 193 · prototype

```
void FAutomationEditorCommonUtils::CollectGameContentTestsByClass(UClass * Class,bool bRecursiveClass,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134003)

Комментарий исходника

```
Generates a list of assets from the GAME by a specific type.
This is to be used by the GetTest() function.
```

<a id="sym-1142642"></a>

## FAutomationEditorCommonUtils::CollectGameContentTests

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 199 · prototype

```
void FAutomationEditorCommonUtils::CollectGameContentTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134006)

Комментарий исходника

```
Generates a list of assets from the GAME by a specific type.
This is to be used by the GetTest() function.
```

<a id="sym-1142643"></a>

## FStartPIEForAutomationCommand::FStartPIEForAutomationCommand

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 299 · prototype

```
FStartPIEForAutomationCommand::FStartPIEForAutomationCommand(FRequestPlaySessionParams InRequestParams)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134023)

<a id="sym-1142644"></a>

## FStartPIEForAutomationCommand::~FStartPIEForAutomationCommand

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 300 · prototype

```
FStartPIEForAutomationCommand::~FStartPIEForAutomationCommand()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134024)

<a id="sym-1142645"></a>

## FStartPIEForAutomationCommand::Update

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 303 · prototype

```
bool FStartPIEForAutomationCommand::Update()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134025)

Комментарий исходника

```
Update returns false until its work is complete, then it returns true to indicate its work is complete.
```

<a id="sym-1142646"></a>

## FStartPIEForAutomationCommand::OnPostPIEStarted

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 306 · prototype

```
void FStartPIEForAutomationCommand::OnPostPIEStarted(const bool bInSimulateInEditor)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134026)

<a id="sym-1142647"></a>

## FStartPIEForAutomationCommand::OnEndPIE

Source/Editor/UnrealEd/Public/Tests/AutomationEditorCommon.h, строка 307 · prototype

```
void FStartPIEForAutomationCommand::OnEndPIE(const bool bInSimulateInEditor)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134027)

<a id="sym-1142648"></a>

## FEditorPromotionTestUtilities::FindFirstWidgetByClass

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 30 · prototype

```
TSharedPtr<SWidget> FEditorPromotionTestUtilities::FindFirstWidgetByClass(TSharedRef<SWidget> InParent,const FName & InWidgetType)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134033)

Комментарий исходника

```
Finds a visible widget by type.     SLOW!!!!!

@param InParent - We search this widget and its children for a matching widget (recursive)
@param InWidgetType - The widget type we are searching for
```

<a id="sym-1142649"></a>

## FEditorPromotionTestUtilities::GetGamePath

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 38 · prototype

```
FString FEditorPromotionTestUtilities::GetGamePath()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134034)

Комментарий исходника

```
Gets the base path for this asset
```

<a id="sym-1142650"></a>

## FEditorPromotionTestUtilities::CreateMaterialFromTexture

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 46 · prototype

```
UMaterial * FEditorPromotionTestUtilities::CreateMaterialFromTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134035)

Комментарий исходника

```
Creates a material from an existing texture

@param InTexture - The texture to use as the diffuse for the new material
```

<a id="sym-1142651"></a>

## FEditorPromotionTestUtilities::SetEditorKeybinding

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 56 · prototype

```
bool FEditorPromotionTestUtilities::SetEditorKeybinding(const FString & CommandContext,const FString & Command,const FInputChord & NewChord,const FInputChord & NewAlternateChord=FInputChord ())
```

[Разбор связанной реализации](symbols-1135.md#sym-1134036)

Комментарий исходника

```
Sets an editor keyboard shortcut

@param CommandContext - The context of the command
@param Command - The command name to set
@param NewChord - The new input chord to assign
```

<a id="sym-1142652"></a>

## FEditorPromotionTestUtilities::GetEditorKeybinding

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 65 · prototype

```
FInputChord FEditorPromotionTestUtilities::GetEditorKeybinding(const FString & CommandContext,const FString & Command)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134037)

Комментарий исходника

```
Gets an editor keyboard shortcut

@param CommandContext - The context of the command
@param Command - The command name to get
```

<a id="sym-1142653"></a>

## FEditorPromotionTestUtilities::GetOrSetUICommand

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 73 · prototype

```
FInputChord FEditorPromotionTestUtilities::GetOrSetUICommand(const FString & Context,const FString & Command)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134038)

Комментарий исходника

```
Gets the current input chord or sets a new one if it doesn't exist

@param Context - The context of the UI Command
@param Command - The name of the UI command
```

<a id="sym-1142654"></a>

## FEditorPromotionTestUtilities::SendCommandToCurrentEditor

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 82 · prototype

```
void FEditorPromotionTestUtilities::SendCommandToCurrentEditor(const FInputChord & InChord,const FName & WidgetTypeToFocus)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134039)

Комментарий исходника

```
Sends a UI command to the active top level window after focusing on a widget of a given type

@param InChord - The chord to send to the window
@param WidgetTypeToFocus - The widget type to find and focus on
```

<a id="sym-1142655"></a>

## FEditorPromotionTestUtilities::GetPropertyByName

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 90 · prototype

```
FString FEditorPromotionTestUtilities::GetPropertyByName(UObject * TargetObject,const FString & InVariableName)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134040)

Комментарий исходника

```
Gets an object property value by name

@param TargetObject - The object to modify
@param InVariableName - The name of the property
```

<a id="sym-1142656"></a>

## FEditorPromotionTestUtilities::SetPropertyByName

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 98 · prototype

```
void FEditorPromotionTestUtilities::SetPropertyByName(UObject * TargetObject,const FString & InVariableName,const FString & NewValueString)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134041)

Комментарий исходника

```
Sets an object property value by name

@param TargetObject - The object to modify
@param InVariableName - The name of the property
```

<a id="sym-1142657"></a>

## FEditorPromotionTestUtilities::StartPIE

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 103 · prototype

```
void FEditorPromotionTestUtilities::StartPIE(bool bSimulateInEditor)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134042)

Комментарий исходника

```
Starts a PIE session
```

<a id="sym-1142658"></a>

## FEditorPromotionTestUtilities::EndPIE

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 108 · prototype

```
void FEditorPromotionTestUtilities::EndPIE()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134043)

Комментарий исходника

```
Ends a PIE session
```

<a id="sym-1142659"></a>

## FEditorPromotionTestUtilities::TakeScreenshot

Source/Editor/UnrealEd/Public/Tests/AutomationEditorPromotionCommon.h, строка 115 · prototype

```
void FEditorPromotionTestUtilities::TakeScreenshot(const FString & ScreenshotName,const FAutomationScreenshotOptions & Options,bool bUseTopWindow=false)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134044)

Комментарий исходника

```
Takes an automation screenshot

@param ScreenshotName - The sub name to use for the screenshot
```

<a id="sym-1142660"></a>

## FFbxTestPlanExpectedResult::FFbxTestPlanExpectedResult

Source/Editor/UnrealEd/Public/Tests/FbxAutomationCommon.h, строка 139 · function

```
FFbxTestPlanExpectedResult::FFbxTestPlanExpectedResult()
```

AST · строки 139–142

```
140 Инициализирует — : ExpectedPresetsType(EFBXExpectedResultPreset::Error_Number)
141 Пустое тело функции.
```

<a id="sym-1142661"></a>

## FbxAutomationTestsAPI::ReadFbxOptions

Source/Editor/UnrealEd/Public/Tests/FbxAutomationCommon.h, строка 181 · prototype

```
void FbxAutomationTestsAPI::ReadFbxOptions(const FString & FileOptionAndResult,TArray<UFbxTestPlan * > & TestPlanArray)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134058)

<a id="sym-1142662"></a>

## FbxAutomationTestsAPI::WriteFbxOptions

Source/Editor/UnrealEd/Public/Tests/FbxAutomationCommon.h, строка 182 · prototype

```
void FbxAutomationTestsAPI::WriteFbxOptions(const FString & Filename,TArray<UFbxTestPlan * > & TestPlanArray)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134059)

<a id="sym-1142663"></a>

## FBspSurfIdx::FBspSurfIdx

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 17 · function

```
FBspSurfIdx::FBspSurfIdx()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1142664"></a>

## FBspSurfIdx::FBspSurfIdx

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 19 · function

```
FBspSurfIdx::FBspSurfIdx(FBspSurf * InSurf,int32 InIdx)
```

AST · строки 19–23

```
21 Записывает в Surf значение InSurf
22 Записывает в Idx значение InIdx
```

<a id="sym-1142665"></a>

## FTexAlignTools::FTexAlignTools

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 37 · prototype

```
FTexAlignTools::FTexAlignTools()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134082)

Комментарий исходника

```
Constructor
```

<a id="sym-1142666"></a>

## FTexAlignTools::~FTexAlignTools

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 40 · prototype

```
FTexAlignTools::~FTexAlignTools()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134083)

Комментарий исходника

```
Destructor
```

<a id="sym-1142667"></a>

## FTexAlignTools::Init

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 48 · prototype

```
void FTexAlignTools::Init()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134080)

Комментарий исходника

```
Creates the list of aligners.
```

<a id="sym-1142668"></a>

## FTexAlignTools::Release

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 50 · prototype

```
void FTexAlignTools::Release()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134081)

<a id="sym-1142669"></a>

## FTexAlignTools::GetAligner

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 54 · prototype

```
UTexAligner * FTexAlignTools::GetAligner(ETexAlign InTexAlign)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134084)

Комментарий исходника

```
Returns the most appropriate texture aligner based on the type passed in.
```

<a id="sym-1142670"></a>

## FTexAlignTools::OnEditorFitTextureToSurface

Source/Editor/UnrealEd/Public/TexAlignTools.h, строка 60 · prototype

```
void FTexAlignTools::OnEditorFitTextureToSurface(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134085)

Комментарий исходника

```
Delegate handlers
```

<a id="sym-1142671"></a>

## FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxHighlighterMarshaller.h, строка 23 · function

```
FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle::FSyntaxTextStyle(const FTextBlockStyle & InNormalTextStyle,const FTextBlockStyle & InOperatorTextStyle,const FTextBlockStyle & InKeywordTextStyle,const FTextBlockStyle & InStringTextStyle,const FTextBlockStyle & InNumberTextStyle,const FTextBlockStyle & InCommentTextStyle,const FTextBlockStyle & InPreProcessorKeywordTextStyle,const FTextBlockStyle & InErrorTextStyle)
```

AST · строки 23–42

```
32 Инициализирует — : NormalTextStyle(InNormalTextStyle), OperatorTextStyle(InOperatorTextStyle), KeywordTextStyle(InKeywordTextStyle), StringTextStyle(InStringTextStyle), NumberTextStyle(InNumberTextStyle), CommentTextStyle(InCommentTextStyle), PreProcessorKeywordTextStyle(InPreProcessorKeywordTextStyle), ErrorTextStyle(InErrorTextStyle)
41 Пустое тело функции.
```

<a id="sym-1142672"></a>

## FHLSLSyntaxHighlighterMarshaller::Create

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxHighlighterMarshaller.h, строка 54 · prototype

```
TSharedRef<FHLSLSyntaxHighlighterMarshaller> FHLSLSyntaxHighlighterMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134089)

<a id="sym-1142673"></a>

## FHLSLSyntaxHighlighterMarshaller::CreateTokenizer

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxHighlighterMarshaller.h, строка 67 · prototype

```
TSharedPtr<ISyntaxTokenizer> FHLSLSyntaxHighlighterMarshaller::CreateTokenizer()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134090)

<a id="sym-1142674"></a>

## FHLSLSyntaxHighlighterMarshaller::ParseTokens

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxHighlighterMarshaller.h, строка 69 · prototype

```
void FHLSLSyntaxHighlighterMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134091)

<a id="sym-1142675"></a>

## FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxHighlighterMarshaller.h, строка 71 · prototype

```
FTextLayout::FNewLineData FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine(const ISyntaxTokenizer::FTokenizedLine & TokenizedLine,const int32 & LineNumber,const FString & SourceString,EParseState & CurrentParseState)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134092)

<a id="sym-1142676"></a>

## FHLSLSyntaxHighlighterMarshaller::FHLSLSyntaxHighlighterMarshaller

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxHighlighterMarshaller.h, строка 73 · prototype

```
FHLSLSyntaxHighlighterMarshaller::FHLSLSyntaxHighlighterMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134093)

<a id="sym-1142677"></a>

## FHlslSyntaxTokenizer::Create

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxTokenizer.h, строка 16 · prototype

```
TSharedRef<FHlslSyntaxTokenizer> FHlslSyntaxTokenizer::Create()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134094)

Комментарий исходника

```
Create a new tokenizer
```

<a id="sym-1142678"></a>

## FHlslSyntaxTokenizer::~FHlslSyntaxTokenizer

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxTokenizer.h, строка 18 · prototype

```
FHlslSyntaxTokenizer::~FHlslSyntaxTokenizer()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1142679"></a>

## FHlslSyntaxTokenizer::Process

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxTokenizer.h, строка 20 · prototype

```
void FHlslSyntaxTokenizer::Process(TArray<FTokenizedLine> & OutTokenizedLines,const FString & Input)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134095)

<a id="sym-1142680"></a>

## FHlslSyntaxTokenizer::FHlslSyntaxTokenizer

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxTokenizer.h, строка 23 · prototype

```
FHlslSyntaxTokenizer::FHlslSyntaxTokenizer()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134096)

<a id="sym-1142681"></a>

## FHlslSyntaxTokenizer::TokenizeLineRanges

Source/Editor/UnrealEd/Public/Text/HLSLSyntaxTokenizer.h, строка 25 · prototype

```
void FHlslSyntaxTokenizer::TokenizeLineRanges(const FString & Input,const TArray<FTextRange> & LineRanges,TArray<FTokenizedLine> & OutTokenizedLines)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134097)

<a id="sym-1142682"></a>

## FBatchedElementTexture2DPreviewParameters::FBatchedElementTexture2DPreviewParameters

Source/Editor/UnrealEd/Public/Texture2DPreview.h, строка 22 · function

```
FBatchedElementTexture2DPreviewParameters::FBatchedElementTexture2DPreviewParameters(float InMipLevel,float InLayerIndex,float InSliceIndex,bool bInIsNormalMap,bool bInIsSingleChannel,bool bInIsSingleVTPhysicalSpace,bool bInIsVirtualTexture,bool bInIsTextureArray,bool bInUsePointSampling)
```

AST · строки 22–33

```
23 Инициализирует — : MipLevel(InMipLevel) , LayerIndex(InLayerIndex) , SliceIndex(InSliceIndex) , bIsNormalMap( bInIsNormalMap ) , bIsSingleChannelFormat( bInIsSingleChannel ) , bIsSingleVTPhysicalSpace(bInIsSingleVTPhysicalSpace) , bIsVirtualTexture(bInIsVirtualTexture) , bIsTextureArray(bInIsTextureArray) , bUsePointSampling(bInUsePointSampling)
32 Пустое тело функции.
```

<a id="sym-1142683"></a>

## FBatchedElementTexture2DPreviewParameters::BindShaders

Source/Editor/UnrealEd/Public/Texture2DPreview.h, строка 36 · prototype

```
void FBatchedElementTexture2DPreviewParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134101)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-1142684"></a>

## UE::TextureAssetActions::TextureSource_Resize_WithDialog

Source/Editor/UnrealEd/Public/TextureAssetActions.h, строка 14 · prototype

```
void UE::TextureAssetActions::TextureSource_Resize_WithDialog(const TArray<UTexture * > & InTextures)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134160)

<a id="sym-1142685"></a>

## UE::TextureAssetActions::TextureSource_ResizeToPowerOfTwo_WithDialog

Source/Editor/UnrealEd/Public/TextureAssetActions.h, строка 16 · prototype

```
void UE::TextureAssetActions::TextureSource_ResizeToPowerOfTwo_WithDialog(const TArray<UTexture * > & InTextures)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134163)

<a id="sym-1142686"></a>

## UE::TextureAssetActions::TextureSource_ConvertTo8bit_WithDialog

Source/Editor/UnrealEd/Public/TextureAssetActions.h, строка 18 · prototype

```
void UE::TextureAssetActions::TextureSource_ConvertTo8bit_WithDialog(const TArray<UTexture * > & InTextures)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134161)

<a id="sym-1142687"></a>

## UE::TextureAssetActions::TextureSource_JPEG_WithDialog

Source/Editor/UnrealEd/Public/TextureAssetActions.h, строка 20 · prototype

```
void UE::TextureAssetActions::TextureSource_JPEG_WithDialog(const TArray<UTexture * > & InTextures)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134162)

<a id="sym-1142688"></a>

## UTextureAssetActionsBlueprintFns::ResizeTextureSourceToPowerOfTwo

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 51 · prototype

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::ResizeTextureSourceToPowerOfTwo(UTexture * Texture,int FilterThresholdValue)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134164)

Комментарий исходника

```
Resizes the texture Source to power of two, if it wasn't already.

Only acts on textures larger than FilterThresholdValue.  Use FilterThresholdValue = 0 to disable filtering by size.

Returns Success if the action was done, returns AlreadyDone if the action did not need to be done because texture already met the goal.
Returns Error if the operation could not be applied because the texture is not a suitable type, or an unexpected error was encountered during processing.
```

<a id="sym-1142689"></a>

## UTextureAssetActionsBlueprintFns::ConvertTo8bitTextureSource

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 64 · prototype

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::ConvertTo8bitTextureSource(UTexture * Texture,bool bNormalMapsKeep16bits)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134165)

Комментарий исходника

```
Resizes the texture Source to 8 bits per color channel, if it wasn't already.  HDR textures are converted to 16F (if they were 32F).

If bNormalMapsKeep16bits is true, then normal maps whose source had >= 16 bits per color channel retain 16 bits per channel (rather than 8).

Returns Success if the action was done, returns AlreadyDone if the action did not need to be done because texture already met the goal.
Returns Error if the operation could not be applied because the texture is not a suitable type, or an unexpected error was encountered during processing.
```

<a id="sym-1142690"></a>

## UTextureAssetActionsBlueprintFns::ResizeTextureSource

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 79 · prototype

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::ResizeTextureSource(UTexture * Texture,int ResizeToLessOrEqualToTargetSize)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134166)

Комментарий исходника

```
Resizes the texture Source to less or equal to ResizeToLessOrEqualToTargetSize

Texture LODBias is automatically adjusted to try to keep output size the same when possible.

Only acts on textures larger than ResizeToLessOrEqualToTargetSize.

Returns Success if the action was done, returns AlreadyDone if the action did not need to be done because texture already met the goal.
Returns Error if the operation could not be applied because the texture is not a suitable type, or an unexpected error was encountered during processing.
```

<a id="sym-1142691"></a>

## UTextureAssetActionsBlueprintFns::CompressTextureSourceWithJPEG

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 96 · prototype

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::CompressTextureSourceWithJPEG(UTexture * Texture,int FilterThresholdValue)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134167)

Комментарий исходника

```
Compresses the texture source with JPEG.  This makes the uasset smaller on disk, but lower quality and slower to access.

JPEG does not make the runtime game asset smaller on disk, only the source uasset.  JPEG can only be used on simple 2d textures.

Only acts on texture sources that are 8 bit.  You may wish to use ConvertTo8bitTextureSource before this, optionally.

Only acts on textures larger than FilterThresholdValue.  Use FilterThresholdValue = 0 to disable filtering by size.

Returns Success if the action was done, returns AlreadyDone if the action did not need to be done because texture already met the goal.
Returns Error if the operation could not be applied because the texture is not a suitable type, or an unexpected error was encountered during processing.
```

<a id="sym-1142692"></a>

## UE::TextureAssetActionsInternal::GetTextureFilterEnabled

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 119 · prototype

```
bool UE::TextureAssetActionsInternal::GetTextureFilterEnabled(UTexture * Texture,ETextureAction Action,int ThresholdValue,bool bNormalMapsKeep16bits,bool * bOutExcludedBecauseAlreadySatisfied)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134144)

Комментарий исходника

```
return true if Action should be applied to texture
ThresholdValue is a 1d dimension, textures smaller than Threshold are excluded
(set ThresholdValue == 0 for no size exclusion)
```

<a id="sym-1142693"></a>

## UE::TextureAssetActionsInternal::ResizeTextureSourceToPowerOfTwo

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 129 · prototype

```
bool UE::TextureAssetActionsInternal::ResizeTextureSourceToPowerOfTwo(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134137)

Комментарий исходника

```
you MUST check GetTextureFilterEnabled before calling these :
```

<a id="sym-1142694"></a>

## UE::TextureAssetActionsInternal::ConvertTo8bitTextureSource

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 130 · prototype

```
bool UE::TextureAssetActionsInternal::ConvertTo8bitTextureSource(UTexture * Texture,bool bNormalMapsKeep16bits)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134140)

<a id="sym-1142695"></a>

## UE::TextureAssetActionsInternal::ResizeTextureSource

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 134 · prototype

```
bool UE::TextureAssetActionsInternal::ResizeTextureSource(UTexture * Texture,int TargetSize)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134138)

Комментарий исходника

```
ResizeTextureSource resizes to <= TargetSize
if size was already <= TargetSize , no change is made and we return false
```

<a id="sym-1142696"></a>

## UE::TextureAssetActionsInternal::CompressTextureSourceWithJPEG

Source/Editor/UnrealEd/Public/TextureAssetActionsBP.h, строка 138 · prototype

```
bool UE::TextureAssetActionsInternal::CompressTextureSourceWithJPEG(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134141)

Комментарий исходника

```
Source must be 8 bit for conversion to JPEG
you may optionally call ConvertTo8bitTextureSource before calling CompressTextureSourceWithJPEG
```

<a id="sym-1142697"></a>

## FSaveThumbnailCacheTask::Compress

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 28 · prototype

```
void FSaveThumbnailCacheTask::Compress(const FThumbnailExternalCacheSettings & InSettings)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134186)

<a id="sym-1142698"></a>

## FSaveThumbnailCacheDeduplicateKey::FSaveThumbnailCacheDeduplicateKey

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 33 · function

```
FSaveThumbnailCacheDeduplicateKey::FSaveThumbnailCacheDeduplicateKey()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1142699"></a>

## FSaveThumbnailCacheDeduplicateKey::FSaveThumbnailCacheDeduplicateKey

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 34 · function

```
FSaveThumbnailCacheDeduplicateKey::FSaveThumbnailCacheDeduplicateKey(uint64 InHash,int32 InNumBytes)
```

AST · строки 34–34

```
34 Инициализирует — : Hash(InHash), NumBytes(InNumBytes)
34 Пустое тело функции.
```

<a id="sym-1142700"></a>

## FSaveThumbnailCacheDeduplicateKey::operator ==

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 39 · function

```
bool FSaveThumbnailCacheDeduplicateKey::operator ==(const FSaveThumbnailCacheDeduplicateKey & Other) const
```

AST · строки 39–42

```
41 Возвращает Hash == Other.Hash && NumBytes == Other.NumBytes
```

<a id="sym-1142701"></a>

## GetTypeHash

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 45 · function

```
uint32 GetTypeHash(const FSaveThumbnailCacheDeduplicateKey & InValue)
```

Возвращает результат GetTypeHash с аргументами InValue.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetTypeHash(InValue.Hash)
```

<a id="sym-1142702"></a>

## FThumbnailExternalCache::FThumbnailExternalCache

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 62 · prototype

```
FThumbnailExternalCache::FThumbnailExternalCache()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134187)

<a id="sym-1142703"></a>

## FThumbnailExternalCache::~FThumbnailExternalCache

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 63 · prototype

```
FThumbnailExternalCache::~FThumbnailExternalCache()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134188)

<a id="sym-1142704"></a>

## FThumbnailExternalCache::Get

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 66 · prototype

```
FThumbnailExternalCache & FThumbnailExternalCache::Get()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134189)

Комментарий исходника

```
Get thumbnail external cache
```

<a id="sym-1142705"></a>

## FThumbnailExternalCache::GetCachedEditorThumbnailsFilename

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 69 · prototype

```
const FString & FThumbnailExternalCache::GetCachedEditorThumbnailsFilename()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134190)

Комментарий исходника

```
Gets the name of the editor thumbnail cache file
```

<a id="sym-1142706"></a>

## FThumbnailExternalCache::LoadThumbnailsFromExternalCache

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 72 · prototype

```
bool FThumbnailExternalCache::LoadThumbnailsFromExternalCache(const TSet<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134193)

Комментарий исходника

```
Load thumbnails for the given object names from external cache
```

<a id="sym-1142707"></a>

## FThumbnailExternalCache::SaveExternalCache

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 75 · prototype

```
bool FThumbnailExternalCache::SaveExternalCache(const FString & InFilename,const TArrayView<FAssetData> InAssetDatas,const FThumbnailExternalCacheSettings & InSettings)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134197)

Комментарий исходника

```
Save thumbnails for the given assets to an external file. Deterministic if assets were sorted.
```

<a id="sym-1142708"></a>

## FThumbnailExternalCache::SaveExternalCache

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 78 · prototype

```
bool FThumbnailExternalCache::SaveExternalCache(const FString & InFilename,FCombinedThumbnailCacheToSave & InCache,const bool bSort)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134196)

Комментарий исходника

```
Save thumbnails for the given assets to an external file. Deterministic if bSort=true.
```

<a id="sym-1142709"></a>

## FThumbnailExternalCache::SortAssetDatas

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 81 · prototype

```
void FThumbnailExternalCache::SortAssetDatas(TArray<FAssetData> & InOutAssetDatas)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134194)

Комментарий исходника

```
Sort asset data list if determinism needed
```

<a id="sym-1142710"></a>

## FThumbnailExternalCache::FThumbnailExternalCacheHeader::Serialize

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 96 · function

```
void FThumbnailExternalCache::FThumbnailExternalCacheHeader::Serialize(FArchive & Ar)
```

AST · строки 96–103

```
98 Операция — Ar << HeaderId
99 Операция — Ar << Version
100 Операция — Ar << Flags
101 Операция — Ar << ImageFormatName
102 Операция — Ar << ThumbnailTableOffset
```

<a id="sym-1142711"></a>

## FThumbnailExternalCache::FThumbnailExternalCacheHeader::HasAnyFlags

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 105 · function

```
bool FThumbnailExternalCache::FThumbnailExternalCacheHeader::HasAnyFlags(EThumbnailExternalCacheHeaderFlags FlagsToCheck) const
```

AST · строки 105–108

```
107 Возвращает (Flags & (uint64)FlagsToCheck) != 0
```

<a id="sym-1142712"></a>

## FThumbnailExternalCache::LoadCompressAndAppend

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 124 · prototype

```
void FThumbnailExternalCache::LoadCompressAndAppend(const TArrayView<FAssetData> InAssetDatas,FCombinedThumbnailCacheToSave & CombinedCache)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134182)

<a id="sym-1142713"></a>

## FThumbnailExternalCache::SaveExternalCache

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 128 · prototype

```
void FThumbnailExternalCache::SaveExternalCache(FArchive & Ar,const TArrayView<FAssetData> InAssetDatas,const FThumbnailExternalCacheSettings & InSettings)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134198)

<a id="sym-1142714"></a>

## FThumbnailExternalCache::Init

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 130 · prototype

```
void FThumbnailExternalCache::Init()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134191)

<a id="sym-1142715"></a>

## FThumbnailExternalCache::Cleanup

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 132 · prototype

```
void FThumbnailExternalCache::Cleanup()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134192)

<a id="sym-1142716"></a>

## FThumbnailExternalCache::OnContentPathMounted

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 134 · prototype

```
void FThumbnailExternalCache::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134199)

<a id="sym-1142717"></a>

## FThumbnailExternalCache::OnContentPathDismounted

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 136 · prototype

```
void FThumbnailExternalCache::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134200)

<a id="sym-1142718"></a>

## FThumbnailExternalCache::LoadCacheFileIndexForPlugin

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 138 · prototype

```
void FThumbnailExternalCache::LoadCacheFileIndexForPlugin(const TSharedPtr<IPlugin> InPlugin)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134201)

<a id="sym-1142719"></a>

## FThumbnailExternalCache::LoadCacheFileIndex

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 140 · prototype

```
bool FThumbnailExternalCache::LoadCacheFileIndex(const FString & Filename)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134202)

<a id="sym-1142720"></a>

## FThumbnailExternalCache::LoadCacheFileIndex

Source/Editor/UnrealEd/Public/ThumbnailExternalCache.h, строка 142 · prototype

```
bool FThumbnailExternalCache::LoadCacheFileIndex(FArchive & Ar,const TSharedPtr<FThumbnailCacheFile> & CacheFile)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134203)

<a id="sym-1142721"></a>

## FThumbnailPreviewScene::FConstructionValues::FConstructionValues

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 25 · function

```
FThumbnailPreviewScene::FConstructionValues::FConstructionValues()
```

AST · строки 25–35

```
26 Инициализирует — : bCreateSkySphere(true) , bDefaultLightingThumbnailScene(true) , LightRotation2(FRotator(-40.0, -144.678, 0.0)) , LightBrightness2(5.0f) , LightRotation3(FRotator(299.235, 144.993, 0.0)) , LightBrightness3(1.0f) , bSetSkyCubeMap(true) , bCreateFloorPlane(true)
34 Пустое тело функции.
```

<a id="sym-1142722"></a>

## FThumbnailPreviewScene::FConstructionValues::SetCreateSkySphere

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 46 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetCreateSkySphere(const bool bInValue)
```

Границы Ctags · строки 46–46

```
46 Записывает в bCreateSkySphere значение bInValue
46 Возвращает *this
```

<a id="sym-1142723"></a>

## FThumbnailPreviewScene::FConstructionValues::SetDefaultLightingThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 47 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetDefaultLightingThumbnailScene(const bool bInValue)
```

Границы Ctags · строки 47–47

```
47 Записывает в bDefaultLightingThumbnailScene значение bInValue
47 Возвращает *this
```

<a id="sym-1142724"></a>

## FThumbnailPreviewScene::FConstructionValues::SetLightRotation2

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 48 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetLightRotation2(const FRotator & InValue)
```

Границы Ctags · строки 48–48

```
48 Записывает в LightRotation2 значение InValue
48 Возвращает *this
```

<a id="sym-1142725"></a>

## FThumbnailPreviewScene::FConstructionValues::SetLightBrightness2

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 49 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetLightBrightness2(const float InValue)
```

Границы Ctags · строки 49–49

```
49 Записывает в LightBrightness2 значение InValue
49 Возвращает *this
```

<a id="sym-1142726"></a>

## FThumbnailPreviewScene::FConstructionValues::SetLightRotation3

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 50 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetLightRotation3(const FRotator & InValue)
```

Границы Ctags · строки 50–50

```
50 Записывает в LightRotation3 значение InValue
50 Возвращает *this
```

<a id="sym-1142727"></a>

## FThumbnailPreviewScene::FConstructionValues::SetLightBrightness3

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 51 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetLightBrightness3(const float InValue)
```

Границы Ctags · строки 51–51

```
51 Записывает в LightBrightness3 значение InValue
51 Возвращает *this
```

<a id="sym-1142728"></a>

## FThumbnailPreviewScene::FConstructionValues::SetSkyCubeMap

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 52 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetSkyCubeMap(const bool bInValue)
```

Границы Ctags · строки 52–52

```
52 Записывает в bSetSkyCubeMap значение bInValue
52 Возвращает *this
```

<a id="sym-1142729"></a>

## FThumbnailPreviewScene::FConstructionValues::SetCreateFloorPlane

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 53 · function

```
FConstructionValues & FThumbnailPreviewScene::FConstructionValues::SetCreateFloorPlane(const bool bInValue)
```

Границы Ctags · строки 53–53

```
53 Записывает в bCreateFloorPlane значение bInValue
53 Возвращает *this
```

<a id="sym-1142730"></a>

## FThumbnailPreviewScene::FThumbnailPreviewScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 57 · prototype

```
FThumbnailPreviewScene::FThumbnailPreviewScene(const FConstructionValues & InCVS=FConstructionValues ())
```

[Разбор связанной реализации](symbols-1135.md#sym-1134204)

Комментарий исходника

```
Constructor
```

<a id="sym-1142731"></a>

## FThumbnailPreviewScene::GetView

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 60 · prototype

```
void FThumbnailPreviewScene::GetView(FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134205)

<a id="sym-1142732"></a>

## FThumbnailPreviewScene::CreateView

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 63 · prototype

```
FSceneView * FThumbnailPreviewScene::CreateView(FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134206)

Комментарий исходника

```
Allocates then adds an FSceneView to the ViewFamily.
```

<a id="sym-1142733"></a>

## FThumbnailPreviewScene::Tick

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 66 · prototype

```
void FThumbnailPreviewScene::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134207)

Комментарий исходника

```
Begin FTickableEditorObject
```

<a id="sym-1142734"></a>

## FThumbnailPreviewScene::GetTickableTickType

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 67 · function

```
ETickableTickType FThumbnailPreviewScene::GetTickableTickType() const
```

AST · строки 67–67

```
67 Возвращает ETickableTickType::Always
```

<a id="sym-1142735"></a>

## FThumbnailPreviewScene::GetStatId

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 68 · prototype

```
TStatId FThumbnailPreviewScene::GetStatId() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134208)

<a id="sym-1142736"></a>

## FThumbnailPreviewScene::GetBoundsZOffset

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 73 · prototype

```
float FThumbnailPreviewScene::GetBoundsZOffset(const FBoxSphereBounds & Bounds) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134209)

Комментарий исходника

```
Helper function to get the bounds offset to display an asset
```

<a id="sym-1142737"></a>

## FThumbnailPreviewScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 83 · prototype

```
void FThumbnailPreviewScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142738"></a>

## FThumbnailPreviewScene::GetFOV

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 86 · prototype

```
float FThumbnailPreviewScene::GetFOV() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134210)

Комментарий исходника

```
Returns FOV value to use for the view matrix
```

<a id="sym-1142739"></a>

## FThumbnailPreviewScene::ShouldClampOrbitZoom

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 87 · function

```
bool FThumbnailPreviewScene::ShouldClampOrbitZoom() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1142740"></a>

## FParticleSystemThumbnailScene::FParticleSystemThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 94 · prototype

```
FParticleSystemThumbnailScene::FParticleSystemThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134211)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1142741"></a>

## FParticleSystemThumbnailScene::~FParticleSystemThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 95 · prototype

```
FParticleSystemThumbnailScene::~FParticleSystemThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134212)

<a id="sym-1142742"></a>

## FParticleSystemThumbnailScene::SetParticleSystem

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 98 · prototype

```
void FParticleSystemThumbnailScene::SetParticleSystem(class UParticleSystem * ParticleSystem)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134213)

Комментарий исходника

```
Sets the particle system to use in the next CreateView()
```

<a id="sym-1142743"></a>

## FParticleSystemThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 102 · prototype

```
void FParticleSystemThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134214)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142744"></a>

## FMaterialThumbnailScene::FMaterialThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 116 · prototype

```
FMaterialThumbnailScene::FMaterialThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134215)

Комментарий исходника

```
Constructor
```

<a id="sym-1142745"></a>

## FMaterialThumbnailScene::SetMaterialInterface

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 119 · prototype

```
void FMaterialThumbnailScene::SetMaterialInterface(class UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134216)

Комментарий исходника

```
Sets the material to use in the next CreateView()
```

<a id="sym-1142746"></a>

## FMaterialThumbnailScene::ShouldSetSeparateTranslucency

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 121 · prototype

```
bool FMaterialThumbnailScene::ShouldSetSeparateTranslucency(class UMaterialInterface * InMaterial) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134217)

<a id="sym-1142747"></a>

## FMaterialThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 125 · prototype

```
void FMaterialThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134218)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142748"></a>

## FSkeletalMeshThumbnailScene::FSkeletalMeshThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 138 · prototype

```
FSkeletalMeshThumbnailScene::FSkeletalMeshThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134219)

Комментарий исходника

```
Constructor
```

<a id="sym-1142749"></a>

## FSkeletalMeshThumbnailScene::SetSkeletalMesh

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 141 · prototype

```
void FSkeletalMeshThumbnailScene::SetSkeletalMesh(class USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134220)

Комментарий исходника

```
Sets the skeletal mesh to use in the next CreateView()
```

<a id="sym-1142750"></a>

## FSkeletalMeshThumbnailScene::SetDrawDebugSkeleton

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 144 · prototype

```
void FSkeletalMeshThumbnailScene::SetDrawDebugSkeleton(bool bInDrawDebugSkeleton,const FLinearColor & InSkeletonColor)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134221)

Комментарий исходника

```
Set whether to draw debug skeleton
```

<a id="sym-1142751"></a>

## FSkeletalMeshThumbnailScene::GetPreviewActor

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 147 · function

```
class:ASkeletalMeshActor * FSkeletalMeshThumbnailScene::GetPreviewActor()
```

AST · строки 147–147

```
147 Возвращает PreviewActor
```

<a id="sym-1142752"></a>

## FSkeletalMeshThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 151 · prototype

```
void FSkeletalMeshThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134222)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142753"></a>

## FStaticMeshThumbnailScene::FStaticMeshThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 168 · prototype

```
FStaticMeshThumbnailScene::FStaticMeshThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134223)

Комментарий исходника

```
Constructor
```

<a id="sym-1142754"></a>

## FStaticMeshThumbnailScene::SetStaticMesh

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 171 · prototype

```
void FStaticMeshThumbnailScene::SetStaticMesh(class UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134224)

Комментарий исходника

```
Sets the static mesh to use in the next CreateView()
```

<a id="sym-1142755"></a>

## FStaticMeshThumbnailScene::SetOverrideMaterials

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 174 · prototype

```
void FStaticMeshThumbnailScene::SetOverrideMaterials(const TArray<class UMaterialInterface * > & OverrideMaterials)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134225)

Комментарий исходника

```
Sets override materials for the static mesh
```

<a id="sym-1142756"></a>

## FStaticMeshThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 178 · prototype

```
void FStaticMeshThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134226)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142757"></a>

## FAnimationSequenceThumbnailScene::FAnimationSequenceThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 195 · prototype

```
FAnimationSequenceThumbnailScene::FAnimationSequenceThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134228)

Комментарий исходника

```
Constructor
```

<a id="sym-1142758"></a>

## FAnimationSequenceThumbnailScene::SetAnimation

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 198 · prototype

```
bool FAnimationSequenceThumbnailScene::SetAnimation(class UAnimSequenceBase * InAnimation)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134229)

Комментарий исходника

```
Sets the animation to use in the next CreateView()
```

<a id="sym-1142759"></a>

## FAnimationSequenceThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 202 · prototype

```
void FAnimationSequenceThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134231)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142760"></a>

## FAnimationSequenceThumbnailScene::CleanupComponentChildren

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 205 · prototype

```
void FAnimationSequenceThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134230)

Комментарий исходника

```
Clean up the children of this component
```

<a id="sym-1142761"></a>

## FBlendSpaceThumbnailScene::FBlendSpaceThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 219 · prototype

```
FBlendSpaceThumbnailScene::FBlendSpaceThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134232)

Комментарий исходника

```
Constructor
```

<a id="sym-1142762"></a>

## FBlendSpaceThumbnailScene::SetBlendSpace

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 222 · prototype

```
bool FBlendSpaceThumbnailScene::SetBlendSpace(class UBlendSpace * InBlendSpace)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134233)

Комментарий исходника

```
Sets the animation to use in the next CreateView()
```

<a id="sym-1142763"></a>

## FBlendSpaceThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 226 · prototype

```
void FBlendSpaceThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134235)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142764"></a>

## FBlendSpaceThumbnailScene::CleanupComponentChildren

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 229 · prototype

```
void FBlendSpaceThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134234)

Комментарий исходника

```
Clean up the children of this component
```

<a id="sym-1142765"></a>

## FAnimBlueprintThumbnailScene::FAnimBlueprintThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 243 · prototype

```
FAnimBlueprintThumbnailScene::FAnimBlueprintThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134236)

Комментарий исходника

```
Constructor
```

<a id="sym-1142766"></a>

## FAnimBlueprintThumbnailScene::SetAnimBlueprint

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 246 · prototype

```
bool FAnimBlueprintThumbnailScene::SetAnimBlueprint(class UAnimBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134237)

Комментарий исходника

```
Sets the animation blueprint to use in the next CreateView()
```

<a id="sym-1142767"></a>

## FAnimBlueprintThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 250 · prototype

```
void FAnimBlueprintThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134239)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142768"></a>

## FAnimBlueprintThumbnailScene::CleanupComponentChildren

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 253 · prototype

```
void FAnimBlueprintThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134238)

Комментарий исходника

```
Clean up the children of this component
```

<a id="sym-1142769"></a>

## FPhysicsAssetThumbnailScene::FPhysicsAssetThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 267 · prototype

```
FPhysicsAssetThumbnailScene::FPhysicsAssetThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134240)

Комментарий исходника

```
Constructor
```

<a id="sym-1142770"></a>

## FPhysicsAssetThumbnailScene::SetPhysicsAsset

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 270 · prototype

```
void FPhysicsAssetThumbnailScene::SetPhysicsAsset(class UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134241)

Комментарий исходника

```
Sets the skeletal mesh to use in the next CreateView()
```

<a id="sym-1142771"></a>

## FPhysicsAssetThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 274 · prototype

```
void FPhysicsAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134242)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142772"></a>

## FClassActorThumbnailScene::FClassActorThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 287 · prototype

```
FClassActorThumbnailScene::FClassActorThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134243)

<a id="sym-1142773"></a>

## FClassActorThumbnailScene::IsValidComponentForVisualization

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 290 · prototype

```
bool FClassActorThumbnailScene::IsValidComponentForVisualization(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134246)

Комментарий исходника

```
Returns true if this component can be visualized
```

<a id="sym-1142774"></a>

## FClassActorThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 294 · prototype

```
void FClassActorThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134248)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1142775"></a>

## FClassActorThumbnailScene::SpawnPreviewActor

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 297 · prototype

```
void FClassActorThumbnailScene::SpawnPreviewActor(class UClass * Obj)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134244)

Комментарий исходника

```
Sets the object (class or blueprint) used in the next CreateView()
```

<a id="sym-1142776"></a>

## FClassActorThumbnailScene::GetSceneThumbnailInfo

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 300 · prototype

```
USceneThumbnailInfo * FClassActorThumbnailScene::GetSceneThumbnailInfo(const float TargetDistance) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142777"></a>

## FClassActorThumbnailScene::GetPreviewActorBounds

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 302 · prototype

```
FBoxSphereBounds FClassActorThumbnailScene::GetPreviewActorBounds() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134247)

<a id="sym-1142778"></a>

## FClassActorThumbnailScene::ClearStaleActors

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 307 · prototype

```
void FClassActorThumbnailScene::ClearStaleActors()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134245)

Комментарий исходника

```
Clears out any stale actors in this scene if PreviewActor enters a stale state
```

<a id="sym-1142779"></a>

## FBlueprintThumbnailScene::FBlueprintThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 317 · prototype

```
FBlueprintThumbnailScene::FBlueprintThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134249)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1142780"></a>

## FBlueprintThumbnailScene::SetBlueprint

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 320 · prototype

```
void FBlueprintThumbnailScene::SetBlueprint(class UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134250)

Комментарий исходника

```
Sets the static mesh to use in the next CreateView()
```

<a id="sym-1142781"></a>

## FBlueprintThumbnailScene::BlueprintChanged

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 323 · prototype

```
void FBlueprintThumbnailScene::BlueprintChanged(class UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134251)

Комментарий исходника

```
Refreshes components for the specified blueprint
```

<a id="sym-1142782"></a>

## FBlueprintThumbnailScene::GetCurrentBlueprint

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 325 · function

```
TWeakObjectPtr<class UBlueprint> FBlueprintThumbnailScene::GetCurrentBlueprint() const
```

AST · строки 325–325

```
325 Возвращает CurrentBlueprint
```

<a id="sym-1142783"></a>

## FBlueprintThumbnailScene::GetSceneThumbnailInfo

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 329 · prototype

```
USceneThumbnailInfo * FBlueprintThumbnailScene::GetSceneThumbnailInfo(const float TargetDistance) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134252)

Комментарий исходника

```
Get the scene thumbnail info to use for the object currently being rendered
```

<a id="sym-1142784"></a>

## FClassThumbnailScene::FClassThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 340 · prototype

```
FClassThumbnailScene::FClassThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134253)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1142785"></a>

## FClassThumbnailScene::SetClass

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 343 · prototype

```
void FClassThumbnailScene::SetClass(class UClass * Class)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134254)

Комментарий исходника

```
Sets the class use in the next CreateView()
```

<a id="sym-1142786"></a>

## FClassThumbnailScene::GetCurrentClass

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 345 · function

```
UClass * FClassThumbnailScene::GetCurrentClass() const
```

AST · строки 345–345

```
345 Возвращает CurrentClass
```

<a id="sym-1142787"></a>

## FClassThumbnailScene::GetSceneThumbnailInfo

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 349 · prototype

```
USceneThumbnailInfo * FClassThumbnailScene::GetSceneThumbnailInfo(const float TargetDistance) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134255)

Комментарий исходника

```
Get the scene thumbnail info to use for the object currently being rendered
```

<a id="sym-1142788"></a>

## TClassInstanceThumbnailScene::TClassInstanceThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 362 · function

```
TClassInstanceThumbnailScene::TClassInstanceThumbnailScene()
```

AST · строки 362–366

```
364 Вызывает InstancedThumbnailScenes.Reserve(MaxNumScenes)
365 Вызывает MRUClassNames.Reserve(MaxNumScenes)
```

<a id="sym-1142789"></a>

## TClassInstanceThumbnailScene::FindThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 369 · function

```
TSharedPtr<ThumbnailSceneType> TClassInstanceThumbnailScene::FindThumbnailScene(const UClass * InClass) const
```

AST · строки 369–381

```
371 Вызывает check(InClass)
372 Объявляет — const FName ClassName = InClass->GetFName();
374 Объявляет — TSharedPtr<ThumbnailSceneType> Scene = InstancedThumbnailScenes.FindRef(ClassName);
375 Если (Scene.IsValid())
377   Вызывает MRUClassNames.AddUnique(ClassName)
380 Возвращает Scene
```

<a id="sym-1142790"></a>

## TClassInstanceThumbnailScene::EnsureThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 384 · function

```
TSharedRef<ThumbnailSceneType> TClassInstanceThumbnailScene::EnsureThumbnailScene(const UClass * InClass)
```

AST · строки 384–448

```
386 Вызывает check(InClass)
387 Объявляет — const FName ClassName = InClass->GetFName();
389 Объявляет — TSharedPtr<ThumbnailSceneType> ExistingThumbnailScene = InstancedThumbnailScenes.FindRef(ClassName);
390 Если (!ExistingThumbnailScene.IsValid())
392   Если (InstancedThumbnailScenes.Num() >= MaxNumScenes)
394     Объявляет — FName ClassNameToRemove = MRUClassNames.Pop();
395     Объявляет — TSharedPtr<ThumbnailSceneType> SceneToDelete;
396     Вызывает InstancedThumbnailScenes.RemoveAndCopyValue(ClassNameToRemove, SceneToDelete)
397     Вызывает ScenesToDelete.Add(MoveTemp(SceneToDelete))
403     Объявляет — const int32 MinBatchSize = 8;
404     Если (!SceneDeleteTimerHandle.IsValid() && ScenesToDelete.Num() >= MinBatchSize)
406       Вызывает checkf(IsInGameThread(), TEXT("Must be running on the game thread."))
407       Вызывает GEditor->GetTimerManager()->SetTimer(SceneDeleteTimerHandle, FTimerDelegate::CreateLambda([this]() mutable { checkf(IsInGameThread(), TEXT("Must be running on the game thread.")); const double TimeoutSeconds = 0.25; int32 Iteration = 0; double StartTime = FPlatformTime::Seconds(); while (!ScenesToDelete.IsEmpty()) { if (++Iteration > MinBatchSize) { if ((FPlatformTime::Seconds() - StartTime) > TimeoutSeconds) { break; } Iteration = 1; } // The destruction of these scenes can be quite expensive if the world has many objects ScenesToDelete.Pop(EAllowShrinking::No); } CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS); if (ScenesToDelete.IsEmpty()) { ScenesToDelete.Shrink(); FTimerHandle LocalHandle = SceneDeleteTimerHandle; SceneDeleteTimerHandle.Invalidate(); GEditor->GetTimerManager()->ClearTimer(LocalHandle); // TimerManager owns this lambda and clearing the timer will destroy it } }), 2.0f/*InRate*/, true /*bInLoop*/, 1.0f/*InFirstDelay*/)
442   Записывает в ExistingThumbnailScene значение MakeShareable(new ThumbnailSceneType())
443   Вызывает InstancedThumbnailScenes.Add(ClassName, ExistingThumbnailScene)
444   Вызывает MRUClassNames.Add(ClassName)
447 Возвращает ExistingThumbnailScene.ToSharedRef()
```

<a id="sym-1142791"></a>

## TClassInstanceThumbnailScene::EnsureThumbnailScene::__anona04c59750102

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 408 · function

```
TClassInstanceThumbnailScene::EnsureThumbnailScene::__anona04c59750102()
```

Лямбда AST · строки 408–438

```
407 Захват лямбды — [this]
409 Вызывает checkf(IsInGameThread(), TEXT("Must be running on the game thread."))
410 Объявляет — const double TimeoutSeconds = 0.25;
412 Объявляет — int32 Iteration = 0;
413 Объявляет — double StartTime = FPlatformTime::Seconds();
414 Цикл с условием — while (!ScenesToDelete.IsEmpty())
416   Если (++Iteration > MinBatchSize)
418     Если ((FPlatformTime::Seconds() - StartTime) > TimeoutSeconds)
420       Выходит из ближайшего цикла или switch — break;
422     Записывает в Iteration значение 1
426   Вызывает ScenesToDelete.Pop(EAllowShrinking::No)
429 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
431 Если (ScenesToDelete.IsEmpty())
433   Вызывает ScenesToDelete.Shrink()
434   Объявляет — FTimerHandle LocalHandle = SceneDeleteTimerHandle;
435   Вызывает SceneDeleteTimerHandle.Invalidate()
436   Вызывает GEditor->GetTimerManager()->ClearTimer(LocalHandle)
```

<a id="sym-1142792"></a>

## TClassInstanceThumbnailScene::RemoveThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 451 · function

```
void TClassInstanceThumbnailScene::RemoveThumbnailScene(const UClass * InClass)
```

AST · строки 451–457

```
453 Вызывает check(InClass)
454 Объявляет — const FName ClassName = InClass->GetFName();
455 Вызывает InstancedThumbnailScenes.Remove(ClassName)
456 Вызывает MRUClassNames.RemoveSingle(ClassName)
```

<a id="sym-1142793"></a>

## TClassInstanceThumbnailScene::Clear

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 460 · function

```
void TClassInstanceThumbnailScene::Clear()
```

AST · строки 460–464

```
462 Вызывает InstancedThumbnailScenes.Reset()
463 Вызывает MRUClassNames.Reset()
```

<a id="sym-1142794"></a>

## TObjectInstanceThumbnailScene::TObjectInstanceThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 488 · function

```
TObjectInstanceThumbnailScene::TObjectInstanceThumbnailScene()
```

Передаёт управление InstancedThumbnailScenes.Reserve с аргументами MaxNumScenes. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает InstancedThumbnailScenes.Reserve(MaxNumScenes)
```

<a id="sym-1142795"></a>

## TObjectInstanceThumbnailScene::FindThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 494 · function

```
TSharedPtr<ThumbnailSceneType> TObjectInstanceThumbnailScene::FindThumbnailScene(const UObject * InObject) const
```

AST · строки 494–500

```
496 Вызывает check(InObject)
497 Объявляет — const FString ObjectPath = InObject->GetPathName();
499 Возвращает InstancedThumbnailScenes.FindRef(ObjectPath)
```

<a id="sym-1142796"></a>

## TObjectInstanceThumbnailScene::EnsureThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 503 · function

```
TSharedRef<ThumbnailSceneType> TObjectInstanceThumbnailScene::EnsureThumbnailScene(const UObject * InObject)
```

AST · строки 503–523

```
505 Вызывает check(InObject)
506 Объявляет — const FString ObjectPath = InObject->GetPathName();
508 Объявляет — TSharedPtr<ThumbnailSceneType> ExistingThumbnailScene = InstancedThumbnailScenes.FindRef(ObjectPath);
509 Если (!ExistingThumbnailScene.IsValid())
511   Если (InstancedThumbnailScenes.Num() >= MaxNumScenes)
513     Вызывает InstancedThumbnailScenes.Reset()
515     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
518   Записывает в ExistingThumbnailScene значение MakeShareable(new ThumbnailSceneType())
519   Вызывает InstancedThumbnailScenes.Add(ObjectPath, ExistingThumbnailScene)
522 Возвращает ExistingThumbnailScene.ToSharedRef()
```

<a id="sym-1142797"></a>

## TObjectInstanceThumbnailScene::RemoveThumbnailScene

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 526 · function

```
void TObjectInstanceThumbnailScene::RemoveThumbnailScene(const UObject * InObject)
```

AST · строки 526–530

```
528 Вызывает check(InObject)
529 Вызывает InstancedThumbnailScenes.Remove(InObject->GetPathName())
```

<a id="sym-1142798"></a>

## TObjectInstanceThumbnailScene::Clear

Source/Editor/UnrealEd/Public/ThumbnailHelpers.h, строка 533 · function

```
void TObjectInstanceThumbnailScene::Clear()
```

Передаёт управление InstancedThumbnailScenes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 533–536

```
535 Вызывает InstancedThumbnailScenes.Reset()
```

<a id="sym-1142799"></a>

## FTickableEditorObject::UE_NONCOPYABLE

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 23 · prototype

```
FTickableEditorObject::UE_NONCOPYABLE(FTickableEditorObject)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1142800"></a>

## FTickableEditorObject::TickObjects

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 26 · function

```
void FTickableEditorObject::TickObjects(const float DeltaSeconds)
```

AST · строки 26–36

```
28 Объявляет — FTickableStatics& Statics = GetStatics();
30 Вызывает SimpleTickObjects(Statics, [DeltaSeconds](FTickableObjectBase* TickableObject) { ObjectBeingTicked = TickableObject; TickableObject->Tick(DeltaSeconds); ObjectBeingTicked = nullptr; })
```

<a id="sym-1142801"></a>

## FTickableEditorObject::TickObjects::__anon957b0a9b0102

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 31 · function

```
FTickableEditorObject::TickObjects::__anon957b0a9b0102(FTickableObjectBase* TickableObject)
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — [DeltaSeconds]
32 Записывает в ObjectBeingTicked значение TickableObject
33 Вызывает TickableObject->Tick(DeltaSeconds)
34 Записывает в ObjectBeingTicked значение nullptr
```

<a id="sym-1142802"></a>

## FTickableEditorObject::FTickableEditorObject

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 39 · function

```
FTickableEditorObject::FTickableEditorObject()
```

AST · строки 39–45

```
41 Вызывает ensure(IsInGameThread() || IsInAsyncLoadingThread())
43 Объявляет — FTickableStatics& Statics = GetStatics();
44 Вызывает Statics.QueueTickableObjectForAdd(this)
```

<a id="sym-1142803"></a>

## FTickableEditorObject::~FTickableEditorObject

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 48 · function

```
FTickableEditorObject::~FTickableEditorObject()
```

AST · строки 48–55

```
50 Вызывает ensureMsgf(ObjectBeingTicked != this, TEXT("Detected possible memory stomp. We are in the Tickable objects Tick function but hit its deconstructor, the 'this' pointer for the Object will now be invalid"))
51 Вызывает ensure(IsInGameThread() || IsInAsyncLoadingThread())
53 Объявляет — FTickableStatics& Statics = GetStatics();
54 Вызывает Statics.SetTickTypeForTickableObject(this, ETickableTickType::Never)
```

<a id="sym-1142804"></a>

## FTickableEditorObject::GetStatics

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 62 · prototype

```
FTickableStatics & FTickableEditorObject::GetStatics()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134421)

Комментарий исходника

```
Returns the tracking struct for this type
```

<a id="sym-1142805"></a>

## FTickableCookObject::UE_NONCOPYABLE

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 74 · prototype

```
FTickableCookObject::UE_NONCOPYABLE(FTickableCookObject)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1142806"></a>

## FTickableCookObject::TickObjects

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 77 · function

```
void FTickableCookObject::TickObjects(const float DeltaSeconds,bool bCookComplete)
```

AST · строки 77–88

```
79 Объявляет — FTickableStatics& Statics = GetStatics();
81 Вызывает SimpleTickObjects(Statics, [DeltaSeconds, bCookComplete](FTickableObjectBase* TickableObject) { FTickableCookObject* CookTickableObject = static_cast<FTickableCookObject*>(TickableObject); ObjectBeingTicked = TickableObject; CookTickableObject->TickCook(DeltaSeconds, bCookComplete); ObjectBeingTicked = nullptr; })
```

<a id="sym-1142807"></a>

## FTickableCookObject::TickObjects::__anon957b0a9b0202

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 82 · function

```
FTickableCookObject::TickObjects::__anon957b0a9b0202(FTickableObjectBase* TickableObject)
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [DeltaSeconds, bCookComplete]
83 Объявляет — FTickableCookObject* CookTickableObject = static_cast<FTickableCookObject*>(TickableObject);
84 Записывает в ObjectBeingTicked значение TickableObject
85 Вызывает CookTickableObject->TickCook(DeltaSeconds, bCookComplete)
86 Записывает в ObjectBeingTicked значение nullptr
```

<a id="sym-1142808"></a>

## FTickableCookObject::FTickableCookObject

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 91 · function

```
FTickableCookObject::FTickableCookObject()
```

AST · строки 91–97

```
93 Вызывает ensure(IsInGameThread() || IsInAsyncLoadingThread())
95 Объявляет — FTickableStatics& Statics = GetStatics();
96 Вызывает Statics.QueueTickableObjectForAdd(this)
```

<a id="sym-1142809"></a>

## FTickableCookObject::~FTickableCookObject

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 100 · function

```
FTickableCookObject::~FTickableCookObject()
```

AST · строки 100–107

```
102 Вызывает ensureMsgf(ObjectBeingTicked != this, TEXT("Detected possible memory stomp. We are in the Tickable objects Tick function but hit its deconstructor, the 'this' pointer for the Object will now be invalid"))
103 Вызывает ensure(IsInGameThread() || IsInAsyncLoadingThread())
105 Объявляет — FTickableStatics& Statics = GetStatics();
106 Вызывает Statics.SetTickTypeForTickableObject(this, ETickableTickType::Never)
```

<a id="sym-1142810"></a>

## FTickableCookObject::TickCook

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 110 · prototype

```
void FTickableCookObject::TickCook(float DeltaTime,bool bCookCompete)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142811"></a>

## FTickableCookObject::GetStatics

Source/Editor/UnrealEd/Public/TickableEditorObject.h, строка 118 · prototype

```
FTickableStatics & FTickableCookObject::GetStatics()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134422)

Комментарий исходника

```
Returns the tracking struct for this type
```

<a id="sym-1142812"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FRequestAssetEditorClose)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRequestAssetEditorClose). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1142813"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 37 · prototype

```
DECLARE_DELEGATE_RetVal(void,FAssetEditorClosing)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FAssetEditorClosing). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1142814"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FAssetEditorExtender,const TSharedRef<FUICommandList>,const TArray<UObject * >)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FAssetEditorExtender,const TSharedRef<FUICommandList>,const TArray<UObject * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1142815"></a>

## FExtensibilityManager::~FExtensibilityManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 61 · prototype

```
FExtensibilityManager::~FExtensibilityManager()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1142816"></a>

## FExtensibilityManager::AddExtender

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 64 · function

```
void FExtensibilityManager::AddExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление Extenders.AddUnique с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает Extenders.AddUnique(Extender)
```

<a id="sym-1142817"></a>

## FExtensibilityManager::RemoveExtender

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 65 · function

```
void FExtensibilityManager::RemoveExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление Extenders.Remove с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает Extenders.Remove(Extender)
```

<a id="sym-1142818"></a>

## FExtensibilityManager::GetExtenderDelegates

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 68 · function

```
TArray<FAssetEditorExtender> & FExtensibilityManager::GetExtenderDelegates()
```

Границы Ctags · строки 68–68

```
68 Возвращает ExtenderDelegates
```

<a id="sym-1142819"></a>

## FExtensibilityManager::GetAllExtenders

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 71 · prototype

```
TSharedPtr<FExtender> FExtensibilityManager::GetAllExtenders()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134524)

Комментарий исходника

```
Gets all extenders, consolidated, for use by the editor to be extended
```

<a id="sym-1142820"></a>

## FExtensibilityManager::GetAllExtenders

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 73 · prototype

```
TSharedPtr<FExtender> FExtensibilityManager::GetAllExtenders(const TSharedRef<FUICommandList> & CommandList,const TArray<UObject * > & ContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134525)

Комментарий исходника

```
Gets all extenders and asset editor extenders from delegates consolidated
```

<a id="sym-1142821"></a>

## IHasMenuExtensibility::GetMenuExtensibilityManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 86 · prototype

```
TSharedPtr<FExtensibilityManager> IHasMenuExtensibility::GetMenuExtensibilityManager()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142822"></a>

## IHasToolBarExtensibility::GetToolBarExtensibilityManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 93 · prototype

```
TSharedPtr<FExtensibilityManager> IHasToolBarExtensibility::GetToolBarExtensibilityManager()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142823"></a>

## FAssetEditorToolkit::FAssetEditorToolkit

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 125 · prototype

```
FAssetEditorToolkit::FAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134427)

Комментарий исходника

```
Default constructor
```

<a id="sym-1142824"></a>

## FAssetEditorToolkit::InitAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 142 · prototype

```
void FAssetEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,const TArray<UObject * > & ObjectsToEdit,const bool bInIsToolbarFocusable=false,const bool bInUseSmallToolbarIcons=false,const TOptional<EAssetOpenMethod> & InOpenMethod=TOptional<EAssetOpenMethod> ())
```

[Разбор связанной реализации](symbols-1135.md#sym-1134429)

Комментарий исходника

```
Initializes this asset editor.  Called immediately after construction.
Override PostInitAssetEditor if you need to do additional initialization

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	AppIdentifier			When Mode is Standalone, this is the app identifier of the app that should host this toolkit
@param	StandaloneDefaultLayout	The default layout for a standalone asset editor
@param	bCreateDefaultToolbar	The default toolbar, which can be extended
@param	bCreateDefaultStandaloneMenu	True if in standalone mode, the asset editor should automatically generate a default "asset" menu, or false if you're going to do this yourself in your derived asset editor's implementation
@param	ObjectToEdit			The object to edit
@param	bInIsToolbarFocusable	Whether the buttons on the default toolbar can receive keyboard focus
@param	bUseSmallToolbarIcons	Whether the buttons on the default toolbar use the small icons
@param	InOpenMethod			Override whether the Asset Editor is being opened in read only or edit mode (otherwise automatically set by the asset editor subsytem for any asset editors opened through it)
```

<a id="sym-1142825"></a>

## FAssetEditorToolkit::InitAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 143 · prototype

```
void FAssetEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,UObject * ObjectToEdit,const bool bInIsToolbarFocusable=false,const bool bInUseSmallToolbarIcons=false,const TOptional<EAssetOpenMethod> & InOpenMethod=TOptional<EAssetOpenMethod> ())
```

[Разбор связанной реализации](symbols-1135.md#sym-1134428)

<a id="sym-1142826"></a>

## FAssetEditorToolkit::FAssetEditorToolkit

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 145 · prototype

```
FAssetEditorToolkit::FAssetEditorToolkit(const FAssetEditorToolkit &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1142827"></a>

## FAssetEditorToolkit::operator =

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 146 · prototype

```
FAssetEditorToolkit & FAssetEditorToolkit::operator =(const FAssetEditorToolkit &)
```

Явное объявление · строки 146–146

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1142828"></a>

## FAssetEditorToolkit::~FAssetEditorToolkit

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 149 · prototype

```
FAssetEditorToolkit::~FAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134431)

Комментарий исходника

```
Virtual destructor, so that we can clean up our app when destroyed
```

<a id="sym-1142829"></a>

## FAssetEditorToolkit::RegisterTabSpawners

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 152 · prototype

```
void FAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134432)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1142830"></a>

## FAssetEditorToolkit::UnregisterTabSpawners

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 153 · prototype

```
void FAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134433)

<a id="sym-1142831"></a>

## FAssetEditorToolkit::IsAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 154 · prototype

```
bool FAssetEditorToolkit::IsAssetEditor() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134434)

<a id="sym-1142832"></a>

## FAssetEditorToolkit::GetObjectsCurrentlyBeingEdited

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 155 · prototype

```
const TArray<UObject * > * FAssetEditorToolkit::GetObjectsCurrentlyBeingEdited() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134442)

<a id="sym-1142833"></a>

## FAssetEditorToolkit::GetToolkitFName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 156 · prototype

```
FName FAssetEditorToolkit::GetToolkitFName() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142834"></a>

## FAssetEditorToolkit::GetBaseToolkitName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 157 · prototype

```
FText FAssetEditorToolkit::GetBaseToolkitName() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142835"></a>

## FAssetEditorToolkit::GetToolkitName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 158 · prototype

```
FText FAssetEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134435)

<a id="sym-1142836"></a>

## FAssetEditorToolkit::GetTabSuffix

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 159 · prototype

```
FText FAssetEditorToolkit::GetTabSuffix() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134436)

<a id="sym-1142837"></a>

## FAssetEditorToolkit::GetToolkitToolTipText

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 160 · prototype

```
FText FAssetEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134438)

<a id="sym-1142838"></a>

## FAssetEditorToolkit::GetWorldCentricTabPrefix

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 161 · prototype

```
FString FAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142839"></a>

## FAssetEditorToolkit::GetEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 162 · prototype

```
FEditorModeTools & FAssetEditorToolkit::GetEditorModeManager() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134441)

<a id="sym-1142840"></a>

## FAssetEditorToolkit::GetEditorName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 165 · prototype

```
FName FAssetEditorToolkit::GetEditorName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134443)

Комментарий исходника

```
IAssetEditorInstance interface
```

<a id="sym-1142841"></a>

## FAssetEditorToolkit::FocusWindow

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 166 · prototype

```
void FAssetEditorToolkit::FocusWindow(UObject * ObjectToFocusOn=nullptr)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134444)

<a id="sym-1142842"></a>

## FAssetEditorToolkit::CloseWindow

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 168 · prototype

```
bool FAssetEditorToolkit::CloseWindow()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134446)

<a id="sym-1142843"></a>

## FAssetEditorToolkit::CloseWindow

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 169 · prototype

```
bool FAssetEditorToolkit::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134447)

<a id="sym-1142844"></a>

## FAssetEditorToolkit::IsPrimaryEditor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 170 · function

```
bool FAssetEditorToolkit::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 170–170

```
170 Возвращает true
```

<a id="sym-1142845"></a>

## FAssetEditorToolkit::InvokeTab

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 171 · prototype

```
void FAssetEditorToolkit::InvokeTab(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134448)

<a id="sym-1142846"></a>

## FAssetEditorToolkit::GetEditingAssetTypeName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 172 · prototype

```
FName FAssetEditorToolkit::GetEditingAssetTypeName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134437)

<a id="sym-1142847"></a>

## FAssetEditorToolkit::GetAssociatedTabManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 173 · prototype

```
TSharedPtr<FTabManager> FAssetEditorToolkit::GetAssociatedTabManager()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134449)

<a id="sym-1142848"></a>

## FAssetEditorToolkit::GetLastActivationTime

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 174 · prototype

```
double FAssetEditorToolkit::GetLastActivationTime()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134450)

<a id="sym-1142849"></a>

## FAssetEditorToolkit::RemoveEditingAsset

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 175 · prototype

```
void FAssetEditorToolkit::RemoveEditingAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134477)

<a id="sym-1142850"></a>

## FAssetEditorToolkit::GetOpenMethod

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 176 · function

```
EAssetOpenMethod FAssetEditorToolkit::GetOpenMethod() const
```

AST · строки 176–176

```
176 Возвращает OpenMethod
```

<a id="sym-1142851"></a>

## FAssetEditorToolkit::FillDefaultFileMenuOpenCommands

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 183 · prototype

```
void FAssetEditorToolkit::FillDefaultFileMenuOpenCommands(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134490)

Комментарий исходника

```
Fills in the supplied menu with commands for working with this asset file

@param	MenuBuilder		The menu to add commands to
```

<a id="sym-1142852"></a>

## FAssetEditorToolkit::FillDefaultFileMenuCommands

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 190 · prototype

```
void FAssetEditorToolkit::FillDefaultFileMenuCommands(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134491)

Комментарий исходника

```
Fills in the supplied menu with commands for working with this asset file

@param	MenuBuilder		The menu to add commands to
```

<a id="sym-1142853"></a>

## FAssetEditorToolkit::FillDefaultAssetMenuCommands

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 197 · prototype

```
void FAssetEditorToolkit::FillDefaultAssetMenuCommands(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134492)

Комментарий исходника

```
Fills in the supplied menu with commands for modifying this asset that are generally common to most asset editors

@param	MenuBuilder		The menu to add commands to
```

<a id="sym-1142854"></a>

## FAssetEditorToolkit::FillDefaultHelpMenuCommands

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 204 · prototype

```
void FAssetEditorToolkit::FillDefaultHelpMenuCommands(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134493)

Комментарий исходника

```
Fills in the supplied menu with commands for the help menu

@param	MenuBuilder		The menu to add commands to
```

<a id="sym-1142855"></a>

## FAssetEditorToolkit::GetPreviousWorldCentricToolkitHost

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 207 · prototype

```
TSharedPtr<IToolkitHost> FAssetEditorToolkit::GetPreviousWorldCentricToolkitHost()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134451)

Комментарий исходника

```
@return	For standalone asset editing tool-kits, returns the toolkit host that was last hosting this asset editor before it was switched to standalone mode (if it's still valid.)  Returns null if these conditions aren't met.
```

<a id="sym-1142856"></a>

## FAssetEditorToolkit::SetPreviousWorldCentricToolkitHostForNewAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 214 · prototype

```
void FAssetEditorToolkit::SetPreviousWorldCentricToolkitHostForNewAssetEditor(TSharedRef<IToolkitHost> ToolkitHost)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134452)

Комментарий исходника

```
Static: Used internally to set the world-centric toolkit host for a newly-created standalone asset editing toolkit

@param ToolkitHost	The tool-kit to use if/when this toolkit is switched back to world-centric mode
```

<a id="sym-1142857"></a>

## FAssetEditorToolkit::RegisterDrawer

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 219 · prototype

```
void FAssetEditorToolkit::RegisterDrawer(struct FWidgetDrawerConfig && Drawer,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134508)

Комментарий исходника

```
Registers a drawer for the asset editor status bar
```

<a id="sym-1142858"></a>

## FAssetEditorToolkit::RestoreFromLayout

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 222 · prototype

```
void FAssetEditorToolkit::RestoreFromLayout(const TSharedRef<FTabManager::FLayout> & NewLayout)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134509)

Комментарий исходника

```
Applies the passed in layout (or the saved user-modified version if available).  Must be called after InitAssetEditor.
```

<a id="sym-1142859"></a>

## FAssetEditorToolkit::GetTabManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 225 · function

```
TSharedPtr<FTabManager> FAssetEditorToolkit::GetTabManager()
```

AST · строки 225–228

```
227 Возвращает TabManager
```

<a id="sym-1142860"></a>

## FAssetEditorToolkit::RegisterDefaultToolBar

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 231 · prototype

```
void FAssetEditorToolkit::RegisterDefaultToolBar()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134498)

Комментарий исходника

```
Registers default tool bar
```

<a id="sym-1142861"></a>

## FAssetEditorToolkit::GenerateToolbar

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 234 · prototype

```
void FAssetEditorToolkit::GenerateToolbar()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134505)

Комментарий исходника

```
Makes a default asset editing toolbar
```

<a id="sym-1142862"></a>

## FAssetEditorToolkit::RegenerateMenusAndToolbars

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 237 · prototype

```
void FAssetEditorToolkit::RegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134507)

Комментарий исходника

```
Regenerates the menubar and toolbar widgets
```

<a id="sym-1142863"></a>

## FAssetEditorToolkit::GetToolMenuToolbarName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 240 · prototype

```
FName FAssetEditorToolkit::GetToolMenuToolbarName(FName & OutParentName) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134497)

Комментарий исходника

```
Get name used by tool menu
```

<a id="sym-1142864"></a>

## FAssetEditorToolkit::InitToolMenuContext

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 241 · prototype

```
void FAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134500)

<a id="sym-1142865"></a>

## FAssetEditorToolkit::CreateMenuBar

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 243 · function

```
TSharedPtr<SWidget> FAssetEditorToolkit::CreateMenuBar(const TSharedPtr<FTabManager> & InTabManager,const FName InMenuName,FToolMenuContext & InToolMenuContext)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 243–243

```
243 Возвращает nullptr
```

<a id="sym-1142866"></a>

## FAssetEditorToolkit::GetToolMenuToolbarName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 244 · prototype

```
FName FAssetEditorToolkit::GetToolMenuToolbarName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134496)

<a id="sym-1142867"></a>

## FAssetEditorToolkit::GetToolMenuAppName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 245 · prototype

```
FName FAssetEditorToolkit::GetToolMenuAppName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134494)

<a id="sym-1142868"></a>

## FAssetEditorToolkit::GetToolMenuName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 246 · prototype

```
FName FAssetEditorToolkit::GetToolMenuName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134495)

<a id="sym-1142869"></a>

## FAssetEditorToolkit::PostRegenerateMenusAndToolbars

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 249 · function

```
void FAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1142870"></a>

## FAssetEditorToolkit::OnToolkitHostingStarted

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 252 · function

```
void FAssetEditorToolkit::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1142871"></a>

## FAssetEditorToolkit::OnToolkitHostingFinished

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 255 · function

```
void FAssetEditorToolkit::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1142872"></a>

## FAssetEditorToolkit::AddViewportOverlayWidget

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 260 · function

```
void FAssetEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1142873"></a>

## FAssetEditorToolkit::RemoveViewportOverlayWidget

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 263 · function

```
void FAssetEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1142874"></a>

## FAssetEditorToolkit::AddMenuExtender

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 266 · prototype

```
void FAssetEditorToolkit::AddMenuExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134512)

Комментарий исходника

```
Adds or removes extenders to the default menu or the toolbar menu this asset editor
```

<a id="sym-1142875"></a>

## FAssetEditorToolkit::RemoveMenuExtender

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 267 · prototype

```
void FAssetEditorToolkit::RemoveMenuExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134513)

<a id="sym-1142876"></a>

## FAssetEditorToolkit::AddToolbarExtender

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 268 · prototype

```
void FAssetEditorToolkit::AddToolbarExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134514)

<a id="sym-1142877"></a>

## FAssetEditorToolkit::RemoveToolbarExtender

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 269 · prototype

```
void FAssetEditorToolkit::RemoveToolbarExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134515)

<a id="sym-1142878"></a>

## FAssetEditorToolkit::GetSharedMenuExtensibilityManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 272 · prototype

```
TSharedPtr<FExtensibilityManager> FAssetEditorToolkit::GetSharedMenuExtensibilityManager()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134516)

Комментарий исходника

```
Returns the default extensibility managers, these are applied for all asset types
```

<a id="sym-1142879"></a>

## FAssetEditorToolkit::GetSharedToolBarExtensibilityManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 273 · prototype

```
TSharedPtr<FExtensibilityManager> FAssetEditorToolkit::GetSharedToolBarExtensibilityManager()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134517)

<a id="sym-1142880"></a>

## FAssetEditorToolkit::SetMenuOverlay

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 280 · prototype

```
void FAssetEditorToolkit::SetMenuOverlay(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134518)

Комментарий исходника

```
Allows the caller to set a menu overlay, displayed to the far right of the editor's menu bar

@param Widget The widget to use as the overlay
```

<a id="sym-1142881"></a>

## FAssetEditorToolkit::AddToolbarWidget

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 283 · prototype

```
void FAssetEditorToolkit::AddToolbarWidget(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134519)

Комментарий исходника

```
Adds or removes widgets from the default toolbar in this asset editor
```

<a id="sym-1142882"></a>

## FAssetEditorToolkit::RemoveAllToolbarWidgets

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 284 · prototype

```
void FAssetEditorToolkit::RemoveAllToolbarWidgets()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134520)

<a id="sym-1142883"></a>

## FAssetEditorToolkit::IsActuallyAnAsset

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 287 · prototype

```
bool FAssetEditorToolkit::IsActuallyAnAsset() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134510)

Комментарий исходника

```
True if this actually is editing an asset
```

<a id="sym-1142884"></a>

## FAssetEditorToolkit::GetStatusBarCreationOptions

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 290 · prototype

```
UE::Editor::Toolbars::ECreateStatusBarOptions FAssetEditorToolkit::GetStatusBarCreationOptions() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134511)

Комментарий исходника

```
Called by StandaloneAssetEditorToolkitHost to determine what sections of the StatusBar should be created.
```

<a id="sym-1142885"></a>

## FAssetEditorToolkit::GetLabelForObject

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 297 · prototype

```
FText FAssetEditorToolkit::GetLabelForObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134439)

Комментарий исходника

```
Gets the text to display in a toolkit titlebar for an object
@param	InObject	The object we want a description of
@return a formatted description of the object state (e.g. "MyObject*")
```

<a id="sym-1142886"></a>

## FAssetEditorToolkit::GetToolTipTextForObject

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 304 · prototype

```
FText FAssetEditorToolkit::GetToolTipTextForObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134440)

Комментарий исходника

```
Gets the text to display in a toolkit tooltip for an object
@param	InObject	The object we want a description of
@return a formatted description of the object
```

<a id="sym-1142887"></a>

## FAssetEditorToolkit::GetAssetEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 308 · prototype

```
class:FAssetEditorModeManager * FAssetEditorToolkit::GetAssetEditorModeManager() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134471)

Комментарий исходника

```
Get the asset editor mode manager we are using
```

<a id="sym-1142888"></a>

## FAssetEditorToolkit::SetAssetEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 312 · prototype

```
void FAssetEditorToolkit::SetAssetEditorModeManager(class FAssetEditorModeManager * InModeManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134472)

Комментарий исходника

```
Set the asset editor mode manager we are using
```

<a id="sym-1142889"></a>

## FAssetEditorToolkit::AddGraphEditorPinActionsToContextMenu

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 314 · function

```
void FAssetEditorToolkit::AddGraphEditorPinActionsToContextMenu(FToolMenuSection & InSection) const
```

Границы Ctags · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1142890"></a>

## FAssetEditorToolkit::OnViewportDragEnter

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 317 · function

```
void FAssetEditorToolkit::OnViewportDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-1142891"></a>

## FAssetEditorToolkit::OnViewportDragLeave

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 318 · function

```
void FAssetEditorToolkit::OnViewportDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1142892"></a>

## FAssetEditorToolkit::OnViewportDrop

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 319 · prototype

```
FReply FAssetEditorToolkit::OnViewportDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134473)

<a id="sym-1142893"></a>

## FAssetEditorToolkit::OnExtendTabContextMenu

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 327 · prototype

```
void FAssetEditorToolkit::OnExtendTabContextMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134474)

Комментарий исходника

```
Allows to extend dock tab context menu for an asset editor
```

<a id="sym-1142894"></a>

## FAssetEditorToolkit::OnCanBrowseAssetInContentBrowser

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 332 · prototype

```
bool FAssetEditorToolkit::OnCanBrowseAssetInContentBrowser() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134475)

Комментарий исходника

```
Are there any assets to browse to
```

<a id="sym-1142895"></a>

## FAssetEditorToolkit::OnBrowseAssetInContentBrowser

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 337 · prototype

```
void FAssetEditorToolkit::OnBrowseAssetInContentBrowser()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134476)

Комментарий исходника

```
Browse to assets in content browser
```

<a id="sym-1142896"></a>

## FAssetEditorToolkit::PostInitAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 343 · function

```
void FAssetEditorToolkit::PostInitAssetEditor()
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-1142897"></a>

## FAssetEditorToolkit::HasEditingObject

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 346 · function

```
bool FAssetEditorToolkit::HasEditingObject() const
```

AST · строки 346–346

```
346 Возвращает !EditingObjects.IsEmpty()
```

<a id="sym-1142898"></a>

## FAssetEditorToolkit::GetEditingObject

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 349 · prototype

```
UObject * FAssetEditorToolkit::GetEditingObject() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134453)

Комментарий исходника

```
Returns the single object currently being edited. Asserts if currently editing no object or multiple objects
```

<a id="sym-1142899"></a>

## FAssetEditorToolkit::GetEditingObjects

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 352 · prototype

```
const TArray<UObject * > & FAssetEditorToolkit::GetEditingObjects() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134454)

Комментарий исходника

```
Returns an array of all the objects currently being edited. Asserts if editing no objects
```

<a id="sym-1142900"></a>

## FAssetEditorToolkit::GetEditingObjectPtrs

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 353 · prototype

```
TArray<TObjectPtr<UObject>> & FAssetEditorToolkit::GetEditingObjectPtrs()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134455)

<a id="sym-1142901"></a>

## FAssetEditorToolkit::GenerateCommonActionsToolbar

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 356 · prototype

```
UToolMenu * FAssetEditorToolkit::GenerateCommonActionsToolbar(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134501)

Комментарий исходника

```
Generate the toolbar for common asset actions like Save
```

<a id="sym-1142902"></a>

## FAssetEditorToolkit::GenerateReadOnlyToolbar

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 359 · prototype

```
UToolMenu * FAssetEditorToolkit::GenerateReadOnlyToolbar(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134503)

Комментарий исходника

```
Generate the toolbar for read only mode specific content
```

<a id="sym-1142903"></a>

## FAssetEditorToolkit::GetSaveableObjects

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 362 · prototype

```
void FAssetEditorToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134456)

Комментарий исходника

```
Get the collection of edited objects that can be saved.
```

<a id="sym-1142904"></a>

## FAssetEditorToolkit::AddEditingObject

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 365 · prototype

```
void FAssetEditorToolkit::AddEditingObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134457)

Комментарий исходника

```
Adds an item to the Editing Objects list
```

<a id="sym-1142905"></a>

## FAssetEditorToolkit::RemoveEditingObject

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 368 · prototype

```
void FAssetEditorToolkit::RemoveEditingObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134458)

Комментарий исходника

```
Removes an item from the Editing Objects list
```

<a id="sym-1142906"></a>

## FAssetEditorToolkit::CanSaveAsset

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 371 · function

```
bool FAssetEditorToolkit::CanSaveAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 371–371

```
371 Возвращает true
```

<a id="sym-1142907"></a>

## FAssetEditorToolkit::CanSaveAsset_Internal

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 374 · prototype

```
bool FAssetEditorToolkit::CanSaveAsset_Internal() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134459)

Комментарий исходника

```
Internal function to check if the asset can be saved that calls CanSaveAsset
```

<a id="sym-1142908"></a>

## FAssetEditorToolkit::IsSaveAssetVisible

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 377 · prototype

```
bool FAssetEditorToolkit::IsSaveAssetVisible() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134460)

Комментарий исходника

```
Called to test if "Save" should be visible for this asset
```

<a id="sym-1142909"></a>

## FAssetEditorToolkit::SaveAsset_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 380 · prototype

```
void FAssetEditorToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134461)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-1142910"></a>

## FAssetEditorToolkit::OnAssetsSaved

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 383 · function

```
void FAssetEditorToolkit::OnAssetsSaved(const TArray<UObject * > & SavedObjects)
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-1142911"></a>

## FAssetEditorToolkit::CanSaveAssetAs

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 386 · function

```
bool FAssetEditorToolkit::CanSaveAssetAs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 386–386

```
386 Возвращает true
```

<a id="sym-1142912"></a>

## FAssetEditorToolkit::CanSaveAssetAs_Internal

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 389 · prototype

```
bool FAssetEditorToolkit::CanSaveAssetAs_Internal() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134462)

Комментарий исходника

```
Internal function to check if the asset can be saved that calls CanSaveAssetAs
```

<a id="sym-1142913"></a>

## FAssetEditorToolkit::IsSaveAssetAsVisible

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 392 · prototype

```
bool FAssetEditorToolkit::IsSaveAssetAsVisible() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134463)

Комментарий исходника

```
Called to test if "Save As" should be visible for this asset
```

<a id="sym-1142914"></a>

## FAssetEditorToolkit::SaveAssetAs_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 395 · prototype

```
void FAssetEditorToolkit::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134464)

Комментарий исходника

```
Called when "Save As" is clicked for this asset
```

<a id="sym-1142915"></a>

## FAssetEditorToolkit::ShouldReopenEditorForSavedAsset

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 398 · function

```
bool FAssetEditorToolkit::ShouldReopenEditorForSavedAsset(const UObject * Asset) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 398–398

```
398 Возвращает true
```

<a id="sym-1142916"></a>

## FAssetEditorToolkit::OnAssetsSavedAs

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 401 · function

```
void FAssetEditorToolkit::OnAssetsSavedAs(const TArray<UObject * > & SavedObjects)
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1142917"></a>

## FAssetEditorToolkit::CanFindInContentBrowser

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 404 · function

```
bool FAssetEditorToolkit::CanFindInContentBrowser() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–404

```
404 Возвращает true
```

<a id="sym-1142918"></a>

## FAssetEditorToolkit::GetVisibilityWhileAssetCompiling

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 407 · prototype

```
EVisibility FAssetEditorToolkit::GetVisibilityWhileAssetCompiling() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134480)

Комментарий исходника

```
Called to get the desired visibility when the asset is compiling
```

<a id="sym-1142919"></a>

## FAssetEditorToolkit::IsFindInContentBrowserButtonVisible

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 410 · function

```
bool FAssetEditorToolkit::IsFindInContentBrowserButtonVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 410–410

```
410 Возвращает true
```

<a id="sym-1142920"></a>

## FAssetEditorToolkit::FindInContentBrowser_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 413 · prototype

```
void FAssetEditorToolkit::FindInContentBrowser_Execute()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134481)

Комментарий исходника

```
Called when "Find in Content Browser" is clicked for this asset
```

<a id="sym-1142921"></a>

## FAssetEditorToolkit::BrowseDocumentation_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 416 · prototype

```
void FAssetEditorToolkit::BrowseDocumentation_Execute() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134482)

Комментарий исходника

```
Called when "Browse Documentation" is clicked for this asset
```

<a id="sym-1142922"></a>

## FAssetEditorToolkit::GetDocumentationLink

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 419 · prototype

```
FString FAssetEditorToolkit::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134483)

Комментарий исходника

```
@return the documentation location for this editor
```

<a id="sym-1142923"></a>

## FAssetEditorToolkit::CanReimport

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 422 · prototype

```
bool FAssetEditorToolkit::CanReimport() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134484)

Комментарий исходника

```
Called to check to see if there's an asset capable of being reimported
```

<a id="sym-1142924"></a>

## FAssetEditorToolkit::CanReimport_Internal

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 424 · prototype

```
bool FAssetEditorToolkit::CanReimport_Internal() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134485)

Комментарий исходника

```
Internal function to check if the asset can be reimported that calls CanReimport
```

<a id="sym-1142925"></a>

## FAssetEditorToolkit::CanReimport

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 425 · prototype

```
bool FAssetEditorToolkit::CanReimport(UObject * EditingObject) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134486)

<a id="sym-1142926"></a>

## FAssetEditorToolkit::Reimport_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 428 · prototype

```
void FAssetEditorToolkit::Reimport_Execute()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134487)

Комментарий исходника

```
Called when "Reimport" is clicked for this asset
```

<a id="sym-1142927"></a>

## FAssetEditorToolkit::Reimport_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 429 · prototype

```
void FAssetEditorToolkit::Reimport_Execute(UObject * EditingObject)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134488)

<a id="sym-1142928"></a>

## FAssetEditorToolkit::ShouldPromptForNewFilesOnReload

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 432 · prototype

```
bool FAssetEditorToolkit::ShouldPromptForNewFilesOnReload(const UObject & object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134489)

Комментарий исходника

```
Called to determine if the user should be prompted for a new file if one is missing during an asset reload
```

<a id="sym-1142929"></a>

## FAssetEditorToolkit::OnRequestClose

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 436 · function

```
bool FAssetEditorToolkit::OnRequestClose()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 436–436

```
436 Возвращает true
```

<a id="sym-1142930"></a>

## FAssetEditorToolkit::OnRequestClose

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 439 · prototype

```
bool FAssetEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134445)

Комментарий исходника

```
Called when this toolkit is requested to close. Returns false if closing should be prevented.
```

<a id="sym-1142931"></a>

## FAssetEditorToolkit::OnClose

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 442 · function

```
void FAssetEditorToolkit::OnClose()
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1142932"></a>

## FAssetEditorToolkit::SwitchToStandaloneEditor_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 448 · prototype

```
void FAssetEditorToolkit::SwitchToStandaloneEditor_Execute(TWeakPtr<FAssetEditorToolkit> ThisToolkitWeakRef)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134478)

Комментарий исходника

```
Static: Called when "Switch to Standalone Editor" is clicked for the asset editor

@param ThisToolkitWeakRef	The toolkit that we want to restart in standalone mode
```

<a id="sym-1142933"></a>

## FAssetEditorToolkit::SwitchToWorldCentricEditor_Execute

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 455 · prototype

```
void FAssetEditorToolkit::SwitchToWorldCentricEditor_Execute(TWeakPtr<FAssetEditorToolkit> ThisToolkitWeakRef)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134479)

Комментарий исходника

```
Static: Called when "Switch to World-Centric Editor" is clicked for the asset editor

@param	ThisToolkitWeakRef			The toolkit that we want to restart in world-centric mode
```

<a id="sym-1142934"></a>

## FAssetEditorToolkit::GetDefaultTabIcon

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 458 · prototype

```
const FSlateBrush * FAssetEditorToolkit::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134465)

Комментарий исходника

```
@return a pointer to the brush to use for the tab icon
```

<a id="sym-1142935"></a>

## FAssetEditorToolkit::GetDefaultTabColor

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 461 · prototype

```
FLinearColor FAssetEditorToolkit::GetDefaultTabColor() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134466)

Комментарий исходника

```
@return the color to use for the tab color
```

<a id="sym-1142936"></a>

## FAssetEditorToolkit::CreateEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 463 · prototype

```
void FAssetEditorToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134467)

<a id="sym-1142937"></a>

## FAssetEditorToolkit::SetupReadOnlyMenuProfiles

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 466 · function

```
void FAssetEditorToolkit::SetupReadOnlyMenuProfiles(FReadOnlyAssetEditorCustomization & OutReadOnlyCustomization)
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-1142938"></a>

## FAssetEditorToolkit::GetReadOnlyMenuProfileName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 469 · function

```
FName FAssetEditorToolkit::GetReadOnlyMenuProfileName()
```

AST · строки 469–469

```
469 Возвращает ReadOnlyMenuProfileName
```

<a id="sym-1142939"></a>

## FAssetEditorToolkit::MapToolkitCommands

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 472 · prototype

```
void FAssetEditorToolkit::MapToolkitCommands()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134468)

Комментарий исходника

```
Can be overriden to prevent registering the default commands.
```

<a id="sym-1142940"></a>

## FAssetEditorToolkit::RestoreFromLayout

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 480 · prototype

```
void FAssetEditorToolkit::RestoreFromLayout(const TSharedRef<FTabManager::FLayout> & NewLayout,bool bLoadUserLayout)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134469)

Комментарий исходника

```
Applies the passed in layout.
@param NewLayout The layout to restore.
@param bLoadUserLayout Whether to attempt loading the saved user-modified version.
@note Must be called after InitAssetEditor.
```

<a id="sym-1142941"></a>

## FAssetEditorToolkit::GetOverrideTabId

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 486 · function

```
FName FAssetEditorToolkit::GetOverrideTabId() const
```

AST · строки 486–486

```
486 Возвращает NAME_None
```

<a id="sym-1142942"></a>

## FAssetEditorToolkit::OnBuildViewportInteractions

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 489 · prototype

```
UE_EXPERIMENTAL (5.8,"Viewport Interactions are Experimental")void FAssetEditorToolkit::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1142943"></a>

## FAssetEditorToolkit::PostBuildViewportInteractions

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 492 · function

```
UE_EXPERIMENTAL (5.8,"Viewport Interactions are Experimental")void FAssetEditorToolkit::PostBuildViewportInteractions(const UViewportInteractionsBehaviorSource * Source)
```

Границы Ctags · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-1142944"></a>

## FAssetEditorToolkit::HandleTabManagerPersistLayout

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 496 · function

```
void FAssetEditorToolkit::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

Передаёт управление FLayoutSaveRestore::SaveToConfig с аргументами GEditorLayoutIni, LayoutToSave. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-1142945"></a>

## FAssetEditorToolkit::InitializeReadOnlyMenuProfiles

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 502 · prototype

```
void FAssetEditorToolkit::InitializeReadOnlyMenuProfiles()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134499)

Комментарий исходника

```
Initialize the base level customizations for read only mode and register the profile
```

<a id="sym-1142946"></a>

## FAssetEditorToolkit::FGCEditingObjects::FGCEditingObjects

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 513 · function

```
FAssetEditorToolkit::FGCEditingObjects::FGCEditingObjects(FAssetEditorToolkit & InOwnerToolkit)
```

AST · строки 513–513

```
513 Инициализирует — : OwnerToolkit(InOwnerToolkit)
513 Пустое тело функции.
```

<a id="sym-1142947"></a>

## FAssetEditorToolkit::FGCEditingObjects::AddReferencedObjects

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 516 · prototype

```
void FAssetEditorToolkit::FGCEditingObjects::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134521)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1142948"></a>

## FAssetEditorToolkit::FGCEditingObjects::GetReferencerName

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkit.h, строка 517 · prototype

```
FString FAssetEditorToolkit::FGCEditingObjects::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134523)

<a id="sym-1142949"></a>

## UAssetEditorToolkitMenuContext::GetEditingObjects

Source/Editor/UnrealEd/Public/Toolkits/AssetEditorToolkitMenuContext.h, строка 20 · prototype

```
TArray<UObject * > UAssetEditorToolkitMenuContext::GetEditingObjects() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134526)

<a id="sym-1142950"></a>

## FBaseToolkit::FBaseToolkit

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 33 · prototype

```
FBaseToolkit::FBaseToolkit()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134527)

Комментарий исходника

```
FBaseToolkit constructor
```

<a id="sym-1142951"></a>

## FBaseToolkit::~FBaseToolkit

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 36 · prototype

```
FBaseToolkit::~FBaseToolkit()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134528)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1142952"></a>

## FBaseToolkit::GetToolkitContextFName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 42 · prototype

```
FName FBaseToolkit::GetToolkitContextFName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134532)

<a id="sym-1142953"></a>

## FBaseToolkit::GetTabSuffix

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 43 · function

```
FText FBaseToolkit::GetTabSuffix() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FText::GetEmpty()
```

<a id="sym-1142954"></a>

## FBaseToolkit::ProcessCommandBindings

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 44 · prototype

```
bool FBaseToolkit::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134533)

<a id="sym-1142955"></a>

## FBaseToolkit::IsHosted

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 45 · prototype

```
bool FBaseToolkit::IsHosted() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134530)

<a id="sym-1142956"></a>

## FBaseToolkit::GetToolkitHost

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 46 · prototype

```
const TSharedRef<IToolkitHost> FBaseToolkit::GetToolkitHost() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134531)

<a id="sym-1142957"></a>

## FBaseToolkit::BringToolkitToFront

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 47 · prototype

```
void FBaseToolkit::BringToolkitToFront()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134537)

<a id="sym-1142958"></a>

## FBaseToolkit::GetInlineContent

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 48 · prototype

```
TSharedPtr<SWidget> FBaseToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134538)

<a id="sym-1142959"></a>

## FBaseToolkit::IsBlueprintEditor

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 49 · prototype

```
bool FBaseToolkit::IsBlueprintEditor() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134539)

<a id="sym-1142960"></a>

## FBaseToolkit::GetWorkspaceMenuCategory

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 50 · function

```
TSharedRef<FWorkspaceItem> FBaseToolkit::GetWorkspaceMenuCategory() const
```

Возвращает результат WorkspaceMenuCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает WorkspaceMenuCategory.ToSharedRef()
```

<a id="sym-1142961"></a>

## FBaseToolkit::GetEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 52 · prototype

```
FEditorModeTools & FBaseToolkit::GetEditorModeManager() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1142962"></a>

## FBaseToolkit::IsWorldCentricAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 57 · prototype

```
bool FBaseToolkit::IsWorldCentricAssetEditor() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134529)

Комментарий исходника

```
@return	Returns true if this is a world-centric asset editor.  That is, the user is editing the asset inline in a Level Editor app.
```

<a id="sym-1142963"></a>

## FBaseToolkit::GetToolkitCommands

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 60 · function

```
const TSharedRef<FUICommandList> FBaseToolkit::GetToolkitCommands() const
```

AST · строки 60–63

```
62 Возвращает ToolkitCommands
```

<a id="sym-1142964"></a>

## FBaseToolkit::GetTabPrefix

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 69 · prototype

```
FString FBaseToolkit::GetTabPrefix() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134534)

Комментарий исходника

```
@return Returns the prefix string to use for tabs created for this toolkit.  In world-centric mode, tabs get a
name prefix to make them distinguishable from other tabs
```

<a id="sym-1142965"></a>

## FBaseToolkit::GetTabColorScale

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 73 · prototype

```
FLinearColor FBaseToolkit::GetTabColorScale() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134535)

Комментарий исходника

```
@return Returns the color to use for tabs created for this toolkit.  In world-centric mode, tabs may be colored to
make them more easy to distinguish compared to other tabs.
```

<a id="sym-1142966"></a>

## FBaseToolkit::CreateEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 76 · prototype

```
void FBaseToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134536)

Комментарий исходника

```
Creates the Editor mode manager for your class. Default is to create none, for legacy reasons.
```

<a id="sym-1142967"></a>

## FModeToolkit::Init

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 105 · prototype

```
void FModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134540)

Комментарий исходника

```
Initializes the mode toolkit
```

<a id="sym-1142968"></a>

## FModeToolkit::Init

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 106 · prototype

```
void FModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134541)

<a id="sym-1142969"></a>

## FModeToolkit::~FModeToolkit

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 107 · prototype

```
FModeToolkit::~FModeToolkit()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134542)

<a id="sym-1142970"></a>

## FModeToolkit::SetModeUILayer

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 110 · prototype

```
void FModeToolkit::SetModeUILayer(const TSharedPtr<FAssetEditorModeUILayer> InLayer)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134543)

<a id="sym-1142971"></a>

## FModeToolkit::RegisterTabSpawners

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 114 · prototype

```
void FModeToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134544)

<a id="sym-1142972"></a>

## FModeToolkit::UnregisterTabSpawners

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 115 · prototype

```
void FModeToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134545)

<a id="sym-1142973"></a>

## FModeToolkit::GetToolkitFName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 118 · prototype

```
FName FModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134546)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1142974"></a>

## FModeToolkit::GetBaseToolkitName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 119 · prototype

```
FText FModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134547)

<a id="sym-1142975"></a>

## FModeToolkit::GetToolkitName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 120 · function

```
FText FModeToolkit::GetToolkitName() const
```

Возвращает результат GetBaseToolkitName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает GetBaseToolkitName()
```

<a id="sym-1142976"></a>

## FModeToolkit::GetToolkitToolTipText

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 121 · function

```
FText FModeToolkit::GetToolkitToolTipText() const
```

Возвращает результат GetBaseToolkitName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает GetBaseToolkitName()
```

<a id="sym-1142977"></a>

## FModeToolkit::GetWorldCentricTabPrefix

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 122 · prototype

```
FString FModeToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134548)

<a id="sym-1142978"></a>

## FModeToolkit::IsAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 123 · prototype

```
bool FModeToolkit::IsAssetEditor() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134549)

<a id="sym-1142979"></a>

## FModeToolkit::GetObjectsCurrentlyBeingEdited

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 124 · prototype

```
const TArray<UObject * > * FModeToolkit::GetObjectsCurrentlyBeingEdited() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134550)

<a id="sym-1142980"></a>

## FModeToolkit::GetWorldCentricTabColorScale

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 125 · prototype

```
FLinearColor FModeToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134551)

<a id="sym-1142981"></a>

## FModeToolkit::GetEditorModeManager

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 126 · prototype

```
FEditorModeTools & FModeToolkit::GetEditorModeManager() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134557)

<a id="sym-1142982"></a>

## FModeToolkit::GetScriptableEditorMode

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 128 · prototype

```
TWeakObjectPtr<UEdMode> FModeToolkit::GetScriptableEditorMode() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134558)

<a id="sym-1142983"></a>

## FModeToolkit::GetInlineContent

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 129 · prototype

```
TSharedPtr<SWidget> FModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134559)

<a id="sym-1142984"></a>

## FModeToolkit::GetEditorMode

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 130 · prototype

```
FEdMode * FModeToolkit::GetEditorMode() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134554)

<a id="sym-1142985"></a>

## FModeToolkit::GetEditorModeDisplayName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 131 · prototype

```
FText FModeToolkit::GetEditorModeDisplayName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134555)

<a id="sym-1142986"></a>

## FModeToolkit::GetEditorModeIcon

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 132 · prototype

```
FSlateIcon FModeToolkit::GetEditorModeIcon() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134556)

<a id="sym-1142987"></a>

## FModeToolkit::GetToolPaletteNames

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 134 · function

```
void FModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1142988"></a>

## FModeToolkit::GetToolPaletteDisplayName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 140 · function

```
FText FModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает FText()
```

<a id="sym-1142989"></a>

## FModeToolkit::HasExclusiveToolPalettes

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 143 · function

```
bool FModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–143

```
143 Возвращает true
```

<a id="sym-1142990"></a>

## FModeToolkit::HasIntegratedToolPalettes

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 146 · function

```
bool FModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–146

```
146 Возвращает true
```

<a id="sym-1142991"></a>

## FModeToolkit::BuildToolPalette

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 152 · prototype

```
void FModeToolkit::BuildToolPalette(FName Palette,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134560)

Комментарий исходника

```
@param PaletteIndex      The index of the ToolPalette to build
@param ToolbarBuilder    The builder to use for given PaletteIndex
```

<a id="sym-1142992"></a>

## FModeToolkit::GetActiveToolDisplayName

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 154 · function

```
FText FModeToolkit::GetActiveToolDisplayName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает FText()
```

<a id="sym-1142993"></a>

## FModeToolkit::GetActiveToolMessage

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 155 · function

```
FText FModeToolkit::GetActiveToolMessage() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает FText()
```

<a id="sym-1142994"></a>

## FModeToolkit::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 157 · prototype

```
FModeToolkit::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPaletteChanged,FName)
```

Явное объявление · строки 157–157

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPaletteChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1142995"></a>

## FModeToolkit::OnPaletteChanged

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 158 · function

```
FOnPaletteChanged & FModeToolkit::OnPaletteChanged()
```

Границы Ctags · строки 158–158

```
158 Возвращает OnPaletteChangedDelegate
```

<a id="sym-1142996"></a>

## FModeToolkit::OnToolPaletteChanged

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 160 · function

```
void FModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

Границы Ctags · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1142997"></a>

## FModeToolkit::SetCurrentPalette

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 161 · prototype

```
void FModeToolkit::SetCurrentPalette(FName InName)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134562)

<a id="sym-1142998"></a>

## FModeToolkit::GetCurrentPalette

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 162 · prototype

```
FName FModeToolkit::GetCurrentPalette() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134561)

<a id="sym-1142999"></a>

## FModeToolkit::SetModeSettingsObject

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 163 · prototype

```
void FModeToolkit::SetModeSettingsObject(UObject * InSettingsObject)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134563)

<a id="sym-1143000"></a>

## FModeToolkit::InvokeUI

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 164 · prototype

```
void FModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134564)

