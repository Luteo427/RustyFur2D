# Записи 1259001–1260000

[По модулям](README.md) · [Предыдущий том](symbols-1259.md) · [Следующий том](symbols-1261.md)

<a id="sym-1259001"></a>

## TSoftObjectPtr::GetUniqueID

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 598 · function

```
UE_FORCEINLINE_HINT const FSoftObjectPath & TSoftObjectPtr::GetUniqueID() const
```

Возвращает результат SoftObjectPtr.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 598–601

```
600 Возвращает SoftObjectPtr.GetUniqueID()
```

<a id="sym-1259002"></a>

## TSoftObjectPtr::ToSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 604 · function

```
UE_FORCEINLINE_HINT const FSoftObjectPath & TSoftObjectPtr::ToSoftObjectPath() const
```

Возвращает результат SoftObjectPtr.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 604–607

```
606 Возвращает SoftObjectPtr.GetUniqueID()
```

<a id="sym-1259003"></a>

## TSoftObjectPtr::ToString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 610 · function

```
UE_FORCEINLINE_HINT FString TSoftObjectPtr::ToString() const
```

AST · строки 610–613

```
612 Возвращает ToSoftObjectPath().ToString()
```

<a id="sym-1259004"></a>

## TSoftObjectPtr::GetLongPackageName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 616 · function

```
UE_FORCEINLINE_HINT FString TSoftObjectPtr::GetLongPackageName() const
```

AST · строки 616–619

```
618 Возвращает ToSoftObjectPath().GetLongPackageName()
```

<a id="sym-1259005"></a>

## TSoftObjectPtr::GetLongPackageFName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 622 · function

```
UE_FORCEINLINE_HINT FName TSoftObjectPtr::GetLongPackageFName() const
```

AST · строки 622–625

```
624 Возвращает ToSoftObjectPath().GetLongPackageFName()
```

<a id="sym-1259006"></a>

## TSoftObjectPtr::GetAssetName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 628 · function

```
UE_FORCEINLINE_HINT FString TSoftObjectPtr::GetAssetName() const
```

AST · строки 628–631

```
630 Возвращает ToSoftObjectPath().GetAssetName()
```

<a id="sym-1259007"></a>

## TSoftObjectPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 634 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 634–637

```
636 Возвращает IsValid()
```

<a id="sym-1259008"></a>

## TSoftObjectPtr::GetPtrTypeHash

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 640 · function

```
UE_FORCEINLINE_HINT uint32 TSoftObjectPtr::GetPtrTypeHash() const
```

AST · строки 640–643

```
642 Возвращает GetTypeHash(static_cast<const TPersistentObjectPtr<FSoftObjectPath>&>(SoftObjectPtr))
```

<a id="sym-1259009"></a>

## TSoftObjectPtr::Serialize

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 645 · function

```
UE_FORCEINLINE_HINT void TSoftObjectPtr::Serialize(FArchive & Ar)
```

AST · строки 645–648

```
647 Операция — Ar << SoftObjectPtr
```

<a id="sym-1259010"></a>

## TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 655 · prototype

```
TSoftObjectPtr(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1259011"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 663 · function

```
UE_FORCEINLINE_HINT bool operator ==(LhsType * Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

Результат определяет оператор == для левого операнда Rhs и правого операнда Lhs.

AST · строки 663–666

```
665 Возвращает Rhs == Lhs
```

<a id="sym-1259012"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 673 · function

```
operator ==(LhsType * Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

Результат определяет оператор == для левого операнда Rhs и правого операнда Lhs.

AST · строки 673–676

```
675 Возвращает Rhs == Lhs
```

<a id="sym-1259013"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 678 · function

```
UE_FORCEINLINE_HINT bool operator ==(TYPE_OF_NULLPTR Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

Результат определяет оператор == для левого операнда Rhs и правого операнда Lhs.

AST · строки 678–681

```
680 Возвращает Rhs == Lhs
```

<a id="sym-1259014"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 687 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TSoftObjectPtr<LhsType> & Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

AST · строки 687–690

```
689 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259015"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 697 · function

```
operator !=(const TSoftObjectPtr<LhsType> & Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

AST · строки 697–700

```
699 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259016"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 706 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TSoftObjectPtr<LhsType> & Lhs,RhsType * Rhs)
```

AST · строки 706–709

```
708 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259017"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 716 · function

```
operator !=(const TSoftObjectPtr<LhsType> & Lhs,RhsType * Rhs)
```

AST · строки 716–719

```
718 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259018"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 721 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TSoftObjectPtr<LhsType> & Lhs,TYPE_OF_NULLPTR Rhs)
```

AST · строки 721–724

```
723 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259019"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 730 · function

```
UE_FORCEINLINE_HINT bool operator !=(LhsType * Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

AST · строки 730–733

```
732 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259020"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 740 · function

```
operator !=(LhsType * Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

AST · строки 740–743

```
742 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259021"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 745 · function

```
UE_FORCEINLINE_HINT bool operator !=(TYPE_OF_NULLPTR Lhs,const TSoftObjectPtr<RhsType> & Rhs)
```

AST · строки 745–748

```
747 Возвращает !(Lhs == Rhs)
```

<a id="sym-1259022"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 753 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TSoftObjectPtr<T> & Ptr)
```

Возвращает результат Ptr.GetPtrTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает Ptr.GetPtrTypeHash()
```

<a id="sym-1259023"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 759 · function

```
FArchive & operator <<(FArchive & Ar,TSoftObjectPtr<T> & Ptr)
```

Границы Ctags · строки 759–763

```
761 Вызывает Ptr.Serialize(Ar)
762 Возвращает Ar
```

<a id="sym-1259024"></a>

## MakeSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 778 · function

```
TSoftObjectPtr<T> MakeSoftObjectPtr(T * Object)
```

AST · строки 778–782

```
780 Операция — static_assert(std::is_base_of_v<UObject, T>, "Type must derive from UObject");
781 Возвращает TSoftObjectPtr<T>(Object)
```

<a id="sym-1259025"></a>

## MakeSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 785 · function

```
TSoftObjectPtr<T> MakeSoftObjectPtr(TObjectPtr<T> Object)
```

AST · строки 785–789

```
787 Операция — static_assert(std::is_base_of_v<UObject, T>, "Type must derive from UObject");
788 Возвращает TSoftObjectPtr<T>(ToRawPtr(Object))
```

<a id="sym-1259026"></a>

## TSoftClassPtr::TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 803 · prototype

```
UE_FORCEINLINE_HINT TSoftClassPtr::TSoftClassPtr()
```

Явное объявление · строки 803–803

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259027"></a>

## TSoftClassPtr::TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 804 · prototype

```
UE_FORCEINLINE_HINT TSoftClassPtr::TSoftClassPtr(const TSoftClassPtr & Other)
```

Явное объявление · строки 804–804

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259028"></a>

## TSoftClassPtr::TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 805 · prototype

```
UE_FORCEINLINE_HINT TSoftClassPtr::TSoftClassPtr(TSoftClassPtr && Other)
```

Явное объявление · строки 805–805

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259029"></a>

## TSoftClassPtr::~TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 806 · prototype

```
UE_FORCEINLINE_HINT TSoftClassPtr::~TSoftClassPtr()
```

Явное объявление · строки 806–806

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259030"></a>

## TSoftClassPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 807 · prototype

```
UE_FORCEINLINE_HINT TSoftClassPtr & TSoftClassPtr::operator =(const TSoftClassPtr & Other)
```

Явное объявление · строки 807–807

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1259031"></a>

## TSoftClassPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 808 · prototype

```
UE_FORCEINLINE_HINT TSoftClassPtr & TSoftClassPtr::operator =(TSoftClassPtr && Other)
```

Явное объявление · строки 808–808

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1259032"></a>

## TSoftClassPtr::TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 815 · function

```
UE_FORCEINLINE_HINT TSoftClassPtr::TSoftClassPtr(const TSoftClassPtr<TClassA> & Other)
```

Границы Ctags · строки 815–818

```
817 Пустое тело функции.
```

<a id="sym-1259033"></a>

## TSoftClassPtr::TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 821 · function

```
UE_FORCEINLINE_HINT TSoftClassPtr::TSoftClassPtr(const UClass * From)
```

Границы Ctags · строки 821–824

```
823 Пустое тело функции.
```

<a id="sym-1259034"></a>

## TSoftClassPtr::TSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 827 · function

```
UE_FORCEINLINE_HINT TSoftClassPtr::TSoftClassPtr(const FSoftObjectPath & ObjectPath)
```

AST · строки 827–830

```
828 Инициализирует — : SoftObjectPtr(ObjectPath)
829 Пустое тело функции.
```

<a id="sym-1259035"></a>

## TSoftClassPtr::Reset

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 833 · function

```
UE_FORCEINLINE_HINT void TSoftClassPtr::Reset()
```

Передаёт управление SoftObjectPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает SoftObjectPtr.Reset()
```

<a id="sym-1259036"></a>

## TSoftClassPtr::ResetWeakPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 839 · function

```
UE_FORCEINLINE_HINT void TSoftClassPtr::ResetWeakPtr()
```

Передаёт управление SoftObjectPtr.ResetWeakPtr без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает SoftObjectPtr.ResetWeakPtr()
```

<a id="sym-1259037"></a>

## TSoftClassPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 845 · function

```
UE_FORCEINLINE_HINT void TSoftClassPtr::operator =(const UClass * From)
```

Выполняет присваивание SoftObjectPtr из From. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 845–848

```
847 Записывает в SoftObjectPtr значение From
```

<a id="sym-1259038"></a>

## TSoftClassPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 851 · function

```
UE_FORCEINLINE_HINT void TSoftClassPtr::operator =(const FSoftObjectPath & ObjectPath)
```

Выполняет присваивание SoftObjectPtr из ObjectPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 851–854

```
853 Записывает в SoftObjectPtr значение ObjectPath
```

<a id="sym-1259039"></a>

## TSoftClassPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 861 · function

```
TSoftClassPtr & TSoftClassPtr::operator =(const TWeakObjectPtr<TClassA> & Other)
```

Границы Ctags · строки 861–865

```
863 Записывает в SoftObjectPtr значение Other
864 Возвращает *this
```

<a id="sym-1259040"></a>

## TSoftClassPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 872 · function

```
TSoftClassPtr & TSoftClassPtr::operator =(const TSoftObjectPtr<TClassA> & Other)
```

Границы Ctags · строки 872–876

```
874 Записывает в SoftObjectPtr значение Other.SoftObjectPtr
875 Возвращает *this
```

<a id="sym-1259041"></a>

## TSoftClassPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 884 · function

```
UE_FORCEINLINE_HINT bool TSoftClassPtr::operator ==(const TSoftClassPtr & Other) const
```

Результат определяет оператор == для левого операнда SoftObjectPtr и правого операнда Other.SoftObjectPtr.

AST · строки 884–887

```
886 Возвращает SoftObjectPtr == Other.SoftObjectPtr
```

<a id="sym-1259042"></a>

## TSoftClassPtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 895 · function

```
UE_FORCEINLINE_HINT bool TSoftClassPtr::operator !=(const TSoftClassPtr & Other) const
```

Результат определяет оператор != для левого операнда SoftObjectPtr и правого операнда Other.SoftObjectPtr.

AST · строки 895–898

```
897 Возвращает SoftObjectPtr != Other.SoftObjectPtr
```

<a id="sym-1259043"></a>

## TSoftClassPtr::Get

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 906 · function

```
UClass * TSoftClassPtr::Get() const
```

AST · строки 906–914

```
908 Объявляет — UClass* Class = dynamic_cast<UClass*>(SoftObjectPtr.Get());
909 Если (!Class || !Class->IsChildOf(TClass::StaticClass()))
911   Возвращает nullptr
913 Возвращает Class
```

<a id="sym-1259044"></a>

## TSoftClassPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 917 · function

```
UE_FORCEINLINE_HINT UClass & TSoftClassPtr::operator *() const
```

Границы Ctags · строки 917–920

```
919 Возвращает *Get()
```

<a id="sym-1259045"></a>

## TSoftClassPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 923 · function

```
UE_FORCEINLINE_HINT UClass * TSoftClassPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–926

```
925 Возвращает Get()
```

<a id="sym-1259046"></a>

## TSoftClassPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 933 · function

```
UE_FORCEINLINE_HINT bool TSoftClassPtr::IsValid() const
```

AST · строки 933–937

```
936 Возвращает Get() != nullptr
```

<a id="sym-1259047"></a>

## TSoftClassPtr::IsPending

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 944 · function

```
UE_FORCEINLINE_HINT bool TSoftClassPtr::IsPending() const
```

Возвращает результат SoftObjectPtr.IsPending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–947

```
946 Возвращает SoftObjectPtr.IsPending()
```

<a id="sym-1259048"></a>

## TSoftClassPtr::IsNull

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 954 · function

```
UE_FORCEINLINE_HINT bool TSoftClassPtr::IsNull() const
```

Возвращает результат SoftObjectPtr.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–957

```
956 Возвращает SoftObjectPtr.IsNull()
```

<a id="sym-1259049"></a>

## TSoftClassPtr::GetUniqueID

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 960 · function

```
UE_FORCEINLINE_HINT const FSoftObjectPath & TSoftClassPtr::GetUniqueID() const
```

Возвращает результат SoftObjectPtr.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 960–963

```
962 Возвращает SoftObjectPtr.GetUniqueID()
```

<a id="sym-1259050"></a>

## TSoftClassPtr::ToSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 966 · function

```
UE_FORCEINLINE_HINT const FSoftObjectPath & TSoftClassPtr::ToSoftObjectPath() const
```

Возвращает результат SoftObjectPtr.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 966–969

```
968 Возвращает SoftObjectPtr.GetUniqueID()
```

<a id="sym-1259051"></a>

## TSoftClassPtr::ToString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 972 · function

```
UE_FORCEINLINE_HINT FString TSoftClassPtr::ToString() const
```

AST · строки 972–975

```
974 Возвращает ToSoftObjectPath().ToString()
```

<a id="sym-1259052"></a>

## TSoftClassPtr::GetLongPackageName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 978 · function

```
UE_FORCEINLINE_HINT FString TSoftClassPtr::GetLongPackageName() const
```

AST · строки 978–981

```
980 Возвращает ToSoftObjectPath().GetLongPackageName()
```

<a id="sym-1259053"></a>

## TSoftClassPtr::GetLongPackageFName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 984 · function

```
UE_FORCEINLINE_HINT FName TSoftClassPtr::GetLongPackageFName() const
```

AST · строки 984–987

```
986 Возвращает ToSoftObjectPath().GetLongPackageFName()
```

<a id="sym-1259054"></a>

## TSoftClassPtr::GetAssetName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 990 · function

```
UE_FORCEINLINE_HINT FString TSoftClassPtr::GetAssetName() const
```

AST · строки 990–993

```
992 Возвращает ToSoftObjectPath().GetAssetName()
```

<a id="sym-1259055"></a>

## TSoftClassPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 996 · function

```
UE_FORCEINLINE_HINT TSoftClassPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 996–999

```
998 Возвращает IsValid()
```

<a id="sym-1259056"></a>

## TSoftClassPtr::GetPtrTypeHash

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1002 · function

```
UE_FORCEINLINE_HINT uint32 TSoftClassPtr::GetPtrTypeHash() const
```

AST · строки 1002–1005

```
1004 Возвращает GetTypeHash(static_cast<const TPersistentObjectPtr<FSoftObjectPath>&>(SoftObjectPtr))
```

<a id="sym-1259057"></a>

## TSoftClassPtr::LoadSynchronous

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1008 · function

```
UClass * TSoftClassPtr::LoadSynchronous(ELoadFlags LoadFlags=LOAD_None) const
```

AST · строки 1008–1017

```
1010 Объявляет — UObject* Asset = SoftObjectPtr.LoadSynchronous(LoadFlags);
1011 Объявляет — UClass* Class = dynamic_cast<UClass*>(Asset);
1012 Если (!Class || !Class->IsChildOf(TClass::StaticClass()))
1014   Возвращает nullptr
1016 Возвращает Class
```

<a id="sym-1259058"></a>

## TSoftClassPtr::LoadAsync

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1027 · function

```
int32 TSoftClassPtr::LoadAsync(FLoadSoftObjectPathAsyncDelegate InCompletionDelegate,FLoadAssetAsyncOptionalParams InOptionalParams=FLoadAssetAsyncOptionalParams ()) const
```

AST · строки 1027–1030

```
1029 Возвращает SoftObjectPtr.ToSoftObjectPath().LoadAsync(MoveTemp(InCompletionDelegate), MoveTemp(InOptionalParams))
```

<a id="sym-1259059"></a>

## TSoftClassPtr::Serialize

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1032 · function

```
void TSoftClassPtr::Serialize(FArchive & Ar)
```

AST · строки 1032–1035

```
1034 Операция — Ar << static_cast<FSoftObjectPtr&>(SoftObjectPtr)
```

<a id="sym-1259060"></a>

## MakeSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1052 · function

```
TSoftClassPtr<std::remove_cv_t<T>> MakeSoftClassPtr(T * Object)
```

AST · строки 1052–1056

```
1054 Операция — static_assert(std::is_base_of_v<UClass, T>, "Type must derive from UClass");
1055 Возвращает TSoftClassPtr<std::remove_cv_t<T>>(Object)
```

<a id="sym-1259061"></a>

## MakeSoftClassPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1059 · function

```
TSoftClassPtr<std::remove_cv_t<T>> MakeSoftClassPtr(TObjectPtr<T> Object)
```

AST · строки 1059–1063

```
1061 Операция — static_assert(std::is_base_of_v<UClass, T>, "Type must derive from UClass");
1062 Возвращает TSoftClassPtr<std::remove_cv_t<T>>(ToRawPtr(Object))
```

<a id="sym-1259062"></a>

## FSoftObjectPtrFastLess::operator ()

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1069 · function

```
bool FSoftObjectPtrFastLess::operator ()(const SoftObjectPtrType & Lhs,const SoftObjectPtrType & Rhs) const
```

AST · строки 1069–1072

```
1071 Возвращает FSoftObjectPathFastLess::operator()(Lhs.ToSoftObjectPath(), Rhs.ToSoftObjectPath())
```

<a id="sym-1259063"></a>

## FSoftObjectPtrLexicalLess::operator ()

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1079 · function

```
bool FSoftObjectPtrLexicalLess::operator ()(const SoftObjectPtrType & Lhs,const SoftObjectPtrType & Rhs) const
```

AST · строки 1079–1082

```
1081 Возвращает FSoftObjectPathLexicalLess::operator()(Lhs.ToSoftObjectPath(), Rhs.ToSoftObjectPath())
```

<a id="sym-1259064"></a>

## TSoftObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1087 · function

```
T * TSoftObjectPtr::Get() const
```

AST · строки 1087–1090

```
1089 Возвращает dynamic_cast<T*>(SoftObjectPtr.Get())
```

<a id="sym-1259065"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1094 · function

```
UE_FORCEINLINE_HINT bool operator ==(const UClass * Lhs,const TSoftClassPtr<TClass> & Rhs)
```

Результат определяет оператор == для левого операнда Rhs и правого операнда Lhs.

AST · строки 1094–1097

```
1096 Возвращает Rhs == Lhs
```

<a id="sym-1259066"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1100 · function

```
UE_FORCEINLINE_HINT bool operator !=(const UClass * Lhs,const TSoftClassPtr<TClass> & Rhs)
```

Результат определяет оператор != для левого операнда Rhs и правого операнда Lhs.

AST · строки 1100–1103

```
1102 Возвращает Rhs != Lhs
```

<a id="sym-1259067"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1108 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TSoftClassPtr<TClass> & Ptr)
```

Возвращает результат Ptr.GetPtrTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1111

```
1110 Возвращает Ptr.GetPtrTypeHash()
```

<a id="sym-1259068"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 1114 · function

```
FArchive & operator <<(FArchive & Ar,TSoftClassPtr<TClass> & Ptr)
```

Границы Ctags · строки 1114–1118

```
1116 Вызывает Ptr.Serialize(Ar)
1117 Возвращает Ar
```

<a id="sym-1259069"></a>

## UE::Reflection::DoesSparseClassDataOverrideArchetype

Source/Runtime/CoreUObject/Public/UObject/SparseClassDataUtils.h, строка 22 · prototype

```
bool UE::Reflection::DoesSparseClassDataOverrideArchetype(const UClass * Class,const TFunctionRef<bool (FProperty *)> & Filter)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247944)

Комментарий исходника

```
Returns true if the provided class has sparse class data and that sparse class data differs from its 
super class's sparse class data.

@param	Class	The class to inspect - its SparseClassData will be compared against its SuperClass's SparseClassData.
@param	Filter	A filter that returns true if the given property should be compared. 
Typically Filter is used to skip transient properties. If an FArchive is available consider 
honoring FProperty::ShouldSerializeValue
```

<a id="sym-1259070"></a>

## FSparseDelegateStorage::RegisterDelegateOffset

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 42 · prototype

```
void FSparseDelegateStorage::RegisterDelegateOffset(const UObject * OwningObject,FName DelegateName,size_t OffsetToOwner)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247950)

Комментарий исходника

```
Registers the sparse delegate so that the offset can be determined.
```

<a id="sym-1259071"></a>

## FSparseDelegateStorage::Add

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 45 · prototype

```
bool FSparseDelegateStorage::Add(const UObject * DelegateOwner,const FName DelegateName,FScriptDelegate Delegate)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247956)

Комментарий исходника

```
Binds a sparse delegate to the owner. Returns if the delegate was successfully bound.
```

<a id="sym-1259072"></a>

## FSparseDelegateStorage::AddUnique

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 48 · prototype

```
bool FSparseDelegateStorage::AddUnique(const UObject * DelegateOwner,const FName DelegateName,FScriptDelegate Delegate)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247957)

Комментарий исходника

```
Binds a sparse delegate to the owner, verifying first that the delegate is not already bound. Returns if the delegate was successfully bound.
```

<a id="sym-1259073"></a>

## FSparseDelegateStorage::Contains

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 51 · prototype

```
bool FSparseDelegateStorage::Contains(const UObject * DelegateOwner,const FName DelegateName,const FScriptDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247958)

Комментарий исходника

```
Returns whether a sparse delegate is bound to the owner.
```

<a id="sym-1259074"></a>

## FSparseDelegateStorage::Contains

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 52 · prototype

```
bool FSparseDelegateStorage::Contains(const UObject * DelegateOwner,const FName DelegateName,const UObject * InObject,FName InFunctionName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247959)

<a id="sym-1259075"></a>

## FSparseDelegateStorage::Remove

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 55 · prototype

```
bool FSparseDelegateStorage::Remove(const UObject * DelegateOwner,const FName DelegateName,const FScriptDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247960)

Комментарий исходника

```
Removes a delegate binding from the owner's sparse delegate storage. Returns true if there are still bindings to the delegate.
```

<a id="sym-1259076"></a>

## FSparseDelegateStorage::Remove

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 56 · prototype

```
bool FSparseDelegateStorage::Remove(const UObject * DelegateOwner,const FName DelegateName,const UObject * InObject,FName InFunctionName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247961)

<a id="sym-1259077"></a>

## FSparseDelegateStorage::RemoveAll

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 59 · prototype

```
bool FSparseDelegateStorage::RemoveAll(const UObject * DelegateOwner,const FName DelegateName,const UObject * UserObject)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247962)

Комментарий исходника

```
Removes all sparse delegate binding from the owner for a given object. Returns true if there are still bindings to the delegate.
```

<a id="sym-1259078"></a>

## FSparseDelegateStorage::Clear

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 62 · prototype

```
void FSparseDelegateStorage::Clear(const UObject * DelegateOwner,const FName DelegateName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247963)

Комментарий исходника

```
Clear all of the named sparse delegate bindings from the owner.
```

<a id="sym-1259079"></a>

## FSparseDelegateStorage::GetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 65 · prototype

```
FMulticastScriptDelegate * FSparseDelegateStorage::GetMulticastDelegate(const UObject * DelegateOwner,const FName DelegateName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247953)

Комментарий исходника

```
Acquires the actual Multicast Delegate from the annotation if any delegates are bound to it. Will be null if no entry exists in the annotation for this object/delegatename.
```

<a id="sym-1259080"></a>

## FSparseDelegateStorage::GetSharedMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 68 · prototype

```
TSharedPtr<FMulticastScriptDelegate> FSparseDelegateStorage::GetSharedMulticastDelegate(const UObject * DelegateOwner,const FName DelegateName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247954)

Комментарий исходника

```
Acquires the actual Multicast Delegate from the annotation if any delegates are bound to it as a shared pointer. Will be null if no entry exists in the annotation for this object/delegatename.
```

<a id="sym-1259081"></a>

## FSparseDelegateStorage::SetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 71 · prototype

```
void FSparseDelegateStorage::SetMulticastDelegate(const UObject * DelegateOwner,const FName DelegateName,FMulticastScriptDelegate Delegate)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247955)

Комментарий исходника

```
Directly sets the Multicast Delegate for this object/delegatename pair. If the delegate is unbound it will be assigned/inserted anyways.
```

<a id="sym-1259082"></a>

## FSparseDelegateStorage::ResolveSparseDelegate

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 74 · prototype

```
FSparseDelegate * FSparseDelegateStorage::ResolveSparseDelegate(const UObject * OwningObject,FName DelegateName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247951)

Комментарий исходника

```
Using the registry of sparse delegates recover the FSparseDelegate address from the UObject and name.
```

<a id="sym-1259083"></a>

## FSparseDelegateStorage::ResolveSparseOwner

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 77 · prototype

```
UObject * FSparseDelegateStorage::ResolveSparseOwner(const FSparseDelegate & SparseDelegate,const FName OwningClassName,const FName DelegateName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247952)

Комментарий исходника

```
Using the registry of sparse delegates recover the UObject owner from the FSparseDelegate address owning class and delegate names.
```

<a id="sym-1259084"></a>

## FSparseDelegateStorage::SparseDelegateReport

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 80 · prototype

```
void FSparseDelegateStorage::SparseDelegateReport(const TArray<FString> &,UWorld *,FOutputDevice &)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247964)

Комментарий исходника

```
Outputs a report about which delegates are bound.
```

<a id="sym-1259085"></a>

## FSparseDelegateStorage::FObjectListener::~FObjectListener

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 86 · prototype

```
FSparseDelegateStorage::FObjectListener::~FObjectListener()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247945)

<a id="sym-1259086"></a>

## FSparseDelegateStorage::FObjectListener::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 87 · prototype

```
void FSparseDelegateStorage::FObjectListener::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247946)

<a id="sym-1259087"></a>

## FSparseDelegateStorage::FObjectListener::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 88 · prototype

```
void FSparseDelegateStorage::FObjectListener::OnUObjectArrayShutdown()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247947)

<a id="sym-1259088"></a>

## FSparseDelegateStorage::FObjectListener::EnableListener

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 89 · prototype

```
void FSparseDelegateStorage::FObjectListener::EnableListener()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247948)

<a id="sym-1259089"></a>

## FSparseDelegateStorage::FObjectListener::DisableListener

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 90 · prototype

```
void FSparseDelegateStorage::FObjectListener::DisableListener()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247949)

<a id="sym-1259090"></a>

## FSparseDelegateStorage::FObjectListener::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 92 · function

```
SIZE_T FSparseDelegateStorage::FObjectListener::GetAllocatedSize() const
```

AST · строки 92–95

```
94 Возвращает 0
```

<a id="sym-1259091"></a>

## FSparseDelegate::FSparseDelegate

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 121 · function

```
FSparseDelegate::FSparseDelegate()
```

AST · строки 121–124

```
122 Инициализирует — : bIsBound(false)
123 Пустое тело функции.
```

<a id="sym-1259092"></a>

## FSparseDelegate::IsBound

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 131 · function

```
bool FSparseDelegate::IsBound() const
```

AST · строки 131–134

```
133 Возвращает bIsBound
```

<a id="sym-1259093"></a>

## FSparseDelegate::__Internal_AddUnique

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 147 · function

```
void FSparseDelegate::__Internal_AddUnique(const UObject * DelegateOwner,FName DelegateName,FScriptDelegate InDelegate)
```

AST · строки 147–150

```
149 Обновляет bIsBound операцией |= с FSparseDelegateStorage::AddUnique(DelegateOwner, DelegateName, MoveTemp(InDelegate))
```

<a id="sym-1259094"></a>

## FSparseDelegate::__Internal_Remove

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 163 · function

```
void FSparseDelegate::__Internal_Remove(const UObject * DelegateOwner,FName DelegateName,const FScriptDelegate & InDelegate)
```

AST · строки 163–169

```
165 Если (bIsBound)
167   Записывает в bIsBound значение FSparseDelegateStorage::Remove(DelegateOwner, DelegateName, InDelegate)
```

<a id="sym-1259095"></a>

## FSparseDelegate::__Internal_Clear

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 180 · function

```
void FSparseDelegate::__Internal_Clear(const UObject * DelegateOwner,FName DelegateName)
```

AST · строки 180–187

```
182 Если (bIsBound)
184   Вызывает FSparseDelegateStorage::Clear(DelegateOwner, DelegateName)
185   Записывает в bIsBound значение false
```

<a id="sym-1259096"></a>

## TSparseDynamicDelegate::GetDelegateName

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 203 · function

```
FName TSparseDynamicDelegate::GetDelegateName() const
```

AST · строки 203–207

```
205 Объявляет — static const FName DelegateFName(DelegateInfoClass::GetDelegateName());
206 Возвращает DelegateFName
```

<a id="sym-1259097"></a>

## TSparseDynamicDelegate::GetDelegateOwner

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 210 · function

```
UObject * TSparseDynamicDelegate::GetDelegateOwner() const
```

AST · строки 210–217

```
212 Объявляет — const size_t OffsetToOwner = DelegateInfoClass::template GetDelegateOffset<OwningClass>();
213 Вызывает check(OffsetToOwner)
214 Объявляет — UObject* DelegateOwner = reinterpret_cast<UObject*>((uint8*)this - OffsetToOwner);
215 Вызывает check(DelegateOwner->IsValidLowLevelFast(false))
216 Возвращает DelegateOwner
```

<a id="sym-1259098"></a>

## TSparseDynamicDelegate::GetShared

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 221 · function

```
TSharedPtr<MulticastDelegate> TSparseDynamicDelegate::GetShared() const
```

AST · строки 221–229

```
223 Объявляет — TSharedPtr<MulticastDelegate> Result;
224 Если (bIsBound)
226   Записывает в Result значение StaticCastSharedPtr<MulticastDelegate>(FSparseDelegateStorage::GetSharedMulticastDelegate(GetDelegateOwner(), GetDelegateName()))
228 Возвращает Result
```

<a id="sym-1259099"></a>

## TSparseDynamicDelegate::Contains

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 237 · function

```
bool TSparseDynamicDelegate::Contains(const FScriptDelegate & InDelegate) const
```

AST · строки 237–240

```
239 Возвращает (bIsBound ? FSparseDelegateStorage::Contains(GetDelegateOwner(), GetDelegateName(), InDelegate) : false)
```

<a id="sym-1259100"></a>

## TSparseDynamicDelegate::Contains

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 249 · function

```
bool TSparseDynamicDelegate::Contains(const UObject * InObject,FName InFunctionName) const
```

AST · строки 249–252

```
251 Возвращает (bIsBound ? FSparseDelegateStorage::Contains(GetDelegateOwner(), GetDelegateName(), InObject, InFunctionName) : false)
```

<a id="sym-1259101"></a>

## TSparseDynamicDelegate::Add

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 259 · function

```
void TSparseDynamicDelegate::Add(FScriptDelegate InDelegate)
```

AST · строки 259–262

```
261 Обновляет bIsBound операцией |= с FSparseDelegateStorage::Add(GetDelegateOwner(), GetDelegateName(), MoveTemp(InDelegate))
```

<a id="sym-1259102"></a>

## TSparseDynamicDelegate::AddUnique

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 270 · function

```
void TSparseDynamicDelegate::AddUnique(FScriptDelegate InDelegate)
```

AST · строки 270–273

```
272 Вызывает FSparseDelegate::__Internal_AddUnique(GetDelegateOwner(), GetDelegateName(), MoveTemp(InDelegate))
```

<a id="sym-1259103"></a>

## TSparseDynamicDelegate::Remove

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 281 · function

```
void TSparseDynamicDelegate::Remove(const FScriptDelegate & InDelegate)
```

AST · строки 281–284

```
283 Вызывает FSparseDelegate::__Internal_Remove(GetDelegateOwner(), GetDelegateName(), InDelegate)
```

<a id="sym-1259104"></a>

## TSparseDynamicDelegate::Remove

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 293 · function

```
void TSparseDynamicDelegate::Remove(const UObject * InObject,FName InFunctionName)
```

AST · строки 293–299

```
295 Если (bIsBound)
297   Записывает в bIsBound значение FSparseDelegateStorage::Remove(GetDelegateOwner(), GetDelegateName(), InObject, InFunctionName)
```

<a id="sym-1259105"></a>

## TSparseDynamicDelegate::RemoveAll

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 309 · function

```
void TSparseDynamicDelegate::RemoveAll(const UObject * Object)
```

AST · строки 309–315

```
311 Если (bIsBound)
313   Записывает в bIsBound значение FSparseDelegateStorage::RemoveAll(GetDelegateOwner(), GetDelegateName(), Object)
```

<a id="sym-1259106"></a>

## TSparseDynamicDelegate::Clear

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 320 · function

```
void TSparseDynamicDelegate::Clear()
```

AST · строки 320–323

```
322 Вызывает FSparseDelegate::__Internal_Clear(GetDelegateOwner(), GetDelegateName())
```

<a id="sym-1259107"></a>

## TSparseDynamicDelegate::Broadcast

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 329 · function

```
void TSparseDynamicDelegate::Broadcast(ParamTypes...Params)
```

AST · строки 329–335

```
331 Если (TSharedPtr<MulticastDelegate> MCDelegate = GetShared())
333   Вызывает MCDelegate->Broadcast(Params...)
```

<a id="sym-1259108"></a>

## TSparseDynamicDelegate::IsAlreadyBoundImpl

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 339 · function

```
bool TSparseDynamicDelegate::IsAlreadyBoundImpl(const UserClass * InUserObject,FName InFunctionName) const
```

AST · строки 339–344

```
341 Вызывает check(InUserObject)
343 Возвращает this->Contains(InUserObject, InFunctionName)
```

<a id="sym-1259109"></a>

## TSparseDynamicDelegate::__Internal_IsAlreadyBound

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 361 · function

```
UE_REWRITE bool TSparseDynamicDelegate::__Internal_IsAlreadyBound(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName) const
```

Возвращает результат this->IsAlreadyBoundImpl с аргументами InUserObject, InFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает this->IsAlreadyBoundImpl(InUserObject, InFunctionName)
```

<a id="sym-1259110"></a>

## TSparseDynamicDelegate::__Internal_IsAlreadyBound

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 366 · function

```
UE_REWRITE bool TSparseDynamicDelegate::__Internal_IsAlreadyBound(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName) const
```

AST · строки 366–369

```
368 Возвращает this->IsAlreadyBoundImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259111"></a>

## TSparseDynamicDelegate::__Internal_IsAlreadyBound

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 371 · function

```
UE_REWRITE bool TSparseDynamicDelegate::__Internal_IsAlreadyBound(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName) const
```

Возвращает результат this->IsAlreadyBoundImpl с аргументами InUserObject, InFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает this->IsAlreadyBoundImpl(InUserObject, InFunctionName)
```

<a id="sym-1259112"></a>

## TSparseDynamicDelegate::__Internal_IsAlreadyBound

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 376 · function

```
UE_REWRITE bool TSparseDynamicDelegate::__Internal_IsAlreadyBound(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName) const
```

AST · строки 376–379

```
378 Возвращает this->IsAlreadyBoundImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259113"></a>

## TSparseDynamicDelegate::AddDynamicImpl

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 383 · function

```
void TSparseDynamicDelegate::AddDynamicImpl(const UserClass * InUserObject,FName InFunctionName)
```

AST · строки 383–391

```
385 Вызывает check(InUserObject)
387 Объявляет — FDelegate NewDelegate;
388 Вызывает NewDelegate.BindDynamicImpl(InUserObject, InFunctionName)
390 Вызывает this->Add(NewDelegate)
```

<a id="sym-1259114"></a>

## TSparseDynamicDelegate::__Internal_AddDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 407 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddDynamic(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 407–411

```
409 Вызывает UE_STATIC_DEPRECATE(5.8, std::is_const_v<UserClass>, "Binding a delegate with a const object pointer and non-const function is deprecated.")
410 Вызывает this->AddDynamicImpl(InUserObject, InFunctionName)
```

<a id="sym-1259115"></a>

## TSparseDynamicDelegate::__Internal_AddDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 413 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddDynamic(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 413–417

```
415 Вызывает UE_STATIC_DEPRECATE(5.8, std::is_const_v<UserClass>, "Binding a delegate with a const object pointer and non-const function is deprecated.")
416 Вызывает this->AddDynamicImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259116"></a>

## TSparseDynamicDelegate::__Internal_AddDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 419 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddDynamic(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

Передаёт управление this->AddDynamicImpl с аргументами InUserObject, InFunctionName. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает this->AddDynamicImpl(InUserObject, InFunctionName)
```

<a id="sym-1259117"></a>

## TSparseDynamicDelegate::__Internal_AddDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 424 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddDynamic(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 424–427

```
426 Вызывает this->AddDynamicImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259118"></a>

## TSparseDynamicDelegate::AddUniqueDynamicImpl

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 431 · function

```
void TSparseDynamicDelegate::AddUniqueDynamicImpl(const UserClass * InUserObject,FName InFunctionName)
```

AST · строки 431–439

```
433 Вызывает check(InUserObject)
435 Объявляет — FDelegate NewDelegate;
436 Вызывает NewDelegate.BindDynamicImpl(InUserObject, InFunctionName)
438 Вызывает this->AddUnique(NewDelegate)
```

<a id="sym-1259119"></a>

## TSparseDynamicDelegate::__Internal_AddUniqueDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 455 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddUniqueDynamic(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 455–459

```
457 Вызывает UE_STATIC_DEPRECATE(5.8, std::is_const_v<UserClass>, "Binding a delegate with a const object pointer and non-const function is deprecated.")
458 Вызывает this->AddUniqueDynamicImpl(InUserObject, InFunctionName)
```

<a id="sym-1259120"></a>

## TSparseDynamicDelegate::__Internal_AddUniqueDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 461 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddUniqueDynamic(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 461–465

```
463 Вызывает UE_STATIC_DEPRECATE(5.8, std::is_const_v<UserClass>, "Binding a delegate with a const object pointer and non-const function is deprecated.")
464 Вызывает this->AddUniqueDynamicImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259121"></a>

## TSparseDynamicDelegate::__Internal_AddUniqueDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 467 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddUniqueDynamic(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

Передаёт управление this->AddUniqueDynamicImpl с аргументами InUserObject, InFunctionName. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает this->AddUniqueDynamicImpl(InUserObject, InFunctionName)
```

<a id="sym-1259122"></a>

## TSparseDynamicDelegate::__Internal_AddUniqueDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 472 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_AddUniqueDynamic(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 472–475

```
474 Вызывает this->AddUniqueDynamicImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259123"></a>

## TSparseDynamicDelegate::RemoveDynamicImpl

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 479 · function

```
void TSparseDynamicDelegate::RemoveDynamicImpl(const UserClass * InUserObject,FName InFunctionName)
```

AST · строки 479–484

```
481 Вызывает check(InUserObject)
483 Вызывает this->Remove(InUserObject, InFunctionName)
```

<a id="sym-1259124"></a>

## TSparseDynamicDelegate::__Internal_RemoveDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 500 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_RemoveDynamic(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

Передаёт управление this->RemoveDynamicImpl с аргументами InUserObject, InFunctionName. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает this->RemoveDynamicImpl(InUserObject, InFunctionName)
```

<a id="sym-1259125"></a>

## TSparseDynamicDelegate::__Internal_RemoveDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 505 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_RemoveDynamic(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<false,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 505–508

```
507 Вызывает this->RemoveDynamicImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259126"></a>

## TSparseDynamicDelegate::__Internal_RemoveDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 510 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_RemoveDynamic(UserClass * InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

Передаёт управление this->RemoveDynamicImpl с аргументами InUserObject, InFunctionName. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает this->RemoveDynamicImpl(InUserObject, InFunctionName)
```

<a id="sym-1259127"></a>

## TSparseDynamicDelegate::__Internal_RemoveDynamic

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 515 · function

```
UE_REWRITE void TSparseDynamicDelegate::__Internal_RemoveDynamic(TObjectPtr<UserClass> InUserObject,typename FDelegate::template TMethodPtrResolver<true,UserClass>::FMethodPtr InMethodPtr,FName InFunctionName)
```

AST · строки 515–518

```
517 Вызывает this->RemoveDynamicImpl(ToRawPtr(InUserObject), InFunctionName)
```

<a id="sym-1259128"></a>

## TSparseDynamicDelegate::__Internal_AddUnique

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 522 · prototype

```
void TSparseDynamicDelegate::__Internal_AddUnique(const UObject *,FName,FScriptDelegate)
```

Комментарий исходника

```
Hide internal functions that never need to be called on the derived classes
```

<a id="sym-1259129"></a>

## TSparseDynamicDelegate::__Internal_Remove

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 523 · prototype

```
void TSparseDynamicDelegate::__Internal_Remove(const UObject *,FName,const FScriptDelegate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1259130"></a>

## TSparseDynamicDelegate::__Internal_Clear

Source/Runtime/CoreUObject/Public/UObject/SparseDelegate.h, строка 524 · prototype

```
void TSparseDynamicDelegate::__Internal_Clear(const UObject *,FName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1259131"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScriptFrame,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1259132"></a>

## UeVstackAllocHelper

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 23 · function

```
void * UeVstackAllocHelper(FVirtualStackAllocator * Allocator,size_t Size,size_t Align)
```

AST · строки 23–34

```
25 Если (Size == 0)
27   Возвращает nullptr
29 Если (Align < 16)
31   Записывает в Align значение 16
33 Возвращает Allocator->Allocate(Size, Align)
```

<a id="sym-1259133"></a>

## FFrame::FFrame

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 160 · prototype

```
FFrame::FFrame(UObject * InObject,UFunction * InNode,void * InLocals,FFrame * InPreviousFrame=NULL,FField * InPropertyChainForCompiledIn=NULL)
```

[Разбор связанной реализации](symbols-1260.md#sym-1259166)

Комментарий исходника

```
Constructors.
```

<a id="sym-1259134"></a>

## FFrame::~FFrame

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 162 · function

```
FFrame::~FFrame()
```

AST · строки 162–189

```
164 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
165   Объявляет — FBlueprintContextTracker& BlueprintExceptionTracker = FBlueprintContextTracker::Get();
166   Если (BlueprintExceptionTracker.ScriptStack.Num())
168     Вызывает BlueprintExceptionTracker.ScriptStack.Pop(EAllowShrinking::No)
172   Если (BlueprintExceptionTracker.ScriptStack.Num() == 0)
174     Вызывает ensure(PreviousTrackingFrame == nullptr)
176   Иначе
178     Вызывает ensure(BlueprintExceptionTracker.ScriptStack.Last() == PreviousTrackingFrame)
181 Вызывает PopThreadLocalTopStackFrame(PreviousTrackingFrame)
183 Если (PreviousTrackingFrame)
187   Обновляет PreviousTrackingFrame->bAbortingExecution операцией |= с bAbortingExecution
```

<a id="sym-1259135"></a>

## FFrame::Step

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 192 · prototype

```
void FFrame::Step(UObject * Context,RESULT_DECL)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247602)

Комментарий исходника

```
Functions.
```

<a id="sym-1259136"></a>

## FFrame::StepAndCheckMostRecentProperty

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 195 · prototype

```
bool FFrame::StepAndCheckMostRecentProperty(UObject * Context,RESULT_DECL)
```

[Разбор связанной реализации](symbols-1260.md#sym-1259180)

Комментарий исходника

```
Convenience function that calls Step, but also returns true if both MostRecentProperty and MostRecentPropertyAddress are non-null.
```

<a id="sym-1259137"></a>

## FFrame::StepExplicitProperty

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 198 · prototype

```
void FFrame::StepExplicitProperty(void * const Result,FProperty * Property)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247603)

Комментарий исходника

```
Replacement for Step that uses an explicitly specified property to unpack arguments *
```

<a id="sym-1259138"></a>

## FFrame::StepCompiledIn

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 202 · prototype

```
void FFrame::StepCompiledIn(void * Result)
```

[Разбор связанной реализации](symbols-1260.md#sym-1259181)

Комментарий исходника

```
Replacement for Step that checks the for byte code, and if none exists, then PropertyChainForCompiledIn is used. Also, makes an effort to verify that the params are in the correct order and the types are compatible. *
```

<a id="sym-1259139"></a>

## FFrame::StepCompiledIn

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 203 · prototype

```
void FFrame::StepCompiledIn(void * Result,const FFieldClass * ExpectedPropertyType)
```

[Разбор связанной реализации](symbols-1260.md#sym-1259182)

<a id="sym-1259140"></a>

## FFrame::StepCompiledInRef

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 207 · prototype

```
TNativeType & FFrame::StepCompiledInRef(void * const TemporaryBuffer)
```

[Разбор связанной реализации](symbols-1260.md#sym-1259183)

Комментарий исходника

```
Replacement for Step that checks the for byte code, and if none exists, then PropertyChainForCompiledIn is used. Also, makes an effort to verify that the params are in the correct order and the types are compatible. *
```

<a id="sym-1259141"></a>

## FFrame::Serialize

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 209 · prototype

```
void FFrame::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247614)

<a id="sym-1259142"></a>

## FFrame::KismetExecutionMessage

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 211 · prototype

```
void FFrame::KismetExecutionMessage(const TCHAR * Message,ELogVerbosity::Type Verbosity,FName WarningId=FName ())
```

[Разбор связанной реализации](symbols-1248.md#sym-1247612)

<a id="sym-1259143"></a>

## FFrame::PeekCode

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 214 · function

```
const uint8 FFrame::PeekCode() const
```

AST · строки 214–214

```
214 Возвращает *Code
```

<a id="sym-1259144"></a>

## FFrame::SkipCode

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 217 · function

```
void FFrame::SkipCode(const int32 NumOps)
```

AST · строки 217–217

```
217 Обновляет Code операцией += с NumOps
```

<a id="sym-1259145"></a>

## FFrame::Read

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 220 · prototype

```
T FFrame::Read()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259167)

<a id="sym-1259146"></a>

## FFrame::ReadInt

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 222 · prototype

```
TNumericType FFrame::ReadInt()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259168)

<a id="sym-1259147"></a>

## FFrame::ReadFloat

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 223 · prototype

```
float FFrame::ReadFloat()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259172)

<a id="sym-1259148"></a>

## FFrame::ReadDouble

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 224 · prototype

```
double FFrame::ReadDouble()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259173)

<a id="sym-1259149"></a>

## FFrame::ReadPointer

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 225 · prototype

```
ScriptPointerType FFrame::ReadPointer()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259174)

<a id="sym-1259150"></a>

## FFrame::ReadName

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 226 · prototype

```
FName FFrame::ReadName()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259178)

<a id="sym-1259151"></a>

## FFrame::ReadObject

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 227 · prototype

```
UObject * FFrame::ReadObject()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259169)

<a id="sym-1259152"></a>

## FFrame::ReadWord

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 228 · prototype

```
int32 FFrame::ReadWord()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259175)

<a id="sym-1259153"></a>

## FFrame::ReadProperty

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 229 · prototype

```
FProperty * FFrame::ReadProperty()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259170)

<a id="sym-1259154"></a>

## FFrame::ReadPropertyUnchecked

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 232 · prototype

```
FProperty * FFrame::ReadPropertyUnchecked()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259171)

Комментарий исходника

```
May return null
```

<a id="sym-1259155"></a>

## FFrame::ReadCodeSkipCount

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 241 · prototype

```
CodeSkipSizeType FFrame::ReadCodeSkipCount()
```

[Разбор связанной реализации](symbols-1260.md#sym-1259176)

Комментарий исходника

```
Reads a value from the bytestream, which represents the number of bytes to advance
the code pointer for certain expressions.

@param	ExpressionField		receives a pointer to the field representing the expression; used by various execs
							to drive VM logic
```

<a id="sym-1259156"></a>

## FFrame::ReadVariableSize

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 250 · prototype

```
VariableSizeType FFrame::ReadVariableSize(FProperty ** ExpressionField)
```

[Разбор связанной реализации](symbols-1260.md#sym-1259177)

Комментарий исходника

```
Reads a value from the bytestream which represents the number of bytes that should be zero'd out if a NULL context
is encountered

@param	ExpressionField		receives a pointer to the field representing the expression; used by various execs
							to drive VM logic
```

<a id="sym-1259157"></a>

## FFrame::GetStackTrace

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 255 · prototype

```
FString FFrame::GetStackTrace() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247615)

Комментарий исходника

```
This will return the StackTrace of the current callstack from the last native entry point
```

<a id="sym-1259158"></a>

## FFrame::GetStackTrace

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 262 · prototype

```
void FFrame::GetStackTrace(FStringBuilderBase & StringBuilder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247616)

Комментарий исходника

```
This will return the StackTrace of the current callstack from the last native entry point

@param StringBuilder to populate
```

<a id="sym-1259159"></a>

## FFrame::GetScriptCallstack

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 270 · prototype

```
FString FFrame::GetScriptCallstack(bool bReturnEmpty=false,bool bTopOfStackOnly=false)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247605)

Комментарий исходника

```
This will return the StackTrace of the all script frames currently active

@param	bReturnEmpty if true, returns empty string when no script callstack found
@param	bTopOfStackOnly if true only returns the top of the callstack
```

<a id="sym-1259160"></a>

## FFrame::GetScriptCallstack

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 279 · prototype

```
void FFrame::GetScriptCallstack(FStringBuilderBase & StringBuilder,bool bReturnEmpty=false,bool bTopOfStackOnly=false)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247606)

Комментарий исходника

```
This will return the StackTrace of the all script frames currently active

@param	StringBuilder to populate
@param	bReturnEmpty if true, returns empty string when no script callstack found
@param	bTopOfStackOnly if true only returns the top of the callstack
```

<a id="sym-1259161"></a>

## FFrame::GetStackDescription

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 286 · prototype

```
void FFrame::GetStackDescription(FStringBuilderBase & StringBuilder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247607)

Комментарий исходника

```
This will append a string of the form "ScopeName.FunctionName" associated with this stack frame

@param	StringBuilder to populate
```

<a id="sym-1259162"></a>

## FFrame::InitPrintScriptCallstack

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 289 · prototype

```
void FFrame::InitPrintScriptCallstack()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247608)

<a id="sym-1259163"></a>

## FFrame::PushThreadLocalTopStackFrame

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 292 · prototype

```
FFrame * FFrame::PushThreadLocalTopStackFrame(FFrame * NewTopStackFrame)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247609)

<a id="sym-1259164"></a>

## FFrame::PopThreadLocalTopStackFrame

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 293 · prototype

```
void FFrame::PopThreadLocalTopStackFrame(FFrame * NewTopStackFrame)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247610)

<a id="sym-1259165"></a>

## FFrame::GetThreadLocalTopStackFrame

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 294 · prototype

```
FFrame * FFrame::GetThreadLocalTopStackFrame()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247611)

<a id="sym-1259166"></a>

## FFrame::FFrame

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 302 · function

```
FFrame::FFrame(UObject * InObject,UFunction * InNode,void * InLocals,FFrame * InPreviousFrame,FField * InPropertyChainForCompiledIn)
```

AST · строки 302–354

```
303 Инициализирует — : Node(InNode) , Object(InObject) , Code(InNode->Script.GetData()) , Locals((uint8*)InLocals) , MostRecentProperty(nullptr) , MostRecentPropertyAddress(nullptr) , MostRecentPropertyContainer(nullptr) , PreviousFrame(InPreviousFrame) , OutParms(NULL) , PropertyChainForCompiledIn(InPropertyChainForCompiledIn) , CurrentNativeFunction(nullptr) , bArrayContextFailed(false) , bAbortingExecution(false) #if PER_FUNCTION_SCRIPT_STATS , DepthCounter(0)
320 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
321   Вызывает FBlueprintContextTracker::Get().ScriptStack.Push(this)
323 Записывает в PreviousTrackingFrame значение PushThreadLocalTopStackFrame(this)
328 Если (PreviousTrackingFrame)
330   Обновляет bAbortingExecution операцией |= с PreviousTrackingFrame->bAbortingExecution
332 Если (InPreviousFrame)
334   Обновляет bAbortingExecution операцией |= с InPreviousFrame->bAbortingExecution
338 Ветка препроцессора — #if PER_FUNCTION_SCRIPT_STATS
339   Если (InPreviousFrame)
341     Записывает в DepthCounter значение (InPreviousFrame->DepthCounter < MAX_uint8) ? InPreviousFrame->DepthCounter + 1 : MAX_uint8
344 Ветка препроцессора — #if UE_USE_VIRTUAL_STACK_ALLOCATOR_FOR_SCRIPT_VM
345   Если (InPreviousFrame == nullptr)
347     Записывает в CachedThreadVirtualStackAllocator значение FBlueprintContext::GetThreadSingleton()->GetVirtualStackAllocator()
349   Иначе
351     Записывает в CachedThreadVirtualStackAllocator значение InPreviousFrame->CachedThreadVirtualStackAllocator
```

<a id="sym-1259167"></a>

## FFrame::Read

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 357 · function

```
T FFrame::Read()
```

AST · строки 357–362

```
359 Объявляет — T Result = FPlatformMemory::ReadUnaligned<T>(Code);
360 Обновляет Code операцией += с sizeof(T)
361 Возвращает Result
```

<a id="sym-1259168"></a>

## FFrame::ReadInt

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 365 · function

```
TNumericType FFrame::ReadInt()
```

AST · строки 365–368

```
367 Возвращает Read<TNumericType>()
```

<a id="sym-1259169"></a>

## FFrame::ReadObject

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 370 · function

```
UObject * FFrame::ReadObject()
```

AST · строки 370–380

```
372 Объявляет — UObject* Result = (UObject*) ReadPointer();
374 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE
375   Объявляет — TObjectPtr<UObject> ObjPtr(Result);
376   Возвращает ObjPtr.Get()
377   Ветка препроцессора — #else
378     Возвращает Result
```

<a id="sym-1259170"></a>

## FFrame::ReadProperty

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 382 · function

```
FProperty * FFrame::ReadProperty()
```

AST · строки 382–390

```
384 Объявляет — FProperty* Result = ReadPropertyUnchecked();
387 Вызывает check(Result)
389 Возвращает Result
```

<a id="sym-1259171"></a>

## FFrame::ReadPropertyUnchecked

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 392 · function

```
FProperty * FFrame::ReadPropertyUnchecked()
```

AST · строки 392–397

```
394 Объявляет — FProperty* Result = (FProperty*)ReadPointer();
395 Записывает в MostRecentProperty значение Result
396 Возвращает Result
```

<a id="sym-1259172"></a>

## FFrame::ReadFloat

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 399 · function

```
float FFrame::ReadFloat()
```

AST · строки 399–402

```
401 Возвращает Read<float>()
```

<a id="sym-1259173"></a>

## FFrame::ReadDouble

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 404 · function

```
double FFrame::ReadDouble()
```

AST · строки 404–407

```
406 Возвращает Read<double>()
```

<a id="sym-1259174"></a>

## FFrame::ReadPointer

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 409 · function

```
ScriptPointerType FFrame::ReadPointer()
```

AST · строки 409–416

```
412 Объявляет — ScriptPointerType Pointer = FPlatformMemory::ReadUnaligned<ScriptPointerType>(Code);
414 Обновляет Code операцией += с sizeof(ScriptPointerType)
415 Возвращает Pointer
```

<a id="sym-1259175"></a>

## FFrame::ReadWord

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 418 · function

```
int32 FFrame::ReadWord()
```

AST · строки 418–421

```
420 Возвращает Read<uint16>()
```

<a id="sym-1259176"></a>

## FFrame::ReadCodeSkipCount

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 427 · function

```
CodeSkipSizeType FFrame::ReadCodeSkipCount()
```

AST · строки 427–432

```
429 Объявляет — CodeSkipSizeType Result = FPlatformMemory::ReadUnaligned<CodeSkipSizeType>(Code);
430 Обновляет Code операцией += с sizeof(CodeSkipSizeType)
431 Возвращает Result
```

<a id="sym-1259177"></a>

## FFrame::ReadVariableSize

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 434 · function

```
VariableSizeType FFrame::ReadVariableSize(FProperty ** ExpressionField)
```

AST · строки 434–451

```
436 Объявляет — VariableSizeType Result=0;
438 Объявляет — FField* Field = (FField*)ReadPropertyUnchecked();
439 Объявляет — FProperty* Property = CastField<FProperty>(Field);
440 Если (Property)
442   Записывает в Result значение (VariableSizeType)Property->GetSize()
445 Если (ExpressionField != nullptr)
447   Записывает в *ExpressionField значение Property
450 Возвращает Result
```

<a id="sym-1259178"></a>

## FFrame::ReadName

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 453 · function

```
FName FFrame::ReadName()
```

AST · строки 453–458

```
455 Объявляет — FScriptName Result = FPlatformMemory::ReadUnaligned<FScriptName>(Code);
456 Обновляет Code операцией += с sizeof(FScriptName)
457 Возвращает ScriptNameToName(Result)
```

<a id="sym-1259179"></a>

## GInitRunaway

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 460 · prototype

```
void GInitRunaway()
```

Реализация для этой записи пока не установлена.

<a id="sym-1259180"></a>

## FFrame::StepAndCheckMostRecentProperty

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 462 · function

```
bool FFrame::StepAndCheckMostRecentProperty(UObject * Context,RESULT_DECL)
```

AST · строки 462–467

```
464 Вызывает Step(Context, RESULT_PARAM)
466 Возвращает (MostRecentProperty && MostRecentPropertyAddress)
```

<a id="sym-1259181"></a>

## FFrame::StepCompiledIn

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 474 · function

```
void FFrame::StepCompiledIn(void * Result)
```

AST · строки 474–477

```
476 Вызывает StepCompiledIn(Result, TProperty::StaticClass())
```

<a id="sym-1259182"></a>

## FFrame::StepCompiledIn

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 479 · function

```
void FFrame::StepCompiledIn(void * Result,const FFieldClass * ExpectedPropertyType)
```

AST · строки 479–493

```
481 Если (Code)
483   Вызывает Step(Object, Result)
485 Иначе
487   Вызывает checkSlow(ExpectedPropertyType && ExpectedPropertyType->IsChildOf(FProperty::StaticClass()))
488   Вызывает checkSlow(PropertyChainForCompiledIn && PropertyChainForCompiledIn->IsA(ExpectedPropertyType))
489   Объявляет — FProperty* Property = (FProperty*)PropertyChainForCompiledIn;
490   Записывает в PropertyChainForCompiledIn значение Property->Next
491   Вызывает StepExplicitProperty(Result, Property)
```

<a id="sym-1259183"></a>

## FFrame::StepCompiledInRef

Source/Runtime/CoreUObject/Public/UObject/Stack.h, строка 496 · function

```
TNativeType & FFrame::StepCompiledInRef(void * const TemporaryBuffer)
```

Границы Ctags · строки 496–514

```
498 Записывает в MostRecentPropertyAddress значение nullptr
499 Записывает в MostRecentPropertyContainer значение nullptr
501 Если (Code)
503   Вызывает Step(Object, TemporaryBuffer)
505 Иначе
507   Вызывает checkSlow(CastField<TProperty>(PropertyChainForCompiledIn) && CastField<FProperty>(PropertyChainForCompiledIn))
508   Объявляет — TProperty* Property = (TProperty*)PropertyChainForCompiledIn;
509   Записывает в PropertyChainForCompiledIn значение Property->Next
510   Вызывает StepExplicitProperty(TemporaryBuffer, Property)
513 Возвращает (MostRecentPropertyAddress != NULL) ? *(TNativeType*)(MostRecentPropertyAddress) : *(TNativeType*)TemporaryBuffer
```

<a id="sym-1259184"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 34 · prototype

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1259185"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 36 · function

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1259186"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 43 · prototype

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(FFieldVariant InOwner,const UECodeGen_Private::UE_STRPROPERTY_PROPERTYPARAMSSTRUCT & Prop)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247966)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1259187"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 46 · function

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 46–49

```
47 Инициализирует — : Super(InBaseParams)
48 Пустое тело функции.
```

<a id="sym-1259188"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 53 · prototype

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(UField * InField)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247967)

<a id="sym-1259189"></a>

## UE_STRPROPERTY_CLASS::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 58 · prototype

```
void UE_STRPROPERTY_CLASS::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247969)

<a id="sym-1259190"></a>

## UE_STRPROPERTY_CLASS::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 59 · prototype

```
const TCHAR * UE_STRPROPERTY_CLASS::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247970)

<a id="sym-1259191"></a>

## UE_STRPROPERTY_CLASS::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 61 · prototype

```
EConvertFromTypeResult UE_STRPROPERTY_CLASS::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247968)

<a id="sym-1259192"></a>

## UE_STRPROPERTY_CLASS::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/StrProperty.h.inl, строка 62 · prototype

```
uint32 UE_STRPROPERTY_CLASS::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247971)

<a id="sym-1259193"></a>

## FStructOnScope::Initialize

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 21 · function

```
void FStructOnScope::Initialize()
```

AST · строки 21–29

```
23 Если (const UStruct* ScriptStructPtr = ScriptStruct.Get())
25   Записывает в SampleStructMemory значение (uint8*)FMemory::Malloc(ScriptStructPtr->GetStructureSize() ? ScriptStructPtr->GetStructureSize() : 1, ScriptStructPtr->GetMinAlignment())
26   Вызывает ScriptStructPtr->InitializeStruct(SampleStructMemory)
27   Записывает в OwnsMemory значение true
```

<a id="sym-1259194"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 33 · prototype

```
FStructOnScope::FStructOnScope()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247973)

<a id="sym-1259195"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 34 · prototype

```
FStructOnScope::FStructOnScope(const UStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247974)

<a id="sym-1259196"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 35 · prototype

```
FStructOnScope::FStructOnScope(const UStruct * InScriptStruct,uint8 * InData)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247975)

<a id="sym-1259197"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 36 · prototype

```
FStructOnScope::FStructOnScope(FStructOnScope && InOther)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247976)

<a id="sym-1259198"></a>

## FStructOnScope::operator =

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 38 · function

```
FStructOnScope & FStructOnScope::operator =(FStructOnScope && InOther)
```

Границы Ctags · строки 38–52

```
40 Если (this != &InOther)
42   Вызывает Reset()
44   Записывает в ScriptStruct значение InOther.ScriptStruct
45   Записывает в SampleStructMemory значение InOther.SampleStructMemory
46   Записывает в OwnsMemory значение InOther.OwnsMemory
48   Записывает в InOther.OwnsMemory значение false
49   Вызывает InOther.Reset()
51 Возвращает *this
```

<a id="sym-1259199"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 54 · prototype

```
FStructOnScope::FStructOnScope(const FStructOnScope &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1259200"></a>

## FStructOnScope::operator =

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 55 · prototype

```
FStructOnScope & FStructOnScope::operator =(const FStructOnScope &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1259201"></a>

## FStructOnScope::OwnsStructMemory

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 57 · function

```
bool FStructOnScope::OwnsStructMemory() const
```

AST · строки 57–60

```
59 Возвращает OwnsMemory
```

<a id="sym-1259202"></a>

## FStructOnScope::GetStructMemory

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 62 · function

```
uint8 * FStructOnScope::GetStructMemory()
```

AST · строки 62–65

```
64 Возвращает SampleStructMemory
```

<a id="sym-1259203"></a>

## FStructOnScope::GetStructMemory

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 67 · function

```
const uint8 * FStructOnScope::GetStructMemory() const
```

AST · строки 67–70

```
69 Возвращает SampleStructMemory
```

<a id="sym-1259204"></a>

## FStructOnScope::GetStruct

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 72 · function

```
const UStruct * FStructOnScope::GetStruct() const
```

Возвращает результат ScriptStruct.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ScriptStruct.Get()
```

<a id="sym-1259205"></a>

## FStructOnScope::GetStructPtr

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 77 · function

```
TWeakObjectPtr<const UStruct> & FStructOnScope::GetStructPtr()
```

Границы Ctags · строки 77–80

```
79 Возвращает ScriptStruct
```

<a id="sym-1259206"></a>

## FStructOnScope::GetPackage

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 82 · prototype

```
UPackage * FStructOnScope::GetPackage() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247978)

<a id="sym-1259207"></a>

## FStructOnScope::SetPackage

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 83 · prototype

```
void FStructOnScope::SetPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247979)

<a id="sym-1259208"></a>

## FStructOnScope::IsValid

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 85 · function

```
bool FStructOnScope::IsValid() const
```

AST · строки 85–88

```
87 Возвращает ScriptStruct.IsValid() && SampleStructMemory
```

<a id="sym-1259209"></a>

## FStructOnScope::Destroy

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 90 · function

```
void FStructOnScope::Destroy()
```

AST · строки 90–111

```
92 Если (!OwnsMemory)
94   Завершает вызов без значения
97 Если (const UStruct* ScriptStructPtr = ScriptStruct.Get())
99   Если (SampleStructMemory)
101     Вызывает ScriptStructPtr->DestroyStruct(SampleStructMemory)
103   Записывает в ScriptStruct значение nullptr
106 Если (SampleStructMemory)
108   Вызывает FMemory::Free(SampleStructMemory)
109   Записывает в SampleStructMemory значение nullptr
```

<a id="sym-1259210"></a>

## FStructOnScope::Reset

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 113 · function

```
void FStructOnScope::Reset()
```

AST · строки 113–120

```
115 Вызывает Destroy()
117 Записывает в ScriptStruct значение nullptr
118 Записывает в SampleStructMemory значение nullptr
119 Записывает в OwnsMemory значение false
```

<a id="sym-1259211"></a>

## FStructOnScope::~FStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 122 · prototype

```
FStructOnScope::~FStructOnScope()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247977)

<a id="sym-1259212"></a>

## FStructOnScope::Initialize

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 125 · function

```
void FStructOnScope::Initialize(TWeakObjectPtr<const UStruct> InScriptStruct)
```

AST · строки 125–130

```
127 Вызывает Destroy()
128 Записывает в ScriptStruct значение InScriptStruct
129 Вызывает Initialize()
```

<a id="sym-1259213"></a>

## FStructOnScope::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 134 · prototype

```
void FStructOnScope::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247980)

Комментарий исходника

```
If the struct definition is still available and there is struct memory to read from,
add any object references in the struct data to the collector
```

<a id="sym-1259214"></a>

## TStructOnScope::TStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 144 · prototype

```
TStructOnScope::TStructOnScope()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259215"></a>

## TStructOnScope::~TStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 145 · prototype

```
TStructOnScope::~TStructOnScope()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259216"></a>

## TStructOnScope::TStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 147 · prototype

```
TStructOnScope::TStructOnScope(TStructOnScope && InOther)
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259217"></a>

## TStructOnScope::operator =

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 148 · prototype

```
TStructOnScope & TStructOnScope::operator =(TStructOnScope && InOther)
```

Явное объявление · строки 148–148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1259218"></a>

## TStructOnScope::TStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 151 · function

```
TStructOnScope::TStructOnScope(U && InStruct)
```

AST · строки 151–158

```
152 Инициализирует — : FStructOnScope(TBaseStructure<typename TRemoveReference<U>::Type>::Get())
154 Если (const UScriptStruct* ScriptStructPtr = ::Cast<UScriptStruct>(ScriptStruct.Get()))
156   Вызывает ScriptStructPtr->CopyScriptStruct(SampleStructMemory, &InStruct)
```

<a id="sym-1259219"></a>

## TStructOnScope::operator =

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 161 · function

```
TStructOnScope & TStructOnScope::operator =(U && InStruct)
```

Границы Ctags · строки 161–169

```
163 Вызывает Initialize(TBaseStructure<typename TRemoveReference<U>::Type>::Get())
164 Если (const UScriptStruct* ScriptStructPtr = ::Cast<UScriptStruct>(ScriptStruct.Get()))
166   Вызывает ScriptStructPtr->CopyScriptStruct(SampleStructMemory, &InStruct)
168 Возвращает *this
```

<a id="sym-1259220"></a>

## TStructOnScope::InitializeAs

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 178 · function

```
void TStructOnScope::InitializeAs(TArgs &&...InArgs)
```

AST · строки 178–188

```
180 Вызывает Destroy()
181 Если (UScriptStruct* ScriptStructPtr = TBaseStructure<U>::Get())
183   Записывает в ScriptStruct значение ScriptStructPtr
184   Записывает в SampleStructMemory значение (uint8*)FMemory::Malloc(ScriptStructPtr->GetStructureSize() ? ScriptStructPtr->GetStructureSize() : 1)
185   Операция — new (SampleStructMemory) U(Forward<TArgs>(InArgs)...)
186   Записывает в OwnsMemory значение true
```

<a id="sym-1259221"></a>

## TStructOnScope::InitializeFrom

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 195 · function

```
bool TStructOnScope::InitializeFrom(const FStructOnScope & InOther)
```

AST · строки 195–212

```
197 Если (const UScriptStruct* ScriptStructPtr = ::Cast<const UScriptStruct>(InOther.GetStruct()))
199   Если (ScriptStructPtr->IsChildOf(TBaseStructure<T>::Get()))
201     Вызывает Initialize(ScriptStructPtr)
202     Вызывает ScriptStructPtr->CopyScriptStruct(SampleStructMemory, InOther.GetStructMemory())
203     Возвращает true
206 Иначе
208   Вызывает Destroy()
209   Возвращает true
211 Возвращает false
```

<a id="sym-1259222"></a>

## TStructOnScope::InitializeFrom

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 219 · function

```
bool TStructOnScope::InitializeFrom(FStructOnScope && InOther)
```

AST · строки 219–239

```
221 Если (this == &InOther)
223   Возвращает true
225 Если (const UScriptStruct* ScriptStructPtr = ::Cast<const UScriptStruct>(InOther.GetStruct()))
227   Если (ScriptStructPtr->IsChildOf(TBaseStructure<T>::Get()) && InOther.OwnsStructMemory())
229     Записывает в *static_cast<FStructOnScope*>(this) значение MoveTemp(InOther)
230     Возвращает true
233 Иначе
235   Вызывает Destroy()
236   Возвращает true
238 Возвращает false
```

<a id="sym-1259223"></a>

## TStructOnScope::InitializeFromChecked

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 245 · function

```
void TStructOnScope::InitializeFromChecked(const FStructOnScope & InOther)
```

AST · строки 245–251

```
247 Если (!InitializeFrom(InOther))
249   Вызывает UE_LOGF(LogClass, Fatal, "Initialize of %ls to %ls failed", *InOther.GetStruct()->GetName(), *TBaseStructure<T>::Get()->GetName())
```

<a id="sym-1259224"></a>

## TStructOnScope::InitializeFromChecked

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 257 · function

```
void TStructOnScope::InitializeFromChecked(FStructOnScope && InOther)
```

AST · строки 257–263

```
259 Если (!InitializeFrom(MoveTemp(InOther)))
261   Вызывает UE_LOGF(LogClass, Fatal, "Initialize of %ls failed", *TBaseStructure<T>::Get()->GetName())
```

<a id="sym-1259225"></a>

## TStructOnScope::Get

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 265 · function

```
T * TStructOnScope::Get() const
```

AST · строки 265–268

```
267 Возвращает reinterpret_cast<T*>(SampleStructMemory)
```

<a id="sym-1259226"></a>

## TStructOnScope::operator ->

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 270 · function

```
T * TStructOnScope::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает Get()
```

<a id="sym-1259227"></a>

## TStructOnScope::operator bool

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 275 · function

```
TStructOnScope::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–278

```
277 Возвращает IsValid()
```

<a id="sym-1259228"></a>

## TStructOnScope::Cast

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 281 · function

```
U * TStructOnScope::Cast()
```

AST · строки 281–288

```
283 Если (GetStruct()->IsChildOf(TBaseStructure<U>::Get()))
285   Возвращает reinterpret_cast<U*>(SampleStructMemory)
287 Возвращает nullptr
```

<a id="sym-1259229"></a>

## TStructOnScope::Cast

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 291 · function

```
const U * TStructOnScope::Cast() const
```

AST · строки 291–294

```
293 Возвращает const_cast<TStructOnScope*>(this)->Cast<U>()
```

<a id="sym-1259230"></a>

## TStructOnScope::CastChecked

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 297 · function

```
U * TStructOnScope::CastChecked()
```

AST · строки 297–312

```
299 Объявляет — U* Result = nullptr;
300 Если (!IsValid())
302   Вызывает UE_LOGF(LogClass, Fatal, "Cast of nullptr to %ls failed", *TBaseStructure<U>::Get()->GetName())
303   Возвращает Result
306 Записывает в Result значение Cast<U>()
307 Если (!Result)
309   Вызывает UE_LOGF(LogClass, Fatal, "Cast of %ls to %ls failed", *TBaseStructure<T>::Get()->GetName(), *TBaseStructure<U>::Get()->GetName())
311 Возвращает Result
```

<a id="sym-1259231"></a>

## TStructOnScope::CastChecked

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 315 · function

```
const U * TStructOnScope::CastChecked() const
```

AST · строки 315–318

```
317 Возвращает const_cast<TStructOnScope*>(this)->CastChecked<U>()
```

<a id="sym-1259232"></a>

## TStructOnScope::Serialize

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 320 · function

```
void TStructOnScope::Serialize(FArchive & Ar)
```

AST · строки 320–354

```
322 Если (Ar.IsLoading())
324   Объявляет — FString StructPath;
325   Операция — Ar << StructPath
326   Если (!StructPath.IsEmpty())
328     Объявляет — UScriptStruct* ScriptStructPtr = FindObject<UScriptStruct>(nullptr, *StructPath, EFindObjectFlags::None);
329     Если (ScriptStructPtr == nullptr || !ScriptStructPtr->IsChildOf(TBaseStructure<T>::Get()))
331       Вызывает Ar.SetError()
332       Завершает вызов без значения
334     Записывает в ScriptStruct значение ScriptStructPtr
335     Вызывает Initialize()
336     Вызывает ScriptStructPtr->SerializeItem(Ar, SampleStructMemory, nullptr)
340 Иначе
342   Объявляет — FString StructPath;
343   Если (UScriptStruct* ScriptStructPtr = const_cast<UScriptStruct*>(::Cast<UScriptStruct>(ScriptStruct.Get())))
345     Записывает в StructPath значение ScriptStructPtr->GetPathName()
346     Операция — Ar << StructPath
347     Вызывает ScriptStructPtr->SerializeItem(Ar, SampleStructMemory, nullptr)
349   Иначе
351     Операция — Ar << StructPath
```

<a id="sym-1259233"></a>

## MakeStructOnScope

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 373 · function

```
TStructOnScope<T> MakeStructOnScope(TArgs &&...Args)
```

AST · строки 373–378

```
375 Объявляет — TStructOnScope<T> Struct;
376 Вызывает Struct.template InitializeAs<U>(Forward<TArgs>(Args)...)
377 Возвращает Struct
```

<a id="sym-1259234"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/StructOnScope.h, строка 381 · function

```
FArchive & operator <<(FArchive & Ar,TStructOnScope<T> & Struct)
```

Границы Ctags · строки 381–385

```
383 Вызывает Struct.Serialize(Ar)
384 Возвращает Ar
```

<a id="sym-1259235"></a>

## UE::FStructPostLoadContext::FAnnotation::IsDefault

Source/Runtime/CoreUObject/Public/UObject/StructPostLoadContext.h, строка 25 · function

```
bool UE::FStructPostLoadContext::FAnnotation::IsDefault() const
```

AST · строки 25–28

```
27 Возвращает !bHasInvalidPropertyPathName && StructPaths.Num() == 0
```

<a id="sym-1259236"></a>

## UE::FStructPostLoadContext::Get

Source/Runtime/CoreUObject/Public/UObject/StructPostLoadContext.h, строка 38 · prototype

```
FStructPostLoadContext & UE::FStructPostLoadContext::Get()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247981)

<a id="sym-1259237"></a>

## UE::FStructPostLoadContext::RequestPostLoad

Source/Runtime/CoreUObject/Public/UObject/StructPostLoadContext.h, строка 41 · prototype

```
bool UE::FStructPostLoadContext::RequestPostLoad(TNotNull<const FUObjectSerializeContext * > Context)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247982)

Комментарий исходника

```
A struct request a post load.
```

<a id="sym-1259238"></a>

## UE::FStructPostLoadContext::GetAndRemoveRequest

Source/Runtime/CoreUObject/Public/UObject/StructPostLoadContext.h, строка 44 · function

```
FAnnotation UE::FStructPostLoadContext::GetAndRemoveRequest(TNotNull<const UObjectBase * > Object)
```

Возвращает результат Annotations.GetAndRemoveAnnotation с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Annotations.GetAndRemoveAnnotation(Object)
```

<a id="sym-1259239"></a>

## UE::FStructPostLoadContext::OnPostLoad

Source/Runtime/CoreUObject/Public/UObject/StructPostLoadContext.h, строка 50 · prototype

```
void UE::FStructPostLoadContext::OnPostLoad(TNotNull<UObjectBase * > Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247983)

Комментарий исходника

```
Run the PostLoad on any request for the object.
```

<a id="sym-1259240"></a>

## FTemplateString::IsValid

Source/Runtime/CoreUObject/Public/UObject/TemplateString.h, строка 32 · prototype

```
bool FTemplateString::IsValid(const TArray<FString> & InValidArgs={}) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248007)

Комментарий исходника

```
Returns validity based on brace matching, and if provided, arg presence in ValidArgs.
```

<a id="sym-1259241"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 29 · prototype

```
FTextProperty::FTextProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1259242"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 31 · function

```
FTextProperty::FTextProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 31–31

```
31 Инициализирует — : FTextProperty(InOwner, InName)
31 Пустое тело функции.
```

<a id="sym-1259243"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 38 · prototype

```
FTextProperty::FTextProperty(FFieldVariant InOwner,const UECodeGen_Private::FTextPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248009)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1259244"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 41 · function

```
FTextProperty::FTextProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 41–44

```
42 Инициализирует — : Super(InBaseParams)
43 Пустое тело функции.
```

<a id="sym-1259245"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 48 · prototype

```
FTextProperty::FTextProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248010)

<a id="sym-1259246"></a>

## FTextProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 52 · prototype

```
EConvertFromTypeResult FTextProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248011)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1259247"></a>

## FTextProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 53 · prototype

```
bool FTextProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248014)

<a id="sym-1259248"></a>

## FTextProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 54 · prototype

```
void FTextProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248015)

<a id="sym-1259249"></a>

## FTextProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 56 · prototype

```
void FTextProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248016)

<a id="sym-1259250"></a>

## FTextProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 57 · prototype

```
const TCHAR * FTextProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248019)

<a id="sym-1259251"></a>

## FTextProperty::Identical_Implementation

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 67 · prototype

```
bool FTextProperty::Identical_Implementation(const FText & A,const FText & B,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248012)

<a id="sym-1259252"></a>

## FTextProperty::Identical_Implementation

Source/Runtime/CoreUObject/Public/UObject/TextProperty.h, строка 68 · prototype

```
bool FTextProperty::Identical_Implementation(const FText & A,const FText & B,uint32 PortFlags,EIdenticalLexicalCompareMethod LexicalCompareMethod)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248013)

<a id="sym-1259253"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 41 · function

```
FTopLevelAssetPath::FTopLevelAssetPath()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1259254"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 42 · function

```
FTopLevelAssetPath::FTopLevelAssetPath(TYPE_OF_NULLPTR)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1259255"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 45 · function

```
FTopLevelAssetPath::FTopLevelAssetPath(FName InPackageName,FName InAssetName)
```

Передаёт управление TrySetPath с аргументами InPackageName, InAssetName. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TrySetPath(InPackageName, InAssetName)
```

<a id="sym-1259256"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 51 · function

```
FTopLevelAssetPath::FTopLevelAssetPath(const FString & Path)
```

AST · строки 51–51

```
51 Вызывает TrySetPath(FStringView(Path))
```

<a id="sym-1259257"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 53 · function

```
FTopLevelAssetPath::FTopLevelAssetPath(TStringView<CharType> Path)
```

Передаёт управление TrySetPath с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает TrySetPath(Path)
```

<a id="sym-1259258"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 55 · function

```
FTopLevelAssetPath::FTopLevelAssetPath(const CharType * Path)
```

AST · строки 55–55

```
55 Вызывает TrySetPath(TStringView<CharType>(Path))
```

<a id="sym-1259259"></a>

## FTopLevelAssetPath::FTopLevelAssetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 58 · function

```
FTopLevelAssetPath::FTopLevelAssetPath(const UObject * InObject)
```

Передаёт управление TrySetPath с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает TrySetPath(InObject)
```

<a id="sym-1259260"></a>

## FTopLevelAssetPath::operator =

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 61 · function

```
FTopLevelAssetPath & FTopLevelAssetPath::operator =(const FString & Path)
```

Границы Ctags · строки 61–61

```
61 Вызывает TrySetPath(FStringView(Path))
61 Возвращает *this
```

<a id="sym-1259261"></a>

## FTopLevelAssetPath::operator =

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 63 · function

```
FTopLevelAssetPath & FTopLevelAssetPath::operator =(TStringView<CharType> Path)
```

Границы Ctags · строки 63–63

```
63 Вызывает TrySetPath(Path)
63 Возвращает *this
```

<a id="sym-1259262"></a>

## FTopLevelAssetPath::operator =

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 65 · function

```
FTopLevelAssetPath & FTopLevelAssetPath::operator =(const CharType * Path)
```

Границы Ctags · строки 65–65

```
65 Вызывает TrySetPath(TStringView<CharType>(Path))
65 Возвращает *this
```

<a id="sym-1259263"></a>

## FTopLevelAssetPath::operator =

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 66 · function

```
FTopLevelAssetPath & FTopLevelAssetPath::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 66–66

```
66 Вызывает Reset()
66 Возвращает *this
```

<a id="sym-1259264"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 69 · prototype

```
bool FTopLevelAssetPath::TrySetPath(FName InPackageName,FName InAssetName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248026)

Комментарий исходника

```
Sets asset path of this reference based on components.
```

<a id="sym-1259265"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 71 · prototype

```
bool FTopLevelAssetPath::TrySetPath(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248027)

Комментарий исходника

```
Sets asset path to path of existing object. Sets an empty path and returns false if the object is not a package or the direct inner of a package.
```

<a id="sym-1259266"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 73 · prototype

```
bool FTopLevelAssetPath::TrySetPath(FWideStringView Path)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248028)

Комментарий исходника

```
Sets asset path of this reference based on a string path. Resets this object and returns false if the string is empty or does not represent a top level asset path.
```

<a id="sym-1259267"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 74 · prototype

```
bool FTopLevelAssetPath::TrySetPath(FUtf8StringView Path)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248029)

<a id="sym-1259268"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 75 · prototype

```
bool FTopLevelAssetPath::TrySetPath(FAnsiStringView Path)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248030)

<a id="sym-1259269"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 77 · function

```
bool FTopLevelAssetPath::TrySetPath(const CharType * Path)
```

AST · строки 77–77

```
77 Возвращает TrySetPath(TStringView<CharType>(Path))
```

<a id="sym-1259270"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 78 · function

```
bool FTopLevelAssetPath::TrySetPath(const FString & Path)
```

AST · строки 78–78

```
78 Возвращает TrySetPath(FStringView(Path))
```

<a id="sym-1259271"></a>

## FTopLevelAssetPath::RemapPackage

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 81 · prototype

```
bool FTopLevelAssetPath::RemapPackage(FName OldPackageName,FName NewPackageName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248025)

Комментарий исходника

```
Remap the package to handle renames.
```

<a id="sym-1259272"></a>

## FTopLevelAssetPath::GetPackageName

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 84 · function

```
FName FTopLevelAssetPath::GetPackageName() const
```

AST · строки 84–84

```
84 Возвращает PackageName
```

<a id="sym-1259273"></a>

## FTopLevelAssetPath::GetAssetName

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 87 · function

```
FName FTopLevelAssetPath::GetAssetName() const
```

AST · строки 87–87

```
87 Возвращает AssetName
```

<a id="sym-1259274"></a>

## FTopLevelAssetPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 90 · prototype

```
void FTopLevelAssetPath::AppendString(FWideStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248020)

Комментарий исходника

```
Append the full asset path (e.g. '/Path/To/Package.AssetName') to the string builder.
```

<a id="sym-1259275"></a>

## FTopLevelAssetPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 91 · prototype

```
void FTopLevelAssetPath::AppendString(FUtf8StringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248021)

<a id="sym-1259276"></a>

## FTopLevelAssetPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 93 · prototype

```
void FTopLevelAssetPath::AppendString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248022)

Комментарий исходника

```
Append the full asset path (e.g. '/Path/To/Package.AssetName') to the string.
```

<a id="sym-1259277"></a>

## FTopLevelAssetPath::ToString

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 96 · prototype

```
FString FTopLevelAssetPath::ToString() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248023)

Комментарий исходника

```
Return the full asset path (e.g. '/Path/To/Package.AssetName') as a string.
```

<a id="sym-1259278"></a>

## FTopLevelAssetPath::ToString

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 98 · prototype

```
void FTopLevelAssetPath::ToString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248024)

Комментарий исходника

```
Copy the full asset path (e.g. '/Path/To/Package.AssetName') into the provided string.
```

<a id="sym-1259279"></a>

## FTopLevelAssetPath::IsValid

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 101 · function

```
bool FTopLevelAssetPath::IsValid() const
```

AST · строки 101–104

```
103 Возвращает !PackageName.IsNone()
```

<a id="sym-1259280"></a>

## FTopLevelAssetPath::IsNull

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 107 · function

```
bool FTopLevelAssetPath::IsNull() const
```

Возвращает результат PackageName.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает PackageName.IsNone()
```

<a id="sym-1259281"></a>

## FTopLevelAssetPath::Reset

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 113 · function

```
void FTopLevelAssetPath::Reset()
```

AST · строки 113–116

```
115 Записывает в PackageName значение AssetName = FName()
```

<a id="sym-1259282"></a>

## FTopLevelAssetPath::operator ==

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 118 · function

```
bool FTopLevelAssetPath::operator ==(FTopLevelAssetPath const & Other) const
```

AST · строки 118–121

```
120 Возвращает PackageName == Other.PackageName && AssetName == Other.AssetName
```

<a id="sym-1259283"></a>

## FTopLevelAssetPath::operator !=

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 124 · function

```
bool FTopLevelAssetPath::operator !=(FTopLevelAssetPath const & Other) const
```

AST · строки 124–127

```
126 Возвращает !(*this == Other)
```

<a id="sym-1259284"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 130 · function

```
FArchive & operator <<(FArchive & Ar,FTopLevelAssetPath & Path)
```

Границы Ctags · строки 130–133

```
132 Возвращает Ar << Path.PackageName << Path.AssetName
```

<a id="sym-1259285"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 136 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FTopLevelAssetPath & Path)
```

AST · строки 136–140

```
138 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
139 Операция — Record << SA_VALUE(TEXT("PackageName"), Path.PackageName) << SA_VALUE(TEXT("AssetName"), Path.AssetName)
```

<a id="sym-1259286"></a>

## FTopLevelAssetPath::Compare

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 143 · function

```
int32 FTopLevelAssetPath::Compare(const FTopLevelAssetPath & Other) const
```

AST · строки 143–150

```
145 Если (int32 Diff = PackageName.Compare(Other.PackageName))
147   Возвращает Diff
149 Возвращает AssetName.Compare(Other.AssetName)
```

<a id="sym-1259287"></a>

## FTopLevelAssetPath::CompareFast

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 153 · function

```
int32 FTopLevelAssetPath::CompareFast(const FTopLevelAssetPath & Other) const
```

AST · строки 153–160

```
155 Если (int32 Diff = PackageName.CompareIndexes(Other.PackageName))
157   Возвращает Diff
159 Возвращает AssetName.CompareIndexes(Other.AssetName)
```

<a id="sym-1259288"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 162 · function

```
uint32 GetTypeHash(FTopLevelAssetPath const & This)
```

AST · строки 162–165

```
164 Возвращает HashCombineFast(GetTypeHash(This.PackageName), GetTypeHash(This.AssetName))
```

<a id="sym-1259289"></a>

## FTopLevelAssetPath::ExportTextItem

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 167 · prototype

```
bool FTopLevelAssetPath::ExportTextItem(FString & ValueStr,FTopLevelAssetPath const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248031)

<a id="sym-1259290"></a>

## FTopLevelAssetPath::ImportTextItem

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 168 · prototype

```
bool FTopLevelAssetPath::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248036)

<a id="sym-1259291"></a>

## FTopLevelAssetPath::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 169 · prototype

```
bool FTopLevelAssetPath::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248037)

<a id="sym-1259292"></a>

## FTopLevelAssetPath::WriteCompactBinary

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 171 · prototype

```
void FTopLevelAssetPath::WriteCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248039)

<a id="sym-1259293"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 173 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FTopLevelAssetPath & Path)
```

Границы Ctags · строки 173–177

```
175 Вызывает Path.WriteCompactBinary(Writer)
176 Возвращает Writer
```

<a id="sym-1259294"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 190 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,const FTopLevelAssetPath & Path)
```

Границы Ctags · строки 190–194

```
192 Вызывает Path.AppendString(Builder)
193 Возвращает Builder
```

<a id="sym-1259295"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 196 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,const FTopLevelAssetPath & Path)
```

Границы Ctags · строки 196–200

```
198 Вызывает Path.AppendString(Builder)
199 Возвращает Builder
```

<a id="sym-1259296"></a>

## FTopLevelAssetPathFastLess::operator ()

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 205 · function

```
UE_FORCEINLINE_HINT bool FTopLevelAssetPathFastLess::operator ()(const FTopLevelAssetPath & A,const FTopLevelAssetPath & B) const
```

AST · строки 205–208

```
207 Возвращает A.CompareFast(B) < 0
```

<a id="sym-1259297"></a>

## FTopLevelAssetPathLexicalLess::operator ()

Source/Runtime/CoreUObject/Public/UObject/TopLevelAssetPath.h, строка 214 · function

```
UE_FORCEINLINE_HINT bool FTopLevelAssetPathLexicalLess::operator ()(const FTopLevelAssetPath & A,const FTopLevelAssetPath & B) const
```

AST · строки 214–217

```
216 Возвращает A.Compare(B) < 0
```

<a id="sym-1259298"></a>

## FUObjectAllocator::DisablePersistentAllocator

Source/Runtime/CoreUObject/Public/UObject/UObjectAllocator.h, строка 22 · prototype

```
void FUObjectAllocator::DisablePersistentAllocator()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248041)

Комментарий исходника

```
Disables allocation of objects from the persistend allocator
Needed by the Editor to be able to clean up all objects
```

<a id="sym-1259299"></a>

## FUObjectAllocator::AllocateUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectAllocator.h, строка 33 · prototype

```
UObjectBase * FUObjectAllocator::AllocateUObject(int32 Size,int32 Alignment,bool bAllowPermanent,int32 OffsetToObject=0)
```

Комментарий исходника

```
Allocates a UObjectBase from the free store or the permanent object pool

@param Size size of uobject to allocate
@param Alignment alignment of uobject to allocate
@param bAllowPermanent if true, allow allocation in the permanent object pool, if it fits
@param OffsetToObject offset of where the UObjectBase* starts. Should be a positive value to create memory in front of returned pointer
@return newly allocated UObjectBase (not really a UObjectBase yet, no constructor like thing has been called).
```

<a id="sym-1259300"></a>

## FUObjectAllocator::FreeUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectAllocator.h, строка 41 · prototype

```
void FUObjectAllocator::FreeUObject(UObjectBase * Object,int32 OffsetToObject=0) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248043)

Комментарий исходника

```
Returns a UObjectBase to the free store, unless it is in the permanent object pool

@param Object object to free
@param OffsetToObject offset to Object in allocation. Should match the value sent into AllocateUObject
```

<a id="sym-1259301"></a>

## FPermanentObjectPoolExtents::FPermanentObjectPoolExtents

Source/Runtime/CoreUObject/Public/UObject/UObjectAllocator.h, строка 51 · function

```
FPermanentObjectPoolExtents::FPermanentObjectPoolExtents(const FPersistentLinearAllocatorExtends & InAllocatorExtends=GPersistentLinearAllocatorExtends)
```

Границы Ctags · строки 51–54

```
54 Пустое тело функции.
```

<a id="sym-1259302"></a>

## FPermanentObjectPoolExtents::Contains

Source/Runtime/CoreUObject/Public/UObject/UObjectAllocator.h, строка 56 · function

```
bool FPermanentObjectPoolExtents::Contains(const UObjectBase * Object) const
```

AST · строки 56–59

```
58 Возвращает reinterpret_cast<uint64>(Object) - Address < Size
```

<a id="sym-1259303"></a>

## FUObjectAnnotationSparse::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 42 · function

```
void FUObjectAnnotationSparse::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

AST с фрагментами · строки 42–56

```
44 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
45   Если (!bAutoRemove)
47     Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_ReadOnly);
49     Вызывает check(!AnnotationMap.Find(Object))
51   Фрагмент с неоднозначным синтаксисом — else
54 Вызывает RemoveAnnotation(Object)
```

<a id="sym-1259304"></a>

## FUObjectAnnotationSparse::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 58 · function

```
void FUObjectAnnotationSparse::OnUObjectArrayShutdown()
```

AST · строки 58–62

```
60 Вызывает RemoveAllAnnotations()
61 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259305"></a>

## FUObjectAnnotationSparse::FUObjectAnnotationSparse

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 67 · function

```
FUObjectAnnotationSparse::FUObjectAnnotationSparse()
```

AST · строки 67–71

```
70 Вызывает check(TAnnotation().IsDefault())
```

<a id="sym-1259306"></a>

## FUObjectAnnotationSparse::~FUObjectAnnotationSparse

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 76 · function

```
FUObjectAnnotationSparse::~FUObjectAnnotationSparse()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259307"></a>

## FUObjectAnnotationSparse::AddAnnotationInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 83 · function

```
void FUObjectAnnotationSparse::AddAnnotationInternal(const UObjectBase * Object,T && Annotation)
```

AST с фрагментами · строки 83–115

```
85 Вызывает check(Object)
86 Объявляет — bool bProcessRegistration = false;
87 Объявляет — TAnnotation LocalAnnotation = Forward<T>(Annotation);
88 Если (LocalAnnotation.IsDefault())
90   Вызывает RemoveAnnotation(Object)
92 Иначе
94   Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_Write);
95   Объявляет — const bool bWasEmpty = (AnnotationMap.Num() == 0);
97   Вызывает AnnotationMap.Add(Object, LocalAnnotation)
99   Если (bWasEmpty)
102     Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
103       Если (bAutoRemove)
103         Операция — 
106     Записывает в bProcessRegistration значение true
111 Если (bProcessRegistration)
113   Вызывает ProcessRegistration()
```

<a id="sym-1259308"></a>

## FUObjectAnnotationSparse::ProcessRegistration

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 117 · function

```
void FUObjectAnnotationSparse::ProcessRegistration()
```

AST с фрагментами · строки 117–145

```
122 Вызывает GUObjectArray.LockUObjectDeleteListeners()
123 Операция — ON_SCOPE_EXIT { GUObjectArray.UnlockUObjectDeleteListeners(); }
128 Объявляет — UE::TWriteScopeLock AnnotationMapLock(AnnotationMapCritical);
129 Если (AnnotationMap.Num() == 0)
131   Если (bRegistered)
133     Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
134     Записывает в bRegistered значение false
137 Иначе
139   Если (!bRegistered)
141     Вызывает GUObjectArray.AddUObjectDeleteListener(this)
142     Записывает в bRegistered значение true
```

<a id="sym-1259309"></a>

## FUObjectAnnotationSparse::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 153 · function

```
void FUObjectAnnotationSparse::AddAnnotation(const UObjectBase * Object,TAnnotation && Annotation)
```

AST · строки 153–156

```
155 Вызывает AddAnnotationInternal(Object, MoveTemp(Annotation))
```

<a id="sym-1259310"></a>

## FUObjectAnnotationSparse::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 158 · function

```
void FUObjectAnnotationSparse::AddAnnotation(const UObjectBase * Object,const TAnnotation & Annotation)
```

Передаёт управление AddAnnotationInternal с аргументами Object, Annotation. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает AddAnnotationInternal(Object, Annotation)
```

<a id="sym-1259311"></a>

## FUObjectAnnotationSparse::GetAndRemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 168 · function

```
TAnnotation FUObjectAnnotationSparse::GetAndRemoveAnnotation(const UObjectBase * Object)
```

AST с фрагментами · строки 168–197

```
170 Вызывает check(Object)
171 Объявляет — bool bProcessRegistration = false;
173 Объявляет — TAnnotation Result;
175 Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_Write);
176 Объявляет — const bool bHadElements = (AnnotationMap.Num() > 0);
177 Вызывает AnnotationMap.RemoveAndCopyValue(Object, Result)
178 Объявляет — const bool bIsNowEmpty = (AnnotationMap.Num() == 0);
180 Если (bHadElements && bIsNowEmpty)
183   Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
184     Если (bAutoRemove)
184       Операция — 
187   Записывает в bProcessRegistration значение true
192 Если (bProcessRegistration)
194   Вызывает ProcessRegistration()
196 Возвращает Result
```

<a id="sym-1259312"></a>

## FUObjectAnnotationSparse::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 203 · function

```
void FUObjectAnnotationSparse::RemoveAnnotation(const UObjectBase * Object)
```

AST с фрагментами · строки 203–230

```
205 Вызывает check(Object)
206 Объявляет — bool bProcessRegistration = false;
209 Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_Write);
210 Объявляет — const bool bHadElements = (AnnotationMap.Num() > 0);
211 Вызывает AnnotationMap.Remove(Object)
212 Объявляет — const bool bIsNowEmpty = (AnnotationMap.Num() == 0);
214 Если (bHadElements && bIsNowEmpty)
217   Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
218     Если (bAutoRemove)
218       Операция — 
221   Записывает в bProcessRegistration значение true
226 Если (bProcessRegistration)
228   Вызывает ProcessRegistration()
```

<a id="sym-1259313"></a>

## FUObjectAnnotationSparse::RemoveAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 235 · function

```
void FUObjectAnnotationSparse::RemoveAllAnnotations()
```

AST с фрагментами · строки 235–260

```
237 Объявляет — bool bProcessRegistration = false;
240 Объявляет — const bool bHadElements = (AnnotationMap.Num() > 0);
241 Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_Write);
242 Вызывает AnnotationMap.Empty()
244 Если (bHadElements)
247   Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
248     Если (bAutoRemove)
248       Операция — 
251   Записывает в bProcessRegistration значение true
256 Если (bProcessRegistration)
258   Вызывает ProcessRegistration()
```

<a id="sym-1259314"></a>

## FUObjectAnnotationSparse::GetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 267 · function

```
TAnnotation FUObjectAnnotationSparse::GetAnnotation(const UObjectBase * Object)
```

AST · строки 267–274

```
269 Вызывает check(Object)
271 Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_ReadOnly);
272 Объявляет — TAnnotation* Entry = AnnotationMap.Find(Object);
273 Возвращает Entry ? *Entry : TAnnotation()
```

<a id="sym-1259315"></a>

## FUObjectAnnotationSparse::GetAnnotationMap

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 280 · function

```
const TMap<const UObjectBase *,TAnnotation> & FUObjectAnnotationSparse::GetAnnotationMap() const
```

Границы Ctags · строки 280–283

```
282 Возвращает AnnotationMap
```

<a id="sym-1259316"></a>

## FUObjectAnnotationSparse::Reserve

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 288 · function

```
void FUObjectAnnotationSparse::Reserve(int32 ExpectedNumElements)
```

AST · строки 288–292

```
290 Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_Write);
291 Вызывает AnnotationMap.Empty(ExpectedNumElements)
```

<a id="sym-1259317"></a>

## FUObjectAnnotationSparse::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 294 · function

```
SIZE_T FUObjectAnnotationSparse::GetAllocatedSize() const
```

AST · строки 294–298

```
296 Объявляет — UE::TRWScopeLock AnnotationMapLock(AnnotationMapCritical, SLT_ReadOnly);
297 Возвращает AnnotationMap.GetAllocatedSize()
```

<a id="sym-1259318"></a>

## FUObjectAnnotationSparseSearchable::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 339 · function

```
void FUObjectAnnotationSparseSearchable::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

Передаёт управление RemoveAnnotation с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает RemoveAnnotation(Object)
```

<a id="sym-1259319"></a>

## FUObjectAnnotationSparseSearchable::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 344 · function

```
void FUObjectAnnotationSparseSearchable::OnUObjectArrayShutdown()
```

AST · строки 344–348

```
346 Вызывает RemoveAllAnnotations()
347 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259320"></a>

## FUObjectAnnotationSparseSearchable::~FUObjectAnnotationSparseSearchable

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 353 · function

```
FUObjectAnnotationSparseSearchable::~FUObjectAnnotationSparseSearchable()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259321"></a>

## FUObjectAnnotationSparseSearchable::Find

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 364 · function

```
UObject * FUObjectAnnotationSparseSearchable::Find(const TAnnotation & Annotation)
```

AST · строки 364–369

```
366 Объявляет — UE::TScopeLock InverseAnnotationMapLock(InverseAnnotationMapCritical);
367 Вызывает checkSlow(!Annotation.IsDefault())
368 Возвращает (UObject*)InverseAnnotationMap.FindRef(Annotation)
```

<a id="sym-1259322"></a>

## FUObjectAnnotationSparseSearchable::AddAnnotationInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 373 · function

```
void FUObjectAnnotationSparseSearchable::AddAnnotationInternal(const UObjectBase * Object,T && Annotation)
```

AST · строки 373–392

```
375 Объявляет — UE::TScopeLock InverseAnnotationMapLock(InverseAnnotationMapCritical);
376 Если (Annotation.IsDefault())
378   Вызывает RemoveAnnotation(Object)
380 Иначе
382   Объявляет — TAnnotation ExistingAnnotation = this->GetAnnotation(Object);
383   Объявляет — int32 NumExistingRemoved = InverseAnnotationMap.Remove(ExistingAnnotation);
384   Вызывает checkSlow(NumExistingRemoved == 0)
386   Вызывает Super::AddAnnotation(Object, Annotation)
388   Объявляет — int32 NumRemoved = InverseAnnotationMap.Remove(Annotation);
389   Вызывает checkSlow(NumRemoved == 0)
390   Вызывает InverseAnnotationMap.Add(Forward<T>(Annotation), Object)
```

<a id="sym-1259323"></a>

## FUObjectAnnotationSparseSearchable::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 403 · function

```
void FUObjectAnnotationSparseSearchable::AddAnnotation(const UObjectBase * Object,const TAnnotation & Annotation)
```

Передаёт управление AddAnnotationInternal с аргументами Object, Annotation. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает AddAnnotationInternal(Object, Annotation)
```

<a id="sym-1259324"></a>

## FUObjectAnnotationSparseSearchable::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 408 · function

```
void FUObjectAnnotationSparseSearchable::AddAnnotation(const UObjectBase * Object,TAnnotation && Annotation)
```

AST · строки 408–411

```
410 Вызывает AddAnnotationInternal(Object, MoveTemp(Annotation))
```

<a id="sym-1259325"></a>

## FUObjectAnnotationSparseSearchable::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 418 · function

```
void FUObjectAnnotationSparseSearchable::RemoveAnnotation(const UObjectBase * Object)
```

AST · строки 418–432

```
420 Объявляет — UE::TScopeLock InverseAnnotationMapLock(InverseAnnotationMapCritical);
421 Объявляет — TAnnotation Annotation = this->GetAndRemoveAnnotation(Object);
422 Если (Annotation.IsDefault())
425   Вызывает checkSlow(!InverseAnnotationMap.Find(Annotation))
427 Иначе
429   Объявляет — int32 NumRemoved = InverseAnnotationMap.Remove(Annotation);
430   Вызывает checkSlow(NumRemoved == 1)
```

<a id="sym-1259326"></a>

## FUObjectAnnotationSparseSearchable::RemoveAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 437 · function

```
void FUObjectAnnotationSparseSearchable::RemoveAllAnnotations()
```

AST · строки 437–442

```
439 Объявляет — UE::TScopeLock InverseAnnotationMapLock(InverseAnnotationMapCritical);
440 Вызывает Super::RemoveAllAnnotations()
441 Вызывает InverseAnnotationMap.Empty()
```

<a id="sym-1259327"></a>

## FUObjectAnnotationSparseSearchable::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 444 · function

```
SIZE_T FUObjectAnnotationSparseSearchable::GetAllocatedSize() const
```

AST · строки 444–447

```
446 Возвращает InverseAnnotationMap.GetAllocatedSize() + Super::GetAllocatedSize()
```

<a id="sym-1259328"></a>

## FBoolAnnotation::FBoolAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 464 · function

```
FBoolAnnotation::FBoolAnnotation()
```

AST · строки 464–467

```
464 Инициализирует — : Mark(false)
466 Пустое тело функции.
```

<a id="sym-1259329"></a>

## FBoolAnnotation::FBoolAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 472 · function

```
FBoolAnnotation::FBoolAnnotation(bool InMark)
```

AST · строки 472–475

```
472 Инициализирует — : Mark(InMark)
474 Пустое тело функции.
```

<a id="sym-1259330"></a>

## FBoolAnnotation::IsDefault

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 480 · function

```
UE_FORCEINLINE_HINT bool FBoolAnnotation::IsDefault()
```

Возвращает результат применения оператора ! к Mark.

AST · строки 480–483

```
482 Возвращает !Mark
```

<a id="sym-1259331"></a>

## FUObjectAnnotationSparseBool::Set

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 509 · function

```
UE_FORCEINLINE_HINT void FUObjectAnnotationSparseBool::Set(const UObjectBase * Object)
```

AST · строки 509–512

```
511 Вызывает this->AddAnnotation(Object,FBoolAnnotation(true))
```

<a id="sym-1259332"></a>

## FUObjectAnnotationSparseBool::Clear

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 518 · function

```
UE_FORCEINLINE_HINT void FUObjectAnnotationSparseBool::Clear(const UObjectBase * Object)
```

Передаёт управление this->RemoveAnnotation с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает this->RemoveAnnotation(Object)
```

<a id="sym-1259333"></a>

## FUObjectAnnotationSparseBool::ClearAll

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 527 · function

```
UE_FORCEINLINE_HINT void FUObjectAnnotationSparseBool::ClearAll()
```

Передаёт управление this->RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает this->RemoveAllAnnotations()
```

<a id="sym-1259334"></a>

## FUObjectAnnotationSparseBool::Get

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 537 · function

```
UE_FORCEINLINE_HINT bool FUObjectAnnotationSparseBool::Get(const UObjectBase * Object)
```

AST · строки 537–540

```
539 Возвращает this->GetAnnotation(Object).Mark
```

<a id="sym-1259335"></a>

## FUObjectAnnotationSparseBool::Reserve

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 545 · function

```
UE_FORCEINLINE_HINT void FUObjectAnnotationSparseBool::Reserve(int32 ExpectedNumElements)
```

AST · строки 545–548

```
547 Вызывает FUObjectAnnotationSparse<FBoolAnnotation,true>::Reserve(ExpectedNumElements)
```

<a id="sym-1259336"></a>

## FUObjectAnnotationSparseBool::Num

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 550 · function

```
UE_FORCEINLINE_HINT int32 FUObjectAnnotationSparseBool::Num() const
```

AST · строки 550–553

```
552 Возвращает this->GetAnnotationMap().Num()
```

<a id="sym-1259337"></a>

## FUObjectAnnotationChunked::TAnnotationChunk::TAnnotationChunk

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 579 · function

```
FUObjectAnnotationChunked::TAnnotationChunk::TAnnotationChunk()
```

AST · строки 579–582

```
580 Инициализирует — : Num(0) , Items(nullptr)
582 Пустое тело функции.
```

<a id="sym-1259338"></a>

## FUObjectAnnotationChunked::ExpandChunksToIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 603 · function

```
void FUObjectAnnotationChunked::ExpandChunksToIndex(int32 Index)
```

AST · строки 603–613

```
605 Вызывает check(Index >= 0)
606 Объявляет — int32 ChunkIndex = Index / NumAnnotationsPerChunk;
607 Если (ChunkIndex >= Chunks.Num())
609   Вызывает Chunks.AddZeroed(ChunkIndex + 1 - Chunks.Num())
611 Вызывает check(ChunkIndex < Chunks.Num())
612 Записывает в MaxAnnotations значение Chunks.Num() * NumAnnotationsPerChunk
```

<a id="sym-1259339"></a>

## FUObjectAnnotationChunked::AllocateAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 618 · function

```
TAnnotation & FUObjectAnnotationChunked::AllocateAnnotation(int32 Index)
```

Границы Ctags · строки 618–640

```
620 Вызывает ExpandChunksToIndex(Index)
622 Объявляет — const int32 ChunkIndex = Index / NumAnnotationsPerChunk;
623 Объявляет — const int32 WithinChunkIndex = Index % NumAnnotationsPerChunk;
625 Объявляет — TAnnotationChunk& Chunk = Chunks[ChunkIndex];
626 Если (!Chunk.Items)
628   Записывает в Chunk.Items значение new TAnnotation[NumAnnotationsPerChunk]
629   Обновляет CurrentAllocatedMemory операцией += с NumAnnotationsPerChunk * sizeof(TAnnotation)
630   Записывает в MaxAllocatedMemory значение FMath::Max(CurrentAllocatedMemory, MaxAllocatedMemory)
632 Если (Chunk.Items[WithinChunkIndex].IsDefault())
634   Операция — Chunk.Num++
635   Вызывает check(Chunk.Num <= NumAnnotationsPerChunk)
636   Операция — NumAnnotations++
639 Возвращает Chunk.Items[WithinChunkIndex]
```

<a id="sym-1259340"></a>

## FUObjectAnnotationChunked::FreeAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 645 · function

```
void FUObjectAnnotationChunked::FreeAnnotation(int32 Index)
```

AST · строки 645–679

```
647 Объявляет — const int32 ChunkIndex = Index / NumAnnotationsPerChunk;
648 Объявляет — const int32 WithinChunkIndex = Index % NumAnnotationsPerChunk;
650 Если (ChunkIndex >= Chunks.Num())
652   Завершает вызов без значения
655 Объявляет — TAnnotationChunk& Chunk = Chunks[ChunkIndex];
656 Если (!Chunk.Items)
658   Завершает вызов без значения
661 Если (Chunk.Items[WithinChunkIndex].IsDefault())
663   Завершает вызов без значения
666 Записывает в Chunk.Items[WithinChunkIndex] значение TAnnotation()
667 Операция — Chunk.Num--
668 Вызывает check(Chunk.Num >= 0)
669 Если (Chunk.Num == 0)
671   Операция — delete[] Chunk.Items
672   Записывает в Chunk.Items значение nullptr
673   Объявляет — const uint32 ChunkMemory = NumAnnotationsPerChunk * sizeof(TAnnotation);
674   Вызывает check(CurrentAllocatedMemory >= ChunkMemory)
675   Обновляет CurrentAllocatedMemory операцией -= с ChunkMemory
677 Операция — NumAnnotations--
678 Вызывает check(NumAnnotations >= 0)
```

<a id="sym-1259341"></a>

## FUObjectAnnotationChunked::FreeAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 684 · function

```
void FUObjectAnnotationChunked::FreeAllAnnotations()
```

AST · строки 684–695

```
686 Перебор — for (TAnnotationChunk& Chunk : Chunks)
688   Операция — delete[] Chunk.Items
690 Вызывает Chunks.Empty()
691 Записывает в NumAnnotations значение 0
692 Записывает в MaxAnnotations значение 0
693 Записывает в CurrentAllocatedMemory значение 0
694 Записывает в MaxAllocatedMemory значение 0
```

<a id="sym-1259342"></a>

## FUObjectAnnotationChunked::AddAnnotationInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 701 · function

```
void FUObjectAnnotationChunked::AddAnnotationInternal(int32 Index,T && Annotation)
```

AST с фрагментами · строки 701–724

```
703 Вызывает check(Index >= 0)
704 Если (Annotation.IsDefault())
706   Вызывает FreeAnnotation(Index)
708 Иначе
710   Если (NumAnnotations == 0 && Chunks.Num() == 0)
713     Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
714       Если (bAutoRemove)
714         Операция — 
717     Вызывает GUObjectArray.AddUObjectDeleteListener(this)
721   Объявляет — TAnnotation& NewAnnotation = AllocateAnnotation(Index);
722   Записывает в NewAnnotation значение Forward<T>(Annotation)
```

<a id="sym-1259343"></a>

## FUObjectAnnotationChunked::FUObjectAnnotationChunked

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 729 · function

```
FUObjectAnnotationChunked::FUObjectAnnotationChunked()
```

Границы Ctags · строки 729–735

```
734 Пустое тело функции.
```

<a id="sym-1259344"></a>

## FUObjectAnnotationChunked::~FUObjectAnnotationChunked

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 737 · function

```
FUObjectAnnotationChunked::~FUObjectAnnotationChunked()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259345"></a>

## FUObjectAnnotationChunked::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 750 · function

```
void FUObjectAnnotationChunked::AddAnnotation(const UObjectBase * Object,const TAnnotation & Annotation)
```

AST · строки 750–754

```
752 Вызывает check(Object)
753 Вызывает AddAnnotation(GUObjectArray.ObjectToIndex(Object), Annotation)
```

<a id="sym-1259346"></a>

## FUObjectAnnotationChunked::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 756 · function

```
void FUObjectAnnotationChunked::AddAnnotation(const UObjectBase * Object,TAnnotation && Annotation)
```

AST · строки 756–760

```
758 Вызывает check(Object)
759 Вызывает AddAnnotation(GUObjectArray.ObjectToIndex(Object), MoveTemp(Annotation))
```

<a id="sym-1259347"></a>

## FUObjectAnnotationChunked::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 768 · function

```
void FUObjectAnnotationChunked::AddAnnotation(int32 Index,const TAnnotation & Annotation)
```

AST · строки 768–772

```
770 Объявляет — UE::TWriteScopeLock AnnotationArrayLock(AnnotationArrayCritical);
771 Вызывает AddAnnotationInternal(Index, Annotation)
```

<a id="sym-1259348"></a>

## FUObjectAnnotationChunked::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 774 · function

```
void FUObjectAnnotationChunked::AddAnnotation(int32 Index,TAnnotation && Annotation)
```

AST · строки 774–778

```
776 Объявляет — UE::TWriteScopeLock AnnotationArrayLock(AnnotationArrayCritical);
777 Вызывает AddAnnotationInternal(Index, MoveTemp(Annotation))
```

<a id="sym-1259349"></a>

## FUObjectAnnotationChunked::AddOrGetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 780 · function

```
TAnnotation & FUObjectAnnotationChunked::AddOrGetAnnotation(const UObjectBase * Object,TFunctionRef<TAnnotation ()> NewAnnotationFn)
```

Границы Ctags · строки 780–784

```
782 Вызывает check(Object)
783 Возвращает AddOrGetAnnotation(GUObjectArray.ObjectToIndex(Object), NewAnnotationFn)
```

<a id="sym-1259350"></a>

## FUObjectAnnotationChunked::AddOrGetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 791 · function

```
TAnnotation & FUObjectAnnotationChunked::AddOrGetAnnotation(int32 Index,TFunctionRef<TAnnotation ()> NewAnnotationFn)
```

Границы Ctags с фрагментами · строки 791–827

```
793 Объявляет — UE::TWriteScopeLock AnnotationArrayLock(AnnotationArrayCritical);
795 Если (NumAnnotations == 0 && Chunks.Num() == 0)
798   Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
799     Если (bAutoRemove)
799       Операция — 
802   Вызывает GUObjectArray.AddUObjectDeleteListener(this)
806 Вызывает ExpandChunksToIndex(Index)
808 Объявляет — const int32 ChunkIndex = Index / NumAnnotationsPerChunk;
809 Объявляет — const int32 WithinChunkIndex = Index % NumAnnotationsPerChunk;
811 Объявляет — TAnnotationChunk& Chunk = Chunks[ChunkIndex];
812 Если (!Chunk.Items)
814   Записывает в Chunk.Items значение new TAnnotation[NumAnnotationsPerChunk]
815   Обновляет CurrentAllocatedMemory операцией += с NumAnnotationsPerChunk * sizeof(TAnnotation)
816   Записывает в MaxAllocatedMemory значение FMath::Max(CurrentAllocatedMemory, MaxAllocatedMemory)
818 Если (Chunk.Items[WithinChunkIndex].IsDefault())
820   Операция — Chunk.Num++
821   Вызывает check(Chunk.Num <= NumAnnotationsPerChunk)
822   Операция — NumAnnotations++
823   Записывает в Chunk.Items[WithinChunkIndex] значение NewAnnotationFn()
824   Вызывает check(!Chunk.Items[WithinChunkIndex].IsDefault())
826 Возвращает Chunk.Items[WithinChunkIndex]
```

<a id="sym-1259351"></a>

## FUObjectAnnotationChunked::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 834 · function

```
void FUObjectAnnotationChunked::RemoveAnnotation(const UObjectBase * Object)
```

AST · строки 834–838

```
836 Вызывает check(Object)
837 Вызывает RemoveAnnotation(GUObjectArray.ObjectToIndex(Object))
```

<a id="sym-1259352"></a>

## FUObjectAnnotationChunked::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 844 · function

```
void FUObjectAnnotationChunked::RemoveAnnotation(int32 Index)
```

AST · строки 844–848

```
846 Объявляет — UE::TWriteScopeLock AnnotationArrayLock(AnnotationArrayCritical);
847 Вызывает FreeAnnotation(Index)
```

<a id="sym-1259353"></a>

## FUObjectAnnotationChunked::GetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 855 · function

```
TAnnotation FUObjectAnnotationChunked::GetAnnotation(const UObjectBase * Object)
```

AST · строки 855–859

```
857 Вызывает check(Object)
858 Возвращает GetAnnotation(GUObjectArray.ObjectToIndex(Object))
```

<a id="sym-1259354"></a>

## FUObjectAnnotationChunked::GetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 866 · function

```
TAnnotation FUObjectAnnotationChunked::GetAnnotation(int32 Index)
```

AST с фрагментами · строки 866–890

```
868 Вызывает check(Index >= 0)
870 Объявляет — TAnnotation Result = TAnnotation();
872 Операция — UE_AUTORTFM_OPEN { UE::TReadScopeLock AnnotationArrayLock(AnnotationArrayCritical)
876 Объявляет — const int32 ChunkIndex = Index / NumAnnotationsPerChunk;
877 Если (ChunkIndex < Chunks.Num())
879   Объявляет — const int32 WithinChunkIndex = Index % NumAnnotationsPerChunk;
881   Объявляет — TAnnotationChunk& Chunk = Chunks[ChunkIndex];
882   Если (Chunk.Items != nullptr)
884     Записывает в Result значение Chunk.Items[WithinChunkIndex]
```

<a id="sym-1259355"></a>

## FUObjectAnnotationChunked::GetAnnotationCount

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 897 · function

```
UE_FORCEINLINE_HINT int32 FUObjectAnnotationChunked::GetAnnotationCount() const
```

AST · строки 897–900

```
899 Возвращает NumAnnotations
```

<a id="sym-1259356"></a>

## FUObjectAnnotationChunked::GetMaxAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 907 · function

```
UE_FORCEINLINE_HINT int32 FUObjectAnnotationChunked::GetMaxAnnotations() const
```

Границы Ctags · строки 907–910

```
909 Возвращает MaxAnnotations
```

<a id="sym-1259357"></a>

## FUObjectAnnotationChunked::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 918 · function

```
UE_FORCEINLINE_HINT bool FUObjectAnnotationChunked::IsValidIndex(int32 Index) const
```

AST · строки 918–921

```
920 Возвращает Index >= 0 && Index < MaxAnnotations
```

<a id="sym-1259358"></a>

## FUObjectAnnotationChunked::RemoveAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 926 · function

```
void FUObjectAnnotationChunked::RemoveAllAnnotations()
```

AST с фрагментами · строки 926–941

```
928 Объявляет — bool bHadAnnotations = (NumAnnotations > 0);
929 Объявляет — UE::TWriteScopeLock AnnotationArrayLock(AnnotationArrayCritical);
930 Вызывает FreeAllAnnotations()
931 Если (bHadAnnotations)
934   Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
935     Если (bAutoRemove)
935       Операция — 
938   Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259359"></a>

## FUObjectAnnotationChunked::TrimAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 946 · function

```
void FUObjectAnnotationChunked::TrimAnnotations()
```

AST · строки 946–960

```
948 Объявляет — UE::TWriteScopeLock AnnotationArrayLock(AnnotationArrayCritical);
949 Перебор — for (TAnnotationChunk& Chunk : Chunks)
951   Если (Chunk.Num == 0 && Chunk.Items)
953     Операция — delete[] Chunk.Items
954     Записывает в Chunk.Items значение nullptr
955     Объявляет — const uint32 ChunkMemory = NumAnnotationsPerChunk * sizeof(TAnnotationChunk);
956     Вызывает check(CurrentAllocatedMemory >= ChunkMemory)
957     Обновляет CurrentAllocatedMemory операцией -= с ChunkMemory
```

<a id="sym-1259360"></a>

## FUObjectAnnotationChunked::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 963 · function

```
SIZE_T FUObjectAnnotationChunked::GetAllocatedSize() const
```

AST · строки 963–974

```
965 Объявляет — SIZE_T AllocatedSize = Chunks.GetAllocatedSize();
966 Перебор — for (const TAnnotationChunk& Chunk : Chunks)
968   Если (Chunk.Items)
970     Обновляет AllocatedSize операцией += с NumAnnotationsPerChunk * sizeof(TAnnotation)
973 Возвращает AllocatedSize
```

<a id="sym-1259361"></a>

## FUObjectAnnotationChunked::GetMaxAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 977 · function

```
uint32 FUObjectAnnotationChunked::GetMaxAllocatedSize() const
```

AST · строки 977–980

```
979 Возвращает Chunks.GetAllocatedSize() + MaxAllocatedMemory
```

<a id="sym-1259362"></a>

## FUObjectAnnotationChunked::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 988 · function

```
void FUObjectAnnotationChunked::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

AST с фрагментами · строки 988–1001

```
990 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
991   Если (!bAutoRemove)
994     Вызывает check(Index >= MaxAnnotations || GetAnnotation(Index).IsDefault())
996   Фрагмент с неоднозначным синтаксисом — else
999 Вызывает RemoveAnnotation(Index)
```

<a id="sym-1259363"></a>

## FUObjectAnnotationChunked::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1003 · function

```
void FUObjectAnnotationChunked::OnUObjectArrayShutdown()
```

AST · строки 1003–1007

```
1005 Вызывает RemoveAllAnnotations()
1006 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259364"></a>

## FUObjectAnnotationDense::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1034 · function

```
void FUObjectAnnotationDense::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

AST с фрагментами · строки 1034–1047

```
1036 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1037   Если (!bAutoRemove)
1040     Вызывает check(Index >= AnnotationArray.Num() || AnnotationArray[Index].IsDefault())
1042   Фрагмент с неоднозначным синтаксисом — else
1045 Вызывает RemoveAnnotation(Index)
```

<a id="sym-1259365"></a>

## FUObjectAnnotationDense::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1049 · function

```
void FUObjectAnnotationDense::OnUObjectArrayShutdown()
```

AST · строки 1049–1053

```
1051 Вызывает RemoveAllAnnotations()
1052 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259366"></a>

## FUObjectAnnotationDense::~FUObjectAnnotationDense

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1058 · function

```
FUObjectAnnotationDense::~FUObjectAnnotationDense()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259367"></a>

## FUObjectAnnotationDense::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1069 · function

```
void FUObjectAnnotationDense::AddAnnotation(const UObjectBase * Object,const TAnnotation & Annotation)
```

AST · строки 1069–1073

```
1071 Вызывает check(Object)
1072 Вызывает AddAnnotation(GUObjectArray.ObjectToIndex(Object), Annotation)
```

<a id="sym-1259368"></a>

## FUObjectAnnotationDense::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1075 · function

```
void FUObjectAnnotationDense::AddAnnotation(const UObjectBase * Object,TAnnotation && Annotation)
```

AST · строки 1075–1079

```
1077 Вызывает check(Object)
1078 Вызывает AddAnnotation(GUObjectArray.ObjectToIndex(Object), MoveTemp(Annotation))
```

<a id="sym-1259369"></a>

## FUObjectAnnotationDense::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1087 · function

```
void FUObjectAnnotationDense::AddAnnotation(int32 Index,const TAnnotation & Annotation)
```

AST · строки 1087–1099

```
1089 Объявляет — bool bProcessRegistration = false;
1091 Объявляет — UE::TRWScopeLock AnnotationArrayLock(AnnotationArrayCritical, SLT_Write);
1092 Записывает в bProcessRegistration значение AddAnnotationInternal(Index, Annotation)
1095 Если (bProcessRegistration)
1097   Вызывает ProcessRegistration()
```

<a id="sym-1259370"></a>

## FUObjectAnnotationDense::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1101 · function

```
void FUObjectAnnotationDense::AddAnnotation(int32 Index,TAnnotation && Annotation)
```

AST · строки 1101–1113

```
1103 Объявляет — bool bProcessRegistration = false;
1105 Объявляет — UE::TRWScopeLock AnnotationArrayLock(AnnotationArrayCritical, SLT_Write);
1106 Записывает в bProcessRegistration значение AddAnnotationInternal(Index, MoveTemp(Annotation))
1109 Если (bProcessRegistration)
1111   Вызывает ProcessRegistration()
```

<a id="sym-1259371"></a>

## FUObjectAnnotationDense::ProcessRegistration

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1117 · function

```
void FUObjectAnnotationDense::ProcessRegistration()
```

AST с фрагментами · строки 1117–1145

```
1122 Вызывает GUObjectArray.LockUObjectDeleteListeners()
1123 Операция — ON_SCOPE_EXIT { GUObjectArray.UnlockUObjectDeleteListeners(); }
1128 Объявляет — UE::TWriteScopeLock AnnotationMapLock(AnnotationArrayCritical);
1129 Если (AnnotationArray.Num() == 0)
1131   Если (bRegistered)
1133     Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
1134     Записывает в bRegistered значение false
1137 Иначе
1139   Если (!bRegistered)
1141     Вызывает GUObjectArray.AddUObjectDeleteListener(this)
1142     Записывает в bRegistered значение true
```

<a id="sym-1259372"></a>

## FUObjectAnnotationDense::AddAnnotationInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1148 · function

```
bool FUObjectAnnotationDense::AddAnnotationInternal(int32 Index,T && Annotation)
```

AST с фрагментами · строки 1148–1182

```
1150 Объявляет — bool bProcessRegistration = false;
1152 Вызывает check(Index >= 0)
1153 Если (Annotation.IsDefault())
1155   Вызывает RemoveAnnotationInternal(Index)
1157 Иначе
1159   Если (AnnotationArray.Num() == 0)
1162     Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
1163       Если (bAutoRemove)
1163         Операция — 
1166     Записывает в bProcessRegistration значение true
1169   Если (Index >= AnnotationArray.Num())
1171     Объявляет — int32 AddNum = 1 + Index - AnnotationArray.Num();
1172     Объявляет — int32 Start = AnnotationArray.AddUninitialized(AddNum);
1173     Цикл с условием — while (AddNum--)
1175       Операция — new (AnnotationArray.GetData() + Start++) TAnnotation()
1178   Записывает в AnnotationArray[Index] значение Forward<T>(Annotation)
1181 Возвращает bProcessRegistration
```

<a id="sym-1259373"></a>

## FUObjectAnnotationDense::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1190 · function

```
void FUObjectAnnotationDense::RemoveAnnotation(const UObjectBase * Object)
```

AST · строки 1190–1194

```
1192 Вызывает check(Object)
1193 Вызывает RemoveAnnotation(GUObjectArray.ObjectToIndex(Object))
```

<a id="sym-1259374"></a>

## FUObjectAnnotationDense::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1200 · function

```
void FUObjectAnnotationDense::RemoveAnnotation(int32 Index)
```

AST · строки 1200–1204

```
1202 Объявляет — UE::TRWScopeLock AnnotationArrayLock(AnnotationArrayCritical, SLT_Write);
1203 Вызывает RemoveAnnotationInternal(Index)
```

<a id="sym-1259375"></a>

## FUObjectAnnotationDense::RemoveAnnotationInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1207 · function

```
void FUObjectAnnotationDense::RemoveAnnotationInternal(int32 Index)
```

AST · строки 1207–1214

```
1209 Вызывает check(Index >= 0)
1210 Если (Index < AnnotationArray.Num())
1212   Записывает в AnnotationArray[Index] значение TAnnotation()
```

<a id="sym-1259376"></a>

## FUObjectAnnotationDense::RemoveAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1221 · function

```
void FUObjectAnnotationDense::RemoveAllAnnotations()
```

AST с фрагментами · строки 1221–1241

```
1223 Объявляет — bool bProcessRegistration = false;
1225 Объявляет — UE::TRWScopeLock AnnotationArrayLock(AnnotationArrayCritical, SLT_Write);
1226 Объявляет — bool bHadElements = (AnnotationArray.Num() > 0);
1227 Вызывает AnnotationArray.Empty()
1228 Если (bHadElements)
1231   Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
1232     Если (bAutoRemove)
1232       Операция — 
1235   Записывает в bProcessRegistration значение true
1240 Вызывает ProcessRegistration()
```

<a id="sym-1259377"></a>

## FUObjectAnnotationDense::GetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1248 · function

```
TAnnotation FUObjectAnnotationDense::GetAnnotation(const UObjectBase * Object)
```

AST · строки 1248–1258

```
1250 Вызывает check(Object)
1251 Объявляет — int32 Index = GUObjectArray.ObjectToIndex(Object);
1255 Вызывает ensureAlwaysMsgf(Index >= 0, TEXT("Corrupt object with negative Index passed to GetAnnotation: Index == %d"), Index)
1256 Вызывает checkf(Index >= 0, TEXT("Failed GetAnnotation for Object '%s'"), *static_cast<const UObjectBaseUtility*>(Object)->GetPathName())
1257 Возвращает GetAnnotation(Index)
```

<a id="sym-1259378"></a>

## FUObjectAnnotationDense::GetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1265 · function

```
TAnnotation FUObjectAnnotationDense::GetAnnotation(int32 Index)
```

AST · строки 1265–1274

```
1267 Вызывает check(Index >= 0)
1268 Объявляет — UE::TRWScopeLock AnnotationArrayLock(AnnotationArrayCritical, SLT_ReadOnly);
1269 Если (Index < AnnotationArray.Num())
1271   Возвращает AnnotationArray[Index]
1273 Возвращает TAnnotation()
```

<a id="sym-1259379"></a>

## FUObjectAnnotationDense::GetAnnotationRef

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1282 · function

```
TAnnotation & FUObjectAnnotationDense::GetAnnotationRef(const UObjectBase * Object)
```

Границы Ctags · строки 1282–1286

```
1284 Вызывает check(Object)
1285 Возвращает GetAnnotationRef(GUObjectArray.ObjectToIndex(Object))
```

<a id="sym-1259380"></a>

## FUObjectAnnotationDense::GetAnnotationRef

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1295 · function

```
TAnnotation & FUObjectAnnotationDense::GetAnnotationRef(int32 Index)
```

Границы Ctags · строки 1295–1311

```
1297 Объявляет — bool bProcessRegistration = false;
1299 Объявляет — UE::TRWScopeLock AnnotationArrayLock(AnnotationArrayCritical, SLT_Write);
1300 Если (Index >= AnnotationArray.Num())
1302   Записывает в bProcessRegistration значение AddAnnotationInternal(Index, TAnnotation())
1306 Если (bProcessRegistration)
1308   Вызывает ProcessRegistration()
1310 Возвращает AnnotationArray[Index]
```

<a id="sym-1259381"></a>

## FUObjectAnnotationDense::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1314 · function

```
SIZE_T FUObjectAnnotationDense::GetAllocatedSize() const
```

Возвращает результат AnnotationArray.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1317

```
1316 Возвращает AnnotationArray.GetAllocatedSize()
```

<a id="sym-1259382"></a>

## FUObjectAnnotationDenseBool::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1348 · function

```
void FUObjectAnnotationDenseBool::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

Передаёт управление RemoveAnnotation с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 1348–1351

```
1350 Вызывает RemoveAnnotation(Index)
```

<a id="sym-1259383"></a>

## FUObjectAnnotationDenseBool::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1353 · function

```
void FUObjectAnnotationDenseBool::OnUObjectArrayShutdown()
```

AST · строки 1353–1357

```
1355 Вызывает RemoveAllAnnotations()
1356 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259384"></a>

## FUObjectAnnotationDenseBool::~FUObjectAnnotationDenseBool

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1362 · function

```
FUObjectAnnotationDenseBool::~FUObjectAnnotationDenseBool()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1362–1365

```
1364 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259385"></a>

## FUObjectAnnotationDenseBool::Set

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1372 · function

```
void FUObjectAnnotationDenseBool::Set(const UObjectBase * Object)
```

AST · строки 1372–1390

```
1374 Вызывает checkSlow(Object)
1375 Объявляет — int32 Index = GUObjectArray.ObjectToIndex(Object);
1376 Вызывает checkSlow(Index >= 0)
1377 Если (AnnotationArray.Num() == 0)
1379   Вызывает GUObjectArray.AddUObjectDeleteListener(this)
1381 Если (Index >= AnnotationArray.Num() * BitsPerElement)
1383   Объявляет — int32 AddNum = 1 + Index - AnnotationArray.Num() * BitsPerElement;
1384   Объявляет — int32 AddElements = (AddNum + BitsPerElement - 1) / BitsPerElement;
1385   Вызывает checkSlow(AddElements)
1386   Вызывает AnnotationArray.AddZeroed(AddElements)
1387   Вызывает checkSlow(Index < AnnotationArray.Num() * BitsPerElement)
1389 Обновляет AnnotationArray[Index / BitsPerElement] операцией |= с TBitType(TBitType(1) << (Index % BitsPerElement))
```

<a id="sym-1259386"></a>

## FUObjectAnnotationDenseBool::Clear

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1396 · function

```
void FUObjectAnnotationDenseBool::Clear(const UObjectBase * Object)
```

AST · строки 1396–1401

```
1398 Вызывает checkSlow(Object)
1399 Объявляет — int32 Index = GUObjectArray.ObjectToIndex(Object);
1400 Вызывает RemoveAnnotation(Index)
```

<a id="sym-1259387"></a>

## FUObjectAnnotationDenseBool::ClearAll

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1407 · function

```
UE_FORCEINLINE_HINT void FUObjectAnnotationDenseBool::ClearAll()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1407–1410

```
1409 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259388"></a>

## FUObjectAnnotationDenseBool::Get

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1417 · function

```
bool FUObjectAnnotationDenseBool::Get(const UObjectBase * Object)
```

AST · строки 1417–1427

```
1419 Вызывает checkSlow(Object)
1420 Объявляет — int32 Index = GUObjectArray.ObjectToIndex(Object);
1421 Вызывает checkSlow(Index >= 0)
1422 Если (Index < AnnotationArray.Num() * BitsPerElement)
1424   Возвращает !!(AnnotationArray[Index / BitsPerElement] & TBitType(TBitType(1) << (Index % BitsPerElement)))
1426 Возвращает false
```

<a id="sym-1259389"></a>

## FUObjectAnnotationDenseBool::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1429 · function

```
SIZE_T FUObjectAnnotationDenseBool::GetAllocatedSize() const
```

Возвращает результат AnnotationArray.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1429–1432

```
1431 Возвращает AnnotationArray.GetAllocatedSize()
```

<a id="sym-1259390"></a>

## FUObjectAnnotationDenseBool::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1440 · function

```
void FUObjectAnnotationDenseBool::RemoveAnnotation(int32 Index)
```

AST · строки 1440–1447

```
1442 Вызывает checkSlow(Index >= 0)
1443 Если (Index < AnnotationArray.Num() * BitsPerElement)
1445   Обновляет AnnotationArray[Index / BitsPerElement] операцией &= с ~TBitType(TBitType(1) << (Index % BitsPerElement))
```

<a id="sym-1259391"></a>

## FUObjectAnnotationDenseBool::RemoveAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1452 · function

```
void FUObjectAnnotationDenseBool::RemoveAllAnnotations()
```

AST · строки 1452–1460

```
1454 Объявляет — bool bHadElements = (AnnotationArray.Num() > 0);
1455 Вызывает AnnotationArray.Empty()
1456 Если (bHadElements)
1458   Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1259392"></a>

## FUObjectAnnotationTemp::FUObjectAnnotationTemp

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1480 · function

```
FUObjectAnnotationTemp::FUObjectAnnotationTemp()
```

AST · строки 1480–1484

```
1483 Вызывает check(AnnotationCacheValue.IsDefault())
```

<a id="sym-1259393"></a>

## FUObjectAnnotationTemp::~FUObjectAnnotationTemp

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1489 · function

```
FUObjectAnnotationTemp::~FUObjectAnnotationTemp()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1489–1492

```
1491 Вызывает RemoveAllAnnotations()
```

<a id="sym-1259394"></a>

## FUObjectAnnotationTemp::AddAnnotationInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1496 · function

```
void FUObjectAnnotationTemp::AddAnnotationInternal(const UObjectBase * Object,T && Annotation)
```

AST · строки 1496–1508

```
1498 Объявляет — TAnnotation LocalAnnotation = Forward<T>(Annotation);
1499 Если (LocalAnnotation.IsDefault())
1501   Вызывает RemoveAnnotation(Object)
1503 Иначе
1505   Вызывает AnnotationMap.Add(Object, LocalAnnotation)
1506   Вызывает SetAnnotationCacheKeyAndValue(Object, MoveTemp(LocalAnnotation))
```

<a id="sym-1259395"></a>

## FUObjectAnnotationTemp::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1517 · function

```
void FUObjectAnnotationTemp::AddAnnotation(const UObjectBase * Object,TAnnotation && Annotation)
```

AST · строки 1517–1520

```
1519 Вызывает AddAnnotationInternal(Object, MoveTemp(Annotation))
```

<a id="sym-1259396"></a>

## FUObjectAnnotationTemp::AddAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1522 · function

```
void FUObjectAnnotationTemp::AddAnnotation(const UObjectBase * Object,const TAnnotation & Annotation)
```

Передаёт управление AddAnnotationInternal с аргументами Object, Annotation. Сам вызов записан как отдельная инструкция.

AST · строки 1522–1525

```
1524 Вызывает AddAnnotationInternal(Object, Annotation)
```

<a id="sym-1259397"></a>

## FUObjectAnnotationTemp::GetAndRemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1532 · function

```
TAnnotation FUObjectAnnotationTemp::GetAndRemoveAnnotation(const UObjectBase * Object)
```

AST · строки 1532–1539

```
1534 Объявляет — TAnnotation Result;
1535 Вызывает SetAnnotationCacheKeyAndValue(Object, TAnnotation())
1536 Вызывает AnnotationMap.RemoveAndCopyValue(Object, Result)
1538 Возвращает Result
```

<a id="sym-1259398"></a>

## FUObjectAnnotationTemp::RemoveAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1545 · function

```
void FUObjectAnnotationTemp::RemoveAnnotation(const UObjectBase * Object)
```

AST · строки 1545–1549

```
1547 Вызывает SetAnnotationCacheKeyAndValue(Object, TAnnotation())
1548 Вызывает AnnotationMap.Remove(Object)
```

<a id="sym-1259399"></a>

## FUObjectAnnotationTemp::RemoveAllAnnotations

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1553 · function

```
void FUObjectAnnotationTemp::RemoveAllAnnotations()
```

AST · строки 1553–1557

```
1555 Вызывает SetAnnotationCacheKeyAndValue(nullptr, TAnnotation())
1556 Вызывает AnnotationMap.Empty()
```

<a id="sym-1259400"></a>

## FUObjectAnnotationTemp::GetAnnotation

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1564 · function

```
TAnnotation FUObjectAnnotationTemp::GetAnnotation(const UObjectBase * Object)
```

AST · строки 1564–1577

```
1567 Если (Object == AnnotationCacheKey)
1569   Возвращает AnnotationCacheValue
1573 Объявляет — TAnnotation* Entry = AnnotationMap.Find(Object);
1574 Вызывает SetAnnotationCacheKeyAndValue(Object, Entry ? *Entry : TAnnotation())
1576 Возвращает Entry ? *Entry : TAnnotation()
```

<a id="sym-1259401"></a>

## FUObjectAnnotationTemp::GetAnnotationMap

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1583 · function

```
const TMap<const UObjectBase *,TAnnotation> & FUObjectAnnotationTemp::GetAnnotationMap() const
```

Границы Ctags · строки 1583–1586

```
1585 Возвращает AnnotationMap
```

<a id="sym-1259402"></a>

## FUObjectAnnotationTemp::Reserve

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1591 · function

```
void FUObjectAnnotationTemp::Reserve(int32 ExpectedNumElements)
```

Передаёт управление AnnotationMap.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 1591–1594

```
1593 Вызывает AnnotationMap.Empty(ExpectedNumElements)
```

<a id="sym-1259403"></a>

## FUObjectAnnotationTemp::SetAnnotationCacheKeyAndValue

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1596 · function

```
void FUObjectAnnotationTemp::SetAnnotationCacheKeyAndValue(const UObjectBase * Key,const TAnnotation & Value)
```

AST · строки 1596–1600

```
1598 Записывает в AnnotationCacheKey значение Key
1599 Записывает в AnnotationCacheValue значение Value
```

<a id="sym-1259404"></a>

## FUObjectAnnotationTemp::SetAnnotationCacheKeyAndValue

Source/Runtime/CoreUObject/Public/UObject/UObjectAnnotation.h, строка 1602 · function

```
void FUObjectAnnotationTemp::SetAnnotationCacheKeyAndValue(const UObjectBase * Key,TAnnotation && Value)
```

AST · строки 1602–1606

```
1604 Записывает в AnnotationCacheKey значение Key
1605 Записывает в AnnotationCacheValue значение MoveTemp(Value)
```

<a id="sym-1259405"></a>

## FUObjectItem::FUObjectItem

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 112 · function

```
FUObjectItem::FUObjectItem()
```

AST · строки 112–120

```
113 Инициализирует — : FlagsAndRefCount(0) , SerialNumber(0) , ClusterRootIndex(0) #if ENABLE_STATNAMEDEVENTS_UOBJECT , StatIDStringStorage(nullptr)
119 Пустое тело функции.
```

<a id="sym-1259406"></a>

## FUObjectItem::~FUObjectItem

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 121 · function

```
FUObjectItem::~FUObjectItem()
```

AST · строки 121–130

```
123 Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS_UOBJECT
124   Если (PROFILER_CHAR* Storage = StatIDStringStorage)
126     Вызывает AutoRTFM::PopOnAbortHandler(Storage)
127     Операция — delete[] Storage
```

<a id="sym-1259407"></a>

## FUObjectItem::FUObjectItem

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 133 · prototype

```
FUObjectItem::FUObjectItem(FUObjectItem &&)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1259408"></a>

## FUObjectItem::FUObjectItem

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 134 · prototype

```
FUObjectItem::FUObjectItem(const FUObjectItem &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1259409"></a>

## FUObjectItem::operator =

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 135 · prototype

```
FUObjectItem & FUObjectItem::operator =(FUObjectItem &&)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1259410"></a>

## FUObjectItem::operator =

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 136 · prototype

```
FUObjectItem & FUObjectItem::operator =(const FUObjectItem &)
```

Явное объявление · строки 136–136

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1259411"></a>

## FUObjectItem::GetObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 138 · function

```
class:UObjectBase * FUObjectItem::GetObject() const
```

AST с фрагментами · строки 138–148

```
140 Ветка препроцессора — #if UE_ENABLE_FUOBJECT_ITEM_PACKING
141   Объявляет — const uintptr_t Obj = (uintptr_t((FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount) >> 32) & PtrMask) << (32 + UObjectPtrTrailingZeroes)) | (uintptr_t(ObjectPtrLow) << UObjectPtrTrailingZeroes);
142   Возвращает (class UObjectBase*)Obj
143   Ветка препроцессора — #else
144     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Object;
146     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1259412"></a>

## FUObjectItem::SetObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 150 · function

```
void FUObjectItem::SetObject(class UObjectBase * InObject)
```

AST с фрагментами · строки 150–162

```
152 Ветка препроцессора — #if UE_ENABLE_FUOBJECT_ITEM_PACKING
153   Объявляет — const uint32 ObjectPtrHi = ((uintptr_t)InObject & 0xFFFF00000000ULL) >> (32 + UObjectPtrTrailingZeroes);
155   Обновляет FlagsAndRefCount операцией |= с ((uint64)ObjectPtrHi) << 32
156   Записывает в ObjectPtrLow значение ((uintptr_t)InObject >> UObjectPtrTrailingZeroes) & 0xFFFFFFFF
157   Ветка препроцессора — #else
158     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Object = InObject;
160     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1259413"></a>

## FUObjectItem::SetOwnerIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 164 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::SetOwnerIndex(int32 OwnerIndex)
```

Выполняет присваивание ClusterRootIndex из OwnerIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в ClusterRootIndex значение OwnerIndex
```

<a id="sym-1259414"></a>

## FUObjectItem::GetOwnerIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 169 · function

```
UE_FORCEINLINE_HINT int32 FUObjectItem::GetOwnerIndex() const
```

AST · строки 169–172

```
171 Возвращает ClusterRootIndex
```

<a id="sym-1259415"></a>

## FUObjectItem::SetClusterIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 175 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::SetClusterIndex(int32 ClusterIndex)
```

AST · строки 175–178

```
177 Записывает в ClusterRootIndex значение -ClusterIndex - 1
```

<a id="sym-1259416"></a>

## FUObjectItem::GetClusterIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 181 · function

```
int32 FUObjectItem::GetClusterIndex() const
```

AST · строки 181–185

```
183 Вызывает checkSlow(ClusterRootIndex < 0)
184 Возвращает -ClusterRootIndex - 1
```

<a id="sym-1259417"></a>

## FUObjectItem::GetSerialNumber

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 187 · function

```
int32 FUObjectItem::GetSerialNumber() const
```

AST · строки 187–197

```
190 Ветка препроцессора — #if USING_INSTRUMENTATION || USING_THREAD_SANITISER
193   Возвращает FPlatformAtomics::AtomicRead_Relaxed(&SerialNumber)
194   Ветка препроцессора — #else
195     Возвращает SerialNumber
```

<a id="sym-1259418"></a>

## FUObjectItem::SetRemoteId

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 200 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::SetRemoteId(FRemoteObjectId Id)
```

AST · строки 200–203

```
202 Записывает в RemoteId значение Id.GetLocalized()
```

<a id="sym-1259419"></a>

## FUObjectItem::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 204 · function

```
UE_FORCEINLINE_HINT FRemoteObjectId FUObjectItem::GetRemoteId() const
```

AST · строки 204–207

```
206 Возвращает RemoteId
```

<a id="sym-1259420"></a>

## FUObjectItem::SetFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 210 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::SetFlags(EInternalObjectFlags FlagsToSet)
```

Передаёт управление ThisThreadAtomicallySetFlag с аргументами FlagsToSet. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает ThisThreadAtomicallySetFlag(FlagsToSet)
```

<a id="sym-1259421"></a>

## FUObjectItem::GetFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 215 · function

```
EInternalObjectFlags FUObjectItem::GetFlags() const
```

AST · строки 215–222

```
217 Ветка препроцессора — #if UE_ENABLE_FUOBJECT_ITEM_PACKING
218   Возвращает EInternalObjectFlags(GetFlagsInternal() & FlagsMask)
219   Ветка препроцессора — #else
220     Возвращает EInternalObjectFlags(GetFlagsInternal())
```

<a id="sym-1259422"></a>

## FUObjectItem::ClearFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 224 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::ClearFlags(EInternalObjectFlags FlagsToClear)
```

Передаёт управление ThisThreadAtomicallyClearedFlag с аргументами FlagsToClear. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает ThisThreadAtomicallyClearedFlag(FlagsToClear)
```

<a id="sym-1259423"></a>

## FUObjectItem::ThisThreadAtomicallyClearedFlag

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 234 · function

```
bool FUObjectItem::ThisThreadAtomicallyClearedFlag(EInternalObjectFlags FlagToClear)
```

AST с фрагментами · строки 234–263

```
236 Вызывает checkf((int32(FlagToClear) & ~int32(EInternalObjectFlags_AllFlags)) == 0, TEXT("%d is not a valid internal flag value"), int32(FlagToClear))
237 Объявляет — bool bIChangedIt = false;
239 Операция — UE_AUTORTFM_OPEN { FlagToClear &= ~EInternalObjectFlags_ReachabilityFlags
242 Если (!!(FlagToClear & EInternalObjectFlags_RootFlags))
244   Записывает в bIChangedIt значение ClearRootFlags(FlagToClear)
246 Иначе
248   Записывает в bIChangedIt значение AtomicallyClearFlag_ForGC(FlagToClear)
```

<a id="sym-1259424"></a>

## FUObjectItem::ThisThreadAtomicallySetFlag

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 270 · function

```
bool FUObjectItem::ThisThreadAtomicallySetFlag(EInternalObjectFlags FlagToSet)
```

AST с фрагментами · строки 270–299

```
272 Вызывает checkf((int32(FlagToSet) & ~int32(EInternalObjectFlags_AllFlags)) == 0, TEXT("%d is not a valid internal flag value"), int32(FlagToSet))
273 Объявляет — bool bIChangedIt = false;
275 Операция — UE_AUTORTFM_OPEN { FlagToSet &= ~EInternalObjectFlags_ReachabilityFlags
278 Если (!!(FlagToSet & EInternalObjectFlags_RootFlags))
280   Записывает в bIChangedIt значение SetRootFlags(FlagToSet)
282 Иначе
284   Записывает в bIChangedIt значение AtomicallySetFlag_ForGC(FlagToSet)
```

<a id="sym-1259425"></a>

## FUObjectItem::HasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 301 · function

```
UE_FORCEINLINE_HINT bool FUObjectItem::HasAnyFlags(EInternalObjectFlags InFlags) const
```

AST · строки 301–304

```
303 Возвращает !!(GetFlagsInternal() & int32(InFlags))
```

<a id="sym-1259426"></a>

## FUObjectItem::HasAllFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 306 · function

```
UE_FORCEINLINE_HINT bool FUObjectItem::HasAllFlags(EInternalObjectFlags InFlags) const
```

AST · строки 306–309

```
308 Возвращает (GetFlagsInternal() & int32(InFlags)) == int32(InFlags)
```

<a id="sym-1259427"></a>

## FUObjectItem::IsUnreachable

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 311 · function

```
UE_FORCEINLINE_HINT bool FUObjectItem::IsUnreachable() const
```

AST · строки 311–314

```
313 Возвращает !!(GetFlagsInternal() & int32(EInternalObjectFlags::Unreachable))
```

<a id="sym-1259428"></a>

## FUObjectItem::SetGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 316 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::SetGarbage()
```

Передаёт управление ThisThreadAtomicallySetFlag с аргументами EInternalObjectFlags::Garbage. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает ThisThreadAtomicallySetFlag(EInternalObjectFlags::Garbage)
```

<a id="sym-1259429"></a>

## FUObjectItem::ClearGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 320 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::ClearGarbage()
```

Передаёт управление ThisThreadAtomicallyClearedFlag с аргументами EInternalObjectFlags::Garbage. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает ThisThreadAtomicallyClearedFlag(EInternalObjectFlags::Garbage)
```

<a id="sym-1259430"></a>

## FUObjectItem::IsGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 324 · function

```
UE_FORCEINLINE_HINT bool FUObjectItem::IsGarbage() const
```

AST · строки 324–327

```
326 Возвращает !!(GetFlagsInternal() & int32(EInternalObjectFlags::Garbage))
```

<a id="sym-1259431"></a>

## FUObjectItem::SetRootSet

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 329 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::SetRootSet()
```

Передаёт управление ThisThreadAtomicallySetFlag с аргументами EInternalObjectFlags::RootSet. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает ThisThreadAtomicallySetFlag(EInternalObjectFlags::RootSet)
```

<a id="sym-1259432"></a>

## FUObjectItem::ClearRootSet

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 333 · function

```
UE_FORCEINLINE_HINT void FUObjectItem::ClearRootSet()
```

Передаёт управление ThisThreadAtomicallyClearedFlag с аргументами EInternalObjectFlags::RootSet. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает ThisThreadAtomicallyClearedFlag(EInternalObjectFlags::RootSet)
```

<a id="sym-1259433"></a>

## FUObjectItem::IsRootSet

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 337 · function

```
UE_FORCEINLINE_HINT bool FUObjectItem::IsRootSet() const
```

AST · строки 337–340

```
339 Возвращает !!(GetFlagsInternal() & int32(EInternalObjectFlags::RootSet))
```

<a id="sym-1259434"></a>

## FUObjectItem::GetRefCount

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 342 · function

```
UE_FORCEINLINE_HINT int32 FUObjectItem::GetRefCount() const
```

Возвращает результат GetRefCountInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает GetRefCountInternal()
```

<a id="sym-1259435"></a>

## FUObjectItem::AddRef

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 347 · function

```
void FUObjectItem::AddRef()
```

AST с фрагментами · строки 347–373

```
349 Операция — UE_AUTORTFM_OPEN { const int64 NewRefCount = FPlatformAtomics::InterlockedIncrement(&FlagsAndRefCount)
354 Если ((NewRefCount & EInternalObjectFlags_RefCountMask) == 1 && (GetFlagsInternal(NewRefCount) & (int32)EInternalObjectFlags_RootFlags) == 0)
356   Если (UE::GC::GIsIncrementalReachabilityPending)
360     Вызывает checkf(GetObject(), TEXT("Setting an internal object flag on a null object entry"))
361     Вызывает GetObject()->MarkAsReachable()
364   Вызывает MarkRootAsDirty()
```

<a id="sym-1259436"></a>

## FUObjectItem::ReleaseRef

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 375 · function

```
void FUObjectItem::ReleaseRef()
```

AST с фрагментами · строки 375–400

```
377 Операция — UE_AUTORTFM_OPEN { // Only dirty root when doing a transition from a refcount to no refcounts and no other root flags present. const int64 NewRefCount = FPlatformAtomics::InterlockedDecrement(&FlagsAndRefCount); check((NewRefCount & EInternalObjectFlags_RefCountMask) >= 0)
382 Если ((NewRefCount & EInternalObjectFlags_RefCountMask) == 0 && (GetFlagsInternal(NewRefCount) & (int32)EInternalObjectFlags_RootFlags) == 0)
384   Вызывает MarkRootAsDirty()
```

<a id="sym-1259437"></a>

## FUObjectItem::CreateStatID

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 403 · prototype

```
void FUObjectItem::CreateStatID() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248060)

<a id="sym-1259438"></a>

## FUObjectItem::GetFlagsInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 407 · function

```
UE_FORCEINLINE_HINT int32 FUObjectItem::GetFlagsInternal(int64 FlagsAndRefCount)
```

AST · строки 407–410

```
409 Возвращает (int32)(FlagsAndRefCount >> 32)
```

<a id="sym-1259439"></a>

## FUObjectItem::GetFlagsInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 412 · function

```
UE_FORCEINLINE_HINT int32 FUObjectItem::GetFlagsInternal() const
```

AST · строки 412–415

```
414 Возвращает GetFlagsInternal(FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount))
```

<a id="sym-1259440"></a>

## FUObjectItem::GetRefCountInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 417 · function

```
UE_FORCEINLINE_HINT int32 FUObjectItem::GetRefCountInternal(int64 FlagsAndRefCount)
```

AST · строки 417–420

```
419 Возвращает (int32)(FlagsAndRefCount & EInternalObjectFlags_RefCountMask)
```

<a id="sym-1259441"></a>

## FUObjectItem::GetRefCountInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 422 · function

```
UE_FORCEINLINE_HINT int32 FUObjectItem::GetRefCountInternal() const
```

AST · строки 422–425

```
424 Возвращает GetRefCountInternal(FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount))
```

<a id="sym-1259442"></a>

## FUObjectItem::MarkRootAsDirty

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 427 · prototype

```
void FUObjectItem::MarkRootAsDirty()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243221)

<a id="sym-1259443"></a>

## FUObjectItem::SetRootFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 428 · prototype

```
bool FUObjectItem::SetRootFlags(EInternalObjectFlags FlagsToSet)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243222)

<a id="sym-1259444"></a>

## FUObjectItem::ClearRootFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 429 · prototype

```
bool FUObjectItem::ClearRootFlags(EInternalObjectFlags FlagsToClear)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243223)

<a id="sym-1259445"></a>

## FUObjectItem::AtomicallySetFlag_ForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 436 · function

```
bool FUObjectItem::AtomicallySetFlag_ForGC(EInternalObjectFlags FlagToSet)
```

AST · строки 436–457

```
438 Операция — static_assert(sizeof(int64) == sizeof(FlagsAndRefCount), "Flags must be 64-bit for atomics.");
439 Объявляет — bool bIChangedIt = false;
440 Цикл с условием — while (true)
442   Объявляет — const int64 StartValue = FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount);
443   Объявляет — const int32 StartFlagsValue = GetFlagsInternal(StartValue);
444   Если ((StartFlagsValue & int32(FlagToSet)) == int32(FlagToSet))
446     Выходит из ближайшего цикла или switch — break;
448   Объявляет — const int32 NewFlagsValue = StartFlagsValue | int32(FlagToSet);
449   Объявляет — const int64 NewValue = ((int64)NewFlagsValue << 32) | GetRefCountInternal(StartValue);
450   Если (FPlatformAtomics::InterlockedCompareExchange((int64*)&FlagsAndRefCount, NewValue, StartValue) == StartValue)
452     Записывает в bIChangedIt значение true
453     Выходит из ближайшего цикла или switch — break;
456 Возвращает bIChangedIt
```

<a id="sym-1259446"></a>

## FUObjectItem::AtomicallySetFlag_ForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 466 · function

```
bool FUObjectItem::AtomicallySetFlag_ForGC(EInternalObjectFlags FlagToSet,int32 & OldFlags,int32 & OldRefCount)
```

AST · строки 466–491

```
468 Операция — static_assert(sizeof(int64) == sizeof(FlagsAndRefCount), "Flags must be 64-bit for atomics.");
469 Объявляет — bool bIChangedIt = false;
470 Цикл с условием — while (true)
472   Объявляет — const int64 StartValue = FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount);
473   Объявляет — const int32 StartFlagsValue = GetFlagsInternal(StartValue);
474   Если ((StartFlagsValue & int32(FlagToSet)) == int32(FlagToSet))
476     Записывает в OldFlags значение StartFlagsValue
477     Записывает в OldRefCount значение GetRefCountInternal(StartValue)
478     Выходит из ближайшего цикла или switch — break;
480   Объявляет — const int32 NewFlagsValue = StartFlagsValue | int32(FlagToSet);
481   Объявляет — const int64 NewValue = ((int64)NewFlagsValue << 32) | GetRefCountInternal(StartValue);
482   Если (FPlatformAtomics::InterlockedCompareExchange((int64*)&FlagsAndRefCount, NewValue, StartValue) == StartValue)
484     Записывает в OldFlags значение StartFlagsValue
485     Записывает в OldRefCount значение GetRefCountInternal(StartValue)
486     Записывает в bIChangedIt значение true
487     Выходит из ближайшего цикла или switch — break;
490 Возвращает bIChangedIt
```

<a id="sym-1259447"></a>

## FUObjectItem::AtomicallyClearFlag_ForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 498 · function

```
bool FUObjectItem::AtomicallyClearFlag_ForGC(EInternalObjectFlags FlagToClear)
```

AST · строки 498–519

```
500 Операция — static_assert(sizeof(int64) == sizeof(FlagsAndRefCount), "Flags must be 64-bit for atomics.");
501 Объявляет — bool bIChangedIt = false;
502 Цикл с условием — while (true)
504   Объявляет — const int64 StartValue = FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount);
505   Объявляет — const int32 StartFlagsValue = GetFlagsInternal(StartValue);
506   Если (!(StartFlagsValue & int32(FlagToClear)))
508     Выходит из ближайшего цикла или switch — break;
510   Объявляет — const int32 NewFlagsValue = StartFlagsValue & ~int32(FlagToClear);
511   Объявляет — const int64 NewValue = ((int64)NewFlagsValue << 32) | GetRefCountInternal(StartValue);
512   Если (FPlatformAtomics::InterlockedCompareExchange((int64*)&FlagsAndRefCount, NewValue, StartValue) == StartValue)
514     Записывает в bIChangedIt значение true
515     Выходит из ближайшего цикла или switch — break;
518 Возвращает bIChangedIt
```

<a id="sym-1259448"></a>

## FUObjectItem::AtomicallyClearFlag_ForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 528 · function

```
bool FUObjectItem::AtomicallyClearFlag_ForGC(EInternalObjectFlags FlagToClear,int32 & OldFlags,int32 & OldRefCount)
```

AST · строки 528–553

```
530 Операция — static_assert(sizeof(int64) == sizeof(FlagsAndRefCount), "Flags must be 64-bit for atomics.");
531 Объявляет — bool bIChangedIt = false;
532 Цикл с условием — while (true)
534   Объявляет — const int64 StartValue = FPlatformAtomics::AtomicRead_Relaxed((int64*)&FlagsAndRefCount);
535   Объявляет — const int32 StartFlagsValue = GetFlagsInternal(StartValue);
536   Если (!(StartFlagsValue & int32(FlagToClear)))
538     Записывает в OldFlags значение StartFlagsValue
539     Записывает в OldRefCount значение GetRefCountInternal(StartValue)
540     Выходит из ближайшего цикла или switch — break;
542   Объявляет — const int32 NewFlagsValue = StartFlagsValue & ~int32(FlagToClear);
543   Объявляет — const int64 NewValue = ((int64)NewFlagsValue << 32) | GetRefCountInternal(StartValue);
544   Если (FPlatformAtomics::InterlockedCompareExchange((int64*)&FlagsAndRefCount, NewValue, StartValue) == StartValue)
546     Записывает в OldFlags значение StartFlagsValue
547     Записывает в OldRefCount значение GetRefCountInternal(StartValue)
548     Записывает в bIChangedIt значение true
549     Выходит из ближайшего цикла или switch — break;
552 Возвращает bIChangedIt
```

<a id="sym-1259449"></a>

## UE::UObjectArrayPrivate::FailMaxUObjectCountExceeded

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 558 · prototype

```
void UE::UObjectArrayPrivate::FailMaxUObjectCountExceeded(const int32 MaxUObjects,const int32 NewUObjectCount)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248081)

<a id="sym-1259450"></a>

## UE::UObjectArrayPrivate::CheckUObjectLimitReached

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 560 · function

```
void UE::UObjectArrayPrivate::CheckUObjectLimitReached(const int32 NumUObjects,const int32 MaxUObjects,const int32 NewUObjectCount)
```

AST · строки 560–566

```
562 Если ((NumUObjects + NewUObjectCount) > MaxUObjects)
564   Вызывает FailMaxUObjectCountExceeded(MaxUObjects, NewUObjectCount)
```

<a id="sym-1259451"></a>

## FFixedUObjectArray::FFixedUObjectArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 584 · function

```
FFixedUObjectArray::FFixedUObjectArray()
```

AST · строки 584–589

```
585 Инициализирует — : Objects(nullptr) , MaxElements(0) , NumElements(0)
588 Пустое тело функции.
```

<a id="sym-1259452"></a>

## FFixedUObjectArray::~FFixedUObjectArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 591 · function

```
FFixedUObjectArray::~FFixedUObjectArray()
```

AST · строки 591–594

```
593 Операция — delete [] Objects
```

<a id="sym-1259453"></a>

## FFixedUObjectArray::PreAllocate

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 600 · function

```
void FFixedUObjectArray::PreAllocate(int32 InMaxElements)
```

AST · строки 600–605

```
602 Вызывает check(!Objects)
603 Записывает в Objects значение new FUObjectItem[InMaxElements]
604 Записывает в MaxElements значение InMaxElements
```

<a id="sym-1259454"></a>

## FFixedUObjectArray::AddSingle

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 607 · function

```
int32 FFixedUObjectArray::AddSingle()
```

AST · строки 607–616

```
609 Объявляет — int32 Result = NumElements;
610 Вызывает UE::UObjectArrayPrivate::CheckUObjectLimitReached(NumElements, MaxElements, 1)
611 Вызывает check(Result == NumElements)
612 Операция — ++NumElements
613 Вызывает FPlatformMisc::MemoryBarrier()
614 Вызывает check(Objects[Result].GetObject() == nullptr)
615 Возвращает Result
```

<a id="sym-1259455"></a>

## FFixedUObjectArray::AddRange

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 618 · function

```
int32 FFixedUObjectArray::AddRange(int32 Count)
```

AST · строки 618–627

```
620 Объявляет — int32 Result = NumElements + Count - 1;
621 Вызывает UE::UObjectArrayPrivate::CheckUObjectLimitReached(NumElements, MaxElements, Count)
622 Вызывает check(Result == (NumElements + Count - 1))
623 Обновляет NumElements операцией += с Count
624 Вызывает FPlatformMisc::MemoryBarrier()
625 Вызывает check(Objects[Result].GetObject() == nullptr)
626 Возвращает Result
```

<a id="sym-1259456"></a>

## FFixedUObjectArray::GetObjectPtr

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 629 · function

```
FUObjectItem const * FFixedUObjectArray::GetObjectPtr(int32 Index) const
```

AST · строки 629–633

```
631 Вызывает check(Index >= 0 && Index < NumElements)
632 Возвращает &Objects[Index]
```

<a id="sym-1259457"></a>

## FFixedUObjectArray::GetObjectPtr

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 635 · function

```
FUObjectItem * FFixedUObjectArray::GetObjectPtr(int32 Index)
```

AST · строки 635–639

```
637 Вызывает check(Index >= 0 && Index < NumElements)
638 Возвращает &Objects[Index]
```

<a id="sym-1259458"></a>

## FFixedUObjectArray::Num

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 646 · function

```
UE_FORCEINLINE_HINT int32 FFixedUObjectArray::Num() const
```

AST · строки 646–649

```
648 Возвращает NumElements
```

<a id="sym-1259459"></a>

## FFixedUObjectArray::Capacity

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 656 · function

```
UE_FORCEINLINE_HINT int32 FFixedUObjectArray::Capacity() const
```

AST · строки 656–659

```
658 Возвращает MaxElements
```

<a id="sym-1259460"></a>

## FFixedUObjectArray::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 667 · function

```
UE_FORCEINLINE_HINT bool FFixedUObjectArray::IsValidIndex(int32 Index) const
```

AST · строки 667–670

```
669 Возвращает Index < Num() && Index >= 0
```

<a id="sym-1259461"></a>

## FFixedUObjectArray::operator []

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 677 · function

```
FUObjectItem const & FFixedUObjectArray::operator [](int32 Index) const
```

Границы Ctags · строки 677–682

```
679 Объявляет — FUObjectItem const* ItemPtr = GetObjectPtr(Index);
680 Вызывает check(ItemPtr)
681 Возвращает *ItemPtr
```

<a id="sym-1259462"></a>

## FFixedUObjectArray::operator []

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 684 · function

```
FUObjectItem & FFixedUObjectArray::operator [](int32 Index)
```

Границы Ctags · строки 684–689

```
686 Объявляет — FUObjectItem* ItemPtr = GetObjectPtr(Index);
687 Вызывает check(ItemPtr)
688 Возвращает *ItemPtr
```

<a id="sym-1259463"></a>

## FFixedUObjectArray::GetRootBlockForDebuggerVisualizers

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 694 · function

```
UObjectBase *** FFixedUObjectArray::GetRootBlockForDebuggerVisualizers()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 694–697

```
696 Возвращает nullptr
```

<a id="sym-1259464"></a>

## FChunkedFixedUObjectArray::ExpandChunksToIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 733 · function

```
void FChunkedFixedUObjectArray::ExpandChunksToIndex(int32 Index)
```

AST · строки 733–754

```
735 Вызывает check(Index >= 0 && Index < MaxElements)
736 Объявляет — int32 ChunkIndex = Index / NumElementsPerChunk;
737 Цикл с условием — while (ChunkIndex >= NumChunks)
740   Объявляет — FUObjectItem** Chunk = &Objects[NumChunks];
741   Объявляет — FUObjectItem* NewChunk = new FUObjectItem[NumElementsPerChunk];
742   Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)Chunk, NewChunk, nullptr))
745     Вызывает check(0)
747   Иначе
749     Операция — NumChunks++
750     Вызывает check(NumChunks <= MaxChunks)
753 Вызывает check(ChunkIndex < NumChunks && Objects[ChunkIndex])
```

<a id="sym-1259465"></a>

## FChunkedFixedUObjectArray::FChunkedFixedUObjectArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 759 · function

```
FChunkedFixedUObjectArray::FChunkedFixedUObjectArray()
```

AST · строки 759–767

```
760 Инициализирует — : Objects(nullptr) , NumElements(0) , MaxElements(0) , NumChunks(0) , MaxChunks(0) , PreAllocatedObjects(nullptr)
766 Пустое тело функции.
```

<a id="sym-1259466"></a>

## FChunkedFixedUObjectArray::~FChunkedFixedUObjectArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 769 · function

```
FChunkedFixedUObjectArray::~FChunkedFixedUObjectArray()
```

AST · строки 769–783

```
771 Если (!PreAllocatedObjects)
773   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < MaxChunks; ++ChunkIndex)
775     Операция — delete[] Objects[ChunkIndex]
778 Иначе
780   Операция — delete[] PreAllocatedObjects
782 Операция — delete[] Objects
```

<a id="sym-1259467"></a>

## FChunkedFixedUObjectArray::PreAllocate

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 789 · function

```
void FChunkedFixedUObjectArray::PreAllocate(int32 InMaxElements,bool bPreAllocateChunks)
```

AST с фрагментами · строки 789–806

```
791 Вызывает check(!Objects)
792 Записывает в MaxChunks значение InMaxElements / NumElementsPerChunk + 1
793 Записывает в MaxElements значение MaxChunks * NumElementsPerChunk
794 Записывает в Objects значение new FUObjectItem*[MaxChunks]; FMemory::Memzero(Objects, sizeof(FUObjectItem*) * MaxChunks)
796 Если (bPreAllocateChunks)
799   Записывает в PreAllocatedObjects значение new FUObjectItem[MaxElements]
800   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < MaxChunks; ++ChunkIndex)
802     Записывает в Objects[ChunkIndex] значение PreAllocatedObjects + ChunkIndex * NumElementsPerChunk
804   Записывает в NumChunks значение MaxChunks
```

<a id="sym-1259468"></a>

## FChunkedFixedUObjectArray::Num

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 813 · function

```
UE_FORCEINLINE_HINT int32 FChunkedFixedUObjectArray::Num() const
```

AST · строки 813–816

```
815 Возвращает NumElements
```

<a id="sym-1259469"></a>

## FChunkedFixedUObjectArray::Capacity

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 823 · function

```
UE_FORCEINLINE_HINT int32 FChunkedFixedUObjectArray::Capacity() const
```

AST · строки 823–826

```
825 Возвращает MaxElements
```

<a id="sym-1259470"></a>

## FChunkedFixedUObjectArray::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 834 · function

```
UE_FORCEINLINE_HINT bool FChunkedFixedUObjectArray::IsValidIndex(int32 Index) const
```

AST · строки 834–837

```
836 Возвращает Index < Num() && Index >= 0
```

<a id="sym-1259471"></a>

## FChunkedFixedUObjectArray::GetObjectPtr

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 843 · function

```
FUObjectItem const * FChunkedFixedUObjectArray::GetObjectPtr(int32 Index) const
```

AST · строки 843–853

```
845 Объявляет — const uint32 ChunkIndex = (uint32)Index / NumElementsPerChunk;
846 Объявляет — const uint32 WithinChunkIndex = (uint32)Index % NumElementsPerChunk;
847 Вызывает checkf(IsValidIndex(Index), TEXT("IsValidIndex(%d)"), Index)
848 Вызывает checkf(ChunkIndex < (uint32)NumChunks, TEXT("ChunkIndex (%d) < NumChunks (%d)"), ChunkIndex, (int32)NumChunks)
849 Вызывает checkf(Index < MaxElements, TEXT("Index (%d) < MaxElements (%d)"), Index, (int32)MaxElements)
850 Объявляет — FUObjectItem* Chunk = Objects[ChunkIndex];
851 Вызывает check(Chunk)
852 Возвращает Chunk + WithinChunkIndex
```

<a id="sym-1259472"></a>

## FChunkedFixedUObjectArray::GetObjectPtr

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 854 · function

```
FUObjectItem * FChunkedFixedUObjectArray::GetObjectPtr(int32 Index)
```

AST · строки 854–864

```
856 Объявляет — const uint32 ChunkIndex = (uint32)Index / NumElementsPerChunk;
857 Объявляет — const uint32 WithinChunkIndex = (uint32)Index % NumElementsPerChunk;
858 Вызывает checkf(IsValidIndex(Index), TEXT("IsValidIndex(%d)"), Index)
859 Вызывает checkf(ChunkIndex < (uint32)NumChunks, TEXT("ChunkIndex (%d) < NumChunks (%d)"), ChunkIndex, (int32)NumChunks)
860 Вызывает checkf(Index < MaxElements, TEXT("Index (%d) < MaxElements (%d)"), Index, (int32)MaxElements)
861 Объявляет — FUObjectItem* Chunk = Objects[ChunkIndex];
862 Вызывает check(Chunk)
863 Возвращает Chunk + WithinChunkIndex
```

<a id="sym-1259473"></a>

## FChunkedFixedUObjectArray::PrefetchObjectPtr

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 866 · function

```
void FChunkedFixedUObjectArray::PrefetchObjectPtr(int32 Index) const
```

AST · строки 866–872

```
868 Объявляет — const uint32 ChunkIndex = (uint32)Index / NumElementsPerChunk;
869 Объявляет — const uint32 WithinChunkIndex = (uint32)Index % NumElementsPerChunk;
870 Объявляет — const FUObjectItem* Chunk = Objects[ChunkIndex];
871 Вызывает FPlatformMisc::Prefetch(Chunk + WithinChunkIndex)
```

<a id="sym-1259474"></a>

## FChunkedFixedUObjectArray::operator []

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 880 · function

```
FUObjectItem const & FChunkedFixedUObjectArray::operator [](int32 Index) const
```

Границы Ctags · строки 880–885

```
882 Объявляет — FUObjectItem const* ItemPtr = GetObjectPtr(Index);
883 Вызывает check(ItemPtr)
884 Возвращает *ItemPtr
```

<a id="sym-1259475"></a>

## FChunkedFixedUObjectArray::operator []

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 886 · function

```
FUObjectItem & FChunkedFixedUObjectArray::operator [](int32 Index)
```

Границы Ctags · строки 886–891

```
888 Объявляет — FUObjectItem* ItemPtr = GetObjectPtr(Index);
889 Вызывает check(ItemPtr)
890 Возвращает *ItemPtr
```

<a id="sym-1259476"></a>

## FChunkedFixedUObjectArray::AddRange

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 893 · function

```
int32 FChunkedFixedUObjectArray::AddRange(int32 NumToAdd)
```

AST · строки 893–900

```
895 Объявляет — int32 Result = NumElements;
896 Вызывает UE::UObjectArrayPrivate::CheckUObjectLimitReached(Result, MaxElements, NumToAdd)
897 Вызывает ExpandChunksToIndex(Result + NumToAdd - 1)
898 Обновляет NumElements операцией += с NumToAdd
899 Возвращает Result
```

<a id="sym-1259477"></a>

## FChunkedFixedUObjectArray::AddSingle

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 902 · function

```
int32 FChunkedFixedUObjectArray::AddSingle()
```

Возвращает результат AddRange с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает AddRange(1)
```

<a id="sym-1259478"></a>

## FChunkedFixedUObjectArray::GetRootBlockForDebuggerVisualizers

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 910 · function

```
FUObjectItem *** FChunkedFixedUObjectArray::GetRootBlockForDebuggerVisualizers()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 910–913

```
912 Возвращает nullptr
```

<a id="sym-1259479"></a>

## FChunkedFixedUObjectArray::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 915 · function

```
int64 FChunkedFixedUObjectArray::GetAllocatedSize() const
```

AST · строки 915–918

```
917 Возвращает MaxChunks * sizeof(FUObjectItem*) + NumChunks * NumElementsPerChunk * sizeof(FUObjectItem)
```

<a id="sym-1259480"></a>

## FUObjectArray::ResetSerialNumber

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 942 · prototype

```
void FUObjectArray::ResetSerialNumber(UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248069)

Комментарий исходника

```
Reset the serial number from the game thread to invalidate all weak object pointers to it

@param Object to reset
```

<a id="sym-1259481"></a>

## FUObjectArray::FUObjectCreateListener::~FUObjectCreateListener

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 957 · prototype

```
FUObjectArray::FUObjectCreateListener::~FUObjectCreateListener()
```

Явное объявление · строки 957–957

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259482"></a>

## FUObjectArray::FUObjectCreateListener::NotifyUObjectCreated

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 964 · prototype

```
void FUObjectArray::FUObjectCreateListener::NotifyUObjectCreated(const class UObjectBase * Object,int32 Index)
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1259483"></a>

## FUObjectArray::FUObjectCreateListener::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 969 · prototype

```
void FUObjectArray::FUObjectCreateListener::OnUObjectArrayShutdown()
```

Явное объявление · строки 969–969

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1259484"></a>

## FUObjectArray::FUObjectDeleteListener::~FUObjectDeleteListener

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 978 · prototype

```
FUObjectArray::FUObjectDeleteListener::~FUObjectDeleteListener()
```

Явное объявление · строки 978–978

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259485"></a>

## FUObjectArray::FUObjectDeleteListener::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 986 · prototype

```
void FUObjectArray::FUObjectDeleteListener::NotifyUObjectDeleted(const class UObjectBase * Object,int32 Index)
```

Явное объявление · строки 986–986

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1259486"></a>

## FUObjectArray::FUObjectDeleteListener::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 991 · prototype

```
void FUObjectArray::FUObjectDeleteListener::OnUObjectArrayShutdown()
```

Явное объявление · строки 991–991

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1259487"></a>

## FUObjectArray::FUObjectDeleteListener::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 996 · function

```
SIZE_T FUObjectArray::FUObjectDeleteListener::GetAllocatedSize() const
```

AST · строки 996–999

```
998 Возвращает 0
```

<a id="sym-1259488"></a>

## FUObjectArray::FUObjectArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1005 · prototype

```
FUObjectArray::FUObjectArray()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248063)

Комментарий исходника

```
Constructor, initializes to no permanent object pool
```

<a id="sym-1259489"></a>

## FUObjectArray::AllocateObjectPool

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1013 · prototype

```
void FUObjectArray::AllocateObjectPool(int32 MaxUObjects,int32 MaxObjectsNotConsideredByGC,bool bPreAllocateObjectArray)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248064)

Комментарий исходника

```
Allocates and initializes the permanent object pool

@param MaxUObjects maximum number of UObjects that can ever exist in the array
@param MaxObjectsNotConsideredByGC number of objects in the permanent object pool
```

<a id="sym-1259490"></a>

## FUObjectArray::DisableDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1019 · prototype

```
void FUObjectArray::DisableDisregardForGC()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248067)

Комментарий исходника

```
Disables the disregard for GC optimization.
```

<a id="sym-1259491"></a>

## FUObjectArray::OpenDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1024 · prototype

```
void FUObjectArray::OpenDisregardForGC()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248065)

Комментарий исходника

```
If there's enough slack in the disregard pool, we can re-open it and keep adding objects to it
```

<a id="sym-1259492"></a>

## FUObjectArray::CloseDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1029 · prototype

```
void FUObjectArray::CloseDisregardForGC()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248066)

Комментарий исходника

```
After the initial load, this closes the disregard pool so that new object are GC-able
```

<a id="sym-1259493"></a>

## FUObjectArray::IsOpenForDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1032 · function

```
bool FUObjectArray::IsOpenForDisregardForGC() const
```

AST · строки 1032–1035

```
1034 Возвращает OpenForDisregardForGC
```

<a id="sym-1259494"></a>

## FUObjectArray::DisregardForGCEnabled

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1042 · function

```
bool FUObjectArray::DisregardForGCEnabled() const
```

Результат определяет оператор > для левого операнда MaxObjectsNotConsideredByGC и правого операнда 0.

AST · строки 1042–1045

```
1044 Возвращает MaxObjectsNotConsideredByGC > 0
```

<a id="sym-1259495"></a>

## FUObjectArray::AllocateUObjectIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1055 · prototype

```
void FUObjectArray::AllocateUObjectIndex(class UObjectBase * Object,EInternalObjectFlags InitialFlags,int32 AlreadyAllocatedIndex=-1,int32 SerialNumber=0,FRemoteObjectId RemoteId=FRemoteObjectId ())
```

[Разбор связанной реализации](symbols-1249.md#sym-1248068)

Комментарий исходника

```
Adds a uobject to the global array which is used for uobject iteration

@param	Object Object to allocate an index for
@param	InitialFlags Flags to set in the object array before the object pointer becomes visible to other threads. 
@param	AlreadyAllocatedIndex already allocated internal index to use, negative value means allocate a new index
@param	SerialNumber serial number to use
```

<a id="sym-1259496"></a>

## FUObjectArray::FreeUObjectIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1062 · prototype

```
void FUObjectArray::FreeUObjectIndex(class UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248071)

Комментарий исходника

```
Returns a UObject index top to the global uobject array

@param Object object to free
```

<a id="sym-1259497"></a>

## FUObjectArray::ObjectToIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1070 · function

```
UE_FORCEINLINE_HINT int32 FUObjectArray::ObjectToIndex(const class UObjectBase * Object) const
```

AST · строки 1070–1073

```
1072 Возвращает Object->InternalIndex
```

<a id="sym-1259498"></a>

## FUObjectArray::IndexToObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1081 · function

```
FUObjectItem * FUObjectArray::IndexToObject(int32 Index)
```

AST · строки 1081–1089

```
1083 Вызывает check(Index >= 0)
1084 Если (Index < ObjObjects.Num())
1086   Возвращает const_cast<FUObjectItem*>(&ObjObjects[Index])
1088 Возвращает nullptr
```

<a id="sym-1259499"></a>

## FUObjectArray::IndexToObjectUnsafeForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1091 · function

```
UE_FORCEINLINE_HINT FUObjectItem * FUObjectArray::IndexToObjectUnsafeForGC(int32 Index)
```

Границы Ctags · строки 1091–1094

```
1093 Возвращает const_cast<FUObjectItem*>(&ObjObjects[Index])
```

<a id="sym-1259500"></a>

## FUObjectArray::IndexToObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1096 · function

```
FUObjectItem * FUObjectArray::IndexToObject(int32 Index,bool bEvenIfGarbage)
```

AST · строки 1096–1107

```
1098 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
1099 Если (ObjectItem && ObjectItem->GetObject())
1101   Если (!bEvenIfGarbage && ObjectItem->HasAnyFlags(EInternalObjectFlags::Garbage))
1103     Записывает в ObjectItem значение nullptr
1106 Возвращает ObjectItem
```

<a id="sym-1259501"></a>

## FUObjectArray::ObjectToObjectItem

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1109 · function

```
FUObjectItem * FUObjectArray::ObjectToObjectItem(const UObjectBase * Object)
```

AST · строки 1109–1113

```
1111 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Object->InternalIndex);
1112 Возвращает ObjectItem
```

<a id="sym-1259502"></a>

## FUObjectArray::IsValid

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1115 · function

```
bool FUObjectArray::IsValid(FUObjectItem * ObjectItem,bool bEvenIfGarbage)
```

AST · строки 1115–1122

```
1117 Если (ObjectItem)
1119   Возвращает bEvenIfGarbage ? !ObjectItem->IsUnreachable() : !(ObjectItem->HasAnyFlags(EInternalObjectFlags::Unreachable | EInternalObjectFlags::Garbage))
1121 Возвращает false
```

<a id="sym-1259503"></a>

## FUObjectArray::IndexToValidObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1124 · function

```
FUObjectItem * FUObjectArray::IndexToValidObject(int32 Index,bool bEvenIfGarbage)
```

AST · строки 1124–1128

```
1126 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
1127 Возвращает IsValid(ObjectItem, bEvenIfGarbage) ? ObjectItem : nullptr
```

<a id="sym-1259504"></a>

## FUObjectArray::IsValid

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1130 · function

```
bool FUObjectArray::IsValid(int32 Index,bool bEvenIfGarbage)
```

AST · строки 1130–1135

```
1133 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
1134 Возвращает IsValid(ObjectItem, bEvenIfGarbage)
```

<a id="sym-1259505"></a>

## FUObjectArray::IsStale

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1137 · function

```
UE_FORCEINLINE_HINT bool FUObjectArray::IsStale(FUObjectItem * ObjectItem,bool bIncludingGarbage)
```

AST · строки 1137–1141

```
1140 Возвращает bIncludingGarbage ? (ObjectItem->HasAnyFlags(EInternalObjectFlags::Unreachable | EInternalObjectFlags::Garbage)) : (ObjectItem->IsUnreachable())
```

<a id="sym-1259506"></a>

## FUObjectArray::IsStale

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1143 · function

```
bool FUObjectArray::IsStale(int32 Index,bool bIncludingGarbage)
```

AST · строки 1143–1152

```
1146 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
1147 Если (ObjectItem)
1149   Возвращает IsStale(ObjectItem, bIncludingGarbage)
1151 Возвращает true
```

<a id="sym-1259507"></a>

## FUObjectArray::GetFirstGCIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1155 · function

```
UE_FORCEINLINE_HINT int32 FUObjectArray::GetFirstGCIndex() const
```

AST · строки 1155–1158

```
1157 Возвращает ObjFirstGCIndex
```

<a id="sym-1259508"></a>

## FUObjectArray::AddUObjectCreateListener

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1165 · prototype

```
void FUObjectArray::AddUObjectCreateListener(FUObjectCreateListener * Listener)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248072)

Комментарий исходника

```
Adds a new listener for object creation

@param Listener listener to notify when an object is deleted
```

<a id="sym-1259509"></a>

## FUObjectArray::RemoveUObjectCreateListener

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1172 · prototype

```
void FUObjectArray::RemoveUObjectCreateListener(FUObjectCreateListener * Listener)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248073)

Комментарий исходника

```
Removes a listener for object creation

@param Listener listener to remove
```

<a id="sym-1259510"></a>

## FUObjectArray::AddUObjectDeleteListener

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1179 · prototype

```
void FUObjectArray::AddUObjectDeleteListener(FUObjectDeleteListener * Listener)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248074)

Комментарий исходника

```
Adds a new listener for object deletion

@param Listener listener to notify when an object is deleted
```

<a id="sym-1259511"></a>

## FUObjectArray::RemoveUObjectDeleteListener

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1186 · prototype

```
void FUObjectArray::RemoveUObjectDeleteListener(FUObjectDeleteListener * Listener)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248075)

Комментарий исходника

```
Removes a listener for object deletion

@param Listener listener to remove
```

<a id="sym-1259512"></a>

## FUObjectArray::RemoveObjectFromDeleteListeners

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1193 · prototype

```
void FUObjectArray::RemoveObjectFromDeleteListeners(UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248070)

Комментарий исходника

```
Removes an object from delete listeners

@param Object to remove from delete listeners
```

<a id="sym-1259513"></a>

## FUObjectArray::IsValid

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1201 · prototype

```
bool FUObjectArray::IsValid(const UObjectBase * Object) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248076)

Комментарий исходника

```
Checks if a UObject pointer is valid

@param	Object object to test for validity
@return	true if this index is valid
```

<a id="sym-1259514"></a>

## FUObjectArray::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1204 · function

```
UE_FORCEINLINE_HINT bool FUObjectArray::IsValidIndex(const UObjectBase * Object) const
```

Возвращает результат ObjObjects.IsValidIndex с аргументами Object->InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1207

```
1206 Возвращает ObjObjects.IsValidIndex(Object->InternalIndex)
```

<a id="sym-1259515"></a>

## FUObjectArray::IsIndexDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1215 · function

```
UE_FORCEINLINE_HINT bool FUObjectArray::IsIndexDisregardForGC(int32 ObjectIndex) const
```

Результат определяет оператор <= для левого операнда ObjectIndex и правого операнда ObjLastNonGCIndex.

AST · строки 1215–1218

```
1217 Возвращает ObjectIndex <= ObjLastNonGCIndex
```

<a id="sym-1259516"></a>

## FUObjectArray::IsDisregardForGC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1226 · function

```
UE_FORCEINLINE_HINT bool FUObjectArray::IsDisregardForGC(const class UObjectBase * Object) const
```

Возвращает результат IsIndexDisregardForGC с аргументами Object->InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1229

```
1228 Возвращает IsIndexDisregardForGC(Object->InternalIndex)
```

<a id="sym-1259517"></a>

## FUObjectArray::GetObjectArrayNum

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1235 · function

```
UE_FORCEINLINE_HINT int32 FUObjectArray::GetObjectArrayNum() const
```

Возвращает результат ObjObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1238

```
1237 Возвращает ObjObjects.Num()
```

<a id="sym-1259518"></a>

## FUObjectArray::GetObjectArrayNumMinusPermanent

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1245 · function

```
UE_FORCEINLINE_HINT int32 FUObjectArray::GetObjectArrayNumMinusPermanent() const
```

AST · строки 1245–1248

```
1247 Возвращает ObjObjects.Num() - (ObjLastNonGCIndex + 1)
```

<a id="sym-1259519"></a>

## FUObjectArray::GetObjectArrayNumPermanent

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1255 · function

```
UE_FORCEINLINE_HINT int32 FUObjectArray::GetObjectArrayNumPermanent() const
```

AST · строки 1255–1258

```
1257 Возвращает ObjLastNonGCIndex + 1
```

<a id="sym-1259520"></a>

## FUObjectArray::GetObjectArrayNumMinusAvailable

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1266 · function

```
int32 FUObjectArray::GetObjectArrayNumMinusAvailable() const
```

AST · строки 1266–1269

```
1268 Возвращает ObjObjects.Num() - ObjAvailableListEstimateCount
```

<a id="sym-1259521"></a>

## FUObjectArray::GetObjectArrayEstimatedAvailable

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1274 · function

```
int32 FUObjectArray::GetObjectArrayEstimatedAvailable() const
```

AST · строки 1274–1277

```
1276 Возвращает ObjObjects.Capacity() - GetObjectArrayNumMinusAvailable()
```

<a id="sym-1259522"></a>

## FUObjectArray::GetObjectArrayCapacity

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1282 · function

```
int32 FUObjectArray::GetObjectArrayCapacity() const
```

Возвращает результат ObjObjects.Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1282–1285

```
1284 Возвращает ObjObjects.Capacity()
```

<a id="sym-1259523"></a>

## FUObjectArray::ShutdownUObjectArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1290 · prototype

```
void FUObjectArray::ShutdownUObjectArray()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248078)

Комментарий исходника

```
Clears some internal arrays to get rid of false memory leaks
```

<a id="sym-1259524"></a>

## FUObjectArray::AllocateSerialNumber

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1297 · prototype

```
int32 FUObjectArray::AllocateSerialNumber(int32 Index)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248077)

Комментарий исходника

```
Given a UObject index return the serial number. If it doesn't have a serial number, give it one. Threadsafe.
@param Index - UObject Index
@return - the serial number for this UObject
```

<a id="sym-1259525"></a>

## FUObjectArray::GetSerialNumber

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1304 · function

```
int32 FUObjectArray::GetSerialNumber(int32 Index)
```

AST · строки 1304–1309

```
1306 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
1307 Вызывает checkSlow(ObjectItem)
1308 Возвращает ObjectItem->GetSerialNumber()
```

<a id="sym-1259526"></a>

## FUObjectArray::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1318 · function

```
FRemoteObjectId FUObjectArray::GetRemoteId(int32 Index)
```

AST · строки 1318–1323

```
1320 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
1321 Вызывает checkSlow(ObjectItem)
1322 Возвращает ObjectItem->GetRemoteId()
```

<a id="sym-1259527"></a>

## FUObjectArray::LockInternalArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1327 · function

```
void FUObjectArray::LockInternalArray() const
```

AST · строки 1327–1334

```
1329 Ветка препроцессора — #if THREADSAFE_UOBJECTS
1330   Вызывает ObjObjectsCritical.Lock()
1331   Ветка препроцессора — #else
1332     Вызывает check(IsInGameThread())
```

<a id="sym-1259528"></a>

## FUObjectArray::UnlockInternalArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1337 · function

```
void FUObjectArray::UnlockInternalArray() const
```

AST · строки 1337–1342

```
1339 Ветка препроцессора — #if THREADSAFE_UOBJECTS
1340   Вызывает ObjObjectsCritical.Unlock()
```

<a id="sym-1259529"></a>

## FUObjectArray::TIterator::TIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1361 · function

```
FUObjectArray::TIterator::TIterator(const FUObjectArray & InArray,bool bOnlyGCedObjects=false)
```

AST · строки 1361–1371

```
1361 Инициализирует — : Array(InArray), Index(-1), CurrentObject(nullptr)
1366 Если (bOnlyGCedObjects)
1368   Записывает в Index значение Array.ObjLastNonGCIndex
1370 Вызывает Advance()
```

<a id="sym-1259530"></a>

## FUObjectArray::TIterator::TIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1379 · function

```
FUObjectArray::TIterator::TIterator(EEndTagType,const TIterator & InIter)
```

AST · строки 1379–1383

```
1379 Инициализирует — : Array (InIter.Array), Index(Array.ObjObjects.Num())
1382 Пустое тело функции.
```

<a id="sym-1259531"></a>

## FUObjectArray::TIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1388 · function

```
UE_FORCEINLINE_HINT void FUObjectArray::TIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1391

```
1390 Вызывает Advance()
```

<a id="sym-1259532"></a>

## FUObjectArray::TIterator::operator ==

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1393 · function

```
bool FUObjectArray::TIterator::operator ==(const TIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 1393–1393

```
1393 Возвращает Index == Rhs.Index
```

<a id="sym-1259533"></a>

## FUObjectArray::TIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1394 · function

```
bool FUObjectArray::TIterator::operator !=(const TIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 1394–1394

```
1394 Возвращает Index != Rhs.Index
```

<a id="sym-1259534"></a>

## FUObjectArray::TIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1397 · function

```
UE_FORCEINLINE_HINT FUObjectArray::TIterator::operator bool() const
```

Границы Ctags · строки 1397–1400

```
1399 Возвращает !!CurrentObject
```

<a id="sym-1259535"></a>

## FUObjectArray::TIterator::operator !

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1402 · function

```
UE_FORCEINLINE_HINT bool FUObjectArray::TIterator::operator !() const
```

AST · строки 1402–1405

```
1404 Возвращает !(bool)*this
```

<a id="sym-1259536"></a>

## FUObjectArray::TIterator::GetIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1407 · function

```
UE_FORCEINLINE_HINT int32 FUObjectArray::TIterator::GetIndex() const
```

AST · строки 1407–1410

```
1409 Возвращает Index
```

<a id="sym-1259537"></a>

## FUObjectArray::TIterator::GetObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1419 · function

```
UE_FORCEINLINE_HINT FUObjectItem * FUObjectArray::TIterator::GetObject() const
```

AST · строки 1419–1422

```
1421 Возвращает CurrentObject
```

<a id="sym-1259538"></a>

## FUObjectArray::TIterator::Advance

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1427 · function

```
bool FUObjectArray::TIterator::Advance()
```

AST · строки 1427–1442

```
1430 Объявляет — FUObjectItem* NextObject = nullptr;
1431 Записывает в CurrentObject значение nullptr
1432 Цикл с условием — while(++Index < Array.GetObjectArrayNum())
1434   Записывает в NextObject значение const_cast<FUObjectItem*>(&Array.ObjObjects[Index])
1435   Если (NextObject->GetObject())
1437     Записывает в CurrentObject значение NextObject
1438     Возвращает true
1441 Возвращает false
```

<a id="sym-1259539"></a>

## FUObjectArray::TIterator::GetIteratedArray

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1445 · function

```
const FUObjectArray & FUObjectArray::TIterator::GetIteratedArray() const
```

Границы Ctags · строки 1445–1448

```
1447 Возвращает Array
```

<a id="sym-1259540"></a>

## FUObjectArray::LockUObjectDeleteListeners

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1460 · function

```
void FUObjectArray::LockUObjectDeleteListeners()
```

AST · строки 1460–1465

```
1462 Ветка препроцессора — #if THREADSAFE_UOBJECTS
1463   Вызывает UObjectDeleteListenersCritical.Lock()
```

<a id="sym-1259541"></a>

## FUObjectArray::UnlockUObjectDeleteListeners

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1468 · function

```
void FUObjectArray::UnlockUObjectDeleteListeners()
```

AST · строки 1468–1473

```
1470 Ветка препроцессора — #if THREADSAFE_UOBJECTS
1471   Вызывает UObjectDeleteListenersCritical.Unlock()
```

<a id="sym-1259542"></a>

## FUObjectArray::TSAN_ATOMIC

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1498 · prototype

```
FUObjectArray::TSAN_ATOMIC(int32)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
We need the estimate without taking a lock on the array to fetch it from ObjAvailableList.
```

<a id="sym-1259543"></a>

## FUObjectArray::GetObjectItemArrayUnsafe

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1526 · function

```
TUObjectArray & FUObjectArray::GetObjectItemArrayUnsafe()
```

Границы Ctags · строки 1526–1529

```
1528 Возвращает ObjObjects
```

<a id="sym-1259544"></a>

## FUObjectArray::GetObjectItemArrayUnsafe

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1531 · function

```
const TUObjectArray & FUObjectArray::GetObjectItemArrayUnsafe() const
```

Границы Ctags · строки 1531–1534

```
1533 Возвращает ObjObjects
```

<a id="sym-1259545"></a>

## FUObjectArray::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1536 · function

```
SIZE_T FUObjectArray::GetAllocatedSize() const
```

AST · строки 1536–1544

```
1538 Объявляет — UE::TScopeLock ObjListLock(ObjObjectsCritical);
1539 Ветка препроцессора — #if THREADSAFE_UOBJECTS
1540   Объявляет — UE::TScopeLock CreateListenersLock(UObjectCreateListenersCritical);
1541   Объявляет — UE::TScopeLock DeleteListenersLock(UObjectDeleteListenersCritical);
1543 Возвращает ObjObjects.GetAllocatedSize() + ObjAvailableList.GetAllocatedSize() + UObjectCreateListeners.GetAllocatedSize() + UObjectDeleteListeners.GetAllocatedSize()
```

<a id="sym-1259546"></a>

## FUObjectArray::GetDeleteListenersAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1546 · function

```
SIZE_T FUObjectArray::GetDeleteListenersAllocatedSize(int32 * OutNumListeners=nullptr) const
```

AST · строки 1546–1561

```
1548 Ветка препроцессора — #if THREADSAFE_UOBJECTS
1549   Объявляет — UE::TScopeLock ListenersLock(UObjectDeleteListenersCritical);
1551 Объявляет — SIZE_T AllocatedSize = 0;
1552 Перебор — for (FUObjectDeleteListener* Listener : UObjectDeleteListeners)
1554   Обновляет AllocatedSize операцией += с Listener->GetAllocatedSize()
1556 Если (OutNumListeners)
1558   Записывает в *OutNumListeners значение UObjectDeleteListeners.Num()
1560 Возвращает AllocatedSize
```

<a id="sym-1259547"></a>

## FUObjectArray::DumpUObjectCountsToLog

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1563 · prototype

```
void FUObjectArray::DumpUObjectCountsToLog() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248079)

<a id="sym-1259548"></a>

## FUObjectCluster::FUObjectCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1569 · function

```
FUObjectCluster::FUObjectCluster()
```

AST · строки 1569–1572

```
1570 Инициализирует — : RootIndex(INDEX_NONE) , bNeedsDissolving(false)
1572 Пустое тело функции.
```

<a id="sym-1259549"></a>

## FUObjectClusterContainer::DissolveCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1605 · prototype

```
void FUObjectClusterContainer::DissolveCluster(FUObjectCluster & Cluster)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248193)

Комментарий исходника

```
Dissolves a cluster
```

<a id="sym-1259550"></a>

## FUObjectClusterContainer::FUObjectClusterContainer

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1609 · prototype

```
FUObjectClusterContainer::FUObjectClusterContainer()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248188)

<a id="sym-1259551"></a>

## FUObjectClusterContainer::operator []

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1611 · function

```
FUObjectCluster & FUObjectClusterContainer::operator [](int32 Index)
```

Границы Ctags · строки 1611–1615

```
1613 Вызывает checkf(Index >= 0 && Index < Clusters.Num(), TEXT("Cluster index %d out of range [0, %d]"), Index, Clusters.Num())
1614 Возвращает Clusters[Index]
```

<a id="sym-1259552"></a>

## FUObjectClusterContainer::AllocateCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1618 · prototype

```
int32 FUObjectClusterContainer::AllocateCluster(int32 InRootObjectIndex)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248189)

Комментарий исходника

```
Returns an index to a new cluster
```

<a id="sym-1259553"></a>

## FUObjectClusterContainer::FreeCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1621 · prototype

```
void FUObjectClusterContainer::FreeCluster(int32 InClusterIndex)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248190)

Комментарий исходника

```
Frees the cluster at the specified index
```

<a id="sym-1259554"></a>

## FUObjectClusterContainer::GetObjectCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1627 · prototype

```
FUObjectCluster * FUObjectClusterContainer::GetObjectCluster(UObjectBaseUtility * ClusterRootOrObjectFromCluster)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248191)

Комментарий исходника

```
Gets the cluster the specified object is a root of or belongs to.
@Param ClusterRootOrObjectFromCluster Root cluster object or object that belongs to a cluster
```

<a id="sym-1259555"></a>

## FUObjectClusterContainer::DissolveCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1634 · prototype

```
void FUObjectClusterContainer::DissolveCluster(UObjectBaseUtility * ClusterRootOrObjectFromCluster)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248192)

Комментарий исходника

```
Dissolves a cluster and all clusters that reference it 
@Param ClusterRootOrObjectFromCluster Root cluster object or object that belongs to a cluster
```

<a id="sym-1259556"></a>

## FUObjectClusterContainer::DissolveClusters

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1640 · prototype

```
void FUObjectClusterContainer::DissolveClusters(bool bForceDissolveAllClusters=false)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248195)

Комментарий исходника

```
Dissolve all clusters marked for dissolving 
@param bForceDissolveAllClusters if true, dissolves all clusters even if they're not marked for dissolving
```

<a id="sym-1259557"></a>

## FUObjectClusterContainer::DissolveClusterAndMarkObjectsAsUnreachable

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1643 · prototype

```
void FUObjectClusterContainer::DissolveClusterAndMarkObjectsAsUnreachable(FUObjectItem * RootObjectItem)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248194)

Комментарий исходника

```
Dissolve the specified cluster and all clusters that reference it
```

<a id="sym-1259558"></a>

## FUObjectClusterContainer::GetMinClusterSize

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1646 · prototype

```
int32 FUObjectClusterContainer::GetMinClusterSize() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248196)

Комментарий исходника

```
* Returns the minimum cluster size as specified in ini settings
```

<a id="sym-1259559"></a>

## FUObjectClusterContainer::GetClustersUnsafe

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1649 · function

```
TArray<FUObjectCluster> & FUObjectClusterContainer::GetClustersUnsafe()
```

Границы Ctags · строки 1649–1652

```
1651 Возвращает Clusters
```

<a id="sym-1259560"></a>

## FUObjectClusterContainer::GetNumAllocatedClusters

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1655 · function

```
int32 FUObjectClusterContainer::GetNumAllocatedClusters() const
```

AST · строки 1655–1658

```
1657 Возвращает NumAllocatedClusters
```

<a id="sym-1259561"></a>

## FUObjectClusterContainer::SetClustersNeedDissolving

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1661 · function

```
void FUObjectClusterContainer::SetClustersNeedDissolving()
```

Выполняет присваивание bClustersNeedDissolving из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1661–1664

```
1663 Записывает в bClustersNeedDissolving значение true
```

<a id="sym-1259562"></a>

## FUObjectClusterContainer::ClustersNeedDissolving

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1667 · function

```
bool FUObjectClusterContainer::ClustersNeedDissolving() const
```

AST · строки 1667–1670

```
1669 Возвращает bClustersNeedDissolving
```

<a id="sym-1259563"></a>

## FIndexToObject::IndexToObject

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1682 · function

```
class:UObjectBase * FIndexToObject::IndexToObject(int32 Index,bool bEvenIfGarbage)
```

AST · строки 1682–1686

```
1684 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(Index, bEvenIfGarbage);
1685 Возвращает ObjectItem ? ObjectItem->GetObject() : nullptr
```

<a id="sym-1259564"></a>

## verse::CanAllocateUObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectArray.h, строка 1691 · prototype

```
bool verse::CanAllocateUObjects()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248082)

<a id="sym-1259565"></a>

## UE::CoreUObject::ConstructCompiledInObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 49 · prototype

```
void UE::CoreUObject::ConstructCompiledInObjects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242529)

Комментарий исходника

```
Finish constructing compiled-in objects with operations that can only be done at runtime
(i.e. creating FNames) but do not create any class default objects and minimize callbacks
to other systems (i.e. FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate)
Expected to be called from Launch before any systems that want basic access to compiled-in
objects such as classes and structs for reflection (i.e. reading config via reflection).
```

<a id="sym-1259566"></a>

## UObjectBase::UObjectBase

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 97 · function

```
UObjectBase::UObjectBase()
```

AST · строки 97–102

```
97 Инициализирует — : ClassPrivate(NoInit), NamePrivate(NoInit), // screwy, but the name was already set and we don't want to set it again OuterPrivate(NoInit)
101 Пустое тело функции.
```

<a id="sym-1259567"></a>

## UObjectBase::UObjectBase

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 106 · function

```
UObjectBase::UObjectBase(UE::CodeGen::ConstInit::FObjectParams InParams)
```

AST · строки 106–113

```
107 Инициализирует — : ObjectFlags(InParams.Flags | RF_MarkAsNative | RF_MarkAsRootSet | RF_NeedInitialization) , InternalIndex(INDEX_NONE) , ClassPrivate(InParams.Class) , UninitializedNameUTF8(InParams.NameUTF8) , OuterPrivate(InParams.Outer)
112 Пустое тело функции.
```

<a id="sym-1259568"></a>

## UObjectBase::UObjectBase

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 121 · prototype

```
UObjectBase::UObjectBase(EObjectFlags InFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248096)

Комментарий исходника

```
Constructor used for bootstrapping
@param	InFlags			RF_Flags to assign
```

<a id="sym-1259569"></a>

## UObjectBase::UObjectBase

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 134 · prototype

```
UObjectBase::UObjectBase(UClass * InClass,EObjectFlags InFlags,EInternalObjectFlags InInternalFlags,UObject * InOuter,FName InName,int32 InInternalIndex=-1,int32 InSerialNumber=0,FRemoteObjectId InRemoteId=FRemoteObjectId ())
```

[Разбор связанной реализации](symbols-1249.md#sym-1248097)

Комментарий исходника

```
Constructor used by StaticAllocateObject
@param	InClass				non NULL, this gives the class of the new object, if known at this time
@param	InFlags				RF_Flags to assign
@param	InInternalFlags EInternalObjectFlags to assign
@param	InOuter				outer for this object
@param	InName				name of the new object
@param	InInternalIndex		internal index to use (if already allocated), negative value means allocate a new index
@param	InSerialNumber		serial number to re-use (if already allocated)
```

<a id="sym-1259570"></a>

## UObjectBase::~UObjectBase

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 146 · prototype

```
UObjectBase::~UObjectBase()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248098)

Комментарий исходника

```
Final destructor, removes the object from the object array, and indirectly, from any annotations
```

<a id="sym-1259571"></a>

## UObjectBase::LowLevelRename

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 155 · prototype

```
void UObjectBase::LowLevelRename(FName NewName,UObject * NewOuter=NULL)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248101)

Комментарий исходника

```
Just change the FName and Outer and rehash into name hash tables. For use by higher level rename functions.

@param NewName	new name for this object
@param NewOuter	new outer for this object, if NULL, outer will be unchanged
```

<a id="sym-1259572"></a>

## UObjectBase::RegisterDependencies

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 159 · function

```
void UObjectBase::RegisterDependencies()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1259573"></a>

## UObjectBase::Register

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 162 · prototype

```
void UObjectBase::Register(class UClass * (* StaticClassFn)(),const TCHAR * PackageName,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248112)

Комментарий исходника

```
Enqueue the registration for this object.
```

<a id="sym-1259574"></a>

## UObjectBase::DeferredRegister

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 170 · prototype

```
void UObjectBase::DeferredRegister(UClass * UClassStaticClass,const TCHAR * PackageName,const TCHAR * Name,FRemoteObjectId InRemoteId)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248099)

Комментарий исходника

```
Convert a boot-strap registered class into a real one, add to uobject array, etc

@param UClassStaticClass Now that it is known, fill in UClass::StaticClass() as the class
```

<a id="sym-1259575"></a>

## UObjectBase::AddObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 185 · prototype

```
void UObjectBase::AddObject(FName Name,EInternalObjectFlags InSetInternalFlags,int32 InInternalIndex=-1,int32 InSerialNumber=0,FRemoteObjectId InRemoteId=FRemoteObjectId ())
```

Комментарий исходника

```
Add a newly created object to the name hash tables and the object array

@param Name name to assign to this uobject
@param InSetInternalFlags Internal object flags to be set on the object once it's been added to the array
@param InInternalIndex already allocated internal index to use, negative value means allocate a new index
@param InSerialNumber already allocated serial number to re-use
```

<a id="sym-1259576"></a>

## UObjectBase::IsValidLowLevelForDestruction

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 191 · prototype

```
bool UObjectBase::IsValidLowLevelForDestruction() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248106)

Комментарий исходника

```
Checks to see if the object appears to be valid when being destroyed
@return true if this appears to be a valid object
```

<a id="sym-1259577"></a>

## UObjectBase::GetPendingRegistrantRemoteId

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 194 · prototype

```
FRemoteObjectId UObjectBase::GetPendingRegistrantRemoteId() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248113)

<a id="sym-1259578"></a>

## UObjectBase::IsValidLowLevel

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 202 · prototype

```
bool UObjectBase::IsValidLowLevel() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248107)

Комментарий исходника

```
Checks to see if the object appears to be valid
@return true if this appears to be a valid object
```

<a id="sym-1259579"></a>

## UObjectBase::IsValidLowLevelFast

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 211 · prototype

```
bool UObjectBase::IsValidLowLevelFast(bool bRecursive=true) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248108)

Комментарий исходника

```
Faster version of IsValidLowLevel.
Checks to see if the object appears to be valid by checking pointers and their alignment.
Name and InternalIndex checks are less accurate than IsValidLowLevel.
@param bRecursive true if the Class pointer should be checked with IsValidLowLevelFast
@return true if this appears to be a valid object
```

<a id="sym-1259580"></a>

## UObjectBase::GetUniqueID

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 217 · function

```
uint32 UObjectBase::GetUniqueID() const
```

AST · строки 217–220

```
219 Возвращает (uint32)InternalIndex
```

<a id="sym-1259581"></a>

## UObjectBase::GetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 223 · function

```
UClass * UObjectBase::GetClass() const
```

AST · строки 223–226

```
225 Возвращает ClassPrivate
```

<a id="sym-1259582"></a>

## UObjectBase::GetOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 229 · function

```
UObject * UObjectBase::GetOuter() const
```

AST · строки 229–236

```
231 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
232   Возвращает ObjectPtr_Private::Friend::NoAccessTrackingGetNoResolve(OuterPrivate.GetAccessTrackedObjectPtr())
233   Ветка препроцессора — #else
234     Возвращает OuterPrivate
```

<a id="sym-1259583"></a>

## UObjectBase::GetFName

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 239 · function

```
FName UObjectBase::GetFName() const
```

AST · строки 239–245

```
241 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
242   Вызывает checkfSlow(!EnumHasAllFlags((EObjectFlags)GetFlagsInternal(), RF_NeedInitialization|RF_MarkAsNative), TEXT("UObjectBase::GetFName called on a native object which is not yet initialized."))
244 Возвращает NamePrivate.Name
```

<a id="sym-1259584"></a>

## UObjectBase::GetFNameForStatID

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 248 · prototype

```
FName UObjectBase::GetFNameForStatID() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248123)

Комментарий исходника

```
Overridable method to return a logical name for identification in stats.
```

<a id="sym-1259585"></a>

## UObjectBase::RemoveClassPrefix

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 251 · prototype

```
FString UObjectBase::RemoveClassPrefix(const TCHAR * ClassName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248124)

Комментарий исходника

```
Removes the class prefix from the given string
```

<a id="sym-1259586"></a>

## UObjectBase::GetExternalPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 254 · prototype

```
UPackage * UObjectBase::GetExternalPackage() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248102)

Комментарий исходника

```
Returns the external UPackage associated with this object, if any
```

<a id="sym-1259587"></a>

## UObjectBase::SetExternalPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 257 · prototype

```
void UObjectBase::SetExternalPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248104)

Комментарий исходника

```
Associate an external package directly to this object.
```

<a id="sym-1259588"></a>

## UObjectBase::GetExternalPackageInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 260 · prototype

```
UPackage * UObjectBase::GetExternalPackageInternal() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248103)

Комментарий исходника

```
Returns the external UPackage for this object, if any, NOT THREAD SAFE, used by internal gc reference collecting.
```

<a id="sym-1259589"></a>

## UObjectBase::MarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 265 · prototype

```
void UObjectBase::MarkAsReachable() const
```

Комментарий исходника

```
Marks the object as Reachable if it's currently marked as MaybeUnreachable by incremental GC.
```

<a id="sym-1259590"></a>

## UObjectBase::AddRef

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 268 · prototype

```
void UObjectBase::AddRef() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243624)

Комментарий исходника

```
Increments ref-count on the object. Should always be paired with RAII (i.e. TStrongObjectPtr).
```

<a id="sym-1259591"></a>

## UObjectBase::ReleaseRef

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 271 · prototype

```
void UObjectBase::ReleaseRef() const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243625)

Комментарий исходника

```
Release ref-count on the object.
```

<a id="sym-1259592"></a>

## UObjectBase::GetFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 278 · function

```
EObjectFlags UObjectBase::GetFlags() const
```

AST · строки 278–283

```
280 Объявляет — EObjectFlags Flags = (EObjectFlags)GetFlagsInternal();
281 Вызывает checkfSlow((Flags & ~RF_AllFlags) == 0, TEXT("%s flagged as RF_AllFlags"), *GetFName().ToString())
282 Возвращает Flags
```

<a id="sym-1259593"></a>

## UObjectBase::GetFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 291 · function

```
EObjectFlags UObjectBase::GetFlags(std::memory_order InMemoryOrder) const
```

AST · строки 291–296

```
293 Объявляет — EObjectFlags Flags = (EObjectFlags)GetFlagsInternal(InMemoryOrder);
294 Вызывает checkfSlow((Flags & ~RF_AllFlags) == 0, TEXT("%s flagged as RF_AllFlags"), *GetFName().ToString())
295 Возвращает Flags
```

<a id="sym-1259594"></a>

## UObjectBase::AtomicallySetFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 301 · function

```
FORCENOINLINE void UObjectBase::AtomicallySetFlags(EObjectFlags FlagsToAdd)
```

AST с фрагментами · строки 301–329

```
303 Объявляет — int32 OldFlags = GetFlagsInternal();
304 Объявляет — int32 NewFlags = OldFlags | FlagsToAdd;
307 Если (NewFlags == OldFlags)
309   Завершает вызов без значения
312 Операция — UE_AUTORTFM_OPEN { FPlatformAtomics::InterlockedOr((int32*)&ObjectFlags, FlagsToAdd); }
318 Вызывает AutoRTFM::OnAbort([this, OldFlags, FlagsToAdd] { int32 MaskFlags = OldFlags; // Now just extract out the old flags that mattered (the ones we were setting). MaskFlags &= FlagsToAdd; // And unmask the flags we didn't mention. MaskFlags |= ~FlagsToAdd; FPlatformAtomics::InterlockedAnd((int32*)&ObjectFlags, MaskFlags); })
```

<a id="sym-1259595"></a>

## UObjectBase::AtomicallySetFlags::__anon328508c20102

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 319 · function

```
UObjectBase::AtomicallySetFlags::__anon328508c20102
```

Лямбда AST · строки 319–328

```
318 Захват лямбды — [this, OldFlags, FlagsToAdd]
320 Объявляет — int32 MaskFlags = OldFlags;
323 Обновляет MaskFlags операцией &= с FlagsToAdd
325 Обновляет MaskFlags операцией |= с ~FlagsToAdd
327 Вызывает FPlatformAtomics::InterlockedAnd((int32*)&ObjectFlags, MaskFlags)
```

<a id="sym-1259596"></a>

## UObjectBase::AtomicallyClearFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 334 · function

```
FORCENOINLINE void UObjectBase::AtomicallyClearFlags(EObjectFlags FlagsToClear)
```

AST с фрагментами · строки 334–360

```
336 Объявляет — int32 OldFlags = GetFlagsInternal();
337 Объявляет — int32 NewFlags = OldFlags & ~FlagsToClear;
340 Если (NewFlags == OldFlags)
342   Завершает вызов без значения
345 Операция — UE_AUTORTFM_OPEN { FPlatformAtomics::InterlockedAnd((int32*)&ObjectFlags, ~FlagsToClear); }
351 Вызывает AutoRTFM::OnAbort([this, OldFlags, FlagsToClear] { int32 MaskFlags = OldFlags; // Now just extract out the old flags that mattered (the ones we were setting). MaskFlags &= FlagsToClear; FPlatformAtomics::InterlockedOr((int32*)&ObjectFlags, MaskFlags); })
```

<a id="sym-1259597"></a>

## UObjectBase::AtomicallyClearFlags::__anon328508c20202

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 352 · function

```
UObjectBase::AtomicallyClearFlags::__anon328508c20202
```

Лямбда AST · строки 352–359

```
351 Захват лямбды — [this, OldFlags, FlagsToClear]
353 Объявляет — int32 MaskFlags = OldFlags;
356 Обновляет MaskFlags операцией &= с FlagsToClear
358 Вызывает FPlatformAtomics::InterlockedOr((int32*)&ObjectFlags, MaskFlags)
```

<a id="sym-1259598"></a>

## UObjectBase::PrefetchClass

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 362 · function

```
void UObjectBase::PrefetchClass(UObject * Object)
```

AST · строки 362–362

```
362 Вызывает FPlatformMisc::Prefetch(Object, offsetof(UObjectBase, ClassPrivate))
```

<a id="sym-1259599"></a>

## UObjectBase::PrefetchOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 363 · function

```
void UObjectBase::PrefetchOuter(UObject * Object)
```

AST · строки 363–363

```
363 Вызывает FPlatformMisc::Prefetch(Object, offsetof(UObjectBase, OuterPrivate))
```

<a id="sym-1259600"></a>

## UObjectBase::GetFlagsInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 366 · function

```
int32 UObjectBase::GetFlagsInternal() const
```

AST с фрагментами · строки 366–378

```
368 Операция — static_assert(sizeof(int32) == sizeof(ObjectFlags), "Flags must be 32-bit for atomics.");
370 Объявляет — int32 Result = 0;
372 Операция — UE_AUTORTFM_OPEN { Result = ((std::atomic<int32>*)&ObjectFlags)->load(std::memory_order_relaxed); }
377 Возвращает Result
```

<a id="sym-1259601"></a>

## UObjectBase::GetFlagsInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 380 · function

```
int32 UObjectBase::GetFlagsInternal(std::memory_order InMemoryOrder) const
```

AST с фрагментами · строки 380–395

```
382 Операция — static_assert(sizeof(int32) == sizeof(ObjectFlags), "Flags must be 32-bit for atomics.");
384 Объявляет — int32 Result = 0;
386 Операция — UE_AUTORTFM_OPEN { // Make this load use memory ordering so that we can rely on looking at flags // as a barrier between the thread setting a flag and a thread taking a decision // depending on that flag. Result = ((std::atomic<int32>*)&ObjectFlags)->load(InMemoryOrder); }
394 Возвращает Result
```

<a id="sym-1259602"></a>

## UObjectBase::FNameAndObjectHashIndex::FNameAndObjectHashIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 419 · function

```
UObjectBase::FNameAndObjectHashIndex::FNameAndObjectHashIndex()
```

AST · строки 419–425

```
420 Инициализирует — : Name() #if UE_STORE_OBJECT_LIST_INTERNAL_INDEX , ObjectListInternalIndex(INDEX_NONE)
424 Пустое тело функции.
```

<a id="sym-1259603"></a>

## UObjectBase::FNameAndObjectHashIndex::FNameAndObjectHashIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 426 · function

```
UObjectBase::FNameAndObjectHashIndex::FNameAndObjectHashIndex(ENoInit)
```

AST · строки 426–428

```
427 Инициализирует — : Name(NoInit)
428 Пустое тело функции.
```

<a id="sym-1259604"></a>

## UObjectBase::FNameAndObjectHashIndex::FNameAndObjectHashIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 429 · function

```
UObjectBase::FNameAndObjectHashIndex::FNameAndObjectHashIndex(FName InName)
```

AST · строки 429–435

```
430 Инициализирует — : Name(InName) #if UE_STORE_OBJECT_LIST_INTERNAL_INDEX , ObjectListInternalIndex(INDEX_NONE)
434 Пустое тело функции.
```

<a id="sym-1259605"></a>

## UObjectBase::GetUninitializedName

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 451 · function

```
FName UObjectBase::GetUninitializedName()
```

AST · строки 451–460

```
453 Если (EnumHasAllFlags(ObjectFlags, RF_MarkAsNative | RF_NeedInitialization))
455   Объявляет — FName NewName(UninitializedNameUTF8);
456   Возвращает NewName
458 Вызывает checkfSlow(false, TEXT("Compiled-in object unexpectedly already had its name initialized? %s"), *NamePrivate.Name.ToString())
459 Возвращает FName()
```

<a id="sym-1259606"></a>

## UObjectBase::AddConstInitObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 476 · prototype

```
void UObjectBase::AddConstInitObject()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242592)

<a id="sym-1259607"></a>

## UObjectBase::GetObjectHashInternalIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 481 · function

```
int32 & UObjectBase::GetObjectHashInternalIndex()
```

Границы Ctags · строки 481–481

```
481 Возвращает NamePrivate.ObjectListInternalIndex
```

<a id="sym-1259608"></a>

## UObjectBase::SetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 486 · prototype

```
void UObjectBase::SetClass(UClass * NewClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248105)

Комментарий исходника

```
This is used by the reinstancer to re-class and re-archetype the current instances of a class before recompiling
```

<a id="sym-1259609"></a>

## UObjectBase::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 492 · prototype

```
void UObjectBase::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242593)

Комментарий исходника

```
Overridden for types generated by UHT which may contain encoded references to compiled-in objects in other modules
```

<a id="sym-1259610"></a>

## UObjectInitialized

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 502 · prototype

```
bool UObjectInitialized()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248088)

Комментарий исходника

```
Checks to see if the UObject subsystem is fully bootstrapped and ready to go.
If true, then all objects are registered and auto registration of natives is over, forever.

@return true if the UObject subsystem is initialized.
```

<a id="sym-1259611"></a>

## UObjectForceRegistration

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 507 · prototype

```
void UObjectForceRegistration(UObjectBase * Object,bool bCheckForModuleRelease=true)
```

Комментарий исходника

```
Force a pending registrant to register now instead of in the natural order
```

<a id="sym-1259612"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 554 · prototype

```
void RegisterCompiledInInfo(class UClass * (* InRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,FClassRegistrationInfo & InInfo,const FClassReloadVersionInfo & InVersionInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248125)

Комментарий исходника

```
Adds a class registration and version information. The InInfo parameter must be static.
```

<a id="sym-1259613"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 606 · prototype

```
void RegisterCompiledInInfo(class UScriptStruct * (* InOuterRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,FStructRegistrationInfo & InInfo,const FStructReloadVersionInfo & InVersionInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248119)

Комментарий исходника

```
Adds a struct registration and version information. The InInfo parameter must be static.
```

<a id="sym-1259614"></a>

## GetStaticStruct

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 611 · prototype

```
class:UScriptStruct * GetStaticStruct(class UScriptStruct * (* InRegister)(ETypeConstructPhase),UObject * StructOuter,const TCHAR * StructName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248120)

Комментарий исходника

```
Invoke the registration method wrapped in notifications.
```

<a id="sym-1259615"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 642 · prototype

```
void RegisterCompiledInInfo(class UEnum * (* InOuterRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,FEnumRegistrationInfo & InInfo,const FEnumReloadVersionInfo & InVersionInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248121)

Комментарий исходника

```
Adds a static enum registration and version information. The InInfo parameter must be static.
```

<a id="sym-1259616"></a>

## GetStaticEnum

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 647 · prototype

```
class:UEnum * GetStaticEnum(class UEnum * (* InRegister)(ETypeConstructPhase),UObject * EnumOuter,const TCHAR * EnumName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248122)

Комментарий исходника

```
Invoke the registration method wrapped in notifications.
```

<a id="sym-1259617"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 668 · prototype

```
void RegisterCompiledInInfo(UPackage * (* InOuterRegister)(ETypeConstructPhase),const TCHAR * InPackageName,FPackageRegistrationInfo & InInfo,const FPackageReloadVersionInfo & InVersionInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248126)

Комментарий исходника

```
Adds a static package registration and version information. The InInfo parameter must be static.
```

<a id="sym-1259618"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 673 · prototype

```
void RegisterCompiledInInfo(const TCHAR * PackageName,const FClassRegisterCompiledInInfo * ClassInfo,size_t NumClassInfo,const FStructRegisterCompiledInInfo * StructInfo,size_t NumStructInfo,const FEnumRegisterCompiledInInfo * EnumInfo,size_t NumEnumInfo,const FPartialRegisterCompiledInInfo * PartialsInfo,size_t NumPartialsInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248127)

Комментарий исходника

```
Register compiled in information for multiple classes, structures, and enumerations
```

<a id="sym-1259619"></a>

## RegisterModularObjectsProcessing

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 679 · prototype

```
void RegisterModularObjectsProcessing()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248136)

Комментарий исходника

```
Must be called to register UObject-related callbacks with the module manager
```

<a id="sym-1259620"></a>

## ProcessNewlyLoadedUObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 682 · prototype

```
void ProcessNewlyLoadedUObjects(FName InModuleName=NAME_None,bool bCanProcessNewlyLoadedObjects=true)
```

Комментарий исходника

```
Must be called after a module has been loaded that contains UObject classes
```

<a id="sym-1259621"></a>

## FRegisterCompiledInInfo::FRegisterCompiledInInfo

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 691 · function

```
FRegisterCompiledInInfo::FRegisterCompiledInInfo(ArgTypes &&...Args)
```

AST · строки 691–694

```
693 Вызывает RegisterCompiledInInfo(Forward<ArgTypes>(Args)...)
```

<a id="sym-1259622"></a>

## UObjectBaseInit

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 701 · prototype

```
void UObjectBaseInit()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248148)

Комментарий исходника

```
Final phase of UObject initialization. all auto register objects are added to the main data structures.
```

<a id="sym-1259623"></a>

## UObjectBaseShutdown

Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h, строка 706 · prototype

```
void UObjectBaseShutdown()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248149)

Комментарий исходника

```
Final phase of UObject shutdown
```

<a id="sym-1259624"></a>

## UObjectBaseUtility::UObjectBaseUtility

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 53 · function

```
UObjectBaseUtility::UObjectBaseUtility()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1259625"></a>

## UObjectBaseUtility::UObjectBaseUtility

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 54 · function

```
UObjectBaseUtility::UObjectBaseUtility(EObjectFlags InFlags)
```

AST · строки 54–57

```
55 Инициализирует — : UObjectBase(InFlags)
56 Пустое тело функции.
```

<a id="sym-1259626"></a>

## UObjectBaseUtility::UObjectBaseUtility

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 60 · function

```
UObjectBaseUtility::UObjectBaseUtility(UE::CodeGen::ConstInit::FObjectParams InParams)
```

AST · строки 60–63

```
61 Инициализирует — : UObjectBase(InParams)
62 Пустое тело функции.
```

<a id="sym-1259627"></a>

## UObjectBaseUtility::SetFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 71 · function

```
void UObjectBaseUtility::SetFlags(EObjectFlags NewFlags)
```

AST · строки 71–76

```
73 Вызывает checkSlow(!(NewFlags & (RF_MarkAsNative | RF_MarkAsRootSet | RF_MirroredGarbage)))
74 Вызывает checkf(!(NewFlags & RF_MirroredGarbage) || (GetFlags() & (NewFlags & RF_MirroredGarbage)) == (NewFlags & RF_MirroredGarbage), TEXT("RF_MirroredGarbage can not be set through SetFlags function. Use MarkAsGarbage() instead"))
75 Вызывает AtomicallySetFlags(NewFlags)
```

<a id="sym-1259628"></a>

## UObjectBaseUtility::ClearFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 79 · function

```
void UObjectBaseUtility::ClearFlags(EObjectFlags FlagsToClear)
```

AST · строки 79–84

```
81 Вызывает checkSlow(!(FlagsToClear & (RF_MarkAsNative | RF_MarkAsRootSet | RF_MirroredGarbage)) || FlagsToClear == RF_AllFlags)
82 Вызывает checkf(!(FlagsToClear & RF_MirroredGarbage) || (GetFlags() & (FlagsToClear & RF_MirroredGarbage)) == RF_NoFlags, TEXT("RF_MirroredGarbage can not be cleared through ClearFlags function. Use ClearGarbage() instead"))
83 Вызывает AtomicallyClearFlags(FlagsToClear)
```

<a id="sym-1259629"></a>

## UObjectBaseUtility::HasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 92 · function

```
bool UObjectBaseUtility::HasAnyFlags(EObjectFlags FlagsToCheck) const
```

AST · строки 92–96

```
94 Вызывает checkSlow(!(FlagsToCheck & (RF_MarkAsNative | RF_MarkAsRootSet)) || FlagsToCheck == RF_AllFlags)
95 Возвращает (GetFlags() & FlagsToCheck) != 0
```

<a id="sym-1259630"></a>

## UObjectBaseUtility::HasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 105 · function

```
bool UObjectBaseUtility::HasAnyFlags(EObjectFlags FlagsToCheck,std::memory_order InMemoryOrder) const
```

AST · строки 105–109

```
107 Вызывает checkSlow(!(FlagsToCheck & (RF_MarkAsNative | RF_MarkAsRootSet)) || FlagsToCheck == RF_AllFlags)
108 Возвращает (GetFlags(InMemoryOrder) & FlagsToCheck) != 0
```

<a id="sym-1259631"></a>

## UObjectBaseUtility::HasAllFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 117 · function

```
bool UObjectBaseUtility::HasAllFlags(EObjectFlags FlagsToCheck) const
```

AST · строки 117–121

```
119 Вызывает checkSlow(!(FlagsToCheck & (RF_MarkAsNative | RF_MarkAsRootSet)) || FlagsToCheck == RF_AllFlags)
120 Возвращает ((GetFlags() & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1259632"></a>

## UObjectBaseUtility::HasAllFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 130 · function

```
bool UObjectBaseUtility::HasAllFlags(EObjectFlags FlagsToCheck,std::memory_order InMemoryOrder) const
```

AST · строки 130–134

```
132 Вызывает checkSlow(!(FlagsToCheck & (RF_MarkAsNative | RF_MarkAsRootSet)) || FlagsToCheck == RF_AllFlags)
133 Возвращает ((GetFlags(InMemoryOrder) & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1259633"></a>

## UObjectBaseUtility::GetMaskedFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 142 · function

```
UE_FORCEINLINE_HINT EObjectFlags UObjectBaseUtility::GetMaskedFlags(EObjectFlags Mask=RF_AllFlags) const
```

AST · строки 142–145

```
144 Возвращает EObjectFlags(GetFlags() & Mask)
```

<a id="sym-1259634"></a>

## UObjectBaseUtility::Mark

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 156 · function

```
UE_FORCEINLINE_HINT void UObjectBaseUtility::Mark(EObjectMark Marks) const
```

Передаёт управление MarkObject с аргументами this,Marks. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает MarkObject(this,Marks)
```

<a id="sym-1259635"></a>

## UObjectBaseUtility::UnMark

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 166 · function

```
UE_FORCEINLINE_HINT void UObjectBaseUtility::UnMark(EObjectMark Marks) const
```

Передаёт управление UnMarkObject с аргументами this,Marks. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает UnMarkObject(this,Marks)
```

<a id="sym-1259636"></a>

## UObjectBaseUtility::HasAnyMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 177 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::HasAnyMarks(EObjectMark Marks) const
```

Возвращает результат ObjectHasAnyMarks с аргументами this,Marks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает ObjectHasAnyMarks(this,Marks)
```

<a id="sym-1259637"></a>

## UObjectBaseUtility::HasAllMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 188 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::HasAllMarks(EObjectMark Marks) const
```

Возвращает результат ObjectHasAllMarks с аргументами this,Marks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает ObjectHasAllMarks(this,Marks)
```

<a id="sym-1259638"></a>

## UObjectBaseUtility::GetAllMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 199 · function

```
UE_FORCEINLINE_HINT EObjectMark UObjectBaseUtility::GetAllMarks() const
```

Возвращает результат ObjectGetAllMarks с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает ObjectGetAllMarks(this)
```

<a id="sym-1259639"></a>

## UObjectBaseUtility::MarkAsGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 207 · function

```
void UObjectBaseUtility::MarkAsGarbage()
```

AST · строки 207–216

```
209 Вызывает check(!IsRooted())
211 Вызывает AtomicallySetFlags(RF_MirroredGarbage)
212 Вызывает GUObjectArray.IndexToObject(InternalIndex)->SetGarbage()
215 Вызывает AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-1259640"></a>

## UObjectBaseUtility::ClearGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 221 · function

```
void UObjectBaseUtility::ClearGarbage()
```

AST · строки 221–225

```
223 Вызывает AtomicallyClearFlags(RF_MirroredGarbage)
224 Вызывает GUObjectArray.IndexToObject(InternalIndex)->ClearGarbage()
```

<a id="sym-1259641"></a>

## UObjectBaseUtility::AddToRoot

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 231 · function

```
UE_FORCEINLINE_HINT void UObjectBaseUtility::AddToRoot()
```

AST · строки 231–234

```
233 Вызывает GUObjectArray.IndexToObject(InternalIndex)->SetRootSet()
```

<a id="sym-1259642"></a>

## UObjectBaseUtility::RemoveFromRoot

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 237 · function

```
UE_FORCEINLINE_HINT void UObjectBaseUtility::RemoveFromRoot()
```

AST · строки 237–240

```
239 Вызывает GUObjectArray.IndexToObject(InternalIndex)->ClearRootSet()
```

<a id="sym-1259643"></a>

## UObjectBaseUtility::IsRooted

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 247 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::IsRooted() const
```

AST · строки 247–250

```
249 Возвращает GUObjectArray.IndexToObject(InternalIndex)->IsRootSet()
```

<a id="sym-1259644"></a>

## UObjectBaseUtility::GetRefCount

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 257 · function

```
UE_FORCEINLINE_HINT int32 UObjectBaseUtility::GetRefCount() const
```

AST · строки 257–260

```
259 Возвращает GUObjectArray.IndexToObject(InternalIndex)->GetRefCount()
```

<a id="sym-1259645"></a>

## UObjectBaseUtility::IsUnreachable

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 263 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::IsUnreachable() const
```

AST · строки 263–266

```
265 Возвращает GUObjectArray.IndexToObject(InternalIndex)->IsUnreachable()
```

<a id="sym-1259646"></a>

## UObjectBaseUtility::IsNative

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 269 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::IsNative() const
```

AST · строки 269–272

```
271 Возвращает GUObjectArray.IndexToObject(InternalIndex)->HasAnyFlags(EInternalObjectFlags::Native)
```

<a id="sym-1259647"></a>

## UObjectBaseUtility::SetInternalFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 280 · function

```
void UObjectBaseUtility::SetInternalFlags(EInternalObjectFlags FlagsToSet) const
```

AST с фрагментами · строки 280–287

```
282 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(InternalIndex);
283 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkf(!(FlagsToSet & EInternalObjectFlags::Garbage) || (FlagsToSet & EInternalObjectFlags::Garbage) == (ObjectItem->GetFlags() & EInternalObjectFlags::Garbage), TEXT("SetInternalFlags should not set the Garbage flag. Use MarkAsGarbage instead"));
285 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ObjectItem->SetFlags(FlagsToSet);
```

<a id="sym-1259648"></a>

## UObjectBaseUtility::GetInternalFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 295 · function

```
UE_FORCEINLINE_HINT EInternalObjectFlags UObjectBaseUtility::GetInternalFlags() const
```

AST · строки 295–298

```
297 Возвращает GUObjectArray.IndexToObject(InternalIndex)->GetFlags()
```

<a id="sym-1259649"></a>

## UObjectBaseUtility::HasAnyInternalFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 306 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::HasAnyInternalFlags(EInternalObjectFlags FlagsToCheck) const
```

AST · строки 306–309

```
308 Возвращает GUObjectArray.IndexToObject(InternalIndex)->HasAnyFlags(FlagsToCheck)
```

<a id="sym-1259650"></a>

## UObjectBaseUtility::ClearInternalFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 317 · function

```
void UObjectBaseUtility::ClearInternalFlags(EInternalObjectFlags FlagsToClear) const
```

AST · строки 317–322

```
319 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(InternalIndex);
320 Вызывает checkf(!(FlagsToClear & EInternalObjectFlags::Garbage) || (ObjectItem->GetFlags() & (FlagsToClear & EInternalObjectFlags::Garbage)) == EInternalObjectFlags::None, TEXT("ClearInternalFlags should not clear Garbage flag. Use ClearGarbage() instead"))
321 Вызывает ObjectItem->ClearFlags(FlagsToClear)
```

<a id="sym-1259651"></a>

## UObjectBaseUtility::AtomicallyClearInternalFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 330 · function

```
bool UObjectBaseUtility::AtomicallyClearInternalFlags(EInternalObjectFlags FlagsToClear) const
```

AST · строки 330–335

```
332 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(InternalIndex);
333 Вызывает checkf((ObjectItem->GetFlags() & (FlagsToClear & EInternalObjectFlags::Garbage)) == EInternalObjectFlags::None, TEXT("ClearInternalFlags should not clear Garbage flag. Use ClearGarbage() instead"))
334 Возвращает ObjectItem->ThisThreadAtomicallyClearedFlag(FlagsToClear)
```

<a id="sym-1259652"></a>

## UObjectBaseUtility::GetFullName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 352 · prototype

```
FString UObjectBaseUtility::GetFullName(const UObject * StopOuter=NULL,EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248156)

Комментарий исходника

```
Returns the fully qualified pathname for this object as well as the name of the class, in the format:
'ClassName Outermost[.Outer].Name'.

@param	StopOuter	if specified, indicates that the output string should be relative to this object.  if StopOuter
					does not exist in this object's Outer chain, the result would be the same as passing NULL.
@param	Flags		flags that control the behavior of full name generation

@note	safe to call on NULL object pointers!
```

<a id="sym-1259653"></a>

## UObjectBaseUtility::GetFullName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 357 · prototype

```
void UObjectBaseUtility::GetFullName(const UObject * StopOuter,FString & ResultString,EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248157)

Комментарий исходника

```
Version of GetFullName() that eliminates unnecessary copies.
```

<a id="sym-1259654"></a>

## UObjectBaseUtility::GetFullName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 370 · prototype

```
void UObjectBaseUtility::GetFullName(FStringBuilderBase & ResultString,const UObject * StopOuter=NULL,EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248158)

Комментарий исходника

```
Returns the fully qualified pathname for this object as well as the name of the class, in the format:
'ClassName Outermost[.Outer].Name'.

@param	ResultString StringBuilder to populate
@param	StopOuter	if specified, indicates that the output string should be relative to this object.  if StopOuter
					does not exist in this object's Outer chain, the result would be the same as passing NULL.
@param	Flags		flags that control the behavior of full name generation

@note	safe to call on NULL object pointers!
```

<a id="sym-1259655"></a>

## UObjectBaseUtility::GetPathName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 381 · prototype

```
FString UObjectBaseUtility::GetPathName(const UObject * StopOuter=NULL) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248153)

Комментарий исходника

```
Returns the fully qualified pathname for this object, in the format:
'Outermost[.Outer].Name'

@param	StopOuter	if specified, indicates that the output string should be relative to this object.  if StopOuter
					does not exist in this object's Outer chain, the result would be the same as passing NULL.

@note	safe to call on NULL object pointers!
```

<a id="sym-1259656"></a>

## UObjectBaseUtility::GetPathName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 386 · prototype

```
void UObjectBaseUtility::GetPathName(const UObject * StopOuter,FString & ResultString) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248154)

Комментарий исходника

```
Versions of GetPathName() that eliminates unnecessary copies and allocations.
```

<a id="sym-1259657"></a>

## UObjectBaseUtility::GetPathName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 387 · prototype

```
void UObjectBaseUtility::GetPathName(const UObject * StopOuter,FStringBuilderBase & ResultString) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248155)

<a id="sym-1259658"></a>

## UObjectBaseUtility::IsGarbageEliminationEnabled

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 390 · function

```
bool UObjectBaseUtility::IsGarbageEliminationEnabled()
```

AST · строки 390–393

```
392 Возвращает bGarbageEliminationEnabled
```

<a id="sym-1259659"></a>

## UObjectBaseUtility::SetGarbageEliminationEnabled

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 396 · prototype

```
void UObjectBaseUtility::SetGarbageEliminationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244694)

Комментарий исходника

```
Helper function to try to set the private bGarbageEliminationEnabled variable.
```

<a id="sym-1259660"></a>

## UObjectBaseUtility::ForceSetGarbageEliminationEnabledForTest

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 399 · function

```
void UObjectBaseUtility::ForceSetGarbageEliminationEnabledForTest(bool bEnabled)
```

Выполняет присваивание bGarbageEliminationEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 399–402

```
401 Записывает в bGarbageEliminationEnabled значение bEnabled
```

<a id="sym-1259661"></a>

## UObjectBaseUtility::CanBeClusterRoot

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 410 · function

```
bool UObjectBaseUtility::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 410–413

```
412 Возвращает false
```

<a id="sym-1259662"></a>

## UObjectBaseUtility::CanBeInCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 420 · prototype

```
bool UObjectBaseUtility::CanBeInCluster() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248224)

Комментарий исходника

```
Called during cluster construction if the object can be added to a cluster

@return	true if this object can be inside of a cluster
```

<a id="sym-1259663"></a>

## UObjectBaseUtility::CreateCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 425 · prototype

```
void UObjectBaseUtility::CreateCluster()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248225)

Комментарий исходника

```
Called after PostLoad to create UObject cluster
```

<a id="sym-1259664"></a>

## UObjectBaseUtility::OnClusterMarkedAsPendingKill

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 430 · function

```
void UObjectBaseUtility::OnClusterMarkedAsPendingKill()
```

AST · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-1259665"></a>

## UObjectBaseUtility::AddToCluster

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 437 · prototype

```
void UObjectBaseUtility::AddToCluster(UObjectBaseUtility * ClusterRootOrObjectFromCluster,bool bAddAsMutableObject=false)
```

Комментарий исходника

```
Adds this objects to a GC cluster that already exists
@param ClusterRootOrObjectFromCluster Object that belongs to the cluster we want to add this object to.
@param Add this object to the target cluster as a mutable object without adding this object's references.
```

<a id="sym-1259666"></a>

## UObjectBaseUtility::GetFullGroupName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 446 · prototype

```
FString UObjectBaseUtility::GetFullGroupName(bool bStartWithOuter) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248159)

Комментарий исходника

```
Walks up the chain of packages until it reaches the top level, which it ignores.

@param	bStartWithOuter		whether to include this object's name in the returned string
@return	string containing the path name for this object, minus the outermost-package's name
```

<a id="sym-1259667"></a>

## UObjectBaseUtility::GetName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 453 · function

```
UE_FORCEINLINE_HINT FString UObjectBaseUtility::GetName() const
```

AST · строки 453–456

```
455 Возвращает GetFName().ToString()
```

<a id="sym-1259668"></a>

## UObjectBaseUtility::GetName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 459 · function

```
UE_FORCEINLINE_HINT void UObjectBaseUtility::GetName(FString & ResultString) const
```

AST · строки 459–462

```
461 Вызывает GetFName().ToString(ResultString)
```

<a id="sym-1259669"></a>

## UObjectBaseUtility::AppendName

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 464 · function

```
UE_FORCEINLINE_HINT void UObjectBaseUtility::AppendName(FString & ResultString) const
```

AST · строки 464–467

```
466 Вызывает GetFName().AppendString(ResultString)
```

<a id="sym-1259670"></a>

## UObjectBaseUtility::IsPackageExternal

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 478 · prototype

```
bool UObjectBaseUtility::IsPackageExternal() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248160)

Комментарий исходника

```
Get the object packaging mode.
@return true if object has a different package than its outer's package
```

<a id="sym-1259671"></a>

## UObjectBaseUtility::DetachExternalPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 484 · prototype

```
void UObjectBaseUtility::DetachExternalPackage()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248161)

Комментарий исходника

```
Utility function to temporarily detach the object external package, if any
GetPackage will report the outer's package once detached
```

<a id="sym-1259672"></a>

## UObjectBaseUtility::ReattachExternalPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 490 · prototype

```
void UObjectBaseUtility::ReattachExternalPackage()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248162)

Комментарий исходника

```
Utility function to reattach the object external package, if any
GetPackage will report the object external package if set after this call
```

<a id="sym-1259673"></a>

## UObjectBaseUtility::GetOutermostObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 497 · prototype

```
UObject * UObjectBaseUtility::GetOutermostObject() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248163)

Комментарий исходника

```
Walks up the list of outers until it finds the top-level one that isn't a package.
Will return null if called on a package
@return outermost non package Outer.
```

<a id="sym-1259674"></a>

## UObjectBaseUtility::GetPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 504 · prototype

```
UPackage * UObjectBaseUtility::GetPackage() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248164)

Комментарий исходника

```
Walks up the list of outers until it finds a package directly associated with the object.

@return the package the object is in.
```

<a id="sym-1259675"></a>

## UObjectBaseUtility::GetVersePath

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 511 · prototype

```
UE_INTERNAL UE::Core::FVersePath UObjectBaseUtility::GetVersePath() const
```

Комментарий исходника

```
Gets the versepath of the UObject.

@return The VersePath of the object
```

<a id="sym-1259676"></a>

## UObjectBaseUtility::GetOutermost

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 519 · prototype

```
UPackage * UObjectBaseUtility::GetOutermost() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248166)

Комментарий исходника

```
Legacy function, has the same behavior as GetPackage
use GetPackage instead.
@return the package the object is in.
@see GetPackage
```

<a id="sym-1259677"></a>

## UObjectBaseUtility::MarkPackageDirty

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 527 · prototype

```
bool UObjectBaseUtility::MarkPackageDirty() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248167)

Комментарий исходника

```
Finds the outermost package and marks it dirty. 
The editor suppresses this behavior during load as it is against policy to dirty packages simply by loading them.

@return false if the request to mark the package dirty was suppressed by the editor and true otherwise.
```

<a id="sym-1259678"></a>

## UObjectBaseUtility::IsTemplate

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 535 · prototype

```
bool UObjectBaseUtility::IsTemplate(EObjectFlags TemplateTypes=RF_ArchetypeObject|RF_ClassDefaultObject) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248168)

Комментарий исходника

```
Determines whether this object is a template object by checking flags on the object and the outer chain.

@param	TemplateTypes	Specific flags to look for, the default checks class default and non-class templates
@return	true if this object is a template object that can be used as an archetype
```

<a id="sym-1259679"></a>

## UObjectBaseUtility::GetTypedOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 543 · prototype

```
UObject * UObjectBaseUtility::GetTypedOuter(UClass * Target) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248169)

Комментарий исходника

```
Traverses the outer chain searching for the next object of a certain type.  (T must be derived from UObject)

@param	Target class to search for
@return	a pointer to the first object in this object's Outer chain which is of the correct type.
```

<a id="sym-1259680"></a>

## UObjectBaseUtility::GetTypedOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 551 · function

```
T * UObjectBaseUtility::GetTypedOuter() const
```

AST · строки 551–554

```
553 Возвращает (T *)GetTypedOuter(T::StaticClass())
```

<a id="sym-1259681"></a>

## UObjectBaseUtility::GetImplementingOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 562 · function

```
InterfaceClassType * UObjectBaseUtility::GetImplementingOuter() const
```

AST · строки 562–570

```
564 Объявляет — UClass* InterfaceClass = InterfaceClassType::UClassType::StaticClass();
565 Если (UObjectBaseUtility* ImplementingOuter = GetImplementingOuterObject(InterfaceClass))
567   Возвращает static_cast<InterfaceClassType*>(ImplementingOuter->GetInterfaceAddress(InterfaceClass))
569 Возвращает nullptr
```

<a id="sym-1259682"></a>

## UObjectBaseUtility::GetImplementingOuterObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 578 · prototype

```
UObjectBaseUtility * UObjectBaseUtility::GetImplementingOuterObject(const UClass * InInterfaceClass) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248170)

Комментарий исходника

```
Traverses the outer chain looking for the next object that implements the specified UInterface (InInterfaceClass must be a subclass of UInterface)

@param	InInterfaceClass	Target interface to search for
@return	a pointer to the first object in this object's Outer chain which implements the specified interface.
```

<a id="sym-1259683"></a>

## UObjectBaseUtility::IsIn

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 584 · prototype

```
bool UObjectBaseUtility::IsIn(const UObject * SomeOuter) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248171)

Комментарий исходника

```
Return the dispatch to `IsInOuter` or `IsInPackage` depending on SomeOuter's class. 
Legacy function, preferably use IsInOuter or IsInPackage depending on use case.
```

<a id="sym-1259684"></a>

## UObjectBaseUtility::IsIn

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 590 · prototype

```
bool UObjectBaseUtility::IsIn(const UPackage * SomePackage) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248172)

Комментарий исходника

```
Overload to determine if an object is in the specified package which can now be different than its outer chain.
Calls IsInPackage.
```

<a id="sym-1259685"></a>

## UObjectBaseUtility::IsInOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 593 · prototype

```
bool UObjectBaseUtility::IsInOuter(const UObject * SomeOuter) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248173)

Комментарий исходника

```
Returns true if the object is contained in the specified outer.
```

<a id="sym-1259686"></a>

## UObjectBaseUtility::IsInPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 596 · prototype

```
bool UObjectBaseUtility::IsInPackage(const UPackage * SomePackage) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248174)

Комментарий исходника

```
Returns true if the object is contained in the specified package.
```

<a id="sym-1259687"></a>

## UObjectBaseUtility::IsInA

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 603 · prototype

```
bool UObjectBaseUtility::IsInA(const UClass * SomeBaseClass) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248175)

Комментарий исходника

```
Find out if this object is inside (has an outer) that is of the specified class
@param SomeBaseClass	The base class to compare against
@return True if this object is in an object of the given type.
```

<a id="sym-1259688"></a>

## UObjectBaseUtility::RootPackageHasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 612 · prototype

```
bool UObjectBaseUtility::RootPackageHasAnyFlags(uint32 CheckFlagMask) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248176)

Комментарий исходника

```
Checks whether this object's top-most package has any of the specified flags

@param	CheckFlagMask	a bitmask of EPackageFlags values to check for

@return	true if the PackageFlags member of this object's top-package has any bits from the mask set.
```

<a id="sym-1259689"></a>

## UObjectBaseUtility::IsChildOfWorkaround

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 621 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::IsChildOfWorkaround(const ClassType * ObjClass,const ClassType * TestCls)
```

Возвращает результат ObjClass->IsChildOf с аргументами TestCls. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–624

```
623 Возвращает ObjClass->IsChildOf(TestCls)
```

<a id="sym-1259690"></a>

## UObjectBaseUtility::IsA

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 633 · function

```
bool UObjectBaseUtility::IsA(OtherClassType SomeBase) const
```

AST · строки 633–650

```
639 Объявляет — const UClass* SomeBaseClass = SomeBase;
640 Операция — (void)SomeBaseClass
641 Вызывает checkfSlow(SomeBaseClass, TEXT("IsA(NULL) cannot yield meaningful results"))
643 Объявляет — const UClass* ThisClass = GetClass();
646 Вызывает UE_ASSUME(SomeBaseClass)
647 Вызывает UE_ASSUME(ThisClass)
649 Возвращает IsChildOfWorkaround(ThisClass, SomeBaseClass)
```

<a id="sym-1259691"></a>

## UObjectBaseUtility::IsA

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 654 · function

```
bool UObjectBaseUtility::IsA() const
```

AST · строки 654–657

```
656 Возвращает IsA(T::StaticClass())
```

<a id="sym-1259692"></a>

## UObjectBaseUtility::FindNearestCommonBaseClass

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 664 · prototype

```
const UClass * UObjectBaseUtility::FindNearestCommonBaseClass(const UClass * TestClass) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248177)

Комментарий исходника

```
Finds the most-derived class which is a parent of both TestClass and this object's class.

@param	TestClass	the class to find the common base for
```

<a id="sym-1259693"></a>

## UObjectBaseUtility::GetInterfaceAddress

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 675 · prototype

```
void * UObjectBaseUtility::GetInterfaceAddress(UClass * InterfaceClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248178)

Комментарий исходника

```
Returns a pointer to this object safely converted to a pointer of the specified interface class.

@param	InterfaceClass	the interface class to use for the returned type

@return	a pointer that can be assigned to a variable of the interface type specified, or NULL if this object's
		class doesn't implement the interface indicated.  Will be the same value as 'this' if the interface class
		isn't native.
```

<a id="sym-1259694"></a>

## UObjectBaseUtility::GetNativeInterfaceAddress

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 681 · prototype

```
void * UObjectBaseUtility::GetNativeInterfaceAddress(UClass * InterfaceClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248179)

Комментарий исходника

```
Returns a pointer to the I* native interface object that this object implements.
Returns NULL if this object does not implement InterfaceClass, or does not do so natively.
```

<a id="sym-1259695"></a>

## UObjectBaseUtility::GetNativeInterfaceAddress

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 687 · function

```
const void * UObjectBaseUtility::GetNativeInterfaceAddress(UClass * InterfaceClass) const
```

AST · строки 687–690

```
689 Возвращает const_cast<UObjectBaseUtility*>(this)->GetNativeInterfaceAddress(InterfaceClass)
```

<a id="sym-1259696"></a>

## UObjectBaseUtility::IsTemplateForSubobjects

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 699 · prototype

```
bool UObjectBaseUtility::IsTemplateForSubobjects(EObjectFlags TemplateTypes=RF_ClassDefaultObject|RF_DefaultSubObject|RF_InheritableComponentTemplate) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248180)

Комментарий исходника

```
Returns whether this is a template that can be used to create instanced subobjects.
By default this includes subobjects of a class default object and other templates associated with a class.

@param	TemplateTypes	Specific flags to check on this object and the outer chain
@return	true if this is a template for creating instanced subobjects
```

<a id="sym-1259697"></a>

## UObjectBaseUtility::IsDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 711 · prototype

```
bool UObjectBaseUtility::IsDefaultSubobject() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248181)

Комментарий исходника

```
Returns whether this is a subobject (template or instance) that was originally defined inside a default class object.
This will return true for all instanced objects created from an archetype that is not a class default object,
but will only return true for template objects nested directly inside a class default object.

@warning The behavior of this function is inconsistent for historical reasons and is not equivalent to RF_DefaultSubobject.
			Call IsTemplateSubobject to handle all types of subobject templates, or call GetArchetype() first if you have an instance.

@return	true if this was instanced from a subobject template, or is the direct subobject of a class default object
```

<a id="sym-1259698"></a>

## UObjectBaseUtility::GetLinker

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 723 · prototype

```
class:FLinkerLoad * UObjectBaseUtility::GetLinker() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248636)

Комментарий исходника

```
Returns the linker for this object.

@return	a pointer to the linker for this object, or NULL if this object has no linker
```

<a id="sym-1259699"></a>

## UObjectBaseUtility::GetLinkerIndex

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 731 · prototype

```
int32 UObjectBaseUtility::GetLinkerIndex() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248637)

Комментарий исходника

```
Returns this object's LinkerIndex.

@return	the index into my linker's ExportMap for the FObjectExport
		corresponding to this object.
```

<a id="sym-1259700"></a>

## UObjectBaseUtility::GetLinkerUEVersion

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 742 · prototype

```
FPackageFileVersion UObjectBaseUtility::GetLinkerUEVersion() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244688)

Комментарий исходника

```
Returns the UE version of the linker for this object.

@return	the UE version of the engine's package file when this object
		was last saved, or GPackageFileUEVersion (current version) if
		this object does not have a linker, which indicates that
		a) this object is a native only class, or
		b) this object's linker has been detached, in which case it is already fully loaded
```

<a id="sym-1259701"></a>

## UObjectBaseUtility::GetLinkerLicenseeUEVersion

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 753 · prototype

```
int32 UObjectBaseUtility::GetLinkerLicenseeUEVersion() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244690)

Комментарий исходника

```
Returns the licensee version of the linker for this object.

@return	the licensee version of the engine's package file when this object
		was last saved, or GPackageFileLicenseeVersion (current version) if
		this object does not have a linker, which indicates that
		a) this object is a native only class, or
		b) this object's linker has been detached, in which case it is already fully loaded
```

<a id="sym-1259702"></a>

## UObjectBaseUtility::GetLinkerCustomVersion

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 764 · prototype

```
int32 UObjectBaseUtility::GetLinkerCustomVersion(FGuid CustomVersionKey) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244689)

Комментарий исходника

```
Returns the custom version of the linker for this object corresponding to the given custom version key.

@return	the custom version of the engine's package file when this object
		was last saved, or the current version if
		this object does not have a linker, which indicates that
		a) this object is a native only class, or
		b) this object's linker has been detached, in which case it is already fully loaded
```

<a id="sym-1259703"></a>

## UObjectBaseUtility::operator <

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 771 · function

```
UE_FORCEINLINE_HINT bool UObjectBaseUtility::operator <(const UObjectBaseUtility & Other) const
```

AST · строки 771–774

```
773 Возвращает GetName() < Other.GetName()
```

<a id="sym-1259704"></a>

## UObjectBaseUtility::ResetStatID

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 782 · function

```
void UObjectBaseUtility::ResetStatID()
```

AST · строки 782–788

```
784 Записывает в GUObjectArray.IndexToObject(InternalIndex)->StatID значение TStatId()
785 Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS_UOBJECT
786   Записывает в GUObjectArray.IndexToObject(InternalIndex)->StatIDStringStorage значение nullptr
```

<a id="sym-1259705"></a>

## UObjectBaseUtility::GetStatID

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 795 · function

```
TStatId UObjectBaseUtility::GetStatID(bool bForDeferredUse=false) const
```

AST с фрагментами · строки 795–828

```
797 Объявляет — TStatId Result{};
798 Фрагмент с неоднозначным синтаксисом — UE_AUTORTFM_OPEN {
800 Ветка препроцессора — #if STATS
801   Объявляет — const TStatId& StatID = GUObjectArray.IndexToObject(InternalIndex)->StatID;
804   Если (bForDeferredUse || FThreadStats::IsCollectingData(GET_STATID(STAT_UObjectsStatGroupTester)))
806     Если (!StatID.IsValidStat())
808       Вызывает CreateStatID()
810     Записывает в Result значение StatID
812   Иначе
814     Записывает в Result значение TStatId()
816   Ветка препроцессора — #elif ENABLE_STATNAMEDEVENTS_UOBJECT
817     Объявляет — const TStatId& StatID = GUObjectArray.IndexToObject(InternalIndex)->StatID;
818     Если (!StatID.IsValidStat() && (bForDeferredUse || GCycleStatsShouldEmitNamedEvents))
820       Вызывает CreateStatID()
822     Записывает в Result значение StatID
823     Ветка препроцессора — #else
824       Записывает в Result значение TStatId()
```

<a id="sym-1259706"></a>

## UObjectBaseUtility::CreateStatID

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 833 · function

```
void UObjectBaseUtility::CreateStatID() const
```

AST · строки 833–836

```
835 Вызывает GUObjectArray.IndexToObject(InternalIndex)->CreateStatID()
```

<a id="sym-1259707"></a>

## UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 844 · prototype

```
void UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections(const class FConfigModificationTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248182)

<a id="sym-1259708"></a>

## IsPossiblyAllocatedUObjectPointer

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 848 · function

```
bool IsPossiblyAllocatedUObjectPointer(UObject * Ptr)
```

AST · строки 848–869

```
850 Объявляет — auto CountByteValues = [](UPTRINT Val, UPTRINT ByteVal) -> int32 { int32 Result = 0; // != changed to < because of false positive in MSVC's static analyzer: warning C6295: Ill-defined for-loop. Loop executes infinitely. for (int32 I = 0; I < sizeof(UPTRINT); ++I) { if ((Val & 0xFF) == ByteVal) { ++Result; } Val >>= 8; } return Result; };
867 Объявляет — UPTRINT PtrVal = (UPTRINT)Ptr;
868 Возвращает PtrVal >= 0x1000 && CountByteValues(PtrVal, 0xCD) < sizeof(UPTRINT) / 2
```

<a id="sym-1259709"></a>

## IsPossiblyAllocatedUObjectPointer::__anon0bb84d360102

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 851 · function

```
int32 IsPossiblyAllocatedUObjectPointer::__anon0bb84d360102(UPTRINT Val, UPTRINT ByteVal)
```

Лямбда AST · строки 851–865

```
850 Захват лямбды — []
852 Объявляет — int32 Result = 0;
855 Цикл — for (int32 I = 0; I < sizeof(UPTRINT); ++I)
857   Если ((Val & 0xFF) == ByteVal)
859     Операция — ++Result
861   Обновляет Val операцией >>= с 8
864 Возвращает Result
```

<a id="sym-1259710"></a>

## GetFNameSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 876 · function

```
FName GetFNameSafe(const UObjectBaseUtility * Object)
```

AST · строки 876–886

```
878 Если (Object == nullptr)
880   Возвращает NAME_None
882 Иначе
884   Возвращает Object->GetFName()
```

<a id="sym-1259711"></a>

## GetNameSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 893 · function

```
FString GetNameSafe(const UObjectBaseUtility * Object)
```

AST · строки 893–903

```
895 Если (Object == nullptr)
897   Возвращает TEXT("None")
899 Иначе
901   Возвращает Object->GetName()
```

<a id="sym-1259712"></a>

## GetNameSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 912 · function

```
FString GetNameSafe(const TObjectPtr<T> & ObjectPtr)
```

AST · строки 912–922

```
914 Если (ObjectPtr)
916   Возвращает ObjectPtr.GetName()
918 Иначе
920   Возвращает TEXT("None")
```

<a id="sym-1259713"></a>

## GetPathNameSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 930 · function

```
FString GetPathNameSafe(const UObjectBaseUtility * Object)
```

AST · строки 930–940

```
932 Если (Object == nullptr)
934   Возвращает TEXT("None")
936 Иначе
938   Возвращает Object->GetPathName()
```

<a id="sym-1259714"></a>

## GetFullNameSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 947 · function

```
FString GetFullNameSafe(const UObjectBaseUtility * Object)
```

AST · строки 947–957

```
949 Если (!Object || !Object->GetClass())
951   Возвращает TEXT("None")
953 Иначе
955   Возвращает Object->GetFullName()
```

<a id="sym-1259715"></a>

## GetParentNativeClass

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 963 · prototype

```
UClass * GetParentNativeClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248185)

Комментарий исходника

```
Returns the native (C++) parent class of the supplied class
If supplied class is native, it will be returned.
```

<a id="sym-1259716"></a>

## GetTopMostNonNativeClass

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 976 · prototype

```
UClass * GetTopMostNonNativeClass(UClass * Class,bool bAllowReturnNativeClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248186)

Комментарий исходника

```
Returns the TopMost non-native parent class of the supplied class.

@param Class - The class used to find its TopMost non-native parent class.
@param bAllowReturnNativeClass - If supplied class is native, it will be returned.

@return
- TopMost non-native parent class found in the hierarchy.
- Class if the supplied Class is already native and bAllowReturnNativeClass is true.
- nullptr if the supplied class is already native and bAllowReturnNativeClass is false.
```

<a id="sym-1259717"></a>

## GetClassTraceScope

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 983 · prototype

```
FName GetClassTraceScope(const UObjectBaseUtility * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244691)

<a id="sym-1259718"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 995 · function

```
FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObjectBaseUtility * Object)
```

AST с фрагментами · строки 995–1019

```
997 Операция — UE_AUTORTFM_OPEN { if (Object) { bool bStarted = false; TStatId ObjectStatId = Object->GetStatID(); if (FThreadStats::IsCollectingData(ObjectStatId)) { Start(ObjectStatId); bStarted = true; } #if CPUPROFILERTRACE_ENABLED if (!bStarted && UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel)) { StartObjectTrace(Object); } #endif } }
1018 Вызывает AutoRTFM::PushOnAbortHandler(this, [this](){ this->Stop(); })
```

<a id="sym-1259719"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject::__anon0bb84d360202

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1018 · function

```
FScopeCycleCounterUObject::FScopeCycleCounterUObject::__anon0bb84d360202()
```

Лямбда AST · строки 1018–1018

```
1018 Захват лямбды — [this]
1018 Вызывает this->Stop()
```

<a id="sym-1259720"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1023 · function

```
FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObjectBaseUtility * Object,TStatId OtherStat)
```

AST с фрагментами · строки 1023–1050

```
1025 Операция — UE_AUTORTFM_OPEN { if (Object) { bool bStarted = false; if (FThreadStats::IsCollectingData(OtherStat)) { TStatId ObjectStatId = Object->GetStatID(); if (!ObjectStatId.IsNone()) { Start(ObjectStatId); bStarted = true; } } #if CPUPROFILERTRACE_ENABLED if (!bStarted && UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel)) { StartObjectTrace(Object); } #endif } }
1049 Вызывает AutoRTFM::PushOnAbortHandler(this, [this](){ this->Stop(); })
```

<a id="sym-1259721"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject::__anon0bb84d360302

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1049 · function

```
FScopeCycleCounterUObject::FScopeCycleCounterUObject::__anon0bb84d360302()
```

Лямбда AST · строки 1049–1049

```
1049 Захват лямбды — [this]
1049 Вызывает this->Stop()
```

<a id="sym-1259722"></a>

## FScopeCycleCounterUObject::StartObjectTrace

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1053 · prototype

```
void FScopeCycleCounterUObject::StartObjectTrace(const UObjectBaseUtility * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244692)

<a id="sym-1259723"></a>

## FScopeCycleCounterUObject::~FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1059 · function

```
FScopeCycleCounterUObject::~FScopeCycleCounterUObject()
```

AST с фрагментами · строки 1059–1066

```
1061 Вызывает AutoRTFM::PopOnAbortHandler(this)
1062 Операция — UE_AUTORTFM_OPEN { Stop(); }
```

<a id="sym-1259724"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1083 · function

```
FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObjectBaseUtility * Object)
```

AST с фрагментами · строки 1083–1108

```
1084 Инициализирует — : ScopeCycleCounter(Object ? Object->GetStatID().StatString : nullptr) #if ENABLE_STATNAMEDEVENTS_UOBJECT && CPUPROFILERTRACE_ENABLED , bPop(false)
1089 Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS_UOBJECT && CPUPROFILERTRACE_ENABLED
1090   Фрагмент с неоднозначным синтаксисом — UE_AUTORTFM_OPEN { if (GCycleStatsShouldEmitNamedEvents && UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel) && Object) {
1094   Объявляет — const TStatId ObjectStatId = Object->GetStatID();
1095   Если (ObjectStatId.IsValidStat())
1097     Записывает в bPop значение true
1098     Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(ObjectStatId.StatString)
1100   Фрагмент с неоднозначным синтаксисом — } }
1101   Операция — ;
1103   Если (bPop)
1105     Вызывает AutoRTFM::PushOnAbortHandler(this, [](){ FCpuProfilerTrace::OutputEndEvent(); })
```

<a id="sym-1259725"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject::__anon0bb84d360402

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1105 · function

```
FScopeCycleCounterUObject::FScopeCycleCounterUObject::__anon0bb84d360402()
```

Лямбда AST · строки 1105–1105

```
1105 Захват лямбды — []
1105 Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-1259726"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1110 · function

```
UE_FORCEINLINE_HINT FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObjectBaseUtility * Object,TStatId OtherStat)
```

AST · строки 1110–1113

```
1112 Пустое тело функции.
```

<a id="sym-1259727"></a>

## FScopeCycleCounterUObject::~FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1115 · function

```
FScopeCycleCounterUObject::~FScopeCycleCounterUObject()
```

AST с фрагментами · строки 1115–1128

```
1117 Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS_UOBJECT && CPUPROFILERTRACE_ENABLED
1118   Если (bPop)
1120     Вызывает AutoRTFM::PopOnAbortHandler(this)
1122     Операция — UE_AUTORTFM_OPEN { FCpuProfilerTrace::OutputEndEvent(); }
```

<a id="sym-1259728"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1141 · function

```
UE_FORCEINLINE_HINT FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObject * InStatObject,TStatId OtherStat=TStatId ())
```

AST · строки 1141–1144

```
1143 Записывает в StatObject значение GHitchDetected ? nullptr : InStatObject
```

<a id="sym-1259729"></a>

## FScopeCycleCounterUObject::~FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1146 · function

```
FScopeCycleCounterUObject::~FScopeCycleCounterUObject()
```

AST с фрагментами · строки 1146–1155

```
1148 Если (GHitchDetected && StatObject)
1150   Операция — UE_AUTORTFM_OPEN { ReportHitch(); }
```

<a id="sym-1259730"></a>

## FScopeCycleCounterUObject::ReportHitch

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1157 · prototype

```
void FScopeCycleCounterUObject::ReportHitch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1259731"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1167 · function

```
UE_FORCEINLINE_HINT FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObjectBaseUtility * Object)
```

AST · строки 1167–1169

```
1168 Пустое тело функции.
```

<a id="sym-1259732"></a>

## FScopeCycleCounterUObject::FScopeCycleCounterUObject

Source/Runtime/CoreUObject/Public/UObject/UObjectBaseUtility.h, строка 1170 · function

```
UE_FORCEINLINE_HINT FScopeCycleCounterUObject::FScopeCycleCounterUObject(const UObjectBaseUtility * Object,TStatId OtherStat)
```

AST · строки 1170–1172

```
1171 Пустое тело функции.
```

<a id="sym-1259733"></a>

## DumpClusterToLog

Source/Runtime/CoreUObject/Public/UObject/UObjectClusters.h, строка 22 · prototype

```
void DumpClusterToLog(const struct FUObjectCluster & Cluster,bool bHierarchy,bool bIndexOnly)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248199)

Комментарий исходника

```
Dumps a single cluster to log
```

<a id="sym-1259734"></a>

## ListClusters

Source/Runtime/CoreUObject/Public/UObject/UObjectClusters.h, строка 25 · prototype

```
void ListClusters(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248202)

Комментарий исходника

```
Dumps all clusters to log.
```

<a id="sym-1259735"></a>

## FindStaleClusters

Source/Runtime/CoreUObject/Public/UObject/UObjectClusters.h, строка 28 · prototype

```
void FindStaleClusters(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248208)

Комментарий исходника

```
Attempts to find clusters with no references to them
```

<a id="sym-1259736"></a>

## CanCreateObjectClusters

Source/Runtime/CoreUObject/Public/UObject/UObjectClusters.h, строка 33 · prototype

```
bool CanCreateObjectClusters()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248221)

Комментарий исходника

```
Whether object clusters can be created or not.
```

<a id="sym-1259737"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 85 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUObjectGlobals,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1259738"></a>

## FObjectDuplicationParameters::FObjectDuplicationParameters

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 236 · prototype

```
FObjectDuplicationParameters::FObjectDuplicationParameters(UObject * InSourceObject,UObject * InDestOuter)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248354)

Комментарий исходника

```
Constructor
```

<a id="sym-1259739"></a>

## UE::IsSavingPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 246 · prototype

```
bool UE::IsSavingPackage()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247388)

Комментарий исходника

```
Return if the current thread is in a saving scope.
@returns true the current thread is inside a saving scope.
```

<a id="sym-1259740"></a>

## UE::IsSavingPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 254 · prototype

```
bool UE::IsSavingPackage(UObject * InOuter)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247389)

Комментарий исходника

```
Return if the passed in package is currently saving,
or if if the current thread is in a saving scope if InOuter == nullptr.
@param InOuter The object which we want to check if its package is saving
@returns true if the package is saving, or if the current thread is in a saving scope if InOuter == nullptr.
```

<a id="sym-1259741"></a>

## UE::SetIsSavingPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 263 · prototype

```
void UE::SetIsSavingPackage(bool bIsSavingPackage)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247390)

Комментарий исходника

```
Used to toggle the value which is needed is some rare circumstance.

@param bIsSavingPackage The value we want to set for the current thread.

@note Should be used with TGuardValueAccessors for RAII style restore of the old flag.
```

<a id="sym-1259742"></a>

## ParsePropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 273 · prototype

```
TArray<const TCHAR * > ParsePropertyFlags(EPropertyFlags Flags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244659)

Комментарий исходника

```
Parses a bit mask of property flags into an array of string literals that match the flags
```

<a id="sym-1259743"></a>

## GetTransientPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 276 · prototype

```
UPackage * GetTransientPackage()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244674)

Комментарий исходника

```
Returns the transient top-level package, which is useful for temporarily storing objects that should never be saved
```

<a id="sym-1259744"></a>

## GetTransientPackageAsObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 277 · prototype

```
UObject * GetTransientPackageAsObject()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244675)

<a id="sym-1259745"></a>

## GetTransientOuterForRename

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 280 · prototype

```
UObject * GetTransientOuterForRename(UClass * ForClass)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244676)

Комментарий исходника

```
Returns an object in the transient package which respects the rules of Within
```

<a id="sym-1259746"></a>

## GetIniFilenameFromObjectsReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 287 · prototype

```
const FString * GetIniFilenameFromObjectsReference(const FString & ObjectsReferenceString)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248298)

Комментарий исходника

```
Gets INI file name from object's reference if it contains one. 

@returns If object reference doesn't contain any INI reference the function returns nullptr. Otherwise a ptr to INI's file name.
```

<a id="sym-1259747"></a>

## ResolveIniObjectsReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 298 · prototype

```
FString ResolveIniObjectsReference(const FString & ObjectReference,const FString * IniFilename=nullptr,bool bThrow=false)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248297)

Комментарий исходника

```
Resolves ini object path to string object path. This used to happen automatically in ResolveName but now must be called manually

@param ObjectReference Ini reference, of the form engine-ini:/Script/Engine.Engine.DefaultMaterialName
@param IniFilename Ini filename. If null it will call GetIniFilenameFromObjectsReference
@param bThrow If true, will print an error if it can't find the file

@returns Resolved object path.
```

<a id="sym-1259748"></a>

## ResolveName

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 312 · prototype

```
bool ResolveName(UObject * & Outer,FString & ObjectsReferenceString,bool Create,bool Throw,uint32 LoadFlags=LOAD_None,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248300)

Комментарий исходника

```
Internal function that takes a fully qualified or relative object path string and converts it into a path relative to a package.
Normally, you should call one of the FindObject or LoadObject functions instead.

@param	Outer					The package to search within. If null, ObjectsReferenceString be a globally scoped path and this will be filled in with the actual package if found/created
@param	ObjectsReferenceString	The object path string to resolve. If it is successfully resolved, this will be replaced with a path relative to Outer
@param	Create					If true, it will try to load or create the required package if it is not in memory
@param	Throw					If true, it will potentially raise an error if the object cannot be found
@param	LoadFlags				Flags to use if Create is true and it needs to load a package, from the ELoadFlags enum
@param	InstancingContext		The linker instancing context used to resolve package name during instacning (i.e. when a package file is loaded into a package with a different name)
@return	True if the name was successfully resolved
```

<a id="sym-1259749"></a>

## SafeLoadError

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 315 · prototype

```
bool SafeLoadError(UObject * Outer,uint32 LoadFlags,const TCHAR * ErrorMessage)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248289)

Комментарий исходника

```
Internal function used to possibly output an error message, taking into account the outer and LoadFlags. Returns true if a log message was emitted.
```

<a id="sym-1259750"></a>

## UpdateSuffixForNextNewObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 318 · prototype

```
int32 UpdateSuffixForNextNewObject(UObject * Parent,const UClass * Class,TFunctionRef<void (int32 &)> IndexMutator)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248270)

Комментарий исходника

```
Internal function used to update the suffix to be given to the next newly-created unnamed object.
```

<a id="sym-1259751"></a>

## StaticFindObjectFast

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 333 · prototype

```
UObject * StaticFindObjectFast(UClass * Class,UObject * InOuter,FName InName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248271)

Комментарий исходника

```
Fast version of StaticFindObject that relies on the passed in FName being the object name without any group/package qualifiers.
This will only find top level packages or subobjects nested directly within a passed in outer.

@param	Class			The to be found object's class
@param	InOuter			Outer object to look inside, if null this will only look for top level packages
@param	InName			Object name to look for relative to InOuter
@param	Flags			Flags which control the search
@param	ExclusiveFlags	Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags  Ignores objects that contain any of the specified internal exclusive flags

@return	Returns a pointer to the found object or null if none could be found
```

<a id="sym-1259752"></a>

## StaticFindObjectFast

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 336 · function

```
StaticFindObjectFast(UClass * Class,UObject * InOuter,FName InName,ExactClassType bExactClass,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindObjectFast с аргументами Class, InOuter, InName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает StaticFindObjectFast(Class, InOuter, InName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags)
```

<a id="sym-1259753"></a>

## StaticFindObjectFastSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 355 · prototype

```
UObject * StaticFindObjectFastSafe(UClass * Class,UObject * InOuter,FName InName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248272)

Комментарий исходника

```
Fast and safe version of StaticFindObject that relies on the passed in FName being the object name without any group/package qualifiers.
It will not assert on UE::IsSavingPackage() or IsGarbageCollectingAndLockingUObjectHashTables(). If called from within package saving code or GC, will return nullptr
This will only find top level packages or subobjects nested directly within a passed in outer.

@param	Class			The to be found object's class
@param	InOuter			Outer object to look inside, if null this will only look for top level packages
@param	InName			Object name to look for relative to InOuter
@param	Flags			Flags which control the search
@param	ExclusiveFlags	Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags  Ignores objects that contain any of the specified internal exclusive flags

@return	Returns a pointer to the found object or null if none could be found
```

<a id="sym-1259754"></a>

## StaticFindObjectFastSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 358 · function

```
StaticFindObjectFastSafe(UClass * Class,UObject * InOuter,FName InName,ExactClassType bExactClass,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindObjectFastSafe с аргументами Class, InOuter, InName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает StaticFindObjectFastSafe(Class, InOuter, InName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags)
```

<a id="sym-1259755"></a>

## StaticFindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 373 · prototype

```
UObject * StaticFindObject(UClass * Class,UObject * InOuter,FStringView Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248276)

Комментарий исходника

```
Tries to find an object in memory. This will handle fully qualified paths of the form /path/packagename.object:subobject and resolve references for you.

@param	Class			The to be found object's class
@param	InOuter			Outer object to look inside. If this is null then InName should start with a package name
@param	InName			The object path to search for an object, relative to InOuter
@param	Flags			Flags which control the search

@return	Returns a pointer to the found object or nullptr if none could be found
```

<a id="sym-1259756"></a>

## StaticFindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 376 · function

```
StaticFindObject(UClass * Class,UObject * InOuter,FStringView Name,ExactClassType bExactClass)
```

Возвращает результат StaticFindObject с аргументами Class, InOuter, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает StaticFindObject(Class, InOuter, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259757"></a>

## StaticFindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 390 · prototype

```
UObject * StaticFindObject(UClass * Class,FTopLevelAssetPath ObjectPath,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248277)

Комментарий исходника

```
Tries to find an object in memory. This version uses FTopLevelAssetPath to find the object.

@param	Class			The to be found object's class
@param	ObjectPath		FName pair representing the outer package object and the inner top level object (asset)
@param	Flags			Flags which control the search

@return	Returns a pointer to the found object or nullptr if none could be found
```

<a id="sym-1259758"></a>

## StaticFindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 393 · function

```
StaticFindObject(UClass * Class,FTopLevelAssetPath ObjectPath,ExactClassType bExactClass)
```

Возвращает результат StaticFindObject с аргументами Class, ObjectPath, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает StaticFindObject(Class, ObjectPath, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259759"></a>

## StaticFindObjectChecked

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 399 · prototype

```
UObject * StaticFindObjectChecked(UClass * Class,UObject * InOuter,FStringView Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248279)

Комментарий исходника

```
Version of StaticFindObject() that will assert if the object is not found
```

<a id="sym-1259760"></a>

## StaticFindObjectChecked

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 402 · function

```
StaticFindObjectChecked(UClass * Class,UObject * InOuter,FStringView Name,ExactClassType bExactClass)
```

Возвращает результат StaticFindObjectChecked с аргументами Class, InOuter, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает StaticFindObjectChecked(Class, InOuter, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259761"></a>

## StaticFindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 408 · prototype

```
UObject * StaticFindObjectSafe(UClass * Class,UObject * InOuter,FStringView Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248280)

Комментарий исходника

```
Internal version of StaticFindObject that will not assert on UE::IsSavingPackage() or IsGarbageCollectingAndLockingUObjectHashTables()
```

<a id="sym-1259762"></a>

## StaticFindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 411 · function

```
StaticFindObjectSafe(UClass * Class,UObject * InOuter,FStringView Name,ExactClassType bExactClass)
```

Возвращает результат StaticFindObjectSafe с аргументами Class, InOuter, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает StaticFindObjectSafe(Class, InOuter, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259763"></a>

## StaticFindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 426 · prototype

```
UObject * StaticFindObjectSafe(UClass * Class,FTopLevelAssetPath ObjectPath,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248278)

Комментарий исходника

```
Tries to find an object in memory. This version uses FTopLevelAssetPath to find the object.
Version of StaticFindObject that will not assert on UE::IsSavingPackage() or IsGarbageCollectingAndLockingUObjectHashTables()

@param	Class			The to be found object's class
@param	ObjectPath		FName pair representing the outer package object and the inner top level object (asset)
@param	Flags			Flags which control the search

@return	Returns a pointer to the found object or nullptr if none could be found
```

<a id="sym-1259764"></a>

## StaticFindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 429 · function

```
StaticFindObjectSafe(UClass * Class,FTopLevelAssetPath ObjectPath,ExactClassType bExactClass)
```

Возвращает результат StaticFindObjectSafe с аргументами Class, ObjectPath, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает StaticFindObjectSafe(Class, ObjectPath, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259765"></a>

## StaticFindAllObjectsFast

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 447 · prototype

```
bool StaticFindAllObjectsFast(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248281)

Комментарий исходника

```
Fast version of StaticFindAllObjects that relies on the passed in FName being the object name without any group/package qualifiers.
This will find all objects matching the specified name and class.

@param	OutFoundObjects	Array of objects matching the search parameters
@param	ObjectClass		The to be found object's class
@param	ObjectName		Object name to look for relative to InOuter
@param	Flags			Flags which control the search
@param	ExclusiveFlags	Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags  Ignores objects that contain any of the specified internal exclusive flags

@return	Returns true if any objects were found, false otherwise
```

<a id="sym-1259766"></a>

## StaticFindAllObjectsFast

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 450 · function

```
StaticFindAllObjectsFast(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,FName ObjectName,ExactClassType bExactClass,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindAllObjectsFast с аргументами OutFoundObjects, ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает StaticFindAllObjectsFast(OutFoundObjects, ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags)
```

<a id="sym-1259767"></a>

## StaticFindAllObjectsFastSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 469 · prototype

```
bool StaticFindAllObjectsFastSafe(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248282)

Комментарий исходника

```
Fast version of StaticFindAllObjects that relies on the passed in FName being the object name without any group/package qualifiers.
This will find all objects matching the specified name and class.
This version of StaticFindAllObjectsFast will not assert on UE::IsSavingPackage() or IsGarbageCollecting()

@param	OutFoundObjects	Array of objects matching the search parameters
@param	ObjectClass		The to be found object's class
@param	ObjectName		Object name to look for relative to InOuter
@param	Flags			Flags which control the search
@param	ExclusiveFlags	Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags  Ignores objects that contain any of the specified internal exclusive flags

@return	Returns true if any objects were found, false otherwise
```

<a id="sym-1259768"></a>

## StaticFindAllObjectsFastSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 472 · function

```
StaticFindAllObjectsFastSafe(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,FName ObjectName,ExactClassType bExactClass,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindAllObjectsFastSafe с аргументами OutFoundObjects, ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает StaticFindAllObjectsFastSafe(OutFoundObjects, ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags)
```

<a id="sym-1259769"></a>

## StaticFindAllObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 487 · prototype

```
bool StaticFindAllObjects(TArray<UObject * > & OutFoundObjects,UClass * Class,const TCHAR * Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248283)

Комментарий исходника

```
Tries to find all objects matching the search parameters in memory. This will handle fully qualified paths of the form /path/packagename.object:subobject and resolve references for you.

@param	OutFoundObjects	Array of objects matching the search parameters
@param	Class			The to be found object's class
@param	Name			The object path to search for an object, relative to InOuter
@param	Flags			Flags which control the search

@return	Returns true if any objects were found, false otherwise
```

<a id="sym-1259770"></a>

## StaticFindAllObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 490 · function

```
StaticFindAllObjects(TArray<UObject * > & OutFoundObjects,UClass * Class,const TCHAR * Name,ExactClassType bExactClass)
```

Возвращает результат StaticFindAllObjects с аргументами OutFoundObjects, Class, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает StaticFindAllObjects(OutFoundObjects, Class, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259771"></a>

## StaticFindAllObjectsSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 506 · prototype

```
bool StaticFindAllObjectsSafe(TArray<UObject * > & OutFoundObjects,UClass * Class,const TCHAR * Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248284)

Комментарий исходника

```
Tries to find all objects matching the search parameters in memory. This will handle fully qualified paths of the form /path/packagename.object:subobject and resolve references for you.
This version of StaticFindAllObjects will not assert on UE::IsSavingPackage() or IsGarbageCollecting()

@param	OutFoundObjects	Array of objects matching the search parameters
@param	Class			The to be found object's class
@param	Name			The object path to search for an object, relative to InOuter
@param	Flags			Flags which control the search

@return	Returns true if any objects were found, false otherwise
```

<a id="sym-1259772"></a>

## StaticFindAllObjectsSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 509 · function

```
StaticFindAllObjectsSafe(TArray<UObject * > & OutFoundObjects,UClass * Class,const TCHAR * Name,ExactClassType bExactClass)
```

Возвращает результат StaticFindAllObjectsSafe с аргументами OutFoundObjects, Class, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает StaticFindAllObjectsSafe(OutFoundObjects, Class, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259773"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 522 · prototype

```
ENUM_CLASS_FLAGS(EFindFirstObjectOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1259774"></a>

## StaticFindFirstObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 537 · prototype

```
UObject * StaticFindFirstObject(UClass * Class,FStringView Name,EFindFirstObjectOptions Options=EFindFirstObjectOptions::None,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * InCurrentOperation=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248285)

Комментарий исходника

```
Tries to find the first object matching the search parameters in memory. This will handle fully qualified paths of the form /path/packagename.object:subobject and resolve references for you.
If multiple objects share the same name the returned object is random and not based on its time of creation unless otherwise specified in Options (see EFindFirstObjectOptions::NativeFirst)
This function is slow and should not be used in performance critical situations.

@param	Class						The to be found object's class
@param	Name						The object path to search for an object, relative to InOuter
@param	Options						Search options
@param	AmbiguousMessageVerbosity	Verbosity with which to print a message if the search result is ambiguous
@param	InCurrentOperation			Current operation to be logged with ambiguous search warning

@return	Returns a pointer to an object if found, null otherwise
```

<a id="sym-1259775"></a>

## StaticFindFirstObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 553 · prototype

```
UObject * StaticFindFirstObjectSafe(UClass * Class,FStringView Name,EFindFirstObjectOptions Options=EFindFirstObjectOptions::None,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * InCurrentOperation=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248286)

Комментарий исходника

```
Tries to find the first objects matching the search parameters in memory. This will handle fully qualified paths of the form /path/packagename.object:subobject and resolve references for you.
This version of StaticFindFirstObject will not assert on UE::IsSavingPackage() or IsGarbageCollecting()
If multiple objects share the same name the returned object is random and not based on its time of creation unless otherwise specified in Options (see EFindFirstObjectOptions::NativeFirst)
This function is slow and should not be used in performance critical situations.

@param	Class						The to be found object's class
@param	Name						The object path to search for an object, relative to InOuter
@param	Options						Search options
@param	AmbiguousMessageVerbosity	Verbosity with which to print a message if the search result is ambiguous
@param	InCurrentOperation			Current operation to be logged with ambiguous search warning

@return	Returns a pointer to an object if found, null otherwise
```

<a id="sym-1259776"></a>

## ParseObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 577 · prototype

```
bool ParseObject(const TCHAR * Stream,const TCHAR * Match,UClass * Class,UObject * & DestRes,UObject * InParent,EParseObjectLoadingPolicy LoadingPolicy,bool * bInvalidObject=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248301)

Комментарий исходника

```
Parse a reference to an object from a text representation

@param Stream			String containing text to parse
@param Match				Tag to search for object representation within string
@param Class				The class of the object to be found.
@param DestRes			Returned object pointer
@param InParent			Outer to search
@oaran LoadingPolicy		Controls whether the parse will attempt to load a fully qualified object reference, if needed.
@param bInvalidObject	[opt] Optional output.  If true, Tag was matched but the specified object wasn't found.

@return True if the object parsed successfully, even if object was not found
```

<a id="sym-1259777"></a>

## ParseObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 578 · function

```
bool ParseObject(const TCHAR * Stream,const TCHAR * Match,UClass * Class,UObject * & DestRes,UObject * InParent,bool * bInvalidObject=nullptr)
```

Возвращает результат ParseObject с аргументами  Stream, Match, Class, DestRes, InParent, EParseObjectLoadingPolicy::Find, bInvalidObject . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает ParseObject( Stream, Match, Class, DestRes, InParent, EParseObjectLoadingPolicy::Find, bInvalidObject )
```

<a id="sym-1259778"></a>

## StaticLoadObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 598 · prototype

```
UObject * StaticLoadObject(UClass * Class,UObject * InOuter,FStringView Name,FStringView Filename={},uint32 LoadFlags=LOAD_None,UPackageMap * Sandbox=nullptr,bool bAllowObjectReconciliation=true,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248304)

Комментарий исходника

```
Find or load an object by string name with optional outer and filename specifications.
These are optional because the InName can contain all of the necessary information.

@param Class			The class (or a superclass) of the object to be loaded.
@param InOuter		An optional object to narrow where to find/load the object from
@param Name			String name of the object. If it's not fully qualified, InOuter and/or Filename will be needed
@param Filename		An optional file to load from (Deprecated parameter)
@param LoadFlags		Flags controlling how to handle loading from disk, from the ELoadFlags enum
@param Sandbox		A list of packages to restrict the search for the object (Deprecated parameter)
@param bAllowObjectReconciliation	Whether to allow the object to be found via FindObject before forcing a load (Deprecated parameter)
@param InstancingContext				InstancingContext used to remap imports when loading a package under a new name

@return The object that was loaded or found. nullptr for a failure.
```

<a id="sym-1259779"></a>

## StaticLoadClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 601 · prototype

```
UClass * StaticLoadClass(UClass * BaseClass,UObject * InOuter,FStringView Name,FStringView Filename={},uint32 LoadFlags=LOAD_None,UPackageMap * Sandbox=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248306)

Комментарий исходника

```
Version of StaticLoadObject() that will load classes
```

<a id="sym-1259780"></a>

## StaticLoadAsset

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 613 · prototype

```
UObject * StaticLoadAsset(UClass * Class,FTopLevelAssetPath InPath,uint32 LoadFlags=LOAD_None,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248307)

Комментарий исходника

```
Find or load an object that is one of the top level assets in a package.

@param	Class				The class (or a superclass) of the object to be loaded.
@param	InPath				FName pair representing the outer package object and the inner top level object (asset)
@param	LoadFlags			Flags controlling how to handle loading from disk, from the ELoadFlags enum
@param	InstancingContext	InstancingContext used to remap imports when loading a package under a new name

@return	Returns a pointer to the found object or nullptr if none could be found
```

<a id="sym-1259781"></a>

## StaticConstructObject_Internal

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 624 · prototype

```
UObject * StaticConstructObject_Internal(const FStaticConstructObjectParameters & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248411)

Комментарий исходника

```
Create a new instance of an object.  The returned object will be fully initialized.  If InFlags contains RF_NeedsLoad (indicating that the object still needs to load its object data from disk), components
are not instanced (this will instead occur in PostLoad()).  The different between StaticConstructObject and StaticAllocateObject is that StaticConstructObject will also call the class constructor on the object
and instance any components.

@param	Params		The parameters to use when construction the object. @see FStaticConstructObjectParameters

@return	A pointer to a fully initialized object of the specified class.
```

<a id="sym-1259782"></a>

## StaticDuplicateObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 643 · prototype

```
UObject * StaticDuplicateObject(UObject const * SourceObject,UObject * DestOuter,const FName DestName=NAME_None,EObjectFlags FlagMask=RF_AllFlags,UClass * DestClass=nullptr,EDuplicateMode::Type DuplicateMode=EDuplicateMode::Normal,EInternalObjectFlags InternalFlagsMask=EInternalObjectFlags_AllFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248356)

Комментарий исходника

```
Creates a copy of SourceObject using the Outer and Name specified, as well as copies of all objects contained by SourceObject.  
Any objects referenced by SourceOuter or RootObject and contained by SourceOuter are also copied, maintaining their name relative to SourceOuter.
Any references to objects that are duplicated are automatically replaced with the copy of the object.

@param	SourceObject	The object to duplicate
@param	DestOuter		The object to use as the Outer for the copy of SourceObject
@param	DestName		The name to use for the copy of SourceObject, if none it will be autogenerated
@param	FlagMask		A bitmask of EObjectFlags that should be propagated to the object copies.  The resulting object copies will only have the object flags
						specified copied from their source object.
@param	DestClass		Optional class to specify for the destination object. MUST BE SERIALIZATION COMPATIBLE WITH SOURCE OBJECT!!!
@param	InternalFlagsMask  Bitmask of EInternalObjectFlags that should be propagated to the object copies.

@return	The duplicate of SourceObject.

@deprecated This version is deprecated in favor of StaticDuplicateObjectEx
```

<a id="sym-1259783"></a>

## InitStaticDuplicateObjectParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 648 · prototype

```
FObjectDuplicationParameters InitStaticDuplicateObjectParams(UObject const * SourceObject,UObject * DestOuter,const FName DestName=NAME_None,EObjectFlags FlagMask=RF_AllFlags,UClass * DestClass=nullptr,EDuplicateMode::Type DuplicateMode=EDuplicateMode::Normal,EInternalObjectFlags InternalFlagsMask=EInternalObjectFlags_AllFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248355)

Комментарий исходника

```
Returns FObjectDuplicationParameters initialized based of StaticDuplicateObject parameters
```

<a id="sym-1259784"></a>

## StaticDuplicateObjectEx

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 659 · prototype

```
UObject * StaticDuplicateObjectEx(FObjectDuplicationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248357)

Комментарий исходника

```
Creates a copy of SourceObject using the Outer and Name specified, as well as copies of all objects contained by SourceObject.
Any objects referenced by SourceOuter or RootObject and contained by SourceOuter are also copied, maintaining their name relative to SourceOuter.
Any references to objects that are duplicated are automatically replaced with the copy of the object.

@param	Parameters  Specific options to use when duplicating this object

@return	The duplicate of SourceObject.
```

<a id="sym-1259785"></a>

## StaticExec

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 670 · prototype

```
bool StaticExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244660)

Комментарий исходника

```
Parses a global context system console or debug command and executes it.

@param	InWorld		The world to use as a context, enables certain commands
@param	Cmd			Command string to execute
@param	Ar			Output device to write results of commands to

@return	True if the command was successfully parsed
```

<a id="sym-1259786"></a>

## StaticTick

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 679 · prototype

```
void StaticTick(float DeltaTime,bool bUseFullTimeLimit=true,float AsyncLoadingTime=0.005f)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248288)

Комментарий исходника

```
Static UObject tick function, used to verify certain key assumptions and to tick the async loading code.

@param DeltaTime	Time in seconds since last call
@param bUseFullTimeLimit	If true, use the entire time limit even if blocked on I/O
@param AsyncLoadingTime Time in seconds to use for async loading limit
```

<a id="sym-1259787"></a>

## LoadPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 693 · prototype

```
UPackage * LoadPackage(UPackage * InOuter,const TCHAR * InLongPackageName,uint32 LoadFlags,FArchive * InReaderOverride=nullptr,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248316)

Комментарий исходника

```
Loads a package and all contained objects that match context flags.

@param	InOuter				Package to load new package into (usually nullptr or ULevel->GetOuter())
@param	InLongPackageName	Long package name to load, if null the name is taken from InOuter
@param	LoadFlags			Flags controlling loading behavior, from the ELoadFlags enum
@param	InReaderOverride	Optional archive to use for reading package data
@param	InLoadContext		Additional context when called during serialization
@param   InstancingContext   Additional context to map object names to their instanced counterpart when loading an instanced package

@return	Loaded package if successful, nullptr otherwise
```

<a id="sym-1259788"></a>

## LoadPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 708 · prototype

```
UPackage * LoadPackage(UPackage * InOuter,const FPackagePath & InPackagePath,uint32 LoadFlags,FArchive * InReaderOverride=nullptr,const FLinkerInstancingContext * InstancingContext=nullptr,const FPackagePath * DiffPackagePath=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248317)

Комментарий исходника

```
Loads a package and all contained objects that match context flags.

@param	InOuter				Package to load new package into (usually nullptr or ULevel->GetOuter())
@param	InPackagePath		PackagePath to load, must be non-empty
@param	LoadFlags			Flags controlling loading behavior, from the ELoadFlags enum
@param	InReaderOverride	Optional archive to use for reading package data
@param	InLoadContext		Additional context when called during serialization
@param   InstancingContext   Additional context to map object names to their instanced counterpart when loading an instanced package
@param   DiffPackagePath		An additional PackagePath to load and compare to the package at InPackagePath, used when diffing packages

@return	Loaded package if successful, nullptr otherwise
```

<a id="sym-1259789"></a>

## FLoadPackageAsyncProgressDelegate::FLoadPackageAsyncProgressDelegate

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 777 · function

```
FLoadPackageAsyncProgressDelegate::FLoadPackageAsyncProgressDelegate(DelegateType && InDelegate,uint32 InMask=MAX_uint32)
```

AST · строки 777–780

```
778 Инициализирует — : Delegate(Forward<DelegateType>(InDelegate)) , Mask(InMask)
780 Пустое тело функции.
```

<a id="sym-1259790"></a>

## FLoadPackageAsyncProgressDelegate::BuildMask

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 782 · function

```
uint32 FLoadPackageAsyncProgressDelegate::BuildMask(EAsyncLoadingProgress Progress)
```

AST · строки 782–785

```
784 Возвращает 1 << (uint32)Progress
```

<a id="sym-1259791"></a>

## FLoadPackageAsyncProgressDelegate::BuildMask

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 787 · function

```
uint32 FLoadPackageAsyncProgressDelegate::BuildMask(auto...Types)
```

AST · строки 787–790

```
789 Возвращает (0 | ... | BuildMask(Types))
```

<a id="sym-1259792"></a>

## FLoadPackageAsyncProgressDelegate::Invoke

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 792 · function

```
void FLoadPackageAsyncProgressDelegate::Invoke(FLoadPackageAsyncProgressParams & Params)
```

AST · строки 792–798

```
794 Если (Mask & BuildMask(Params.ProgressType))
796   Вызывает Delegate.ExecuteIfBound(Params)
```

<a id="sym-1259793"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 837 · prototype

```
int32 LoadPackageAsync(const FPackagePath & InPackagePath,FLoadPackageAsyncOptionalParams InOptionalParams)
```

Комментарий исходника

```
Asynchronously load a package and all contained objects that match context flags. Non-blocking.
Use this version to specify the PackagePath rather than having the other versions internally convert the InName to a PackagePath by searching the current package mount points.
Use this version if you need to specify a packagename that is different from the packagename on disk; this is useful when loading multiple copies of the same package.

@param	InPackagePath           PackagePath to load. Must be a mounted path. The package is created if it does not already exist.
@param	InOptionalParams        Optional parameters.
@return Unique ID associated with this load request (the same package can be associated with multiple IDs).
```

<a id="sym-1259794"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 854 · prototype

```
int32 LoadPackageAsync(const FPackagePath & InPackagePath,FName InPackageNameToCreate=NAME_None,FLoadPackageAsyncDelegate InCompletionDelegate=FLoadPackageAsyncDelegate (),EPackageFlags InPackageFlags=PKG_None,int32 InPIEInstanceID=INDEX_NONE,TAsyncLoadPriority InPackagePriority=0,const FLinkerInstancingContext * InstancingContext=nullptr,uint32 LoadFlags=LOAD_None)
```

Комментарий исходника

```
Asynchronously load a package and all contained objects that match context flags. Non-blocking.
Use this version to specify the PackagePath rather than having the other versions internally convert the InName to a PackagePath by searching the current package mount points.
Use this version if you need to specify a packagename that is different from the packagename on disk; this is useful when loading multiple copies of the same package.

@param	InPackagePath			PackagePath to load. Must be a mounted path. The package is created if it does not already exist.
@param	InPackageNameToCreate	If not none, this is the name of the package to load the bytes on disk into (and create if not yet existing). If none, the name is taken from PackagePath.
@param	InCompletionDelegate	Delegate to be invoked when the packages has finished streaming
@param	InPackageFlags			Package flags used to construct loaded package in memory
@param	InPIEInstanceID			Play in Editor instance ID
@param	InPackagePriority		Loading priority
@param   InstancingContext		Additional context to map object names to their instanced counterpart when loading an instanced package
@param	LoadFlags				Flags controlling loading behavior, from the ELoadFlags enum
@return Unique ID associated with this load request (the same package can be associated with multiple IDs).
```

<a id="sym-1259795"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 864 · prototype

```
int32 LoadPackageAsync(const FString & InName,const FGuid * InGuid=nullptr)
```

Комментарий исходника

```
Asynchronously load a package and all contained objects that match context flags. Non-blocking.
Use this version for convenience when you just need to load a package without notification and with default behavior from a packagename/filename.

@param	InName					PackageName or LocalFilePath of package to load. Must be a mounted name/path. The package is created if it does not already exist.
@param	InGuid					GUID of the package to load, or nullptr for "don't care"
@return Unique ID associated with this load request (the same package can be associated with multiple IDs).
```

<a id="sym-1259796"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 877 · prototype

```
int32 LoadPackageAsync(const FString & InName,FLoadPackageAsyncDelegate InCompletionDelegate,TAsyncLoadPriority InPackagePriority=0,EPackageFlags InPackageFlags=PKG_None,int32 InPIEInstanceID=INDEX_NONE)
```

Комментарий исходника

```
Asynchronously load a package and all contained objects that match context flags. Non-blocking.
Use this version when you need to load a package with default behavior from a packagename/filename, and need to be notified when it is loaded.

@param	InName					PackageName or LocalFilePath of package to load. Must be a mounted name/path. The package is created if it does not already exist.
@param	InCompletionDelegate	Delegate to be invoked when the packages has finished streaming
@param	InPackagePriority		Loading priority
@param	InPackageFlags			Package flags used to construct loaded package in memory
@param	InPIEInstanceID			Play in Editor instance ID
@return Unique ID associated with this load request (the same package can be associated with multiple IDs).
```

<a id="sym-1259797"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 887 · prototype

```
int32 LoadPackageAsync(const FString & InName,FLoadPackageAsyncOptionalParams InOptionalParams)
```

Комментарий исходника

```
Asynchronously load a package and all contained objects that match context flags. Non-blocking.
Use this version when you need to load a package with default behavior from a packagename/filename, and need to be notified when it is loaded.

@param	InName                  PackageName or LocalFilePath of package to load. Must be a mounted name/path. The package is created if it does not already exist.
@param	InOptionalParams        Optional parameters.
@return Unique ID associated with this load request (the same package can be associated with multiple IDs).
```

<a id="sym-1259798"></a>

## LoadAssetAsync

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 922 · prototype

```
int32 LoadAssetAsync(FTopLevelAssetPath InAssetPath,FLoadAssetAsyncDelegate InCompletionDelegate,FLoadAssetAsyncOptionalParams InOptionalParams=FLoadAssetAsyncOptionalParams ())
```

[Разбор связанной реализации](symbols-1249.md#sym-1248308)

Комментарий исходника

```
Asynchronously load a top level asset along with other objects in the same package. This is non-blocking and will call LoadPackageAsync.
FSoftObjectPath::LoadAsync can be used to asynchronously load subobjects.

@param	InAssetPath				Top level asset to load
@param	InCompletionDelegate	Delegate to be invoked when the async load finishes, this will execute on the game thread as soon as the load succeeds or fails
@param	InOptionalParams		Optional parameters 
@return Unique ID associated with this load request (the same object or package can be associated with multiple IDs).
```

<a id="sym-1259799"></a>

## CancelAsyncLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 929 · prototype

```
void CancelAsyncLoading()
```

Комментарий исходника

```
Cancels all async package loading requests.
```

<a id="sym-1259800"></a>

## IsEventDrivenLoaderEnabled

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 935 · prototype

```
bool IsEventDrivenLoaderEnabled()
```

Комментарий исходника

```
Returns true if the event driven loader is enabled in the current build
```

<a id="sym-1259801"></a>

## GetAsyncLoadPercentage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 944 · prototype

```
float GetAsyncLoadPercentage(const FName & PackageName)
```

Комментарий исходника

```
Returns the async load percentage for a package in flight with the passed in name or -1 if there isn't one.
@warning THIS IS SLOW. MAY BLOCK ASYNC LOADING.

@param	PackageName			Name of package to query load percentage for
@return	Async load percentage if package is currently being loaded, -1 otherwise
```

<a id="sym-1259802"></a>

## CollectGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 952 · prototype

```
void CollectGarbage(EObjectFlags KeepFlags,bool bPerformFullPurge=true)
```

Употребления имени в той же области · [строка 668](symbols-1241.md#sym-1240689) · [строка 658](symbols-1246.md#sym-1245170)

Комментарий исходника

```
Deletes all unreferenced objects, keeping objects that have any of the passed in KeepFlags set. Will wait for other threads to unlock GC.

@param	KeepFlags			objects with those flags will be kept regardless of being referenced or not
@param	bPerformFullPurge	if true, perform a full purge after the mark pass
```

<a id="sym-1259803"></a>

## TryCollectGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 962 · prototype

```
bool TryCollectGarbage(EObjectFlags KeepFlags,bool bPerformFullPurge=true)
```

Комментарий исходника

```
Performs garbage collection only if no other thread holds a lock on GC

@param	KeepFlags			objects with those flags will be kept regardless of being referenced or not
@param	bPerformFullPurge	if true, perform a full purge after the mark pass

@return true if an actual attempt at garbage collection occurred
```

<a id="sym-1259804"></a>

## UnhashUnreachableObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 972 · prototype

```
bool UnhashUnreachableObjects(bool bUseTimeLimit,double TimeLimit=0.0)
```

Комментарий исходника

```
Calls ConditionalBeginDestroy on unreachable objects

@param	bUseTimeLimit	whether the time limit parameter should be used
@param	TimeLimit		soft time limit for this function call

@return true if the time limit passed and there's still objects pending to be unhashed
```

<a id="sym-1259805"></a>

## IsIncrementalUnhashPending

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 979 · prototype

```
bool IsIncrementalUnhashPending()
```

Комментарий исходника

```
Checks if there's objects pending to be unhashed when running incremental purge

@return true if the time limit passed and there's still objects pending to be unhashed
```

<a id="sym-1259806"></a>

## IsIncrementalPurgePending

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 986 · prototype

```
bool IsIncrementalPurgePending()
```

Комментарий исходника

```
Returns whether an incremental purge is still pending/ in progress.

@return	true if incremental purge needs to be kicked off or is currently in progress, false othwerise.
```

<a id="sym-1259807"></a>

## GatherUnreachableObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 993 · prototype

```
AUTORTFM_DISABLE void GatherUnreachableObjects(bool bForceSingleThreaded)
```

Употребления имени в той же области · [строка 6515](symbols-1244.md#sym-1243616)

Комментарий исходника

```
Gathers unreachable objects for IncrementalPurgeGarbage.

@param bForceSingleThreaded true to force the process to just one thread
```

<a id="sym-1259808"></a>

## IsIncrementalReachabilityAnalysisPending

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1000 · prototype

```
bool IsIncrementalReachabilityAnalysisPending()
```

Комментарий исходника

```
Returns whether an incremental reachability analysis is still pending/ in progress.

@return	true if incremental reachability analysis needs to be kicked off or is currently in progress, false othwerise.
```

<a id="sym-1259809"></a>

## PerformIncrementalReachabilityAnalysis

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1007 · prototype

```
void PerformIncrementalReachabilityAnalysis(double TimeLimit)
```

Комментарий исходника

```
Incrementally perform reachability analysis

@param	TimeLimit	Time limit (in seconds) for this function call. 0.0 results in no time limit being used.
```

<a id="sym-1259810"></a>

## FinalizeIncrementalReachabilityAnalysis

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1012 · prototype

```
void FinalizeIncrementalReachabilityAnalysis()
```

Комментарий исходника

```
Finalizes incremental reachability analysis (if currently running) without any time limit
```

<a id="sym-1259811"></a>

## IncrementalPurgeGarbage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1023 · prototype

```
void IncrementalPurgeGarbage(bool bUseTimeLimit,double TimeLimit=0.002)
```

Комментарий исходника

```
Incrementally purge garbage by deleting all unreferenced objects after routing Destroy.

Calling code needs to be EXTREMELY careful when and how to call this function as 
RF_Unreachable cannot change on any objects unless any pending purge has completed!

@param	bUseTimeLimit	whether the time limit parameter should be used
@param	TimeLimit		soft time limit for this function call
```

<a id="sym-1259812"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1032 · prototype

```
ENUM_CLASS_FLAGS(EUniqueObjectNameOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1259813"></a>

## ReleaseUniquelyNamedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1047 · prototype

```
void ReleaseUniquelyNamedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248345)

<a id="sym-1259814"></a>

## MakeUniqueObjectName

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1062 · prototype

```
FName MakeUniqueObjectName(UObject * Outer,const UClass * Class,FName BaseName=NAME_None,EUniqueObjectNameOptions Options=EUniqueObjectNameOptions::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248346)

Комментарий исходника

```
Create a unique name by combining a base name and an arbitrary number string.
The object name returned is guaranteed not to exist.

@param	Outer		the outer for the object that needs to be named
@param	Class		the class for the object
@param	BaseName	optional base name to use when generating the unique object name; if not specified, the class's name is used
@param	Options		Additional options. See EUniqueObjectNameOptions.

@return	name is the form BaseName_##, where ## is the number of objects of this
		type that have been created since the last time the class was garbage collected.
```

<a id="sym-1259815"></a>

## FUniversallyUniqueObjectNameGenerator::FUniversallyUniqueObjectNameGenerator

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1069 · prototype

```
FUniversallyUniqueObjectNameGenerator::FUniversallyUniqueObjectNameGenerator(const FGuid & Seed)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248348)

<a id="sym-1259816"></a>

## FUniversallyUniqueObjectNameGenerator::GetNewValue

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1070 · prototype

```
uint32 FUniversallyUniqueObjectNameGenerator::GetNewValue() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248349)

<a id="sym-1259817"></a>

## MakeUniversallyUniqueObjectName

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1086 · prototype

```
FName MakeUniversallyUniqueObjectName(UObject * Outer,FName InBaseName=NAME_None,FUniversallyUniqueObjectNameGenerator const * Generator=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248350)

Комментарий исходника

```
Create a universally unique name by combining a base name, a GUID and a timestamp.
The object name returned is guaranteed not to locally and globally exist.

@param	Outer		the outer for the object that needs to be named
@param	BaseName	optional base name to use when generating the globally unique object name.
@param	Generator	optional generator session that can be passed to not use instead of the global one.

@return	name is the form BaseName_##, where ## a universally unique identifier making sure that name is universally unique.
```

<a id="sym-1259818"></a>

## HasUniversallyUniqueObjectNameIdentifier

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1095 · prototype

```
bool HasUniversallyUniqueObjectNameIdentifier(FName Name)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248351)

Комментарий исходника

```
Checks if the given FName is marked as a Universally Unique Object Name.
Note: This is an early out check. This function may return true for FNames that are not Universally Unique Object Names.

@param	Name	The name to check.
@return	True if the FName is marked as a Universally Unique Object Name, otherwise false.
```

<a id="sym-1259819"></a>

## MakeObjectNameFromDisplayLabel

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1109 · prototype

```
FName MakeObjectNameFromDisplayLabel(const FString & DisplayLabel,const FName CurrentObjectName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248352)

Комментарий исходника

```
Given a display label string, generates an FName slug that is a valid FName for that label.
If the object's current name is already satisfactory, then that name will be returned.
For example, "[MyObject]: Object Label" becomes "MyObjectObjectLabel" FName slug.

Note: The generated name isn't guaranteed to be unique.

@param DisplayLabel The label string to convert to an FName
@param CurrentObjectName The object's current name, or NAME_None if it has no name yet

@return	The generated object name
```

<a id="sym-1259820"></a>

## IsReferenced

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1121 · prototype

```
bool IsReferenced(UObject * & Res,EObjectFlags KeepFlags,EInternalObjectFlags InternalKeepFlags,bool bCheckSubObjects=false,FReferencerInformationList * FoundReferences=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248471)

Комментарий исходника

```
Returns whether an object is referenced, not counting references from itself

@param	Res			Object to check
@param	KeepFlags	Objects with these flags will be considered as being referenced
@param	InternalKeepFlags	Objects with these internal flags will be considered as being referenced
@param	bCheckSubObjects	Treat subobjects as if they are the same as passed in object
@param	FoundReferences		If non-nullptr fill in with list of objects that hold references
@return true if object is referenced, false otherwise
```

<a id="sym-1259821"></a>

## FlushAsyncLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1129 · prototype

```
void FlushAsyncLoading(int32 PackageID=INDEX_NONE)
```

Комментарий исходника

```
Blocks till all pending package/ linker requests are fulfilled.

@param PackageID if the package associated with this request ID gets loaded, FlushAsyncLoading returns 
       immediately without waiting for the remaining packages to finish loading.
```

<a id="sym-1259822"></a>

## FlushAsyncLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1136 · prototype

```
void FlushAsyncLoading(TConstArrayView<int32> RequestIds)
```

Комментарий исходника

```
Blocks till a set of pending async load requests are complete.

@param RequestIds list of return values from LoadPackageAsync to wait for. An empty list means all requests
```

<a id="sym-1259823"></a>

## GetNumAsyncPackages

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1141 · prototype

```
int32 GetNumAsyncPackages()
```

Комментарий исходника

```
Return number of active async load package requests
```

<a id="sym-1259824"></a>

## IsLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1148 · prototype

```
bool IsLoading()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248318)

Комментарий исходника

```
Returns whether we are currently loading a package (sync or async)

@return true if we are loading a package, false otherwise
```

<a id="sym-1259825"></a>

## SetAsyncLoadingAllowed

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1155 · prototype

```
void SetAsyncLoadingAllowed(bool bAllowAsyncLoading)
```

Комментарий исходника

```
Allows or disallows async loading (for example async loading is not allowed after the final flush on exit)

@param bAllowAsyncLoading true if async loading should be allowed, false otherwise
```

<a id="sym-1259826"></a>

## ProcessAsyncLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1182 · prototype

```
EAsyncPackageState::Type ProcessAsyncLoading(bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

Комментарий исходника

```
Serializes a bit of data each frame with a soft time limit. The function is designed to be able
to fully load a package in a single pass given sufficient time.

@param	bUseTimeLimit	Whether to use a time limit
@param	bUseFullTimeLimit	If true, use the entire time limit even if blocked on I/O
@param	TimeLimit		Soft limit of time this function is allowed to consume
@return The minimum state of any of the queued packages.
```

<a id="sym-1259827"></a>

## ProcessAsyncLoadingUntilComplete

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1191 · prototype

```
EAsyncPackageState::Type ProcessAsyncLoadingUntilComplete(TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

Комментарий исходника

```
Blocks and runs ProcessAsyncLoading until the time limit is hit, the completion predicate returns true, or all async loading is done

@param	CompletionPredicate	If this returns true, stop loading. This is called periodically as long as loading continues
@param	TimeLimit			Hard time limit. 0 means infinite length
@return The minimum state of any of the queued packages.
```

<a id="sym-1259828"></a>

## BeginLoad

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1194 · prototype

```
void BeginLoad(FUObjectSerializeContext * LoadContext,const TCHAR * DebugContext=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248319)

Комментарий исходника

```
UObjects are being loaded between these calls
```

<a id="sym-1259829"></a>

## EndLoad

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1195 · prototype

```
void EndLoad(FUObjectSerializeContext * LoadContext)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248322)

<a id="sym-1259830"></a>

## FindPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1204 · prototype

```
UPackage * FindPackage(UObject * InOuter,const TCHAR * PackageName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248290)

Комментарий исходника

```
Find an existing package by name
@param InOuter		The Outer object to search inside
@param PackageName	The name of the package to find

@return The package if it exists
```

<a id="sym-1259831"></a>

## SetMountPointDefaultPackageFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1211 · prototype

```
void SetMountPointDefaultPackageFlags(const TMap<FString,EPackageFlags> & InMountPointToDefaultPackageFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248294)

Комментарий исходника

```
Sets default PackageFlags for new packages made in specified mount points during CreatePackage
@param InMountPointToDefaultPackageFlags A map of MountPoints to PackageFlags. Used to provide new Packages in each mount point with the associated DefaultFlags
```

<a id="sym-1259832"></a>

## RemoveMountPointDefaultPackageFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1217 · prototype

```
void RemoveMountPointDefaultPackageFlags(const TArrayView<FString> InMountPoints)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248295)

Комментарий исходника

```
Removes the provided list of mount points from the MountPointToDefaultPackageFlags map
@param InMountPoints A list of mount points that will be removed and no longer have DefaultPackageFlags associated with them
```

<a id="sym-1259833"></a>

## CreatePackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1225 · prototype

```
UPackage * CreatePackage(const TCHAR * PackageName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248296)

Комментарий исходника

```
Find an existing package by name or create it if it doesn't exist
@return The existing package or a newly created one
```

<a id="sym-1259834"></a>

## GlobalSetProperty

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1228 · prototype

```
void GlobalSetProperty(const TCHAR * Value,UClass * Class,FProperty * Property,bool bNotifyObjectOfChange)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248287)

Комментарий исходника

```
Internal function used to set a specific property value from debug/console code
```

<a id="sym-1259835"></a>

## SaveToTransactionBuffer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1242 · prototype

```
bool SaveToTransactionBuffer(UObject * Object,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248359)

Комментарий исходника

```
Save a copy of this object into the transaction buffer if we are currently recording into
one (undo/redo). If bMarkDirty is true, will also mark the package as needing to be saved.

@param	bMarkDirty	If true, marks the package dirty if we are currently recording into a
					transaction buffer
@param	Object		object to save.

@return	true if a copy of the object was saved and the package potentially marked dirty; false
		if we are not recording into a transaction buffer, the package is a PIE/script package,
		or the object is not transactional (implies the package was not marked dirty)
```

<a id="sym-1259836"></a>

## SnapshotTransactionBuffer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1252 · prototype

```
void SnapshotTransactionBuffer(UObject * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248360)

Комментарий исходника

```
Causes the transaction system to emit a snapshot event for the given object if the following conditions are met:
 a) The object is currently transacting.
 b) The object has changed since it started transacting.

@param	Object		object to snapshot.
@param	Properties	optional list of properties that have potentially changed on the object (to avoid snapshotting the entire object).
```

<a id="sym-1259837"></a>

## SnapshotTransactionBuffer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1253 · prototype

```
void SnapshotTransactionBuffer(UObject * Object,TArrayView<const FProperty * > Properties)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248361)

<a id="sym-1259838"></a>

## FScopedAllowAbstractClassAllocation::FScopedAllowAbstractClassAllocation

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1262 · prototype

```
FScopedAllowAbstractClassAllocation::FScopedAllowAbstractClassAllocation()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248362)

<a id="sym-1259839"></a>

## FScopedAllowAbstractClassAllocation::~FScopedAllowAbstractClassAllocation

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1263 · prototype

```
FScopedAllowAbstractClassAllocation::~FScopedAllowAbstractClassAllocation()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248363)

<a id="sym-1259840"></a>

## FScopedAllowAbstractClassAllocation::IsDisallowedAbstractClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1264 · prototype

```
bool FScopedAllowAbstractClassAllocation::IsDisallowedAbstractClass(const UClass * InClass,EObjectFlags InFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248364)

<a id="sym-1259841"></a>

## StaticAllocateObjectErrorTests

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1279 · prototype

```
bool StaticAllocateObjectErrorTests(const UClass * Class,UObject * InOuter,FName Name,EObjectFlags SetFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248365)

Комментарий исходника

```
Check for StaticAllocateObject error; only for use with the editor, make or other commandlets.

@param	Class		the class of the object to create
@param	InOuter		the object to create this object within (the Outer property for the new object will be set to the value specified here).
@param	Name		the name to give the new object. If no value (NAME_None) is specified, the object will be given a unique name in the form of ClassName_#.
@param	SetFlags	the ObjectFlags to assign to the new object. some flags can affect the behavior of constructing the object.
@return	true if nullptr should be returned; there was a problem reported
```

<a id="sym-1259842"></a>

## StaticAllocateObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1297 · prototype

```
UObject * StaticAllocateObject(const UClass * Class,UObject * InOuter,FName Name,EObjectFlags SetFlags,EInternalObjectFlags InternalSetFlags=EInternalObjectFlags::None,bool bCanReuseSubobjects=false,bool * bOutReusedSubobject=nullptr,UPackage * ExternalPackage=nullptr,int32 SerialNumber=0,FRemoteObjectId RemoteId=FRemoteObjectId (),class FGCReconstructionGuard * GCGuard=nullptr)
```

Комментарий исходника

```
Create a new instance of an object or replace an existing object.  If both an Outer and Name are specified, and there is an object already in memory with the same Class, Outer, and Name, the
existing object will be destructed, and the new object will be created in its place.

@param	Class		the class of the object to create
@param	InOuter		the object to create this object within (the Outer property for the new object will be set to the value specified here).
@param	Name		the name to give the new object. If no value (NAME_None) is specified, the object will be given a unique name in the form of ClassName_#.
@param	SetFlags	the ObjectFlags to assign to the new object. some flags can affect the behavior of constructing the object.
@param InternalSetFlags	the InternalObjectFlags to assign to the new object. some flags can affect the behavior of constructing the object.
@param bCanReuseSubobjects	if set to true, SAO will not attempt to destroy a subobject if it already exists in memory.
@param bOutReusedSubobject	flag indicating if the object is a subobject that has already been created (in which case further initialization is not necessary).
@param ExternalPackage	External Package assigned to the allocated object, if any	
@param RemoteId		Globally unique id for this object
@param GCGuard		Special synchronization object that prevents GC from running when reconstructing an object on top of existing one
@return	a pointer to a fully initialized object of the specified class.
```

<a id="sym-1259843"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1319 · prototype

```
FObjectInitializer::FObjectInitializer()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248381)

Комментарий исходника

```
Default Constructor, used when you are using the C++ "new" syntax. UObject::UObject will set the object pointer
```

<a id="sym-1259844"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1328 · prototype

```
FObjectInitializer::FObjectInitializer(UObject * InObj,UObject * InObjectArchetype,EObjectInitializerOptions InOptions,struct FObjectInstancingGraph * InInstanceGraph=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248384)

Комментарий исходника

```
Constructor
@param	InObj object to initialize, from static allocate object, after construction
@param	InObjectArchetype object to initialize properties from
@param	InOptions initialization options, see EObjectInitializerOptions
@param	InInstanceGraph passed instance graph
```

<a id="sym-1259845"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1331 · prototype

```
FObjectInitializer::FObjectInitializer(UObject * InObj,const FStaticConstructObjectParameters & StaticConstructParams)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248382)

Комментарий исходника

```
Special constructor for static construct object internal that passes along the params block directly
```

<a id="sym-1259846"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1334 · function

```
FObjectInitializer::FObjectInitializer(UObject * InObj,const FStaticConstructObjectParameters & StaticConstructParams,UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides * RemoteObjectOverides)
```

AST · строки 1334–1337

```
1335 Инициализирует — : FObjectInitializer(InObj, StaticConstructParams)
1336 Пустое тело функции.
```

<a id="sym-1259847"></a>

## FObjectInitializer::Construct_Internal

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1341 · prototype

```
void FObjectInitializer::Construct_Internal()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248385)

Комментарий исходника

```
Helper for the common behaviors in the constructors
```

<a id="sym-1259848"></a>

## FObjectInitializer::~FObjectInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1344 · prototype

```
FObjectInitializer::~FObjectInitializer()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248389)

<a id="sym-1259849"></a>

## FObjectInitializer::GetArchetype

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1349 · function

```
UE_FORCEINLINE_HINT UObject * FObjectInitializer::GetArchetype() const
```

AST · строки 1349–1352

```
1351 Возвращает ObjectArchetype
```

<a id="sym-1259850"></a>

## FObjectInitializer::GetObj

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1357 · function

```
UE_FORCEINLINE_HINT UObject * FObjectInitializer::GetObj() const
```

AST · строки 1357–1360

```
1359 Возвращает Obj
```

<a id="sym-1259851"></a>

## FObjectInitializer::GetInstancingGraph

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1362 · function

```
UE_FORCEINLINE_HINT struct FObjectInstancingGraph * FObjectInitializer::GetInstancingGraph()
```

AST · строки 1362–1365

```
1364 Возвращает InstanceGraph
```

<a id="sym-1259852"></a>

## FObjectInitializer::AddPropertyPostInitCallback

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1367 · function

```
UE_FORCEINLINE_HINT void FObjectInitializer::AddPropertyPostInitCallback(TFunction<void ()> && Callback)
```

AST · строки 1367–1370

```
1369 Вызывает PropertyPostInitCallbacks.Add(MoveTemp(Callback))
```

<a id="sym-1259853"></a>

## FObjectInitializer::GetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1375 · prototype

```
UClass * FObjectInitializer::GetClass() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248395)

Комментарий исходника

```
Return the class of the object that is being constructed
```

<a id="sym-1259854"></a>

## FObjectInitializer::CreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1385 · function

```
TReturnType * FObjectInitializer::CreateDefaultSubobject(UObject * Outer,FName SubobjectName,bool bTransient=false) const
```

AST · строки 1385–1389

```
1387 Объявляет — UClass* ReturnType = TReturnType::StaticClass();
1388 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(Outer, SubobjectName, ReturnType, ReturnType, /*bIsRequired =*/ true, bTransient))
```

<a id="sym-1259855"></a>

## FObjectInitializer::CreateOptionalDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1400 · function

```
TReturnType * FObjectInitializer::CreateOptionalDefaultSubobject(UObject * Outer,FName SubobjectName,bool bTransient=false) const
```

AST · строки 1400–1404

```
1402 Объявляет — UClass* ReturnType = TReturnType::StaticClass();
1403 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(Outer, SubobjectName, ReturnType, ReturnType, /*bIsRequired =*/ false, bTransient))
```

<a id="sym-1259856"></a>

## FObjectInitializer::CreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1415 · function

```
TReturnType * FObjectInitializer::CreateDefaultSubobject(UObject * Outer,FName SubobjectName,bool bTransient=false) const
```

AST · строки 1415–1418

```
1417 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(Outer, SubobjectName, TReturnType::StaticClass(), TClassToConstructByDefault::StaticClass(), /*bIsRequired =*/ true, bTransient))
```

<a id="sym-1259857"></a>

## FObjectInitializer::CreateEditorOnlyDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1428 · function

```
TReturnType * FObjectInitializer::CreateEditorOnlyDefaultSubobject(UObject * Outer,FName SubobjectName,bool bTransient=false) const
```

AST · строки 1428–1432

```
1430 Объявляет — const UClass* ReturnType = TReturnType::StaticClass();
1431 Возвращает static_cast<TReturnType*>(CreateEditorOnlyDefaultSubobject(Outer, SubobjectName, ReturnType, bTransient))
```

<a id="sym-1259858"></a>

## FObjectInitializer::CreateEditorOnlyDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1441 · prototype

```
UObject * FObjectInitializer::CreateEditorOnlyDefaultSubobject(UObject * Outer,FName SubobjectName,const UClass * ReturnType,bool bTransient=false) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248475)

Комментарий исходника

```
Create a component or subobject only to be used with the editor.
@param	Outer						outer to construct the subobject in
@param	SubobjectName				name of the new component, this will be the same for all instances of this class
@param	ReturnType					type of the new component
@param	bTransient					true if the component is being assigned to a transient property
```

<a id="sym-1259859"></a>

## FObjectInitializer::CreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1452 · prototype

```
UObject * FObjectInitializer::CreateDefaultSubobject(UObject * Outer,FName SubobjectFName,const UClass * ReturnType,const UClass * ClassToCreateByDefault,bool bIsRequired=true,bool bIsTransient=false) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248474)

Комментарий исходника

```
Create a component or subobject that will be instanced inside all instances of this class.
@param	Outer                       outer to construct the subobject in
@param	SubobjectName               name of the new component
@param	ReturnType                  class of return type, all overrides must be of this type
@param	ClassToConstructByDefault   if the derived class has not overridden, create a component of this type
@param	bIsRequired                 true if the component is required and will always be created even if DoNotCreateDefaultSubobject was specified.
@param	bIsTransient                true if the component is being assigned to a transient property
```

<a id="sym-1259860"></a>

## FObjectInitializer::SetDefaultSubobjectClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1459 · function

```
const FObjectInitializer & FObjectInitializer::SetDefaultSubobjectClass(FName SubobjectName,const UClass * Class) const
```

Границы Ctags · строки 1459–1464

```
1461 Вызывает AssertIfSubobjectSetupIsNotAllowed(SubobjectName)
1462 Вызывает SubobjectOverrides.Add(SubobjectName, Class)
1463 Возвращает *this
```

<a id="sym-1259861"></a>

## FObjectInitializer::SetDefaultSubobjectClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1471 · function

```
const FObjectInitializer & FObjectInitializer::SetDefaultSubobjectClass(FName SubobjectName) const
```

Границы Ctags · строки 1471–1474

```
1473 Возвращает SetDefaultSubobjectClass(SubobjectName, T::StaticClass())
```

<a id="sym-1259862"></a>

## FObjectInitializer::DoNotCreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1480 · function

```
const FObjectInitializer & FObjectInitializer::DoNotCreateDefaultSubobject(FName SubobjectName) const
```

Границы Ctags · строки 1480–1485

```
1482 Вызывает AssertIfSubobjectSetupIsNotAllowed(SubobjectName)
1483 Вызывает SubobjectOverrides.Add(SubobjectName, nullptr)
1484 Возвращает *this
```

<a id="sym-1259863"></a>

## FObjectInitializer::SetNestedDefaultSubobjectClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1492 · function

```
const FObjectInitializer & FObjectInitializer::SetNestedDefaultSubobjectClass(FStringView SubobjectName,const UClass * Class) const
```

Границы Ctags · строки 1492–1497

```
1494 Вызывает AssertIfSubobjectSetupIsNotAllowed(SubobjectName)
1495 Вызывает SubobjectOverrides.Add(SubobjectName, Class)
1496 Возвращает *this
```

<a id="sym-1259864"></a>

## FObjectInitializer::SetNestedDefaultSubobjectClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1504 · function

```
const FObjectInitializer & FObjectInitializer::SetNestedDefaultSubobjectClass(TArrayView<const FName> SubobjectNames,const UClass * Class) const
```

Границы Ctags · строки 1504–1509

```
1506 Вызывает AssertIfSubobjectSetupIsNotAllowed(SubobjectNames)
1507 Вызывает SubobjectOverrides.Add(SubobjectNames, Class)
1508 Возвращает *this
```

<a id="sym-1259865"></a>

## FObjectInitializer::SetNestedDefaultSubobjectClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1516 · function

```
const FObjectInitializer & FObjectInitializer::SetNestedDefaultSubobjectClass(FStringView SubobjectName) const
```

Границы Ctags · строки 1516–1519

```
1518 Возвращает SetNestedDefaultSubobjectClass(SubobjectName, T::StaticClass())
```

<a id="sym-1259866"></a>

## FObjectInitializer::SetNestedDefaultSubobjectClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1526 · function

```
const FObjectInitializer & FObjectInitializer::SetNestedDefaultSubobjectClass(TArrayView<const FName> SubobjectNames) const
```

Границы Ctags · строки 1526–1529

```
1528 Возвращает SetNestedDefaultSubobjectClass(SubobjectNames, T::StaticClass())
```

<a id="sym-1259867"></a>

## FObjectInitializer::DoNotCreateNestedDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1535 · function

```
const FObjectInitializer & FObjectInitializer::DoNotCreateNestedDefaultSubobject(FStringView SubobjectName) const
```

Границы Ctags · строки 1535–1540

```
1537 Вызывает AssertIfSubobjectSetupIsNotAllowed(SubobjectName)
1538 Вызывает SubobjectOverrides.Add(SubobjectName, nullptr)
1539 Возвращает *this
```

<a id="sym-1259868"></a>

## FObjectInitializer::DoNotCreateNestedDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1546 · function

```
const FObjectInitializer & FObjectInitializer::DoNotCreateNestedDefaultSubobject(TArrayView<const FName> SubobjectNames) const
```

Границы Ctags · строки 1546–1551

```
1548 Вызывает AssertIfSubobjectSetupIsNotAllowed(SubobjectNames)
1549 Вызывает SubobjectOverrides.Add(SubobjectNames, nullptr)
1550 Возвращает *this
```

<a id="sym-1259869"></a>

## FObjectInitializer::AddPropertyToSubobjectExclusionList

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1556 · function

```
UE_INTERNAL void FObjectInitializer::AddPropertyToSubobjectExclusionList(const FProperty * Property)
```

Передаёт управление SubobjectInstantiationExclusionList.Add с аргументами Property. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1559

```
1558 Вызывает SubobjectInstantiationExclusionList.Add(Property)
```

<a id="sym-1259870"></a>

## FObjectInitializer::IsPropertyInSubobjectExclusionList

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1564 · function

```
UE_INTERNAL bool FObjectInitializer::IsPropertyInSubobjectExclusionList(const FProperty * Property) const
```

Возвращает результат SubobjectInstantiationExclusionList.Contains с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1564–1567

```
1566 Возвращает SubobjectInstantiationExclusionList.Contains(Property)
```

<a id="sym-1259871"></a>

## FObjectInitializer::AssertIfInConstructor

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1572 · prototype

```
void FObjectInitializer::AssertIfInConstructor(UObject * Outer,const TCHAR * ErrorMessage)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248412)

Комментарий исходника

```
Asserts with the specified message if code is executed inside UObject constructor
```

<a id="sym-1259872"></a>

## FObjectInitializer::FinalizeSubobjectClassInitialization

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1574 · function

```
UE_FORCEINLINE_HINT void FObjectInitializer::FinalizeSubobjectClassInitialization()
```

Выполняет присваивание bSubobjectClassInitializationAllowed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1574–1577

```
1576 Записывает в bSubobjectClassInitializationAllowed значение false
```

<a id="sym-1259873"></a>

## FObjectInitializer::Get

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1580 · prototype

```
FObjectInitializer & FObjectInitializer::Get()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248413)

Комментарий исходника

```
Gets ObjectInitializer for the currently constructed object. Can only be used inside of a constructor of UObject-derived class.
```

<a id="sym-1259874"></a>

## FObjectInitializer::InitProperties

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1598 · prototype

```
void FObjectInitializer::InitProperties(UObject * Obj,UClass * DefaultsClass,UObject * DefaultData,bool bCopyTransientsFromClassDefaults)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248396)

Комментарий исходника

```
Binary initialize object properties to zero or defaults.

@param	Obj					object to initialize data for
@param	DefaultsClass		the class to use for initializing the data
@param	DefaultData			the buffer containing the source data for the initialization
@param	bCopyTransientsFromClassDefaults if true, copy the transients from the DefaultsClass defaults, otherwise copy the transients from DefaultData
```

<a id="sym-1259875"></a>

## FObjectInitializer::IsInstancingAllowed

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1600 · prototype

```
bool FObjectInitializer::IsInstancingAllowed() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248392)

<a id="sym-1259876"></a>

## FObjectInitializer::InitSubobjectProperties

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1607 · prototype

```
bool FObjectInitializer::InitSubobjectProperties(bool bAllowInstancing) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248393)

Комментарий исходника

```
Calls InitProperties for any default subobjects created through this ObjectInitializer.
@param bAllowInstancing	Indicates whether the object's components may be copied from their templates.
@return true if there are any subobjects which require instancing.
```

<a id="sym-1259877"></a>

## FObjectInitializer::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1615 · prototype

```
void FObjectInitializer::InstanceSubobjects(UClass * Class,bool bNeedInstancing,bool bNeedSubobjectInstancing) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248394)

Комментарий исходника

```
Create copies of the object's components from their templates.
@param Class						Class of the object we are initializing
@param bNeedInstancing			Indicates whether the object's components need to be instanced
@param bNeedSubobjectInstancing	Indicates whether subobjects of the object's components need to be instanced
```

<a id="sym-1259878"></a>

## FObjectInitializer::InitNonNativeProperty

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1624 · prototype

```
bool FObjectInitializer::InitNonNativeProperty(FProperty * Property,UObject * Data)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238832)

Комментарий исходника

```
Initializes a non-native property, according to the initialization rules. If the property is non-native
and does not have a zero contructor, it is inialized with the default value.
@param	Property			Property to be initialized
@param	Data				Default data
@return	Returns true if that property was a non-native one, otherwise false
```

<a id="sym-1259879"></a>

## FObjectInitializer::PostConstructInit

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1630 · prototype

```
void FObjectInitializer::PostConstructInit()
```

Комментарий исходника

```
Finalizes a constructed UObject by initializing properties, 
instancing/initializing sub-objects, etc.
```

<a id="sym-1259880"></a>

## FObjectInitializer::FOverrides::Add

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1638 · prototype

```
void FObjectInitializer::FOverrides::Add(FName InComponentName,const UClass * InComponentClass,const TArrayView<const FName> * FullPath=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248398)

Комментарий исходника

```
Add an override, make sure it is legal *
```

<a id="sym-1259881"></a>

## FObjectInitializer::FOverrides::Add

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1641 · prototype

```
void FObjectInitializer::FOverrides::Add(FStringView InComponentPath,const UClass * InComponentClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248400)

Комментарий исходника

```
Add a potentially nested override, make sure it is legal *
```

<a id="sym-1259882"></a>

## FObjectInitializer::FOverrides::Add

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1644 · prototype

```
void FObjectInitializer::FOverrides::Add(TArrayView<const FName> InComponentPath,const UClass * InComponentClass,const TArrayView<const FName> * FullPath=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248401)

Комментарий исходника

```
Add a potentially nested override, make sure it is legal *
```

<a id="sym-1259883"></a>

## FObjectInitializer::FOverrides::Get

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1653 · prototype

```
FOverrideDetails FObjectInitializer::FOverrides::Get(FName InComponentName,const UClass * ReturnType,const UClass * ClassToConstructByDefault,bool bOptional) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248402)

Комментарий исходника

```
Retrieve an override, or TClassToConstructByDefault::StaticClass or nullptr if this was removed by a derived class *
```

<a id="sym-1259884"></a>

## FObjectInitializer::FOverrides::IsLegalOverride

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1656 · prototype

```
bool FObjectInitializer::FOverrides::IsLegalOverride(const UClass * DerivedComponentClass,const UClass * BaseComponentClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248403)

<a id="sym-1259885"></a>

## FObjectInitializer::FOverrides::Find

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1659 · function

```
int32 FObjectInitializer::FOverrides::Find(FName InComponentName) const
```

AST · строки 1659–1669

```
1661 Цикл — for (int32 Index = 0 ; Index < Overrides.Num(); Index++)
1663   Если (Overrides[Index].ComponentName == InComponentName)
1665     Возвращает Index
1668 Возвращает INDEX_NONE
```

<a id="sym-1259886"></a>

## FObjectInitializer::FOverrides::FOverride::FOverride

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1677 · function

```
FObjectInitializer::FOverrides::FOverride::FOverride(FName InComponentName)
```

AST · строки 1677–1680

```
1678 Инициализирует — : ComponentName(InComponentName)
1679 Пустое тело функции.
```

<a id="sym-1259887"></a>

## FObjectInitializer::FOverrides::FOverride::operator =

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1682 · function

```
FOverride & FObjectInitializer::FOverrides::FOverride::operator =(const FOverride & Other)
```

Границы Ctags · строки 1682–1689

```
1684 Записывает в ComponentName значение Other.ComponentName
1685 Записывает в ComponentClass значение Other.ComponentClass
1686 Записывает в SubOverrides значение (Other.SubOverrides ? MakeUnique<FOverrides>(*Other.SubOverrides) : nullptr)
1687 Записывает в bDoNotCreate значение Other.bDoNotCreate
1688 Возвращает *this
```

<a id="sym-1259888"></a>

## FObjectInitializer::FOverrides::FOverride::FOverride

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1691 · function

```
FObjectInitializer::FOverrides::FOverride::FOverride(const FOverride & Other)
```

AST · строки 1691–1694

```
1693 Записывает в *this значение Other
```

<a id="sym-1259889"></a>

## FObjectInitializer::FOverrides::FOverride::FOverride

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1696 · prototype

```
FObjectInitializer::FOverrides::FOverride::FOverride(FOverride &&)
```

Явное объявление · строки 1696–1696

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1259890"></a>

## FObjectInitializer::FOverrides::FOverride::operator =

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1697 · prototype

```
FOverride & FObjectInitializer::FOverrides::FOverride::operator =(FOverride &&)
```

Явное объявление · строки 1697–1697

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1259891"></a>

## FObjectInitializer::FSubobjectsToInit::Add

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1706 · function

```
void FObjectInitializer::FSubobjectsToInit::Add(UObject * Subobject,UObject * Template)
```

AST · строки 1706–1713

```
1708 Цикл — for (int32 Index = 0; Index < SubobjectInits.Num(); Index++)
1710   Вызывает check(SubobjectInits[Index].Subobject != Subobject)
1712 Вызывает SubobjectInits.Emplace(Subobject, Template)
```

<a id="sym-1259892"></a>

## FObjectInitializer::FSubobjectsToInit::FSubobjectInit::FSubobjectInit

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1719 · function

```
FObjectInitializer::FSubobjectsToInit::FSubobjectInit::FSubobjectInit(UObject * InSubobject,UObject * InTemplate)
```

AST · строки 1719–1723

```
1720 Инициализирует — : Subobject(InSubobject) , Template(InTemplate)
1722 Пустое тело функции.
```

<a id="sym-1259893"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1730 · prototype

```
void FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed(const FName SubobjectName) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248404)

Комментарий исходника

```
Asserts if SetDefaultSubobjectClass or DoNotCreateOptionalDefaultSuobject are called inside of the constructor body
```

<a id="sym-1259894"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1733 · prototype

```
void FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed(FStringView SubobjectName) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248405)

Комментарий исходника

```
Asserts if SetDefaultSubobjectClass or DoNotCreateOptionalDefaultSuobject are called inside of the constructor body
```

<a id="sym-1259895"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1736 · prototype

```
void FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed(TArrayView<const FName> SubobjectNames) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248406)

Комментарий исходника

```
Asserts if SetDefaultSubobjectClass or DoNotCreateOptionalDefaultSuobject are called inside of the constructor body
```

<a id="sym-1259896"></a>

## FObjectInitializer::OnGCObjectCreated

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1775 · prototype

```
void FObjectInitializer::OnGCObjectCreated(FGCObject * InObject)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248388)

Комментарий исходника

```
Detects when a new GC object was created
```

<a id="sym-1259897"></a>

## FObjectInitializer::GetRemoteSubObjectOverrides

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1786 · function

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides * FObjectInitializer::GetRemoteSubObjectOverrides() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1786–1789

```
1788 Возвращает nullptr
```

<a id="sym-1259898"></a>

## FStaticConstructObjectParameters::FStaticConstructObjectParameters

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1851 · prototype

```
FStaticConstructObjectParameters::FStaticConstructObjectParameters(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248410)

<a id="sym-1259899"></a>

## FScriptIntegrationObjectHelper::InitProperties

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1870 · function

```
void FScriptIntegrationObjectHelper::InitProperties(const FObjectInitializer & ObjectInitializer,UObject * Obj,UClass * DefaultsClass,UObject * DefaultData)
```

Передаёт управление FObjectInitializer::InitProperties с аргументами Obj, DefaultsClass, DefaultData, ObjectInitializer.bCopyTransientsFromClassDefaults. Сам вызов записан как отдельная инструкция.

AST · строки 1870–1873

```
1872 Вызывает FObjectInitializer::InitProperties(Obj, DefaultsClass, DefaultData, ObjectInitializer.bCopyTransientsFromClassDefaults)
```

<a id="sym-1259900"></a>

## FScriptIntegrationObjectHelper::InitSubobjectProperties

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1880 · function

```
bool FScriptIntegrationObjectHelper::InitSubobjectProperties(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1880–1883

```
1882 Возвращает ObjectInitializer.InitSubobjectProperties(ObjectInitializer.IsInstancingAllowed())
```

<a id="sym-1259901"></a>

## FScriptIntegrationObjectHelper::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1892 · function

```
void FScriptIntegrationObjectHelper::InstanceSubobjects(const FObjectInitializer & ObjectInitializer,UClass * Class,bool bNeedInstancing,bool bNeedSubobjectInstancing)
```

Передаёт управление ObjectInitializer.InstanceSubobjects с аргументами Class, bNeedInstancing, bNeedSubobjectInstancing. Сам вызов записан как отдельная инструкция.

AST · строки 1892–1895

```
1894 Вызывает ObjectInitializer.InstanceSubobjects(Class, bNeedInstancing, bNeedSubobjectInstancing)
```

<a id="sym-1259902"></a>

## FScriptIntegrationObjectHelper::PostConstructInitObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1903 · function

```
void FScriptIntegrationObjectHelper::PostConstructInitObject(FObjectInitializer & ObjectInitializer)
```

Передаёт управление ObjectInitializer.PostConstructInit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1903–1906

```
1905 Вызывает ObjectInitializer.PostConstructInit()
```

<a id="sym-1259903"></a>

## CheckIsClassChildOf_Internal

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1911 · prototype

```
void CheckIsClassChildOf_Internal(const UClass * Parent,const UClass * Child)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248408)

Комментарий исходника

```
Called by NewObject to make sure Child is actually a child of Parent
```

<a id="sym-1259904"></a>

## NewObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1931 · function

```
FUNCTION_NON_NULL_RETURN_START T * NewObject(UObject * Outer,const UClass * Class,FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags,UObject * Template=nullptr,bool bCopyTransientsFromClassDefaults=false,FObjectInstancingGraph * InInstanceGraph=nullptr,UPackage * InExternalPackage=nullptr)
```

AST · строки 1931–1955

```
1934 Если (Name == NAME_None)
1936   Вызывает FObjectInitializer::AssertIfInConstructor(Outer, TEXT("NewObject with empty name can't be used to create default subobjects (inside of UObject derived class constructor) as it produces inconsistent object names. Use ObjectInitializer.CreateDefaultSubobject<> instead."))
1939 Ветка препроцессора — #if DO_CHECK
1941   Вызывает CheckIsClassChildOf_Internal(T::StaticClass(), Class)
1944 Объявляет — FStaticConstructObjectParameters Params(Class);
1945 Записывает в Params.Outer значение Outer
1946 Записывает в Params.Name значение Name
1947 Записывает в Params.SetFlags значение Flags
1948 Записывает в Params.Template значение Template
1949 Записывает в Params.bCopyTransientsFromClassDefaults значение bCopyTransientsFromClassDefaults
1950 Записывает в Params.InstanceGraph значение InInstanceGraph
1951 Записывает в Params.ExternalPackage значение InExternalPackage
1953 Объявляет — T* Result = static_cast<T*>(StaticConstructObject_Internal(Params));
1954 Возвращает Result
```

<a id="sym-1259905"></a>

## NewObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1959 · function

```
FUNCTION_NON_NULL_RETURN_START T * NewObject(UObject * Outer=GetTransientPackageAsObject ())
```

AST · строки 1959–1970

```
1963 Вызывает FObjectInitializer::AssertIfInConstructor(Outer, TEXT("NewObject with empty name can't be used to create default subobjects (inside of UObject derived class constructor) as it produces inconsistent object names. Use ObjectInitializer.CreateDefaultSubobject<> instead."))
1965 Объявляет — FStaticConstructObjectParameters Params(T::StaticClass());
1966 Записывает в Params.Outer значение Outer
1968 Объявляет — T* Result = static_cast<T*>(StaticConstructObject_Internal(Params));
1969 Возвращает Result
```

<a id="sym-1259906"></a>

## NewObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 1974 · function

```
FUNCTION_NON_NULL_RETURN_START T * NewObject(UObject * Outer,FName Name,EObjectFlags Flags=RF_NoFlags,UObject * Template=nullptr,bool bCopyTransientsFromClassDefaults=false,FObjectInstancingGraph * InInstanceGraph=nullptr,UPackage * InExternalPackage=nullptr)
```

AST · строки 1974–1993

```
1977 Если (Name == NAME_None)
1979   Вызывает FObjectInitializer::AssertIfInConstructor(Outer, TEXT("NewObject with empty name can't be used to create default subobjects (inside of UObject derived class constructor) as it produces inconsistent object names. Use ObjectInitializer.CreateDefaultSubobject<> instead."))
1982 Объявляет — FStaticConstructObjectParameters Params(T::StaticClass());
1983 Записывает в Params.Outer значение Outer
1984 Записывает в Params.Name значение Name
1985 Записывает в Params.SetFlags значение Flags
1986 Записывает в Params.Template значение Template
1987 Записывает в Params.bCopyTransientsFromClassDefaults значение bCopyTransientsFromClassDefaults
1988 Записывает в Params.InstanceGraph значение InInstanceGraph
1989 Записывает в Params.ExternalPackage значение InExternalPackage
1991 Объявляет — T* Result = static_cast<T*>(StaticConstructObject_Internal(Params));
1992 Возвращает Result
```

<a id="sym-1259907"></a>

## DuplicateObject_Internal

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2005 · prototype

```
UObject * DuplicateObject_Internal(UClass * Class,const UObject * SourceObject,UObject * Outer,const FName NAME_None)
```

Комментарий исходника

```
Convenience function for duplicating an object

@param Class the class of the object being copied
@param SourceObject the object being copied
@param Outer the outer to use for the object
@param Name the optional name of the object

@return the copied object or null if it failed for some reason
```

<a id="sym-1259908"></a>

## DuplicateObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2017 · function

```
T * DuplicateObject(T const * SourceObject,UObject * Outer,const FName Name=NAME_None)
```

AST · строки 2017–2020

```
2019 Возвращает static_cast<T*>(DuplicateObject_Internal(T::StaticClass(), SourceObject, Outer, Name))
```

<a id="sym-1259909"></a>

## DuplicateObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2023 · function

```
T * DuplicateObject(const TObjectPtr<T> & SourceObject,UObject * Outer,const FName Name=NAME_None)
```

AST · строки 2023–2026

```
2025 Возвращает static_cast<T*>(DuplicateObject_Internal(T::StaticClass(), SourceObject, Outer, Name))
```

<a id="sym-1259910"></a>

## UsesPerObjectConfig

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2031 · prototype

```
bool UsesPerObjectConfig(UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244590)

Комментарий исходника

```
Determines whether the specified object should load values using PerObjectConfig rules
```

<a id="sym-1259911"></a>

## GetConfigFilename

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2036 · prototype

```
FString GetConfigFilename(UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244591)

Комментарий исходника

```
Returns the file to load ini values from for the specified object, taking into account PerObjectConfig-ness
```

<a id="sym-1259912"></a>

## ParseObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2044 · function

```
bool ParseObject(const TCHAR * Stream,const TCHAR * Match,T * & Obj,UObject * Outer,EParseObjectLoadingPolicy LoadingPolicy,bool * bInvalidObject=nullptr)
```

AST · строки 2044–2047

```
2046 Возвращает ParseObject( Stream, Match, T::StaticClass(), (UObject*&)Obj, Outer, LoadingPolicy, bInvalidObject )
```

<a id="sym-1259913"></a>

## ParseObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2049 · function

```
bool ParseObject(const TCHAR * Stream,const TCHAR * Match,T * & Obj,UObject * Outer,bool * bInvalidObject=nullptr)
```

AST · строки 2049–2052

```
2051 Возвращает ParseObject( Stream, Match, T::StaticClass(), (UObject*&)Obj, Outer, EParseObjectLoadingPolicy::Find, bInvalidObject )
```

<a id="sym-1259914"></a>

## FindObjectFast

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2059 · function

```
T * FindObjectFast(UObject * Outer,FName Name,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExclusiveFlags=RF_NoFlags)
```

AST · строки 2059–2062

```
2061 Возвращает (T*)StaticFindObjectFast(T::StaticClass(), Outer, Name, Flags, ExclusiveFlags)
```

<a id="sym-1259915"></a>

## FindObjectFast

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2065 · function

```
FindObjectFast(UObject * Outer,FName Name,ExactClassType bExactClass,EObjectFlags ExclusiveFlags=RF_NoFlags)
```

AST · строки 2065–2068

```
2067 Возвращает FindObjectFast<T>(Outer, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags)
```

<a id="sym-1259916"></a>

## FindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2075 · function

```
T * FindObject(UObject * Outer,FStringView Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

AST · строки 2075–2078

```
2077 Возвращает (T*)StaticFindObject( T::StaticClass(), Outer, Name, Flags )
```

<a id="sym-1259917"></a>

## FindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2081 · function

```
FindObject(UObject * Outer,FStringView Name,ExactClassType bExactClass)
```

AST · строки 2081–2084

```
2083 Возвращает FindObject<T>(Outer, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259918"></a>

## FindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2091 · function

```
T * FindObject(FTopLevelAssetPath InPath,EFindObjectFlags Flags=EFindObjectFlags::None)
```

AST · строки 2091–2094

```
2093 Возвращает (T*)StaticFindObject(T::StaticClass(), InPath, Flags)
```

<a id="sym-1259919"></a>

## FindObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2097 · function

```
FindObject(FTopLevelAssetPath InPath,ExactClassType bExactClass)
```

AST · строки 2097–2100

```
2099 Возвращает FindObject<T>(InPath, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259920"></a>

## FindObjectChecked

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2107 · function

```
T * FindObjectChecked(UObject * Outer,FStringView Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

AST · строки 2107–2110

```
2109 Возвращает (T*)StaticFindObjectChecked( T::StaticClass(), Outer, Name, Flags )
```

<a id="sym-1259921"></a>

## FindObjectChecked

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2113 · function

```
FindObjectChecked(UObject * Outer,FStringView Name,ExactClassType bExactClass)
```

AST · строки 2113–2116

```
2115 Возвращает FindObjectChecked<T>(Outer, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259922"></a>

## FindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2123 · function

```
T * FindObjectSafe(UObject * Outer,FStringView Name,EFindObjectFlags Flags=EFindObjectFlags::None)
```

AST · строки 2123–2126

```
2125 Возвращает (T*)StaticFindObjectSafe( T::StaticClass(), Outer, Name, Flags )
```

<a id="sym-1259923"></a>

## FindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2129 · function

```
FindObjectSafe(UObject * Outer,FStringView Name,ExactClassType bExactClass)
```

AST · строки 2129–2132

```
2131 Возвращает FindObjectSafe<T>(Outer, Name, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259924"></a>

## FindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2139 · function

```
T * FindObjectSafe(FTopLevelAssetPath InPath,EFindObjectFlags Flags=EFindObjectFlags::None)
```

AST · строки 2139–2142

```
2141 Возвращает (T*)StaticFindObjectSafe(T::StaticClass(), InPath, Flags)
```

<a id="sym-1259925"></a>

## FindObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2145 · function

```
FindObjectSafe(FTopLevelAssetPath InPath,ExactClassType bExactClass)
```

AST · строки 2145–2148

```
2147 Возвращает FindObjectSafe<T>(InPath, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
```

<a id="sym-1259926"></a>

## FindFirstObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2155 · function

```
T * FindFirstObject(FStringView Name,EFindFirstObjectOptions Options=EFindFirstObjectOptions::None,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * CurrentOperation=nullptr)
```

AST · строки 2155–2158

```
2157 Возвращает (T*)StaticFindFirstObject(T::StaticClass(), Name, Options, AmbiguousMessageVerbosity, CurrentOperation)
```

<a id="sym-1259927"></a>

## FindFirstObjectSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2165 · function

```
T * FindFirstObjectSafe(FStringView Name,EFindFirstObjectOptions Options=EFindFirstObjectOptions::None,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * CurrentOperation=nullptr)
```

AST · строки 2165–2168

```
2167 Возвращает (T*)StaticFindFirstObjectSafe(T::StaticClass(), Name, Options, AmbiguousMessageVerbosity, CurrentOperation)
```

<a id="sym-1259928"></a>

## LoadObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2175 · function

```
T * LoadObject(UObject * Outer,FStringView Name,FStringView Filename={},uint32 LoadFlags=LOAD_None,UPackageMap * Sandbox=nullptr,const FLinkerInstancingContext * InstancingContext=nullptr)
```

AST · строки 2175–2178

```
2177 Возвращает (T*)StaticLoadObject( T::StaticClass(), Outer, Name, Filename, LoadFlags, Sandbox, true, InstancingContext )
```

<a id="sym-1259929"></a>

## LoadClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2185 · function

```
UClass * LoadClass(UObject * Outer,FStringView Name,FStringView Filename={},uint32 LoadFlags=LOAD_None,UPackageMap * Sandbox=nullptr)
```

AST · строки 2185–2188

```
2187 Возвращает StaticLoadClass( T::StaticClass(), Outer, Name, Filename, LoadFlags, Sandbox )
```

<a id="sym-1259930"></a>

## GetDefault

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2195 · function

```
const T * GetDefault()
```

AST · строки 2195–2198

```
2197 Возвращает (const T*)T::StaticClass()->GetDefaultObject()
```

<a id="sym-1259931"></a>

## GetDefault

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2205 · prototype

```
const T * GetDefault(const UClass * Class)
```

Комментарий исходника

```
Get default object of a class.
@see Class.h
```

<a id="sym-1259932"></a>

## GetMutableDefault

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2209 · function

```
T * GetMutableDefault()
```

AST · строки 2209–2212

```
2211 Возвращает (T*)T::StaticClass()->GetDefaultObject()
```

<a id="sym-1259933"></a>

## GetMutableDefault

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2216 · prototype

```
T * GetMutableDefault(UClass * Class)
```

Комментарий исходника

```
Version of GetDefault() that allows modification
```

<a id="sym-1259934"></a>

## IsClassLoaded

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2220 · function

```
bool IsClassLoaded()
```

AST · строки 2220–2223

```
2222 Возвращает T::StaticClass()->GetDefaultObject(false) != nullptr
```

<a id="sym-1259935"></a>

## FindDelegateSignature

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2228 · prototype

```
UFunction * FindDelegateSignature(FName DelegateSignatureName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248476)

Комментарий исходника

```
Looks for delegate signature with given name.
```

<a id="sym-1259936"></a>

## ContainsObjectOfClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2239 · function

```
bool ContainsObjectOfClass(const TArray<T * > & ObjectArray,UClass * ClassToCheck,EFindObjectFlags Flags=EFindObjectFlags::None,TArray<T * > * out_Objects=nullptr)
```

AST · строки 2239–2267

```
2241 Объявляет — bool bResult = false;
2242 Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ObjectArray.Num(); ArrayIndex++ )
2244   Если ( ObjectArray[ArrayIndex] != nullptr )
2246     Объявляет — bool bMatchesSearchCriteria = !!(Flags & EFindObjectFlags::ExactClass) ? ObjectArray[ArrayIndex]->GetClass() == ClassToCheck : ObjectArray[ArrayIndex]->IsA(ClassToCheck);
2250     Если ( bMatchesSearchCriteria )
2252       Записывает в bResult значение true
2253       Если ( out_Objects != nullptr )
2255         Вызывает out_Objects->Add(ObjectArray[ArrayIndex])
2257       Иначе
2260         Выходит из ближайшего цикла или switch — break;
2266 Возвращает bResult
```

<a id="sym-1259937"></a>

## ContainsObjectOfClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2270 · function

```
ContainsObjectOfClass(const TArray<T * > & ObjectArray,UClass * ClassToCheck,ExactClassType bExactClass,TArray<T * > * out_Objects=nullptr)
```

Возвращает результат ContainsObjectOfClass с аргументами ObjectArray, ClassToCheck, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, out_Objects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2270–2273

```
2272 Возвращает ContainsObjectOfClass(ObjectArray, ClassToCheck, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, out_Objects )
```

<a id="sym-1259938"></a>

## FScopedObjectFlagMarker::FStoredObjectFlags::FStoredObjectFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2282 · function

```
FScopedObjectFlagMarker::FStoredObjectFlags::FStoredObjectFlags()
```

AST · строки 2282–2285

```
2283 Инициализирует — : Flags(RF_NoFlags) , InternalFlags(EInternalObjectFlags::None)
2285 Пустое тело функции.
```

<a id="sym-1259939"></a>

## FScopedObjectFlagMarker::FStoredObjectFlags::FStoredObjectFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2286 · function

```
FScopedObjectFlagMarker::FStoredObjectFlags::FStoredObjectFlags(EObjectFlags InFlags,EInternalObjectFlags InInternalFlags)
```

AST · строки 2286–2289

```
2287 Инициализирует — : Flags(InFlags) , InternalFlags(InInternalFlags)
2289 Пустое тело функции.
```

<a id="sym-1259940"></a>

## FScopedObjectFlagMarker::SaveObjectFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2303 · prototype

```
void FScopedObjectFlagMarker::SaveObjectFlags()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248414)

Комментарий исходника

```
Stores the object flags for all objects in the tracking array.
```

<a id="sym-1259941"></a>

## FScopedObjectFlagMarker::RestoreObjectFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2308 · prototype

```
void FScopedObjectFlagMarker::RestoreObjectFlags()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248415)

Комментарий исходника

```
Restores the object flags for all objects from the tracking array.
```

<a id="sym-1259942"></a>

## FScopedObjectFlagMarker::FScopedObjectFlagMarker

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2312 · function

```
FScopedObjectFlagMarker::FScopedObjectFlagMarker()
```

Передаёт управление SaveObjectFlags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2312–2315

```
2314 Вызывает SaveObjectFlags()
```

<a id="sym-1259943"></a>

## FScopedObjectFlagMarker::~FScopedObjectFlagMarker

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2318 · function

```
FScopedObjectFlagMarker::~FScopedObjectFlagMarker()
```

Передаёт управление RestoreObjectFlags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2318–2321

```
2320 Вызывает RestoreObjectFlags()
```

<a id="sym-1259944"></a>

## TObjectArrayIterator::TObjectArrayIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2348 · function

```
TObjectArrayIterator::TObjectArrayIterator(TArray<TObjectClass * > & InArray,UClass * InClassToCheck=nullptr,EFindObjectFlags InFlags=EFindObjectFlags::None)
```

AST · строки 2348–2355

```
2348 Инициализирует — : Array(InArray), Index(-1), ClassToCheck(InClassToCheck), Flags(InFlags)
2354 Вызывает Advance()
```

<a id="sym-1259945"></a>

## TObjectArrayIterator::TObjectArrayIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2358 · function

```
TObjectArrayIterator::TObjectArrayIterator(TArray<TObjectClass * > & InArray,UClass * InClassToCheck,ExactClassType bInExactClass)
```

Границы Ctags · строки 2358–2361

```
2360 Пустое тело функции.
```

<a id="sym-1259946"></a>

## TObjectArrayIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2365 · function

```
UE_FORCEINLINE_HINT void TObjectArrayIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2365–2368

```
2367 Вызывает Advance()
```

<a id="sym-1259947"></a>

## TObjectArrayIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2370 · function

```
UE_FORCEINLINE_HINT TObjectArrayIterator::operator bool() const
```

Границы Ctags · строки 2370–2373

```
2372 Возвращает Index < Array.Num()
```

<a id="sym-1259948"></a>

## TObjectArrayIterator::operator !

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2375 · function

```
UE_FORCEINLINE_HINT bool TObjectArrayIterator::operator !() const
```

AST · строки 2375–2378

```
2377 Возвращает !(bool)*this
```

<a id="sym-1259949"></a>

## TObjectArrayIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2384 · function

```
TObjectClass & TObjectArrayIterator::operator *() const
```

Границы Ctags · строки 2384–2388

```
2386 Вызывает checkSlow(GetObject())
2387 Возвращает *GetObject()
```

<a id="sym-1259950"></a>

## TObjectArrayIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2393 · function

```
TObjectClass * TObjectArrayIterator::operator ->() const
```

AST · строки 2393–2397

```
2395 Вызывает checkSlow(GetObject())
2396 Возвращает GetObject()
```

<a id="sym-1259951"></a>

## TObjectArrayIterator::RemoveCurrent

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2403 · function

```
UE_FORCEINLINE_HINT void TObjectArrayIterator::RemoveCurrent()
```

Передаёт управление Array.RemoveAt с аргументами Index--. Сам вызов записан как отдельная инструкция.

AST · строки 2403–2406

```
2405 Вызывает Array.RemoveAt(Index--)
```

<a id="sym-1259952"></a>

## TObjectArrayIterator::RemoveCurrentSwap

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2411 · function

```
UE_FORCEINLINE_HINT void TObjectArrayIterator::RemoveCurrentSwap()
```

Передаёт управление Array.RemoveSwap с аргументами Index--. Сам вызов записан как отдельная инструкция.

AST · строки 2411–2414

```
2413 Вызывает Array.RemoveSwap(Index--)
```

<a id="sym-1259953"></a>

## TObjectArrayIterator::GetObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2421 · function

```
UE_FORCEINLINE_HINT TObjectClass * TObjectArrayIterator::GetObject() const
```

Возвращает результат Array с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2421–2424

```
2423 Возвращает Array(Index)
```

<a id="sym-1259954"></a>

## TObjectArrayIterator::Advance

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2429 · function

```
bool TObjectArrayIterator::Advance()
```

AST · строки 2429–2446

```
2431 Цикл с условием — while(++Index < Array.Num())
2433   Объявляет — TObjectClass* At = GetObject();
2434   Если ( IsValid(At) && (!ClassToCheck || (!!(Flags & EFindObjectFlags::ExactClass) ? At->GetClass() == ClassToCheck : At->IsA(ClassToCheck))) )
2442     Возвращает true
2445 Возвращает false
```

<a id="sym-1259955"></a>

## FReferenceCollectorArchive::GetCollector

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2469 · function

```
UE_FORCEINLINE_HINT class FReferenceCollector & FReferenceCollectorArchive::GetCollector()
```

Границы Ctags · строки 2469–2472

```
2471 Возвращает Collector
```

<a id="sym-1259956"></a>

## FReferenceCollectorArchive::FReferenceCollectorArchive

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2476 · prototype

```
FReferenceCollectorArchive::FReferenceCollectorArchive(const UObject * InSerializingObject,FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248421)

Комментарий исходника

```
Constructor not COREUOBJECT-exported because constructing this class is for internal use only
```

<a id="sym-1259957"></a>

## FReferenceCollectorArchive::SetSerializingObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2478 · function

```
void FReferenceCollectorArchive::SetSerializingObject(const UObject * InSerializingObject)
```

Выполняет присваивание SerializingObject из InSerializingObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2478–2481

```
2480 Записывает в SerializingObject значение InSerializingObject
```

<a id="sym-1259958"></a>

## FReferenceCollectorArchive::GetSerializingObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2482 · function

```
const UObject * FReferenceCollectorArchive::GetSerializingObject() const
```

AST · строки 2482–2485

```
2484 Возвращает SerializingObject
```

<a id="sym-1259959"></a>

## FReferenceCollectorArchive::SetSerializedDataContainer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2486 · function

```
void FReferenceCollectorArchive::SetSerializedDataContainer(const UObject * InDataContainer)
```

Выполняет присваивание SerializedDataContainer из InDataContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2486–2489

```
2488 Записывает в SerializedDataContainer значение InDataContainer
```

<a id="sym-1259960"></a>

## FReferenceCollectorArchive::GetSerializedDataContainer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2490 · function

```
const UObject * FReferenceCollectorArchive::GetSerializedDataContainer() const
```

AST · строки 2490–2493

```
2492 Возвращает SerializedDataContainer
```

<a id="sym-1259961"></a>

## FReferenceCollectorArchive::operator <<

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2495 · prototype

```
FArchive & FReferenceCollectorArchive::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248460)

<a id="sym-1259962"></a>

## FReferenceCollectorArchive::operator <<

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2496 · prototype

```
FArchive & FReferenceCollectorArchive::operator <<(FObjectPtr & Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248461)

<a id="sym-1259963"></a>

## FVerySlowReferenceCollectorArchiveScope::FVerySlowReferenceCollectorArchiveScope

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2508 · function

```
FVerySlowReferenceCollectorArchiveScope::FVerySlowReferenceCollectorArchiveScope(FReferenceCollectorArchive & InArchive,const UObject * InSerializingObject,FProperty * InSerializedProperty=nullptr,const UObject * InSerializedDataContainer=nullptr)
```

AST · строки 2508–2517

```
2509 Инициализирует — : Archive(InArchive) , OldSerializingObject(InArchive.GetSerializingObject()) , OldSerializedProperty(InArchive.GetSerializedProperty()) , OldSerializedDataContainer(InArchive.GetSerializedDataContainer())
2514 Вызывает Archive.SetSerializingObject(InSerializingObject)
2515 Вызывает Archive.SetSerializedProperty(InSerializedProperty)
2516 Вызывает Archive.SetSerializedDataContainer(InSerializedDataContainer)
```

<a id="sym-1259964"></a>

## FVerySlowReferenceCollectorArchiveScope::~FVerySlowReferenceCollectorArchiveScope

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2518 · function

```
FVerySlowReferenceCollectorArchiveScope::~FVerySlowReferenceCollectorArchiveScope()
```

AST · строки 2518–2523

```
2520 Вызывает Archive.SetSerializingObject(OldSerializingObject)
2521 Вызывает Archive.SetSerializedProperty(OldSerializedProperty)
2522 Вызывает Archive.SetSerializedDataContainer(OldSerializedDataContainer)
```

<a id="sym-1259965"></a>

## FVerySlowReferenceCollectorArchiveScope::GetArchive

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2524 · function

```
FReferenceCollectorArchive & FVerySlowReferenceCollectorArchiveScope::GetArchive()
```

Границы Ctags · строки 2524–2527

```
2526 Возвращает Archive
```

<a id="sym-1259966"></a>

## FReferenceCollector::~FReferenceCollector

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2534 · prototype

```
FReferenceCollector::~FReferenceCollector()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248424)

<a id="sym-1259967"></a>

## FReferenceCollector::AddStableReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2537 · prototype

```
void FReferenceCollector::AddStableReference(TObjectPtr<UObject> * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248428)

Комментарий исходника

```
Preferred way to add a reference that allows batching. Object must outlive GC tracing, can't be used for temporary/stack references.
```

<a id="sym-1259968"></a>

## FReferenceCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2540 · prototype

```
void FReferenceCollector::AddStableReferenceArray(TArray<TObjectPtr<UObject>> * Objects)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248429)

Комментарий исходника

```
Preferred way to add a reference array that allows batching. Can't be used for temporary/stack array.
```

<a id="sym-1259969"></a>

## FReferenceCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2543 · prototype

```
void FReferenceCollector::AddStableReferenceSet(TSet<TObjectPtr<UObject>> * Objects)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248430)

Комментарий исходника

```
Preferred way to add a reference set that allows batching. Can't be used for temporary/stack set.
```

<a id="sym-1259970"></a>

## FReferenceCollector::AddStableReferenceMap

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2546 · function

```
void FReferenceCollector::AddStableReferenceMap(TMapBase<KeyType,ValueType,Allocator,KeyFuncs> & Map)
```

AST · строки 2546–2571

```
2548 Ветка препроцессора — #if UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR
2549   Объявляет — static constexpr bool bKeyReference = TIsTObjectPtr<KeyType>::Value;
2550   Объявляет — static constexpr bool bValueReference = TIsTObjectPtr<ValueType>::Value;
2551   Операция — static_assert(bKeyReference || bValueReference);
2552   Операция — static_assert(!(std::is_pointer_v<KeyType> && std::is_convertible_v<KeyType, const UObjectBase*>));
2553   Операция — static_assert(!(std::is_pointer_v<ValueType> && std::is_convertible_v<ValueType, const UObjectBase*>));
2554   Ветка препроцессора — #else
2555     Объявляет — static constexpr bool bKeyReference = std::is_convertible_v<KeyType, const UObjectBase*>;
2556     Объявляет — static constexpr bool bValueReference = std::is_convertible_v<ValueType, const UObjectBase*>;
2557     Операция — static_assert(bKeyReference || bValueReference, "Key or value must be pointer to fully-defined UObject type");
2560 Перебор — for (TPair<KeyType, ValueType>& Pair : Map)
2562   Если (bKeyReference)
2564     Вызывает AddStableReference(&Pair.Key)
2566   Если (bValueReference)
2568     Вызывает AddStableReference(&Pair.Value)
```

<a id="sym-1259971"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2574 · prototype

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1260.md#sym-1259974) · [вариант 2](symbols-1260.md#sym-1259975) · [вариант 3](symbols-1260.md#sym-1259976) · [вариант 4](symbols-1260.md#sym-1259980) · [вариант 5](symbols-1260.md#sym-1259981) · [вариант 6](symbols-1260.md#sym-1259982) · [вариант 7](symbols-1260.md#sym-1259983) · [вариант 8](symbols-1260.md#sym-1259984) · [вариант 9](symbols-1260.md#sym-1259985) · [вариант 10](symbols-1260.md#sym-1259986) · [вариант 11](symbols-1260.md#sym-1259987)

Комментарий исходника

```
Preferred way to add a reference that allows batching. Object must outlive GC tracing, can't be used for temporary/stack references.
```

<a id="sym-1259972"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2578 · prototype

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1260.md#sym-1259974) · [вариант 2](symbols-1260.md#sym-1259975) · [вариант 3](symbols-1260.md#sym-1259976) · [вариант 4](symbols-1260.md#sym-1259980) · [вариант 5](symbols-1260.md#sym-1259981) · [вариант 6](symbols-1260.md#sym-1259982) · [вариант 7](symbols-1260.md#sym-1259983) · [вариант 8](symbols-1260.md#sym-1259984) · [вариант 9](symbols-1260.md#sym-1259985) · [вариант 10](symbols-1260.md#sym-1259986) · [вариант 11](symbols-1260.md#sym-1259987)

Комментарий исходника

```
Preferred way to add a reference array that allows batching. Can't be used for temporary/stack array.
```

<a id="sym-1259973"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2582 · prototype

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1260.md#sym-1259974) · [вариант 2](symbols-1260.md#sym-1259975) · [вариант 3](symbols-1260.md#sym-1259976) · [вариант 4](symbols-1260.md#sym-1259980) · [вариант 5](symbols-1260.md#sym-1259981) · [вариант 6](symbols-1260.md#sym-1259982) · [вариант 7](symbols-1260.md#sym-1259983) · [вариант 8](symbols-1260.md#sym-1259984) · [вариант 9](symbols-1260.md#sym-1259985) · [вариант 10](symbols-1260.md#sym-1259986) · [вариант 11](symbols-1260.md#sym-1259987)

Комментарий исходника

```
Preferred way to add a reference set that allows batching. Can't be used for temporary/stack set.
```

<a id="sym-1259974"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2586 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2586–2592

```
2589 Операция — static_assert(sizeof(UObjectType) > 0, "Element must be a pointer to a fully-defined type");
2590 Операция — static_assert(std::is_convertible_v<UObjectType*, const UObjectBase*>, "Element must be a pointer to a type derived from UObject");
2591 Вызывает AddStableReference(reinterpret_cast<UObject**>(Object))
```

<a id="sym-1259975"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2595 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2595–2601

```
2598 Операция — static_assert(sizeof(UObjectType) > 0, "Element must be a pointer to a fully-defined type");
2599 Операция — static_assert(std::is_convertible_v<UObjectType*, const UObjectBase*>, "Element must be a pointer to a type derived from UObject");
2600 Вызывает AddStableReferenceArray(reinterpret_cast<TArray<UObject*>*>(Objects))
```

<a id="sym-1259976"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2604 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2604–2610

```
2607 Операция — static_assert(sizeof(UObjectType) > 0, "Element must be a pointer to a fully-defined type");
2608 Операция — static_assert(std::is_convertible_v<UObjectType*, const UObjectBase*>, "Element must be a pointer to a type derived from UObject");
2609 Вызывает AddStableReferenceSet(reinterpret_cast<TSet<UObject*>*>(Objects))
```

<a id="sym-1259977"></a>

## FReferenceCollector::AddStableReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2613 · function

```
UE_FORCEINLINE_HINT void FReferenceCollector::AddStableReference(TObjectPtr<UObjectType> * Object)
```

AST · строки 2613–2616

```
2615 Вызывает AddStableReferenceFwd(reinterpret_cast<FObjectPtr*>(Object))
```

<a id="sym-1259978"></a>

## FReferenceCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2619 · function

```
UE_FORCEINLINE_HINT void FReferenceCollector::AddStableReferenceArray(TArray<TObjectPtr<UObjectType>> * Objects)
```

AST · строки 2619–2622

```
2621 Вызывает AddStableReferenceArrayFwd(reinterpret_cast<TArray<FObjectPtr>*>(Objects))
```

<a id="sym-1259979"></a>

## FReferenceCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2625 · function

```
UE_FORCEINLINE_HINT void FReferenceCollector::AddStableReferenceSet(TSet<TObjectPtr<UObjectType>> * Objects)
```

AST · строки 2625–2628

```
2627 Вызывает AddStableReferenceSetFwd(reinterpret_cast<TSet<FObjectPtr>*>(Objects))
```

<a id="sym-1259980"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2638 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2638–2642

```
2641 Вызывает AROPrivate::AddReferencedObject<UObjectType>(*this, Object, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259981"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2652 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2652–2656

```
2655 Вызывает AROPrivate::AddReferencedObject<UObjectType>(*this, Object, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259982"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2666 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2666–2670

```
2669 Вызывает AROPrivate::AddReferencedObjects<UObjectType>(*this, ObjectArray, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259983"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2680 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2680–2684

```
2683 Вызывает AROPrivate::AddReferencedObjects<UObjectType>(*this, ObjectArray, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259984"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2694 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2694–2698

```
2697 Вызывает AROPrivate::AddReferencedObjects<UObjectType>(*this, ObjectSet, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259985"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2708 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2708–2712

```
2711 Вызывает AROPrivate::AddReferencedObjects<KeyType, ValueType, Allocator, KeyFuncs>(*this, Map, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259986"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2715 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2715–2719

```
2718 Вызывает AROPrivate::AddReferencedObjects<KeyType, ValueType, Allocator, KeyFuncs>(*this, Map, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259987"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2722 · function

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Границы Ctags · строки 2722–2726

```
2725 Вызывает AROPrivate::AddReferencedObjects<KeyType, ValueType, Allocator, KeyFuncs>(*this, Map, ReferencingObject, ReferencingProperty)
```

<a id="sym-1259988"></a>

## FReferenceCollector::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2736 · function

```
void FReferenceCollector::AddReferencedObject(TObjectPtr<UObjectType> & Object,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2736–2742

```
2738 Если (IsObjectHandleResolved_ForGC(Object.GetHandle()))
2740   Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&Object), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259989"></a>

## FReferenceCollector::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2752 · function

```
void FReferenceCollector::AddReferencedObject(TObjectPtr<const UObjectType> & Object,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2752–2760

```
2754 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObject: Element must be a pointer to a fully-defined type");
2755 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObject: Element must be a pointer to a type derived from UObject");
2756 Если (IsObjectHandleResolved_ForGC(Object.GetHandle()))
2758   Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&Object), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259990"></a>

## FReferenceCollector::AddReferencedVerseValue

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2771 · prototype

```
void FReferenceCollector::AddReferencedVerseValue(Verse::TWriteBarrier<VCellType> & Value,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1265.md#sym-1264715)

Комментарий исходника

```
Adds Verse value reference. Defined in VVMWriteBarrier.h.

@param Value Referenced value.
@param ReferencingObject Referencing object (if available).
@param ReferencingProperty Referencing property (if available).
```

<a id="sym-1259991"></a>

## FReferenceCollector::AddReferencedVerseValue

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2780 · prototype

```
void FReferenceCollector::AddReferencedVerseValue(Verse::VRestValue & Value,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1264.md#sym-1263958)

Комментарий исходника

```
Adds Verse value reference. Defined in VVMRestValue.h.

@param Value Referenced value.
@param ReferencingObject Referencing object (if available).
@param ReferencingProperty Referencing property (if available).
```

<a id="sym-1259992"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2791 · function

```
void FReferenceCollector::AddReferencedObjects(TArray<TObjectPtr<UObjectType>> & ObjectArray,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2791–2798

```
2793 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObjects: Elements must be pointers to a fully-defined type");
2794 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObjects: Elements must be pointers to a type derived from UObject");
2797 Вызывает HandleObjectReferences((FObjectPtr*)(ObjectArray.GetData()), ObjectArray.Num(), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259993"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2808 · function

```
void FReferenceCollector::AddReferencedObjects(TArray<TObjectPtr<const UObjectType>> & ObjectArray,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2808–2815

```
2810 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObjects: Elements must be pointers to a fully-defined type");
2811 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObjects: Elements must be pointers to a type derived from UObject");
2814 Вызывает HandleObjectReferences((FObjectPtr*)(ObjectArray.GetData()), ObjectArray.Num(), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259994"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2825 · function

```
void FReferenceCollector::AddReferencedObjects(TSet<TObjectPtr<UObjectType>> & ObjectSet,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2825–2836

```
2827 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObjects: Elements must be pointers to a fully-defined type");
2828 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObjects: Elements must be pointers to a type derived from UObject");
2829 Перебор — for (auto& Object : ObjectSet)
2831   Если (IsObjectHandleResolved_ForGC(Object.GetHandle()))
2833     Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&Object), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259995"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2846 · function

```
void FReferenceCollector::AddReferencedObjects(TMapBase<TObjectPtr<KeyType>,ValueType,Allocator,KeyFuncs> & Map,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2846–2859

```
2848 Операция — static_assert(sizeof(KeyType) > 0, "AddReferencedObjects: Keys must be pointers to a fully-defined type");
2849 Операция — static_assert(TPointerIsConvertibleFromTo<KeyType, const UObjectBase>::Value, "AddReferencedObjects: Keys must be pointers to a type derived from UObject");
2850 Операция — static_assert(!UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR || !(std::is_pointer_v<ValueType> && std::is_convertible_v<ValueType, const UObjectBase*>));
2852 Перебор — for (auto& It : Map)
2854   Если (IsObjectHandleResolved_ForGC(It.Key.GetHandle()))
2856     Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&It.Key), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259996"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2861 · function

```
void FReferenceCollector::AddReferencedObjects(TMapBase<KeyType,TObjectPtr<ValueType>,Allocator,KeyFuncs> & Map,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2861–2874

```
2863 Операция — static_assert(sizeof(ValueType) > 0, "AddReferencedObjects: Values must be pointers to a fully-defined type");
2864 Операция — static_assert(TPointerIsConvertibleFromTo<ValueType, const UObjectBase>::Value, "AddReferencedObjects: Values must be pointers to a type derived from UObject");
2865 Операция — static_assert(!UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR || !(std::is_pointer_v<KeyType> && std::is_convertible_v<KeyType, const UObjectBase*>));
2867 Перебор — for (auto& It : Map)
2869   Если (IsObjectHandleResolved_ForGC(It.Value.GetHandle()))
2871     Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&It.Value), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259997"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2876 · function

```
void FReferenceCollector::AddReferencedObjects(TMapBase<TObjectPtr<KeyType>,TObjectPtr<ValueType>,Allocator,KeyFuncs> & Map,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2876–2893

```
2878 Операция — static_assert(sizeof(KeyType) > 0, "AddReferencedObjects: Keys must be pointers to a fully-defined type");
2879 Операция — static_assert(sizeof(ValueType) > 0, "AddReferencedObjects: Values must be pointers to a fully-defined type");
2880 Операция — static_assert(TPointerIsConvertibleFromTo<KeyType, const UObjectBase>::Value, "AddReferencedObjects: Keys must be pointers to a type derived from UObject");
2881 Операция — static_assert(TPointerIsConvertibleFromTo<ValueType, const UObjectBase>::Value, "AddReferencedObjects: Values must be pointers to a type derived from UObject");
2882 Перебор — for (auto& It : Map)
2884   Если (IsObjectHandleResolved_ForGC(It.Key.GetHandle()))
2886     Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&It.Key), ReferencingObject, ReferencingProperty)
2888   Если (IsObjectHandleResolved_ForGC(It.Value.GetHandle()))
2890     Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&It.Value), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259998"></a>

## FReferenceCollector::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2896 · function

```
void FReferenceCollector::AddReferencedObject(TWeakObjectPtr<T> & P,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 2896–2903

```
2900 Вызывает AddReferencedObject(reinterpret_cast<FWeakObjectPtr&>(P), ReferencingObject, ReferencingProperty)
```

<a id="sym-1259999"></a>

## FReferenceCollector::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2905 · prototype

```
void FReferenceCollector::AddReferencedObject(FWeakObjectPtr & P,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248434)

<a id="sym-1260000"></a>

## FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2920 · prototype

```
FReferenceCollector::UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR_DEPRECATED()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1260.md#sym-1259974) · [вариант 2](symbols-1260.md#sym-1259975) · [вариант 3](symbols-1260.md#sym-1259976) · [вариант 4](symbols-1260.md#sym-1259980) · [вариант 5](symbols-1260.md#sym-1259981) · [вариант 6](symbols-1260.md#sym-1259982) · [вариант 7](symbols-1260.md#sym-1259983) · [вариант 8](symbols-1260.md#sym-1259984) · [вариант 9](symbols-1260.md#sym-1259985) · [вариант 10](symbols-1260.md#sym-1259986) · [вариант 11](symbols-1260.md#sym-1259987)

Комментарий исходника

```
Adds all strong property references from a UScriptStruct instance including the struct itself

Only necessary to handle cases of an unreflected/non-UPROPERTY struct that wants to have references emitted.

Calls AddStructReferencedObjects() but not recursively on nested structs. 

This and other AddPropertyReferences functions will hopefully merge into a single function in the future.
They're kept separate initially to maintain exact semantics while replacing the much slower
SerializeBin/TPropertyValueIterator/GetVerySlowReferenceCollectorArchive paths.
```

