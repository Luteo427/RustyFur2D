# Записи 1584001–1585000

[По модулям](README.md) · [Предыдущий том](symbols-1584.md) · [Следующий том](symbols-1586.md)

<a id="sym-1584001"></a>

## TypedElementListObjectUtil::GetTopObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 92 · prototype

```
UObject * TypedElementListObjectUtil::GetTopObject(FTypedElementListConstRef InElementList,const UClass * InRequiredClass=nullptr)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583884)

Комментарий исходника

```
Get the first object of the given type from the given list of elements.
```

<a id="sym-1584002"></a>

## TypedElementListObjectUtil::GetTopObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 98 · function

```
RequiredClassType * TypedElementListObjectUtil::GetTopObject(FTypedElementListConstRef InElementList)
```

AST · строки 98–101

```
100 Возвращает Cast<RequiredClassType>(GetTopObject(InElementList, RequiredClassType::StaticClass()))
```

<a id="sym-1584003"></a>

## TypedElementListObjectUtil::GetBottomObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 106 · prototype

```
UObject * TypedElementListObjectUtil::GetBottomObject(FTypedElementListConstRef InElementList,const UClass * InRequiredClass=nullptr)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583885)

Комментарий исходника

```
Get the last object of the given type from the given list of elements.
```

<a id="sym-1584004"></a>

## TypedElementListObjectUtil::GetBottomObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 112 · function

```
RequiredClassType * TypedElementListObjectUtil::GetBottomObject(FTypedElementListConstRef InElementList)
```

AST · строки 112–115

```
114 Возвращает Cast<RequiredClassType>(GetBottomObject(InElementList, RequiredClassType::StaticClass()))
```

<a id="sym-1584005"></a>

## TypedElementListObjectUtil::HasObjectsOfExactClass

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 120 · prototype

```
bool TypedElementListObjectUtil::HasObjectsOfExactClass(FTypedElementListConstRef InElementList,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583886)

Комментарий исходника

```
Test if there are any objects of the exact class in the given list of elements (a quick test using the class counter, skipping derived types).
```

<a id="sym-1584006"></a>

## TypedElementListObjectUtil::HasObjectsOfExactClass

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 126 · function

```
bool TypedElementListObjectUtil::HasObjectsOfExactClass(FTypedElementListConstRef InElementList)
```

AST · строки 126–129

```
128 Возвращает HasObjectsOfExactClass(InElementList, ClassType::StaticClass())
```

<a id="sym-1584007"></a>

## TypedElementListObjectUtil::CountObjectsOfExactClass

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 134 · prototype

```
int32 TypedElementListObjectUtil::CountObjectsOfExactClass(FTypedElementListConstRef InElementList,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583887)

Комментарий исходника

```
Count the number of objects of the exact class in the given list of elements (a quick test using the class counter, skipping derived types).
```

<a id="sym-1584008"></a>

## TypedElementListObjectUtil::CountObjectsOfExactClass

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 140 · function

```
bool TypedElementListObjectUtil::CountObjectsOfExactClass(FTypedElementListConstRef InElementList)
```

AST · строки 140–143

```
142 Возвращает CountObjectsOfExactClass(InElementList, ClassType::StaticClass())
```

<a id="sym-1584009"></a>

## TypedElementListObjectUtil::ForEachObjectClass

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 149 · prototype

```
void TypedElementListObjectUtil::ForEachObjectClass(FTypedElementListConstRef InElementList,TFunctionRef<bool (UClass *)> InCallback)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583888)

Комментарий исходника

```
Enumerate the classes of the objects in the given list of elements.
@note Return true from the callback to continue enumeration.
```

<a id="sym-1584010"></a>

## FTypedElementSelectionNormalizationOptions::SetExpandGroups

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 41 · function

```
FTypedElementSelectionNormalizationOptions & FTypedElementSelectionNormalizationOptions::SetExpandGroups(const bool InExpandGroups)
```

Границы Ctags · строки 41–41

```
41 Записывает в bExpandGroups значение InExpandGroups
41 Возвращает *this
```

<a id="sym-1584011"></a>

## FTypedElementSelectionNormalizationOptions::ExpandGroups

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 42 · function

```
bool FTypedElementSelectionNormalizationOptions::ExpandGroups() const
```

AST · строки 42–42

```
42 Возвращает bExpandGroups
```

<a id="sym-1584012"></a>

## FTypedElementSelectionNormalizationOptions::SetFollowAttachment

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 44 · function

```
FTypedElementSelectionNormalizationOptions & FTypedElementSelectionNormalizationOptions::SetFollowAttachment(const bool InFollowAttachment)
```

Границы Ctags · строки 44–44

```
44 Записывает в bFollowAttachment значение InFollowAttachment
44 Возвращает *this
```

<a id="sym-1584013"></a>

## FTypedElementSelectionNormalizationOptions::FollowAttachment

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 45 · function

```
bool FTypedElementSelectionNormalizationOptions::FollowAttachment() const
```

AST · строки 45–45

```
45 Возвращает bFollowAttachment
```

<a id="sym-1584014"></a>

## FTypedElementSelectionNormalizationOptions::SetNameForTEDSIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 48 · function

```
FTypedElementSelectionNormalizationOptions & FTypedElementSelectionNormalizationOptions::SetNameForTEDSIntegration(const FName & InTEDSIntegrationSelectionSetName)
```

Границы Ctags · строки 48–48

```
48 Записывает в TEDSIntegrationSelectionSetName значение InTEDSIntegrationSelectionSetName
48 Возвращает *this
```

<a id="sym-1584015"></a>

## FTypedElementSelectionNormalizationOptions::GetNameForTEDSIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 49 · function

```
FName FTypedElementSelectionNormalizationOptions::GetNameForTEDSIntegration() const
```

AST · строки 49–49

```
49 Возвращает TEDSIntegrationSelectionSetName
```

<a id="sym-1584016"></a>

## FTypedElementSelectionCustomization::~FTypedElementSelectionCustomization

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 68 · prototype

```
FTypedElementSelectionCustomization::~FTypedElementSelectionCustomization()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584017"></a>

## FTypedElementSelectionCustomization::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 71 · function

```
bool FTypedElementSelectionCustomization::IsElementSelected(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListConstRef InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

Возвращает результат InElementSelectionHandle.IsElementSelected с аргументами InSelectionSet, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает InElementSelectionHandle.IsElementSelected(InSelectionSet, InSelectionOptions)
```

<a id="sym-1584018"></a>

## FTypedElementSelectionCustomization::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 72 · function

```
bool FTypedElementSelectionCustomization::CanSelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

Возвращает результат InElementSelectionHandle.CanSelectElement с аргументами InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает InElementSelectionHandle.CanSelectElement(InSelectionOptions)
```

<a id="sym-1584019"></a>

## FTypedElementSelectionCustomization::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 73 · function

```
bool FTypedElementSelectionCustomization::CanDeselectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

Возвращает результат InElementSelectionHandle.CanDeselectElement с аргументами InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает InElementSelectionHandle.CanDeselectElement(InSelectionOptions)
```

<a id="sym-1584020"></a>

## FTypedElementSelectionCustomization::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 74 · function

```
bool FTypedElementSelectionCustomization::SelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

Возвращает результат InElementSelectionHandle.SelectElement с аргументами InSelectionSet, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает InElementSelectionHandle.SelectElement(InSelectionSet, InSelectionOptions)
```

<a id="sym-1584021"></a>

## FTypedElementSelectionCustomization::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 75 · function

```
bool FTypedElementSelectionCustomization::DeselectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

Возвращает результат InElementSelectionHandle.DeselectElement с аргументами InSelectionSet, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает InElementSelectionHandle.DeselectElement(InSelectionSet, InSelectionOptions)
```

<a id="sym-1584022"></a>

## FTypedElementSelectionCustomization::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 76 · function

```
bool FTypedElementSelectionCustomization::AllowSelectionModifiers(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListConstRef InSelectionSet)
```

Возвращает результат InElementSelectionHandle.AllowSelectionModifiers с аргументами InSelectionSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает InElementSelectionHandle.AllowSelectionModifiers(InSelectionSet)
```

<a id="sym-1584023"></a>

## FTypedElementSelectionCustomization::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 77 · function

```
FTypedElementHandle FTypedElementSelectionCustomization::GetSelectionElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListConstRef InCurrentSelection,const ETypedElementSelectionMethod InSelectionMethod)
```

Возвращает результат InElementSelectionHandle.GetSelectionElement с аргументами InCurrentSelection, InSelectionMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает InElementSelectionHandle.GetSelectionElement(InCurrentSelection, InSelectionMethod)
```

<a id="sym-1584024"></a>

## FTypedElementSelectionCustomization::GetNormalizedElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 78 · prototype

```
void FTypedElementSelectionCustomization::GetNormalizedElements(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListConstRef InSelectionSet,const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583890)

<a id="sym-1584025"></a>

## FTypedElementSelectionSetElement::FTypedElementSelectionSetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 87 · prototype

```
FTypedElementSelectionSetElement::FTypedElementSelectionSetElement()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584026"></a>

## FTypedElementSelectionSetElement::FTypedElementSelectionSetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 89 · function

```
FTypedElementSelectionSetElement::FTypedElementSelectionSetElement(TTypedElement<ITypedElementSelectionInterface> InElementSelectionHandle,FTypedElementListPtr InElementList,FTypedElementSelectionCustomization * InSelectionCustomization)
```

AST · строки 89–94

```
90 Инициализирует — : ElementSelectionHandle(MoveTemp(InElementSelectionHandle)) , ElementList(InElementList) , SelectionCustomization(InSelectionCustomization)
93 Пустое тело функции.
```

<a id="sym-1584027"></a>

## FTypedElementSelectionSetElement::FTypedElementSelectionSetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 96 · prototype

```
FTypedElementSelectionSetElement::FTypedElementSelectionSetElement(const FTypedElementSelectionSetElement &)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584028"></a>

## FTypedElementSelectionSetElement::operator =

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 97 · prototype

```
FTypedElementSelectionSetElement & FTypedElementSelectionSetElement::operator =(const FTypedElementSelectionSetElement &)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1584029"></a>

## FTypedElementSelectionSetElement::FTypedElementSelectionSetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 99 · prototype

```
FTypedElementSelectionSetElement::FTypedElementSelectionSetElement(FTypedElementSelectionSetElement &&)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584030"></a>

## FTypedElementSelectionSetElement::operator =

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 100 · prototype

```
FTypedElementSelectionSetElement & FTypedElementSelectionSetElement::operator =(FTypedElementSelectionSetElement &&)
```

Явное объявление · строки 100–100

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1584031"></a>

## FTypedElementSelectionSetElement::operator bool

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 102 · function

```
FTypedElementSelectionSetElement::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–105

```
104 Возвращает IsSet()
```

<a id="sym-1584032"></a>

## FTypedElementSelectionSetElement::IsSet

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 107 · function

```
bool FTypedElementSelectionSetElement::IsSet() const
```

AST · строки 107–112

```
109 Возвращает ElementSelectionHandle.IsSet() && ElementList && SelectionCustomization
```

<a id="sym-1584033"></a>

## FTypedElementSelectionSetElement::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 115 · function

```
bool FTypedElementSelectionSetElement::IsElementSelected(const FTypedElementIsSelectedOptions & InSelectionOptions) const
```

AST · строки 115–115

```
115 Возвращает SelectionCustomization->IsElementSelected(ElementSelectionHandle, ElementList.ToSharedRef(), InSelectionOptions)
```

<a id="sym-1584034"></a>

## FTypedElementSelectionSetElement::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 116 · function

```
bool FTypedElementSelectionSetElement::CanSelectElement(const FTypedElementSelectionOptions & InSelectionOptions) const
```

Возвращает результат SelectionCustomization->CanSelectElement с аргументами ElementSelectionHandle, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает SelectionCustomization->CanSelectElement(ElementSelectionHandle, InSelectionOptions)
```

<a id="sym-1584035"></a>

## FTypedElementSelectionSetElement::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 117 · function

```
bool FTypedElementSelectionSetElement::CanDeselectElement(const FTypedElementSelectionOptions & InSelectionOptions) const
```

Возвращает результат SelectionCustomization->CanDeselectElement с аргументами ElementSelectionHandle, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает SelectionCustomization->CanDeselectElement(ElementSelectionHandle, InSelectionOptions)
```

<a id="sym-1584036"></a>

## FTypedElementSelectionSetElement::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 118 · function

```
bool FTypedElementSelectionSetElement::SelectElement(const FTypedElementSelectionOptions & InSelectionOptions) const
```

AST · строки 118–118

```
118 Возвращает SelectionCustomization->SelectElement(ElementSelectionHandle, ElementList.ToSharedRef(), InSelectionOptions)
```

<a id="sym-1584037"></a>

## FTypedElementSelectionSetElement::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 119 · function

```
bool FTypedElementSelectionSetElement::DeselectElement(const FTypedElementSelectionOptions & InSelectionOptions) const
```

AST · строки 119–119

```
119 Возвращает SelectionCustomization->DeselectElement(ElementSelectionHandle, ElementList.ToSharedRef(), InSelectionOptions)
```

<a id="sym-1584038"></a>

## FTypedElementSelectionSetElement::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 120 · function

```
bool FTypedElementSelectionSetElement::AllowSelectionModifiers() const
```

AST · строки 120–120

```
120 Возвращает SelectionCustomization->AllowSelectionModifiers(ElementSelectionHandle, ElementList.ToSharedRef())
```

<a id="sym-1584039"></a>

## FTypedElementSelectionSetElement::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 121 · function

```
FTypedElementHandle FTypedElementSelectionSetElement::GetSelectionElement(const ETypedElementSelectionMethod InSelectionMethod) const
```

AST · строки 121–121

```
121 Возвращает SelectionCustomization->GetSelectionElement(ElementSelectionHandle, ElementList.ToSharedRef(), InSelectionMethod)
```

<a id="sym-1584040"></a>

## FTypedElementSelectionSetElement::GetNormalizedElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 122 · function

```
void FTypedElementSelectionSetElement::GetNormalizedElements(const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements) const
```

AST · строки 122–122

```
122 Возвращает SelectionCustomization->GetNormalizedElements(ElementSelectionHandle, ElementList.ToSharedRef(), InNormalizationOptions, OutNormalizedElements)
```

<a id="sym-1584041"></a>

## FTypedElementSelectionSetState::FTypedElementSelectionSetState

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 137 · prototype

```
FTypedElementSelectionSetState::FTypedElementSelectionSetState()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584042"></a>

## FTypedElementSelectionSetState::FTypedElementSelectionSetState

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 139 · prototype

```
FTypedElementSelectionSetState::FTypedElementSelectionSetState(FTypedElementSelectionSetState &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584043"></a>

## FTypedElementSelectionSetState::operator =

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 140 · prototype

```
FTypedElementSelectionSetState & FTypedElementSelectionSetState::operator =(FTypedElementSelectionSetState &&)
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1584044"></a>

## FTypedElementSelectionSetState::FTypedElementSelectionSetState

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 142 · function

```
FTypedElementSelectionSetState::FTypedElementSelectionSetState(const FTypedElementSelectionSetState & InOther)
```

AST · строки 142–150

```
143 Инициализирует — : CreatedFromSelectionSet(InOther.CreatedFromSelectionSet)
145 Вызывает TransactedElements.Reserve(InOther.TransactedElements.Num())
146 Перебор — for (const TUniquePtr<ITypedElementTransactedElement>& OtherTransactedElement : InOther.TransactedElements)
148   Вызывает TransactedElements.Emplace(OtherTransactedElement->Clone())
```

<a id="sym-1584045"></a>

## FTypedElementSelectionSetState::operator =

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 152 · function

```
FTypedElementSelectionSetState & FTypedElementSelectionSetState::operator =(const FTypedElementSelectionSetState & InOther)
```

Границы Ctags · строки 152–165

```
154 Если (&InOther != this)
156   Записывает в CreatedFromSelectionSet значение InOther.CreatedFromSelectionSet
158   Вызывает TransactedElements.Reset(InOther.TransactedElements.Num())
159   Перебор — for (const TUniquePtr<ITypedElementTransactedElement>& OtherTransactedElement : InOther.TransactedElements)
161     Вызывает TransactedElements.Emplace(OtherTransactedElement->Clone())
164 Возвращает *this
```

<a id="sym-1584046"></a>

## UTypedElementSelectionSet::UTypedElementSelectionSet

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 184 · prototype

```
UTypedElementSelectionSet::UTypedElementSelectionSet()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583891)

<a id="sym-1584047"></a>

## UTypedElementSelectionSet::PreEditUndo

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 188 · prototype

```
void UTypedElementSelectionSet::PreEditUndo()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583893)

<a id="sym-1584048"></a>

## UTypedElementSelectionSet::PostEditUndo

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 189 · prototype

```
void UTypedElementSelectionSet::PostEditUndo()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583894)

<a id="sym-1584049"></a>

## UTypedElementSelectionSet::Modify

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 190 · prototype

```
bool UTypedElementSelectionSet::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583895)

<a id="sym-1584050"></a>

## UTypedElementSelectionSet::BeginDestroy

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 192 · prototype

```
void UTypedElementSelectionSet::BeginDestroy()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583897)

<a id="sym-1584051"></a>

## UTypedElementSelectionSet::Serialize

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 193 · prototype

```
void UTypedElementSelectionSet::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583898)

<a id="sym-1584052"></a>

## UTypedElementSelectionSet::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 198 · prototype

```
bool UTypedElementSelectionSet::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementIsSelectedOptions InSelectionOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583899)

Комментарий исходника

```
Test to see whether the given element is currently considered selected.
```

<a id="sym-1584053"></a>

## UTypedElementSelectionSet::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 203 · prototype

```
bool UTypedElementSelectionSet::CanSelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583900)

Комментарий исходника

```
Test to see whether the given element can be selected.
```

<a id="sym-1584054"></a>

## UTypedElementSelectionSet::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 208 · prototype

```
bool UTypedElementSelectionSet::CanDeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583901)

Комментарий исходника

```
Test to see whether the given element can be deselected.
```

<a id="sym-1584055"></a>

## UTypedElementSelectionSet::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 214 · prototype

```
bool UTypedElementSelectionSet::SelectElement(const FTypedElementHandle & InElementHandle,FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583902)

Комментарий исходника

```
Attempt to select the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584056"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 220 · prototype

```
bool UTypedElementSelectionSet::SelectElements(const TArray<FTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583903)

Комментарий исходника

```
Attempt to select the given elements.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584057"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 221 · prototype

```
bool UTypedElementSelectionSet::SelectElements(TArrayView<const FTypedElementHandle> InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583904)

<a id="sym-1584058"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 222 · prototype

```
bool UTypedElementSelectionSet::SelectElements(FTypedElementListConstRef InElementList,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583905)

<a id="sym-1584059"></a>

## UTypedElementSelectionSet::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 228 · prototype

```
bool UTypedElementSelectionSet::DeselectElement(const FTypedElementHandle & InElementHandle,FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583907)

Комментарий исходника

```
Attempt to deselect the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584060"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 234 · prototype

```
bool UTypedElementSelectionSet::DeselectElements(const TArray<FTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583908)

Комментарий исходника

```
Attempt to deselect the given elements.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584061"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 235 · prototype

```
bool UTypedElementSelectionSet::DeselectElements(TArrayView<const FTypedElementHandle> InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583909)

<a id="sym-1584062"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 236 · prototype

```
bool UTypedElementSelectionSet::DeselectElements(FTypedElementListConstRef InElementList,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583910)

<a id="sym-1584063"></a>

## UTypedElementSelectionSet::ClearSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 243 · prototype

```
bool UTypedElementSelectionSet::ClearSelection(const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583912)

Комментарий исходника

```
Clear the current selection.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584064"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 250 · prototype

```
bool UTypedElementSelectionSet::SetSelection(const TArray<FTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583913)

Комментарий исходника

```
Attempt to make the selection the given elements.
@note Equivalent to calling ClearSelection then SelectElements, but happens in a single batch.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584065"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 251 · prototype

```
bool UTypedElementSelectionSet::SetSelection(TArrayView<const FTypedElementHandle> InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583914)

<a id="sym-1584066"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 252 · prototype

```
bool UTypedElementSelectionSet::SetSelection(FTypedElementListConstRef InElementList,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583915)

<a id="sym-1584067"></a>

## UTypedElementSelectionSet::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 257 · prototype

```
bool UTypedElementSelectionSet::AllowSelectionModifiers(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583916)

Комментарий исходника

```
Test to see whether selection modifiers (Ctrl or Shift) are allowed while selecting this element.
```

<a id="sym-1584068"></a>

## UTypedElementSelectionSet::SetNameForTedsIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 262 · prototype

```
void UTypedElementSelectionSet::SetNameForTedsIntegration(const FName InNameForIntegration)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583917)

Комментарий исходника

```
Sets the name to use for teds integration so that it can be reapplied on undo/redo
```

<a id="sym-1584069"></a>

## UTypedElementSelectionSet::GetNameForTedsIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 264 · prototype

```
FName UTypedElementSelectionSet::GetNameForTedsIntegration() const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583918)

<a id="sym-1584070"></a>

## UTypedElementSelectionSet::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 269 · prototype

```
FTypedElementHandle UTypedElementSelectionSet::GetSelectionElement(const FTypedElementHandle & InElementHandle,const ETypedElementSelectionMethod InSelectionMethod) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583919)

Комментарий исходника

```
Given an element, return the element that should actually perform a selection operation.
```

<a id="sym-1584071"></a>

## UTypedElementSelectionSet::GetNormalizedSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 275 · prototype

```
FTypedElementListRef UTypedElementSelectionSet::GetNormalizedSelection(const FTypedElementSelectionNormalizationOptions InNormalizationOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583920)

Комментарий исходника

```
Get a normalized version of this selection set that can be used to perform operations like gizmo manipulation, deletion, copying, etc.
This will do things like expand out groups, and resolve any parent<->child elements so that duplication operations aren't performed on both the parent and the child.
```

<a id="sym-1584072"></a>

## UTypedElementSelectionSet::GetNormalizedSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 276 · prototype

```
void UTypedElementSelectionSet::GetNormalizedSelection(const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583921)

<a id="sym-1584073"></a>

## UTypedElementSelectionSet::GetNormalizedElementList

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 282 · prototype

```
FTypedElementListRef UTypedElementSelectionSet::GetNormalizedElementList(FTypedElementListConstRef InElementList,const FTypedElementSelectionNormalizationOptions InNormalizationOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583922)

Комментарий исходника

```
Get a normalized version of the given element list that can be used to perform operations like gizmo manipulation, deletion, copying, etc.
This will do things like expand out groups, and resolve any parent<->child elements so that duplication operations aren't performed on both the parent and the child.
```

<a id="sym-1584074"></a>

## UTypedElementSelectionSet::GetNormalizedElementList

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 283 · prototype

```
void UTypedElementSelectionSet::GetNormalizedElementList(FTypedElementListConstRef InElementList,const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583923)

<a id="sym-1584075"></a>

## UTypedElementSelectionSet::GetNumSelectedElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 289 · function

```
int32 UTypedElementSelectionSet::GetNumSelectedElements() const
```

Возвращает результат ElementList->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает ElementList->Num()
```

<a id="sym-1584076"></a>

## UTypedElementSelectionSet::HasSelectedElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 298 · function

```
bool UTypedElementSelectionSet::HasSelectedElements(const TSubclassOf<UInterface> InBaseInterfaceType={}) const
```

Возвращает результат ElementList->HasElements с аргументами InBaseInterfaceType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает ElementList->HasElements(InBaseInterfaceType)
```

<a id="sym-1584077"></a>

## UTypedElementSelectionSet::CountSelectedElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 307 · function

```
int32 UTypedElementSelectionSet::CountSelectedElements(const TSubclassOf<UInterface> InBaseInterfaceType={}) const
```

Возвращает результат ElementList->CountElements с аргументами InBaseInterfaceType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает ElementList->CountElements(InBaseInterfaceType)
```

<a id="sym-1584078"></a>

## UTypedElementSelectionSet::GetSelectedElementHandles

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 315 · function

```
TArray<FTypedElementHandle> UTypedElementSelectionSet::GetSelectedElementHandles(const TSubclassOf<UInterface> InBaseInterfaceType={}) const
```

Возвращает результат ElementList->GetElementHandles с аргументами InBaseInterfaceType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает ElementList->GetElementHandles(InBaseInterfaceType)
```

<a id="sym-1584079"></a>

## UTypedElementSelectionSet::GetSelectedElementHandles

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 324 · function

```
void UTypedElementSelectionSet::GetSelectedElementHandles(TArray<FTypedElementHandle,ArrayAllocator> & OutArray,const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

Передаёт управление ElementList->GetElementHandles с аргументами OutArray, InBaseInterfaceType. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает ElementList->GetElementHandles(OutArray, InBaseInterfaceType)
```

<a id="sym-1584080"></a>

## UTypedElementSelectionSet::ForEachSelectedElementHandle

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 333 · function

```
void UTypedElementSelectionSet::ForEachSelectedElementHandle(TFunctionRef<bool (const FTypedElementHandle &)> InCallback,const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

Передаёт управление ElementList->ForEachElementHandle с аргументами InCallback, InBaseInterfaceType. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает ElementList->ForEachElementHandle(InCallback, InBaseInterfaceType)
```

<a id="sym-1584081"></a>

## UTypedElementSelectionSet::ForEachSelectedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 343 · function

```
void UTypedElementSelectionSet::ForEachSelectedElement(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> InCallback) const
```

AST · строки 343–346

```
345 Вызывает ElementList->ForEachElement<BaseInterfaceType>(InCallback)
```

<a id="sym-1584082"></a>

## UTypedElementSelectionSet::GetTopSelectedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 352 · function

```
TTypedElement<BaseInterfaceType> UTypedElementSelectionSet::GetTopSelectedElement() const
```

AST · строки 352–355

```
354 Возвращает ElementList->GetTopElement<BaseInterfaceType>()
```

<a id="sym-1584083"></a>

## UTypedElementSelectionSet::GetTopSelectedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 362 · function

```
TTypedElement<BaseInterfaceType> UTypedElementSelectionSet::GetTopSelectedElement(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> Predicate) const
```

AST · строки 362–365

```
364 Возвращает ElementList->GetTopElement<BaseInterfaceType>(Predicate)
```

<a id="sym-1584084"></a>

## UTypedElementSelectionSet::GetBottomSelectedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 371 · function

```
TTypedElement<BaseInterfaceType> UTypedElementSelectionSet::GetBottomSelectedElement() const
```

AST · строки 371–374

```
373 Возвращает ElementList->GetBottomElement<BaseInterfaceType>()
```

<a id="sym-1584085"></a>

## UTypedElementSelectionSet::GetBottomSelectedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 381 · function

```
TTypedElement<BaseInterfaceType> UTypedElementSelectionSet::GetBottomSelectedElement(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> Predicate) const
```

AST · строки 381–384

```
383 Возвращает ElementList->GetBottomElement<BaseInterfaceType>(Predicate)
```

<a id="sym-1584086"></a>

## UTypedElementSelectionSet::HasSelectedObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 390 · function

```
bool UTypedElementSelectionSet::HasSelectedObjects(const UClass * InRequiredClass=nullptr) const
```

AST · строки 390–393

```
392 Возвращает TypedElementListObjectUtil::HasObjects(ElementList.ToSharedRef(), InRequiredClass)
```

<a id="sym-1584087"></a>

## UTypedElementSelectionSet::HasSelectedObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 399 · function

```
bool UTypedElementSelectionSet::HasSelectedObjects() const
```

AST · строки 399–402

```
401 Возвращает TypedElementListObjectUtil::HasObjects<RequiredClassType>(ElementList.ToSharedRef())
```

<a id="sym-1584088"></a>

## UTypedElementSelectionSet::CountSelectedObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 408 · function

```
int32 UTypedElementSelectionSet::CountSelectedObjects(const UClass * InRequiredClass=nullptr) const
```

AST · строки 408–411

```
410 Возвращает TypedElementListObjectUtil::CountObjects(ElementList.ToSharedRef(), InRequiredClass)
```

<a id="sym-1584089"></a>

## UTypedElementSelectionSet::CountSelectedObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 417 · function

```
int32 UTypedElementSelectionSet::CountSelectedObjects() const
```

AST · строки 417–420

```
419 Возвращает TypedElementListObjectUtil::CountObjects<RequiredClassType>(ElementList.ToSharedRef())
```

<a id="sym-1584090"></a>

## UTypedElementSelectionSet::GetSelectedObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 426 · function

```
TArray<UObject * > UTypedElementSelectionSet::GetSelectedObjects(const UClass * InRequiredClass=nullptr) const
```

AST · строки 426–429

```
428 Возвращает TypedElementListObjectUtil::GetObjects(ElementList.ToSharedRef(), InRequiredClass)
```

<a id="sym-1584091"></a>

## UTypedElementSelectionSet::GetSelectedObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 435 · function

```
TArray<RequiredClassType * > UTypedElementSelectionSet::GetSelectedObjects() const
```

AST · строки 435–438

```
437 Возвращает TypedElementListObjectUtil::GetObjects<RequiredClassType>(ElementList.ToSharedRef())
```

<a id="sym-1584092"></a>

## UTypedElementSelectionSet::ForEachSelectedObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 444 · function

```
void UTypedElementSelectionSet::ForEachSelectedObject(TFunctionRef<bool (UObject *)> InCallback,const UClass * InRequiredClass=nullptr) const
```

AST · строки 444–447

```
446 Вызывает TypedElementListObjectUtil::ForEachObject(ElementList.ToSharedRef(), InCallback, InRequiredClass)
```

<a id="sym-1584093"></a>

## UTypedElementSelectionSet::ForEachSelectedObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 454 · function

```
void UTypedElementSelectionSet::ForEachSelectedObject(TFunctionRef<bool (RequiredClassType *)> InCallback) const
```

AST · строки 454–457

```
456 Вызывает TypedElementListObjectUtil::ForEachObject<RequiredClassType>(ElementList.ToSharedRef(), InCallback)
```

<a id="sym-1584094"></a>

## UTypedElementSelectionSet::GetTopSelectedObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 463 · function

```
UObject * UTypedElementSelectionSet::GetTopSelectedObject(const UClass * InRequiredClass=nullptr) const
```

AST · строки 463–466

```
465 Возвращает TypedElementListObjectUtil::GetTopObject(ElementList.ToSharedRef(), InRequiredClass)
```

<a id="sym-1584095"></a>

## UTypedElementSelectionSet::GetTopSelectedObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 472 · function

```
RequiredClassType * UTypedElementSelectionSet::GetTopSelectedObject() const
```

AST · строки 472–475

```
474 Возвращает TypedElementListObjectUtil::GetTopObject<RequiredClassType>(ElementList.ToSharedRef())
```

<a id="sym-1584096"></a>

## UTypedElementSelectionSet::GetBottomSelectedObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 481 · function

```
UObject * UTypedElementSelectionSet::GetBottomSelectedObject(const UClass * InRequiredClass=nullptr) const
```

AST · строки 481–484

```
483 Возвращает TypedElementListObjectUtil::GetBottomObject(ElementList.ToSharedRef(), InRequiredClass)
```

<a id="sym-1584097"></a>

## UTypedElementSelectionSet::GetBottomSelectedObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 490 · function

```
RequiredClassType * UTypedElementSelectionSet::GetBottomSelectedObject() const
```

AST · строки 490–493

```
492 Возвращает TypedElementListObjectUtil::GetBottomObject<RequiredClassType>(ElementList.ToSharedRef())
```

<a id="sym-1584098"></a>

## UTypedElementSelectionSet::DECLARE_EVENT_OneParam

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 499 · prototype

```
UTypedElementSelectionSet::DECLARE_EVENT_OneParam(UTypedElementSelectionSet,FOnPreChange,const UTypedElementSelectionSet *)
```

Явное объявление · строки 499–499

```
Объявляет событие. Аргументы объявления — (UTypedElementSelectionSet,FOnPreChange,const UTypedElementSelectionSet *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1584099"></a>

## UTypedElementSelectionSet::OnPreChange

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 500 · function

```
FOnPreChange & UTypedElementSelectionSet::OnPreChange()
```

Границы Ctags · строки 500–503

```
502 Возвращает OnPreChangeDelegate
```

<a id="sym-1584100"></a>

## UTypedElementSelectionSet::DECLARE_EVENT_OneParam

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 509 · prototype

```
UTypedElementSelectionSet::DECLARE_EVENT_OneParam(UTypedElementSelectionSet,FOnChanged,const UTypedElementSelectionSet *)
```

Явное объявление · строки 509–509

```
Объявляет событие. Аргументы объявления — (UTypedElementSelectionSet,FOnChanged,const UTypedElementSelectionSet *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1584101"></a>

## UTypedElementSelectionSet::OnChanged

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 510 · function

```
FOnChanged & UTypedElementSelectionSet::OnChanged()
```

Границы Ctags · строки 510–513

```
512 Возвращает OnChangedDelegate
```

<a id="sym-1584102"></a>

## UTypedElementSelectionSet::NotifyPendingChanges

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 518 · function

```
void UTypedElementSelectionSet::NotifyPendingChanges()
```

Передаёт управление ElementList->NotifyPendingChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает ElementList->NotifyPendingChanges()
```

<a id="sym-1584103"></a>

## UTypedElementSelectionSet::GetScopedClearNewPendingChange

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 526 · function

```
FTypedElementList::FScopedClearNewPendingChange UTypedElementSelectionSet::GetScopedClearNewPendingChange()
```

Возвращает результат ElementList->GetScopedClearNewPendingChange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает ElementList->GetScopedClearNewPendingChange()
```

<a id="sym-1584104"></a>

## UTypedElementSelectionSet::Legacy_GetElementListSync

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 535 · function

```
FTypedElementList::FLegacySync & UTypedElementSelectionSet::Legacy_GetElementListSync()
```

Возвращает результат ElementList->Legacy_GetSync без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 535–538

```
537 Возвращает ElementList->Legacy_GetSync()
```

<a id="sym-1584105"></a>

## UTypedElementSelectionSet::Legacy_GetElementListSyncPtr

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 544 · function

```
FTypedElementList::FLegacySync * UTypedElementSelectionSet::Legacy_GetElementListSyncPtr()
```

Возвращает результат ElementList->Legacy_GetSyncPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ElementList->Legacy_GetSyncPtr()
```

<a id="sym-1584106"></a>

## UTypedElementSelectionSet::GetElementList

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 552 · function

```
FTypedElementListConstRef UTypedElementSelectionSet::GetElementList() const
```

Возвращает результат ElementList.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает ElementList.ToSharedRef()
```

<a id="sym-1584107"></a>

## UTypedElementSelectionSet::GetCurrentSelectionState

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 564 · prototype

```
FTypedElementSelectionSetState UTypedElementSelectionSet::GetCurrentSelectionState() const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583925)

Комментарий исходника

```
Serializes the current selection set. 
The calling code is responsible for storing any state information. The selection set can be returned to a prior state using RestoreSelectionState.

@returns the current state of the selection set.
```

<a id="sym-1584108"></a>

## UTypedElementSelectionSet::RestoreSelectionState

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 571 · prototype

```
void UTypedElementSelectionSet::RestoreSelectionState(const FTypedElementSelectionSetState & InSelectionState)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583927)

Комментарий исходника

```
Restores the selection set from the given state.
The calling code is responsible for managing any undo state.
```

<a id="sym-1584109"></a>

## UTypedElementSelectionSet::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 582 · prototype

```
bool UTypedElementSelectionSet::IsElementSelected(const FScriptTypedElementHandle & InElementHandle,const FTypedElementIsSelectedOptions InSelectionOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583933)

Комментарий исходника

```
Test to see whether the given element is currently considered selected.
```

<a id="sym-1584110"></a>

## UTypedElementSelectionSet::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 588 · prototype

```
bool UTypedElementSelectionSet::CanSelectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583934)

Комментарий исходника

```
Test to see whether the given element can be selected.
```

<a id="sym-1584111"></a>

## UTypedElementSelectionSet::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 594 · prototype

```
bool UTypedElementSelectionSet::CanDeselectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583935)

Комментарий исходника

```
Test to see whether the given element can be deselected.
```

<a id="sym-1584112"></a>

## UTypedElementSelectionSet::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 601 · prototype

```
bool UTypedElementSelectionSet::SelectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583936)

Комментарий исходника

```
Attempt to select the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584113"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 608 · prototype

```
bool UTypedElementSelectionSet::SelectElements(const TArray<FScriptTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583937)

Комментарий исходника

```
Attempt to select the given elements.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584114"></a>

## UTypedElementSelectionSet::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 615 · prototype

```
bool UTypedElementSelectionSet::DeselectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583938)

Комментарий исходника

```
Attempt to deselect the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584115"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 622 · prototype

```
bool UTypedElementSelectionSet::DeselectElements(const TArray<FScriptTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583939)

Комментарий исходника

```
Attempt to deselect the given elements.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584116"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 630 · prototype

```
bool UTypedElementSelectionSet::SetSelection(const TArray<FScriptTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583940)

Комментарий исходника

```
Attempt to make the selection the given elements.
@note Equivalent to calling ClearSelection then SelectElements, but happens in a single batch.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584117"></a>

## UTypedElementSelectionSet::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 636 · prototype

```
bool UTypedElementSelectionSet::AllowSelectionModifiers(const FScriptTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583941)

Комментарий исходника

```
Test to see whether selection modifiers (Ctrl or Shift) are allowed while selecting this element.
```

<a id="sym-1584118"></a>

## UTypedElementSelectionSet::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 642 · prototype

```
FScriptTypedElementHandle UTypedElementSelectionSet::GetSelectionElement(const FScriptTypedElementHandle & InElementHandle,const ETypedElementSelectionMethod InSelectionMethod) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583942)

Комментарий исходника

```
Given an element, return the element that should actually perform a selection operation.
```

<a id="sym-1584119"></a>

## UTypedElementSelectionSet::K2_GetSelectedElementHandles

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 649 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementSelectionSet::K2_GetSelectedElementHandles(const TSubclassOf<UInterface> InBaseInterfaceType={}) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583943)

Комментарий исходника

```
Get the handle of every selected element, optionally filtering to elements that implement the given interface.
```

<a id="sym-1584120"></a>

## UTypedElementSelectionSet::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 651 · prototype

```
UTypedElementSelectionSet::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPreChangeDynamic,const UTypedElementSelectionSet *,SelectionSet)
```

Явное объявление · строки 651–651

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreChangeDynamic,const UTypedElementSelectionSet *,SelectionSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1584121"></a>

## UTypedElementSelectionSet::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 657 · prototype

```
UTypedElementSelectionSet::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChangeDynamic,const UTypedElementSelectionSet *,SelectionSet)
```

Явное объявление · строки 657–657

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChangeDynamic,const UTypedElementSelectionSet *,SelectionSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1584122"></a>

## UTypedElementSelectionSet::ResolveSelectionSetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 667 · prototype

```
FTypedElementSelectionSetElement UTypedElementSelectionSet::ResolveSelectionSetElement(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583928)

Комментарий исходника

```
Attempt to resolve the selection interface and selection customization for the given element, if any.
```

<a id="sym-1584123"></a>

## UTypedElementSelectionSet::OnElementReplaced

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 672 · prototype

```
void UTypedElementSelectionSet::OnElementReplaced(TArrayView<const TTuple<FTypedElementHandle,FTypedElementHandle>> InReplacedElements)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583929)

Комментарий исходника

```
Update the selection from a replacement request.
```

<a id="sym-1584124"></a>

## UTypedElementSelectionSet::OnElementUpdated

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 677 · prototype

```
void UTypedElementSelectionSet::OnElementUpdated(TArrayView<const FTypedElementHandle> InUpdatedElements)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583930)

Комментарий исходника

```
Force a selection update if an element internal state changes.
```

<a id="sym-1584125"></a>

## UTypedElementSelectionSet::OnElementListPreChange

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 682 · prototype

```
void UTypedElementSelectionSet::OnElementListPreChange(const FTypedElementList & InElementList)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583931)

Комментарий исходника

```
Proxy the internal OnPreChange event from the underlying element list.
```

<a id="sym-1584126"></a>

## UTypedElementSelectionSet::OnElementListChanged

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementSelectionSet.h, строка 687 · prototype

```
void UTypedElementSelectionSet::OnElementListChanged(const FTypedElementList & InElementList)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583932)

Комментарий исходника

```
Proxy the internal OnChanged event from the underlying element list.
```

<a id="sym-1584127"></a>

## FTypedElementAssetDataReferencedOptions::SetOnlyTopLevelAsset

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 23 · function

```
FTypedElementAssetDataReferencedOptions & FTypedElementAssetDataReferencedOptions::SetOnlyTopLevelAsset(const bool InTopLevelAsset)
```

Границы Ctags · строки 23–23

```
23 Записывает в bOnlyTopLevelAsset значение InTopLevelAsset
23 Возвращает *this
```

<a id="sym-1584128"></a>

## FTypedElementAssetDataReferencedOptions::OnlyTopLevelAsset

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 24 · function

```
bool FTypedElementAssetDataReferencedOptions::OnlyTopLevelAsset() const
```

AST · строки 24–24

```
24 Возвращает bOnlyTopLevelAsset
```

<a id="sym-1584129"></a>

## ITypedElementAssetDataInterface::GetAllReferencedAssetDatas

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 48 · prototype

```
TArray<FAssetData> ITypedElementAssetDataInterface::GetAllReferencedAssetDatas(const FTypedElementHandle & InElementHandle,const FTypedElementAssetDataReferencedOptions & InOptions=FTypedElementAssetDataReferencedOptions ())
```

[Разбор связанной реализации](symbols-1584.md#sym-1583950)

Комментарий исходника

```
Returns any asset datas for content objects referenced by handle.
If the given handle itself has valid asset data, it should be returned as the last element of the array.

@returns An array of valid asset datas.
```

<a id="sym-1584130"></a>

## ITypedElementAssetDataInterface::GetAssetData

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 53 · prototype

```
FAssetData ITypedElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583951)

Комментарий исходника

```
Returns the asset data for the given handle, if it exists.
```

<a id="sym-1584131"></a>

## ITypedElementAssetDataInterface::GetAllReferencedAssetDatas

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 66 · prototype

```
TArray<FAssetData> ITypedElementAssetDataInterface::GetAllReferencedAssetDatas(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583952)

Комментарий исходника

```
Returns any asset datas for content objects referenced by handle.
If the given handle itself has valid asset data, it should be returned as the last element of the array.

@returns An array of valid asset datas.
```

<a id="sym-1584132"></a>

## ITypedElementAssetDataInterface::GetAssetData

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 72 · prototype

```
FAssetData ITypedElementAssetDataInterface::GetAssetData(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583953)

Комментарий исходника

```
Returns the asset data for the given handle, if it exists.
```

<a id="sym-1584133"></a>

## TTypedElement::GetAllReferencedAssetDatas

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 78 · function

```
TArray<FAssetData> TTypedElement::GetAllReferencedAssetDatas(const FTypedElementAssetDataReferencedOptions & InOptions=FTypedElementAssetDataReferencedOptions ()) const
```

Возвращает результат InterfacePtr->GetAllReferencedAssetDatas с аргументами *this, InOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает InterfacePtr->GetAllReferencedAssetDatas(*this, InOptions)
```

<a id="sym-1584134"></a>

## TTypedElement::GetAssetData

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementAssetDataInterface.h, строка 79 · function

```
FAssetData TTypedElement::GetAssetData() const
```

Возвращает результат InterfacePtr->GetAssetData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает InterfacePtr->GetAssetData(*this)
```

<a id="sym-1584135"></a>

## ITypedElementHierarchyInterface::GetParentElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 31 · function

```
FTypedElementHandle ITypedElementHierarchyInterface::GetParentElement(const FTypedElementHandle & InElementHandle,const bool bAllowCreate=true)
```

Возвращает результат FTypedElementHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FTypedElementHandle()
```

<a id="sym-1584136"></a>

## ITypedElementHierarchyInterface::GetChildElements

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 39 · function

```
void ITypedElementHierarchyInterface::GetChildElements(const FTypedElementHandle & InElementHandle,TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1584137"></a>

## ITypedElementHierarchyInterface::GetParentElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 50 · prototype

```
FScriptTypedElementHandle ITypedElementHierarchyInterface::GetParentElement(const FScriptTypedElementHandle & InElementHandle,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583954)

Комментарий исходника

```
Get the logical parent of this element, if any.
eg) A component might return its actor, or a static mesh instance might return its ISM component.
```

<a id="sym-1584138"></a>

## ITypedElementHierarchyInterface::GetChildElements

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 59 · prototype

```
void ITypedElementHierarchyInterface::GetChildElements(const FScriptTypedElementHandle & InElementHandle,TArray<FScriptTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583955)

Комментарий исходника

```
Get the logical children of this element, if any.
eg) An actor might return its component, or an ISM component might return its static mesh instances.

@note Appends to OutElementHandles.
```

<a id="sym-1584139"></a>

## ITypedElementHierarchyInterface::GetRegistry

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 66 · prototype

```
class:UTypedElementRegistry & ITypedElementHierarchyInterface::GetRegistry() const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583956)

Комментарий исходника

```
Return the registry used when creating new elements.
```

<a id="sym-1584140"></a>

## TTypedElement::GetParentElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 72 · function

```
FTypedElementHandle TTypedElement::GetParentElement(const bool bAllowCreate=true) const
```

Возвращает результат InterfacePtr->GetParentElement с аргументами *this, bAllowCreate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает InterfacePtr->GetParentElement(*this, bAllowCreate)
```

<a id="sym-1584141"></a>

## TTypedElement::GetChildElements

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementHierarchyInterface.h, строка 73 · function

```
void TTypedElement::GetChildElements(TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true) const
```

Возвращает результат InterfacePtr->GetChildElements с аргументами *this, OutElementHandles, bAllowCreate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает InterfacePtr->GetChildElements(*this, OutElementHandles, bAllowCreate)
```

<a id="sym-1584142"></a>

## ITypedElementObjectInterface::GetObject

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 32 · prototype

```
UObject * ITypedElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583957)

Комментарий исходника

```
Get the object instance that this handle represents, if any.
```

<a id="sym-1584143"></a>

## ITypedElementObjectInterface::GetObjectClass

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 37 · prototype

```
UClass * ITypedElementObjectInterface::GetObjectClass(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583958)

Комментарий исходника

```
Gets the object instance's class that the handle represents, if any.
```

<a id="sym-1584144"></a>

## ITypedElementObjectInterface::GetObjectAs

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 45 · function

```
CastTo * ITypedElementObjectInterface::GetObjectAs(const FTypedElementHandle & InElementHandle)
```

AST · строки 45–48

```
47 Возвращает Cast<CastTo>(GetObject(InElementHandle))
```

<a id="sym-1584145"></a>

## ITypedElementObjectInterface::GetObjectAs

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 57 · function

```
CastTo * ITypedElementObjectInterface::GetObjectAs(const FTypedElementHandle & InElementHandle,TSubclassOf<CastTo> TargetClass)
```

AST · строки 57–71

```
59 Если (!TargetClass)
61   Возвращает nullptr
64 Объявляет — UObject* ObjectPtr = GetObject(InElementHandle);
65 Если (ObjectPtr && ObjectPtr->IsA(TargetClass))
67   Возвращает (CastTo*)ObjectPtr
70 Возвращает nullptr
```

<a id="sym-1584146"></a>

## ITypedElementObjectInterface::GetObject

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 82 · prototype

```
UObject * ITypedElementObjectInterface::GetObject(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583959)

Комментарий исходника

```
Get the object instance that this handle represents, if any.
```

<a id="sym-1584147"></a>

## ITypedElementObjectInterface::GetObjectClass

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 88 · prototype

```
UClass * ITypedElementObjectInterface::GetObjectClass(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583960)

Комментарий исходника

```
Gets the object instance's class that the handle represents, if any.
```

<a id="sym-1584148"></a>

## TTypedElement::GetObject

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 94 · function

```
UObject * TTypedElement::GetObject() const
```

Возвращает результат InterfacePtr->GetObject с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает InterfacePtr->GetObject(*this)
```

<a id="sym-1584149"></a>

## TTypedElement::GetObjectClass

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 95 · function

```
UClass * TTypedElement::GetObjectClass() const
```

Возвращает результат InterfacePtr->GetObjectClass с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает InterfacePtr->GetObjectClass(*this)
```

<a id="sym-1584150"></a>

## TTypedElement::GetObjectAs

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 98 · function

```
CastTo * TTypedElement::GetObjectAs() const
```

AST · строки 98–98

```
98 Возвращает InterfacePtr->GetObjectAs<CastTo>(*this)
```

<a id="sym-1584151"></a>

## TTypedElement::GetObjectAs

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementObjectInterface.h, строка 101 · function

```
CastTo * TTypedElement::GetObjectAs(TSubclassOf<CastTo> TargetClass) const
```

AST · строки 101–101

```
101 Возвращает InterfacePtr->GetObjectAs<CastTo>(*this, TargetClass)
```

<a id="sym-1584152"></a>

## ITypedElementPrimitiveCustomDataInterface::SetCustomData

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.h, строка 26 · function

```
void ITypedElementPrimitiveCustomDataInterface::SetCustomData(const FTypedElementHandle & InElementHandle,TArrayView<const float> CustomDataFloats,bool bMarkRenderStateDirty=false)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1584153"></a>

## ITypedElementPrimitiveCustomDataInterface::SetCustomDataValue

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.h, строка 27 · function

```
void ITypedElementPrimitiveCustomDataInterface::SetCustomDataValue(const FTypedElementHandle & InElementHandle,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty=false)
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1584154"></a>

## ITypedElementPrimitiveCustomDataInterface::SetCustomData

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.h, строка 33 · prototype

```
void ITypedElementPrimitiveCustomDataInterface::SetCustomData(const FScriptTypedElementHandle & InElementHandle,const TArray<float> & CustomDataFloats,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583961)

Комментарий исходника

```
Sets all Primitive's CustomData values
```

<a id="sym-1584155"></a>

## ITypedElementPrimitiveCustomDataInterface::SetCustomDataValue

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.h, строка 37 · prototype

```
void ITypedElementPrimitiveCustomDataInterface::SetCustomDataValue(const FScriptTypedElementHandle & InElementHandle,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583962)

Комментарий исходника

```
Sets a single Primitive's CustomData value
```

<a id="sym-1584156"></a>

## TTypedElement::SetCustomData

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.h, строка 43 · function

```
void TTypedElement::SetCustomData(TArrayView<float> CustomDataFloats,bool bMarkRenderStateDirty=false) const
```

Возвращает результат InterfacePtr->SetCustomData с аргументами *this, CustomDataFloats, bMarkRenderStateDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает InterfacePtr->SetCustomData(*this, CustomDataFloats, bMarkRenderStateDirty)
```

<a id="sym-1584157"></a>

## TTypedElement::SetCustomDataValue

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.h, строка 44 · function

```
void TTypedElement::SetCustomDataValue(int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty=false)
```

Возвращает результат InterfacePtr->SetCustomDataValue с аргументами *this, CustomDataIndex, CustomDataValue, bMarkRenderStateDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает InterfacePtr->SetCustomDataValue(*this, CustomDataIndex, CustomDataValue, bMarkRenderStateDirty)
```

<a id="sym-1584158"></a>

## FTypedElementIsSelectedOptions::SetAllowIndirect

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 51 · function

```
FTypedElementIsSelectedOptions & FTypedElementIsSelectedOptions::SetAllowIndirect(const bool InAllowIndirect)
```

Границы Ctags · строки 51–51

```
51 Записывает в bAllowIndirect значение InAllowIndirect
51 Возвращает *this
```

<a id="sym-1584159"></a>

## FTypedElementIsSelectedOptions::AllowIndirect

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 52 · function

```
bool FTypedElementIsSelectedOptions::AllowIndirect() const
```

AST · строки 52–52

```
52 Возвращает bAllowIndirect
```

<a id="sym-1584160"></a>

## FTypedElementIsSelectedOptions::SetNameForTEDSIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 55 · function

```
FTypedElementIsSelectedOptions & FTypedElementIsSelectedOptions::SetNameForTEDSIntegration(const FName & InTEDSIntegrationSelectionSetName)
```

Границы Ctags · строки 55–55

```
55 Записывает в TEDSIntegrationSelectionSetName значение InTEDSIntegrationSelectionSetName
55 Возвращает *this
```

<a id="sym-1584161"></a>

## FTypedElementIsSelectedOptions::GetNameForTEDSIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 56 · function

```
FName FTypedElementIsSelectedOptions::GetNameForTEDSIntegration() const
```

AST · строки 56–56

```
56 Возвращает TEDSIntegrationSelectionSetName
```

<a id="sym-1584162"></a>

## FTypedElementSelectionOptions::SetAllowHidden

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 71 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetAllowHidden(const bool InAllowHidden)
```

Границы Ctags · строки 71–71

```
71 Записывает в bAllowHidden значение InAllowHidden
71 Возвращает *this
```

<a id="sym-1584163"></a>

## FTypedElementSelectionOptions::AllowHidden

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 72 · function

```
bool FTypedElementSelectionOptions::AllowHidden() const
```

AST · строки 72–72

```
72 Возвращает bAllowHidden
```

<a id="sym-1584164"></a>

## FTypedElementSelectionOptions::SetAllowGroups

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 74 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetAllowGroups(const bool InAllowGroups)
```

Границы Ctags · строки 74–74

```
74 Записывает в bAllowGroups значение InAllowGroups
74 Возвращает *this
```

<a id="sym-1584165"></a>

## FTypedElementSelectionOptions::AllowGroups

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 75 · function

```
bool FTypedElementSelectionOptions::AllowGroups() const
```

AST · строки 75–75

```
75 Возвращает bAllowGroups
```

<a id="sym-1584166"></a>

## FTypedElementSelectionOptions::SetAllowLegacyNotifications

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 77 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetAllowLegacyNotifications(const bool InAllowLegacyNotifications)
```

Границы Ctags · строки 77–77

```
77 Записывает в bAllowLegacyNotifications значение InAllowLegacyNotifications
77 Возвращает *this
```

<a id="sym-1584167"></a>

## FTypedElementSelectionOptions::AllowLegacyNotifications

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 78 · function

```
bool FTypedElementSelectionOptions::AllowLegacyNotifications() const
```

AST · строки 78–78

```
78 Возвращает bAllowLegacyNotifications
```

<a id="sym-1584168"></a>

## FTypedElementSelectionOptions::SetWarnIfLocked

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 80 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetWarnIfLocked(const bool InWarnIfLocked)
```

Границы Ctags · строки 80–80

```
80 Записывает в bWarnIfLocked значение InWarnIfLocked
80 Возвращает *this
```

<a id="sym-1584169"></a>

## FTypedElementSelectionOptions::WarnIfLocked

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 81 · function

```
bool FTypedElementSelectionOptions::WarnIfLocked() const
```

AST · строки 81–81

```
81 Возвращает bWarnIfLocked
```

<a id="sym-1584170"></a>

## FTypedElementSelectionOptions::SetAllowSubRootSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 83 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetAllowSubRootSelection(const bool InAllowSubRootSelectioin)
```

Границы Ctags · строки 83–83

```
83 Записывает в bAllowSubRootSelection значение InAllowSubRootSelectioin
83 Возвращает *this
```

<a id="sym-1584171"></a>

## FTypedElementSelectionOptions::AllowSubRootSelection

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 84 · function

```
bool FTypedElementSelectionOptions::AllowSubRootSelection() const
```

AST · строки 84–84

```
84 Возвращает bAllowSubRootSelection
```

<a id="sym-1584172"></a>

## FTypedElementSelectionOptions::SetChildElementInclusionMethod

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 86 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetChildElementInclusionMethod(const ETypedElementChildInclusionMethod InChildElementInclusionMethod)
```

Границы Ctags · строки 86–86

```
86 Записывает в ChildElementInclusionMethod значение InChildElementInclusionMethod
86 Возвращает *this
```

<a id="sym-1584173"></a>

## FTypedElementSelectionOptions::GetChildElementInclusionMethod

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 87 · function

```
ETypedElementChildInclusionMethod FTypedElementSelectionOptions::GetChildElementInclusionMethod() const
```

AST · строки 87–87

```
87 Возвращает ChildElementInclusionMethod
```

<a id="sym-1584174"></a>

## FTypedElementSelectionOptions::SetNameForTEDSIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 90 · function

```
FTypedElementSelectionOptions & FTypedElementSelectionOptions::SetNameForTEDSIntegration(const FName & InTEDSIntegrationSelectionSetName)
```

Границы Ctags · строки 90–90

```
90 Записывает в TEDSIntegrationSelectionSetName значение InTEDSIntegrationSelectionSetName
90 Возвращает *this
```

<a id="sym-1584175"></a>

## FTypedElementSelectionOptions::GetNameForTEDSIntegration

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 91 · function

```
FName FTypedElementSelectionOptions::GetNameForTEDSIntegration() const
```

AST · строки 91–91

```
91 Возвращает TEDSIntegrationSelectionSetName
```

<a id="sym-1584176"></a>

## ITypedElementTransactedElement::~ITypedElementTransactedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 117 · prototype

```
ITypedElementTransactedElement::~ITypedElementTransactedElement()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1584177"></a>

## ITypedElementTransactedElement::Clone

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 119 · function

```
TUniquePtr<ITypedElementTransactedElement> ITypedElementTransactedElement::Clone() const
```

AST · строки 119–124

```
121 Объявляет — TUniquePtr<ITypedElementTransactedElement> Cloned = CloneImpl();
122 Вызывает checkf(Cloned, TEXT("ITypedElementTransactedElement derived types must implement a valid Clone function!"))
123 Возвращает Cloned
```

<a id="sym-1584178"></a>

## ITypedElementTransactedElement::GetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 126 · function

```
FTypedElementHandle ITypedElementTransactedElement::GetElement() const
```

Возвращает результат GetElementImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает GetElementImpl()
```

<a id="sym-1584179"></a>

## ITypedElementTransactedElement::GetElementType

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 131 · function

```
FTypedHandleTypeId ITypedElementTransactedElement::GetElementType() const
```

AST · строки 131–134

```
133 Возвращает TypeId
```

<a id="sym-1584180"></a>

## ITypedElementTransactedElement::SetElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 136 · function

```
void ITypedElementTransactedElement::SetElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 136–140

```
138 Вызывает SetElementType(InElementHandle.GetId().GetTypeId())
139 Вызывает SetElementImpl(InElementHandle)
```

<a id="sym-1584181"></a>

## ITypedElementTransactedElement::SetElementType

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 142 · function

```
void ITypedElementTransactedElement::SetElementType(const FTypedHandleTypeId InTypeId)
```

Выполняет присваивание TypeId из InTypeId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в TypeId значение InTypeId
```

<a id="sym-1584182"></a>

## ITypedElementTransactedElement::Serialize

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 147 · function

```
void ITypedElementTransactedElement::Serialize(FArchive & InArchive)
```

AST · строки 147–151

```
149 Вызывает checkf(!InArchive.IsPersistent(), TEXT("ITypedElementTransactedElement can only be serialized by transient archives!"))
150 Вызывает SerializeImpl(InArchive)
```

<a id="sym-1584183"></a>

## ITypedElementTransactedElement::CloneImpl

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 154 · prototype

```
TUniquePtr<ITypedElementTransactedElement> ITypedElementTransactedElement::CloneImpl() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1584184"></a>

## ITypedElementTransactedElement::GetElementImpl

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 155 · prototype

```
FTypedElementHandle ITypedElementTransactedElement::GetElementImpl() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1584185"></a>

## ITypedElementTransactedElement::SetElementImpl

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 156 · prototype

```
void ITypedElementTransactedElement::SetElementImpl(const FTypedElementHandle & InElementHandle)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1584186"></a>

## ITypedElementTransactedElement::SerializeImpl

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 157 · prototype

```
void ITypedElementTransactedElement::SerializeImpl(FArchive & InArchive)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1584187"></a>

## ITypedElementSelectionInterface::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 177 · prototype

```
bool ITypedElementSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & SelectionSetPtr,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583963)

Комментарий исходника

```
Test to see whether the given element is currently considered selected.
```

<a id="sym-1584188"></a>

## ITypedElementSelectionInterface::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 182 · function

```
bool ITypedElementSelectionInterface::CanSelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–182

```
182 Возвращает true
```

<a id="sym-1584189"></a>

## ITypedElementSelectionInterface::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 187 · function

```
bool ITypedElementSelectionInterface::CanDeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–187

```
187 Возвращает true
```

<a id="sym-1584190"></a>

## ITypedElementSelectionInterface::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 193 · prototype

```
bool ITypedElementSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583964)

Комментарий исходника

```
Attempt to select the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584191"></a>

## ITypedElementSelectionInterface::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 199 · prototype

```
bool ITypedElementSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583965)

Комментарий исходника

```
Attempt to deselect the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584192"></a>

## ITypedElementSelectionInterface::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 204 · function

```
bool ITypedElementSelectionInterface::AllowSelectionModifiers(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & InSelectionSet)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 204–204

```
204 Возвращает true
```

<a id="sym-1584193"></a>

## ITypedElementSelectionInterface::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 209 · function

```
FTypedElementHandle ITypedElementSelectionInterface::GetSelectionElement(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & InCurrentSelection,const ETypedElementSelectionMethod InSelectionMethod)
```

AST · строки 209–209

```
209 Возвращает InElementHandle
```

<a id="sym-1584194"></a>

## ITypedElementSelectionInterface::ShouldPreventTransactions

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 214 · function

```
bool ITypedElementSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-1584195"></a>

## ITypedElementSelectionInterface::CreateTransactedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 219 · function

```
TUniquePtr<ITypedElementTransactedElement> ITypedElementSelectionInterface::CreateTransactedElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 219–227

```
221 Объявляет — TUniquePtr<ITypedElementTransactedElement> TransactedElement = CreateTransactedElementImpl();
222 Если (TransactedElement)
224   Вызывает TransactedElement->SetElement(InElementHandle)
226 Возвращает TransactedElement
```

<a id="sym-1584196"></a>

## ITypedElementSelectionInterface::CreateTransactedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 232 · function

```
TUniquePtr<ITypedElementTransactedElement> ITypedElementSelectionInterface::CreateTransactedElement(const FTypedHandleTypeId InTypeId)
```

AST · строки 232–240

```
234 Объявляет — TUniquePtr<ITypedElementTransactedElement> TransactedElement = CreateTransactedElementImpl();
235 Если (TransactedElement)
237   Вызывает TransactedElement->SetElementType(InTypeId)
239 Возвращает TransactedElement
```

<a id="sym-1584197"></a>

## ITypedElementSelectionInterface::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 251 · prototype

```
bool ITypedElementSelectionInterface::IsElementSelected(const FScriptTypedElementHandle & InElementHandle,const FScriptTypedElementListProxy InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583966)

Комментарий исходника

```
Test to see whether the given element is currently considered selected.
```

<a id="sym-1584198"></a>

## ITypedElementSelectionInterface::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 257 · prototype

```
bool ITypedElementSelectionInterface::CanSelectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583967)

Комментарий исходника

```
Test to see whether the given element can be selected.
```

<a id="sym-1584199"></a>

## ITypedElementSelectionInterface::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 263 · prototype

```
bool ITypedElementSelectionInterface::CanDeselectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583968)

Комментарий исходника

```
Test to see whether the given element can be deselected.
```

<a id="sym-1584200"></a>

## ITypedElementSelectionInterface::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 270 · prototype

```
bool ITypedElementSelectionInterface::SelectElement(const FScriptTypedElementHandle & InElementHandle,FScriptTypedElementListProxy InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583969)

Комментарий исходника

```
Attempt to select the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584201"></a>

## ITypedElementSelectionInterface::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 277 · prototype

```
bool ITypedElementSelectionInterface::DeselectElement(const FScriptTypedElementHandle & InElementHandle,FScriptTypedElementListProxy InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583970)

Комментарий исходника

```
Attempt to deselect the given element.
@return True if the selection was changed, false otherwise.
```

<a id="sym-1584202"></a>

## ITypedElementSelectionInterface::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 283 · prototype

```
bool ITypedElementSelectionInterface::AllowSelectionModifiers(const FScriptTypedElementHandle & InElementHandle,const FScriptTypedElementListProxy InSelectionSet)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583971)

Комментарий исходника

```
Test to see whether selection modifiers (Ctrl or Shift) are allowed while selecting this element.
```

<a id="sym-1584203"></a>

## ITypedElementSelectionInterface::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 289 · prototype

```
FScriptTypedElementHandle ITypedElementSelectionInterface::GetSelectionElement(const FScriptTypedElementHandle & InElementHandle,const FScriptTypedElementListProxy InCurrentSelection,const ETypedElementSelectionMethod InSelectionMethod)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583972)

Комментарий исходника

```
Given an element, return the element that should actually perform a selection operation.
```

<a id="sym-1584204"></a>

## ITypedElementSelectionInterface::CreateTransactedElementImpl

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 296 · function

```
TUniquePtr<ITypedElementTransactedElement> ITypedElementSelectionInterface::CreateTransactedElementImpl()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 296–296

```
296 Возвращает nullptr
```

<a id="sym-1584205"></a>

## TTypedElement::IsElementSelected

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 302 · function

```
bool TTypedElement::IsElementSelected(FTypedElementListConstRef InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions) const
```

Возвращает результат InterfacePtr->IsElementSelected с аргументами *this, InSelectionSet, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает InterfacePtr->IsElementSelected(*this, InSelectionSet, InSelectionOptions)
```

<a id="sym-1584206"></a>

## TTypedElement::CanSelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 303 · function

```
bool TTypedElement::CanSelectElement(const FTypedElementSelectionOptions & InSelectionOptions) const
```

Возвращает результат InterfacePtr->CanSelectElement с аргументами *this, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает InterfacePtr->CanSelectElement(*this, InSelectionOptions)
```

<a id="sym-1584207"></a>

## TTypedElement::CanDeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 304 · function

```
bool TTypedElement::CanDeselectElement(const FTypedElementSelectionOptions & InSelectionOptions) const
```

Возвращает результат InterfacePtr->CanDeselectElement с аргументами *this, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает InterfacePtr->CanDeselectElement(*this, InSelectionOptions)
```

<a id="sym-1584208"></a>

## TTypedElement::SelectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 305 · function

```
bool TTypedElement::SelectElement(FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions) const
```

Возвращает результат InterfacePtr->SelectElement с аргументами *this, InSelectionSet, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает InterfacePtr->SelectElement(*this, InSelectionSet, InSelectionOptions)
```

<a id="sym-1584209"></a>

## TTypedElement::DeselectElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 306 · function

```
bool TTypedElement::DeselectElement(FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions) const
```

Возвращает результат InterfacePtr->DeselectElement с аргументами *this, InSelectionSet, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает InterfacePtr->DeselectElement(*this, InSelectionSet, InSelectionOptions)
```

<a id="sym-1584210"></a>

## TTypedElement::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 307 · function

```
bool TTypedElement::AllowSelectionModifiers(FTypedElementListConstRef InSelectionSet) const
```

Возвращает результат InterfacePtr->AllowSelectionModifiers с аргументами *this, InSelectionSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает InterfacePtr->AllowSelectionModifiers(*this, InSelectionSet)
```

<a id="sym-1584211"></a>

## TTypedElement::GetSelectionElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 308 · function

```
FTypedElementHandle TTypedElement::GetSelectionElement(FTypedElementListConstRef InCurrentSelection,const ETypedElementSelectionMethod InSelectionMethod) const
```

Возвращает результат InterfacePtr->GetSelectionElement с аргументами *this, InCurrentSelection, InSelectionMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает InterfacePtr->GetSelectionElement(*this, InCurrentSelection, InSelectionMethod)
```

<a id="sym-1584212"></a>

## TTypedElement::ShouldPreventTransactions

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 309 · function

```
bool TTypedElement::ShouldPreventTransactions() const
```

Возвращает результат InterfacePtr->ShouldPreventTransactions с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает InterfacePtr->ShouldPreventTransactions(*this)
```

<a id="sym-1584213"></a>

## TTypedElement::CreateTransactedElement

Source/Runtime/TypedElementRuntime/Public/Elements/Interfaces/TypedElementSelectionInterface.h, строка 310 · function

```
TUniquePtr<ITypedElementTransactedElement> TTypedElement::CreateTransactedElement() const
```

Возвращает результат InterfacePtr->CreateTransactedElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает InterfacePtr->CreateTransactedElement(*this)
```

<a id="sym-1584214"></a>

## uejpeg_set_alloc

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 139 · prototype

```
void uejpeg_set_alloc(const uejpeg_alloc_t * alloc)
```

Комментарий исходника

```
Set custom allocators.  If not set, malloc/free/realloc will be used.
```

<a id="sym-1584215"></a>

## uejpeg_set_compression

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 141 · prototype

```
void uejpeg_set_compression(const uejpeg_compression_t * compression)
```

Комментарий исходника

```
Set custom compression methods.  If not set, oodle compression methods will be used.
```

<a id="sym-1584216"></a>

## uejpeg_encode_jpeg_mem

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 240 · prototype

```
int uejpeg_encode_jpeg_mem(const unsigned char * jpeg_data,int jpeg_data_size,unsigned char ** out_uejpeg_data,int * out_uejpeg_size,int flags)
```

Комментарий исходника

```
Encode a JPEG file to uejpeg format.
This second function operates totally in memory.
```

<a id="sym-1584217"></a>

## uejpeg_encode_jpeg_mem_threaded_start

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 247 · prototype

```
uejpeg_encode_context_t uejpeg_encode_jpeg_mem_threaded_start(const unsigned char * data,int size,int flags)
```

Комментарий исходника

```
Threaded API
In this API you first call start, and it does some synchronous work and gives you a state context to pass to the run function.
Then inside threads, you call the run function with job_idx == 0 .. context.jobs_to_run
Then you wait for all the threads to finish processing all the jobs.
Then you call finish to get the output data.
```

<a id="sym-1584218"></a>

## uejpeg_encode_jpeg_thread_run

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 248 · prototype

```
int uejpeg_encode_jpeg_thread_run(uejpeg_encode_context_t * context,int job_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584219"></a>

## uejpeg_encode_jpeg_mem_threaded_finish

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 249 · prototype

```
int uejpeg_encode_jpeg_mem_threaded_finish(uejpeg_encode_context_t * context,unsigned char ** out_data,int * out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584220"></a>

## uejpeg_encode_to_mem

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 252 · prototype

```
int uejpeg_encode_to_mem(unsigned char ** out_data,int * out_size,int width,int height,int channels,const unsigned char * rgba,int quality,int flags)
```

Комментарий исходника

```
Encode a raw image to a uejpeg file.
```

<a id="sym-1584221"></a>

## uejpeg_encode_image_mem_threaded_start

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 254 · prototype

```
uejpeg_encode_image_context_t uejpeg_encode_image_mem_threaded_start(int width,int height,int comp,const unsigned char * in_data,int quality,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584222"></a>

## uejpeg_encode_image_threaded_start

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 255 · prototype

```
uejpeg_encode_image_context_t uejpeg_encode_image_threaded_start(const uejpeg_io_callbacks_t * io,void * io_user,int width,int height,int comp,const unsigned char * in_data,int quality,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584223"></a>

## uejpeg_encode_image_thread_run

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 256 · prototype

```
int uejpeg_encode_image_thread_run(uejpeg_encode_image_context_t * ctx,int job_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584224"></a>

## uejpeg_encode_image_threaded_finish

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 257 · prototype

```
int uejpeg_encode_image_threaded_finish(uejpeg_encode_image_context_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584225"></a>

## uejpeg_encode_image_mem_threaded_finish

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 258 · prototype

```
int uejpeg_encode_image_mem_threaded_finish(uejpeg_encode_image_context_t * ctx,unsigned char ** out_data,int * out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584226"></a>

## uejpeg_decode_mem

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 262 · prototype

```
unsigned char * uejpeg_decode_mem(const unsigned char * data,int size,int * width,int * height,int * channels,int flags)
```

Комментарий исходника

```
Decode a UEJPEG file to a raw image.
Interface is like stbi_load_from_file, stbi_load_from_memory, stbi_load, etc.
```

<a id="sym-1584227"></a>

## uejpeg_decode

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 263 · prototype

```
unsigned char * uejpeg_decode(const uejpeg_io_callbacks_t * io,void * io_user,int * out_width,int * out_height,int * out_comp,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584228"></a>

## uejpeg_decode_mem_threaded_start

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 271 · prototype

```
uejpeg_decode_context_t uejpeg_decode_mem_threaded_start(const unsigned char * data,int size,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584229"></a>

## uejpeg_decode_threaded_start

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 272 · prototype

```
uejpeg_decode_context_t uejpeg_decode_threaded_start(const uejpeg_io_callbacks_t * io,void * io_user,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584230"></a>

## uejpeg_decode_thread_run

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 273 · prototype

```
int uejpeg_decode_thread_run(uejpeg_decode_context_t * context,int job_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584231"></a>

## uejpeg_decode_threaded_finish

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 274 · prototype

```
unsigned char * uejpeg_decode_threaded_finish(uejpeg_decode_context_t * context,int * out_width,int * out_height,int * out_comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584232"></a>

## uejpeg_decode_to_jpeg

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 277 · prototype

```
int uejpeg_decode_to_jpeg(const uejpeg_io_callbacks_t * in_io,void * in_io_user,const uejpeg_io_callbacks_t * out_io,void * out_io_user,int flags)
```

Комментарий исходника

```
Decode a UEJPEG file to a JPEG file.
```

<a id="sym-1584233"></a>

## uejpeg_decode_mem_to_jpeg

Source/Runtime/UEJpegComp/Source/uejpeg.h, строка 278 · prototype

```
int uejpeg_decode_mem_to_jpeg(const unsigned char * data,int size,unsigned char ** out_data,int * out_size,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584234"></a>

## LaunchWindowsStartup

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 23 · prototype

```
int32 LaunchWindowsStartup(HINSTANCE hInInstance,HINSTANCE hPrevInstance,char *,int32 nCmdShow,const TCHAR * CmdLine)
```

Комментарий исходника

```
From Launch
```

<a id="sym-1584235"></a>

## LaunchWindowsShutdown

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 24 · prototype

```
void LaunchWindowsShutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-1585.md#sym-1584245)

<a id="sym-1584236"></a>

## EngineTick

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 25 · prototype

```
void EngineTick()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 127](symbols-1585.md#sym-1584243)

<a id="sym-1584237"></a>

## EngineExit

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 26 · prototype

```
void EngineExit()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 152](symbols-1585.md#sym-1584245)

<a id="sym-1584238"></a>

## WindowsApplication_WndProc

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 29 · prototype

```
LRESULT WindowsApplication_WndProc(HWND hWnd,UINT message,WPARAM wParam,LPARAM lParam)
```

Комментарий исходника

```
From ApplicationCore
```

<a id="sym-1584239"></a>

## UE::UELibrary::Private::CheckInitPreconditions

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 47 · function

```
EError UE::UELibrary::Private::CheckInitPreconditions(HINSTANCE hInst,HWND MainWnd)
```

AST · строки 47–62

```
50 Если (!hInst || !MainWnd)
52   Возвращает EError::BadArguments
56 Если (LibraryIsInitialized)
58   Возвращает EError::LibraryAlreadyInitialized
61 Возвращает EError::NoError
```

<a id="sym-1584240"></a>

## UE::UELibrary::Private::InitImpl

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 64 · function

```
void UE::UELibrary::Private::InitImpl(HINSTANCE hInst,HWND MainWnd,const TCHAR * CmdLine)
```

AST · строки 64–90

```
66 Объявляет — bool bHasGame = FParse::Param(CmdLine, TEXT("Game"));
67 Объявляет — bool bHasWindowed = FParse::Param(CmdLine, TEXT("Windowed"));
69 Объявляет — FString PatchedCmdLine;
70 Если (!bHasGame || !bHasWindowed)
72   Записывает в PatchedCmdLine значение CmdLine
73   Если (!bHasGame)
75     Обновляет PatchedCmdLine операцией += с TEXT(" -game")
77   Если (!bHasWindowed)
79     Обновляет PatchedCmdLine операцией += с TEXT(" -windowed")
81   Записывает в CmdLine значение *PatchedCmdLine
84 Записывает в *(HWND*)&GUELibraryOverrideSettings.WindowHandle значение MainWnd
85 Записывает в GUELibraryOverrideSettings.bIsEmbedded значение true
87 Вызывает LaunchWindowsStartup(hInst, nullptr, nullptr, 0, CmdLine)
89 Записывает в LibraryIsInitialized значение true
```

<a id="sym-1584241"></a>

## UELibrary_InitA

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 95 · function

```
int UELibrary_InitA(HINSTANCE hInst,HWND MainWnd,const char * CmdLine)
```

AST · строки 95–105

```
97 Объявляет — UE::UELibrary::Private::EError Result = UE::UELibrary::Private::CheckInitPreconditions(hInst, MainWnd);
98 Если (Result == UE::UELibrary::Private::EError::NoError)
100   Объявляет — FString ConvertedCmdLine = UTF8_TO_TCHAR(CmdLine);
101   Вызывает UE::UELibrary::Private::InitImpl(hInst, MainWnd, *ConvertedCmdLine)
104 Возвращает (int)Result
```

<a id="sym-1584242"></a>

## UELibrary_InitW

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 107 · function

```
int UELibrary_InitW(HINSTANCE hInst,HWND MainWnd,const wchar_t * CmdLine)
```

AST · строки 107–117

```
109 Объявляет — UE::UELibrary::Private::EError Result = UE::UELibrary::Private::CheckInitPreconditions(hInst, MainWnd);
110 Если (Result == UE::UELibrary::Private::EError::NoError)
112   Объявляет — FString ConvertedCmdLine = StringCast<TCHAR>(CmdLine).Get();
113   Вызывает UE::UELibrary::Private::InitImpl(hInst, MainWnd, *ConvertedCmdLine)
116 Возвращает (int)Result
```

<a id="sym-1584243"></a>

## UELibrary_Tick

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 119 · function

```
int UELibrary_Tick()
```

AST · строки 119–129

```
122 Если (!UE::UELibrary::Private::LibraryIsInitialized)
124   Возвращает (int)UE::UELibrary::Private::EError::LibraryNotInitialized
127 Вызывает EngineTick()
128 Возвращает 0
```

<a id="sym-1584244"></a>

## UELibrary_WndProc

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 131 · function

```
LRESULT UELibrary_WndProc(HWND hWnd,UINT message,WPARAM wParam,LPARAM lParam)
```

AST · строки 131–142

```
134 Если (!UE::UELibrary::Private::LibraryIsInitialized)
136   Возвращает DefWindowProc(hWnd, message, wParam, lParam)
138 Иначе
140   Возвращает WindowsApplication_WndProc(hWnd, message, wParam, lParam)
```

<a id="sym-1584245"></a>

## UELibrary_Shutdown

Source/Runtime/UELibrary/Private/UELibrary.cpp, строка 144 · function

```
int UELibrary_Shutdown()
```

AST · строки 144–157

```
147 Если (!UE::UELibrary::Private::LibraryIsInitialized)
149   Возвращает (int)UE::UELibrary::Private::EError::LibraryNotInitialized
152 Вызывает EngineExit()
153 Вызывает LaunchWindowsShutdown()
154 Записывает в UE::UELibrary::Private::LibraryIsInitialized значение false
155 Вызывает UE::Trace::Shutdown()
156 Возвращает 0
```

<a id="sym-1584246"></a>

## UELibrary_InitA

Source/Runtime/UELibrary/Public/UELibraryAPI.h, строка 37 · prototype

```
UELIBRARYAPI int UELibrary_InitA(HINSTANCE hInst,HWND hWnd,const char * CmdLine)
```

Комментарий исходника

```
Initializes UE as a library.

@param  hInst    The instance of the outer application which wants to embed UE.
@param  hWnd     The window of the outer application into which UE is to be embedded.
@param  CmdLine  The command line to pass to UE - should contain a .uproject file and map to load at minimum.

@return  Zero if creation was successful, non-zero if an error occurred.

@note  UE can currently only be embedded in a single window.
@note  There is an A and W overload for different character widths of the command line argument. Typical usage
       should be to use the UELibrary_Init function which maps to the appropriate overload for the outer
       application's Unicode setting.
```

<a id="sym-1584247"></a>

## UELibrary_InitW

Source/Runtime/UELibrary/Public/UELibraryAPI.h, строка 38 · prototype

```
UELIBRARYAPI int UELibrary_InitW(HINSTANCE hInst,HWND hWnd,const wchar_t * CmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584248"></a>

## UELibrary_Tick

Source/Runtime/UELibrary/Public/UELibraryAPI.h, строка 52 · prototype

```
UELIBRARYAPI int UELibrary_Tick()
```

Комментарий исходника

```
Ticks the UE library.  This should be called frequently by the outer application.

@return  Zero if ticking was successful, non-zero if an error occurred.
```

<a id="sym-1584249"></a>

## UELibrary_WndProc

Source/Runtime/UELibrary/Public/UELibraryAPI.h, строка 65 · prototype

```
UELIBRARYAPI LRESULT UELibrary_WndProc(HWND hWnd,UINT message,WPARAM wParam,LPARAM lParam)
```

Комментарий исходника

```
Passes windows messages from the outer application to the UE library.

@param  hWnd     As per WndProc.
@param  message  As per WndProc.
@param  wParam   As per WndProc.
@param  lParam   As per WndProc.

@return  As per WndProc.
```

<a id="sym-1584250"></a>

## UELibrary_Shutdown

Source/Runtime/UELibrary/Public/UELibraryAPI.h, строка 75 · prototype

```
UELIBRARYAPI int UELibrary_Shutdown()
```

Комментарий исходника

```
Shuts down the UE library.

@return  Zero if shutdown was successful, non-zero if an error occurred.

@note  UE cannot be started up again once shut down.
```

<a id="sym-1584251"></a>

## uewav_encode16

Source/Runtime/UEWavComp/Source/uewav.h, строка 16 · prototype

```
void uewav_encode16(short * samples,short * scratch_buffer,long long num_samples,long long num_channels)
```

Комментарий исходника

```
Encodes/decodes 16-bit samples. samples is the input/output buffer, scratch_buffer is a temporary buffer.
operates in place. samples is both input and output.
scratch_buffer should be the same size as samples.
num_samples is the number of samples in the buffer
num_channels is the number of channels in the buffer.
```

<a id="sym-1584252"></a>

## uewav_decode16

Source/Runtime/UEWavComp/Source/uewav.h, строка 17 · prototype

```
void uewav_decode16(short * samples,short * scratch_buffer,long long num_samples,long long num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1584253"></a>

## UMovieScene2DTransformPropertySystem::UMovieScene2DTransformPropertySystem

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformPropertySystem.cpp, строка 15 · function

```
UMovieScene2DTransformPropertySystem::UMovieScene2DTransformPropertySystem(const FObjectInitializer & ObjInit)
```

AST · строки 15–25

```
16 Инициализирует — : Super(ObjInit)
18 Вызывает BindToProperty(UE::MovieScene::FMovieSceneUMGComponentTypes::Get()->WidgetTransform)
20 Если (HasAnyFlags(RF_ClassDefaultObject))
22   Вызывает DefineImplicitPrerequisite(UMovieScenePiecewiseDoubleBlenderSystem::StaticClass(), GetClass())
23   Вызывает DefineImplicitPrerequisite(UFloatChannelEvaluatorSystem::StaticClass(), GetClass())
```

<a id="sym-1584254"></a>

## UMovieScene2DTransformPropertySystem::OnRun

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformPropertySystem.cpp, строка 27 · function

```
void UMovieScene2DTransformPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

Передаёт управление Super::OnRun с аргументами InPrerequisites, Subsequents. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Super::OnRun(InPrerequisites, Subsequents)
```

<a id="sym-1584255"></a>

## F2DTransformSectionEditorData::F2DTransformSectionEditorData

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 27 · function

```
F2DTransformSectionEditorData::F2DTransformSectionEditorData(EMovieScene2DTransformChannel Mask)
```

AST · строки 27–85

```
29 Объявляет — FText TranslationGroup = NSLOCTEXT("MovieScene2DTransformSection", "Translation", "Translation");
30 Объявляет — FText RotationGroup = NSLOCTEXT("MovieScene2DTransformSection", "Rotation", "Rotation");
31 Объявляет — FText ScaleGroup = NSLOCTEXT("MovieScene2DTransformSection", "Scale", "Scale");
32 Объявляет — FText ShearGroup = NSLOCTEXT("MovieScene2DTransformSection", "Shear", "Shear");
34 Вызывает MetaData[0].SetIdentifiers("Translation.X", FCommonChannelData::ChannelX, TranslationGroup)
35 Записывает в MetaData[0].SubPropertyPath значение MetaData[0].Name
36 Записывает в MetaData[0].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::TranslationX)
37 Записывает в MetaData[0].SortOrder значение 0
38 Записывает в MetaData[0].bCanCollapseToTrack значение false
40 Вызывает MetaData[1].SetIdentifiers("Translation.Y", FCommonChannelData::ChannelY, TranslationGroup)
41 Записывает в MetaData[1].SubPropertyPath значение MetaData[1].Name
42 Записывает в MetaData[1].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::TranslationY)
43 Записывает в MetaData[1].SortOrder значение 1
44 Записывает в MetaData[1].bCanCollapseToTrack значение false
46 Вызывает MetaData[2].SetIdentifiers("Angle", NSLOCTEXT("MovieScene2DTransformSection", "AngleText", "Angle"), RotationGroup)
47 Записывает в MetaData[2].SubPropertyPath значение MetaData[2].Name
48 Записывает в MetaData[2].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::Rotation)
49 Записывает в MetaData[2].SortOrder значение 2
50 Записывает в MetaData[2].bCanCollapseToTrack значение false
52 Вызывает MetaData[3].SetIdentifiers("Scale.X", FCommonChannelData::ChannelX, ScaleGroup)
53 Записывает в MetaData[3].SubPropertyPath значение MetaData[3].Name
54 Записывает в MetaData[3].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::ScaleX)
55 Записывает в MetaData[3].SortOrder значение 3
56 Записывает в MetaData[3].bCanCollapseToTrack значение false
57 Записывает в MetaData[3].bCanPreserveRatio значение true
59 Вызывает MetaData[4].SetIdentifiers("Scale.Y", FCommonChannelData::ChannelY, ScaleGroup)
60 Записывает в MetaData[4].SubPropertyPath значение MetaData[4].Name
61 Записывает в MetaData[4].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::ScaleY)
62 Записывает в MetaData[4].SortOrder значение 4
63 Записывает в MetaData[4].bCanCollapseToTrack значение false
64 Записывает в MetaData[4].bCanPreserveRatio значение true
66 Вызывает MetaData[5].SetIdentifiers("Shear.X", FCommonChannelData::ChannelX, ShearGroup)
67 Записывает в MetaData[5].SubPropertyPath значение MetaData[5].Name
68 Записывает в MetaData[5].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::ShearX)
69 Записывает в MetaData[5].SortOrder значение 5
70 Записывает в MetaData[5].bCanCollapseToTrack значение false
72 Вызывает MetaData[6].SetIdentifiers("Shear.Y", FCommonChannelData::ChannelY, ShearGroup)
73 Записывает в MetaData[6].SubPropertyPath значение MetaData[6].Name
74 Записывает в MetaData[6].bEnabled значение EnumHasAllFlags(Mask, EMovieScene2DTransformChannel::ShearY)
75 Записывает в MetaData[6].SortOrder значение 6
76 Записывает в MetaData[6].bCanCollapseToTrack значение false
78 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractTranslationX
79 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractTranslationY
80 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractRotation
81 Записывает в ExternalValues[3].OnGetExternalValue значение ExtractScaleX
82 Записывает в ExternalValues[4].OnGetExternalValue значение ExtractScaleY
83 Записывает в ExternalValues[5].OnGetExternalValue значение ExtractShearX
84 Записывает в ExternalValues[6].OnGetExternalValue значение ExtractShearY
```

<a id="sym-1584256"></a>

## F2DTransformSectionEditorData::ExtractTranslationX

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 87 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractTranslationX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 87–90

```
89 Возвращает Bindings ? static_cast<float>(Bindings->GetCurrentValue<FWidgetTransform>(InObject).Translation.X) : TOptional<float>()
```

<a id="sym-1584257"></a>

## F2DTransformSectionEditorData::ExtractTranslationY

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 91 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractTranslationY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 91–94

```
93 Возвращает Bindings ? static_cast<float>(Bindings->GetCurrentValue<FWidgetTransform>(InObject).Translation.Y) : TOptional<float>()
```

<a id="sym-1584258"></a>

## F2DTransformSectionEditorData::ExtractRotation

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 96 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractRotation(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 96–99

```
98 Возвращает Bindings ? Bindings->GetCurrentValue<FWidgetTransform>(InObject).Angle : TOptional<float>()
```

<a id="sym-1584259"></a>

## F2DTransformSectionEditorData::ExtractScaleX

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 101 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractScaleX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 101–104

```
103 Возвращает Bindings ? static_cast<float>(Bindings->GetCurrentValue<FWidgetTransform>(InObject).Scale.X) : TOptional<float>()
```

<a id="sym-1584260"></a>

## F2DTransformSectionEditorData::ExtractScaleY

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 105 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractScaleY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 105–108

```
107 Возвращает Bindings ? static_cast<float>(Bindings->GetCurrentValue<FWidgetTransform>(InObject).Scale.Y) : TOptional<float>()
```

<a id="sym-1584261"></a>

## F2DTransformSectionEditorData::ExtractShearX

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 110 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractShearX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 110–113

```
112 Возвращает Bindings ? static_cast<float>(Bindings->GetCurrentValue<FWidgetTransform>(InObject).Shear.X) : TOptional<float>()
```

<a id="sym-1584262"></a>

## F2DTransformSectionEditorData::ExtractShearY

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 114 · function

```
TOptional<float> F2DTransformSectionEditorData::ExtractShearY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 114–117

```
116 Возвращает Bindings ? static_cast<float>(Bindings->GetCurrentValue<FWidgetTransform>(InObject).Shear.Y) : TOptional<float>()
```

<a id="sym-1584263"></a>

## UMovieScene2DTransformSection::UMovieScene2DTransformSection

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 125 · function

```
UMovieScene2DTransformSection::UMovieScene2DTransformSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 125–139

```
126 Инициализирует — : Super(ObjectInitializer)
128 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
135 Записывает в TransformMask значение EMovieScene2DTransformChannel::AllTransform
137 Записывает в BlendType значение EMovieSceneBlendType::Absolute
138 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-1584264"></a>

## UMovieScene2DTransformSection::GetMask

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 141 · function

```
FMovieScene2DTransformMask UMovieScene2DTransformSection::GetMask() const
```

AST · строки 141–144

```
143 Возвращает TransformMask
```

<a id="sym-1584265"></a>

## UMovieScene2DTransformSection::SetMask

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 146 · function

```
void UMovieScene2DTransformSection::SetMask(FMovieScene2DTransformMask NewMask)
```

AST · строки 146–150

```
148 Записывает в TransformMask значение NewMask
149 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1584266"></a>

## UMovieScene2DTransformSection::CacheChannelProxy

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 152 · function

```
EMovieSceneChannelProxyType UMovieScene2DTransformSection::CacheChannelProxy()
```

AST · строки 152–183

```
154 Объявляет — FMovieSceneChannelProxyData Channels;
156 Ветка препроцессора — #if WITH_EDITOR
158   Объявляет — F2DTransformSectionEditorData EditorData(TransformMask.GetChannels());
160   Вызывает Channels.Add(Translation[0], EditorData.MetaData[0], EditorData.ExternalValues[0])
161   Вызывает Channels.Add(Translation[1], EditorData.MetaData[1], EditorData.ExternalValues[1])
162   Вызывает Channels.Add(Rotation, EditorData.MetaData[2], EditorData.ExternalValues[2])
163   Вызывает Channels.Add(Scale[0], EditorData.MetaData[3], EditorData.ExternalValues[3])
164   Вызывает Channels.Add(Scale[1], EditorData.MetaData[4], EditorData.ExternalValues[4])
165   Вызывает Channels.Add(Shear[0], EditorData.MetaData[5], EditorData.ExternalValues[5])
166   Вызывает Channels.Add(Shear[1], EditorData.MetaData[6], EditorData.ExternalValues[6])
168   Ветка препроцессора — #else
170     Вызывает Channels.Add(Translation[0])
171     Вызывает Channels.Add(Translation[1])
172     Вызывает Channels.Add(Rotation)
173     Вызывает Channels.Add(Scale[0])
174     Вызывает Channels.Add(Scale[1])
175     Вызывает Channels.Add(Shear[0])
176     Вызывает Channels.Add(Shear[1])
180 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
182 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1584267"></a>

## UMovieScene2DTransformSection::GetMaskByName

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 185 · function

```
FMovieScene2DTransformMask UMovieScene2DTransformSection::GetMaskByName(const FName & InName) const
```

AST · строки 185–230

```
187 Если (InName.ToString() == NSLOCTEXT("MovieScene2DTransformSection", "Translation", "Translation").ToString())
189   Возвращает EMovieScene2DTransformChannel::Translation
191 Иначе
191   Если (InName == TEXT("Translation.X"))
193     Возвращает EMovieScene2DTransformChannel::TranslationX
195   Иначе
195     Если (InName == TEXT("Translation.Y"))
197       Возвращает EMovieScene2DTransformChannel::TranslationY
199     Иначе
199       Если (InName.ToString() == NSLOCTEXT("MovieScene2DTransformSection", "Angle", "Angle").ToString() || InName.ToString() == NSLOCTEXT("MovieScene2DTransformSection", "Rotation", "Rotation").ToString())
202         Возвращает EMovieScene2DTransformChannel::Rotation
204       Иначе
204         Если (InName.ToString() == NSLOCTEXT("MovieScene2DTransformSection", "Scale", "Scale").ToString())
206           Возвращает EMovieScene2DTransformChannel::Scale
208         Иначе
208           Если (InName == TEXT("Scale.X"))
210             Возвращает EMovieScene2DTransformChannel::ScaleX
212           Иначе
212             Если (InName == TEXT("Scale.Y"))
214               Возвращает EMovieScene2DTransformChannel::ScaleY
216             Иначе
216               Если (InName.ToString() == NSLOCTEXT("MovieScene2DTransformSection", "Shear", "Shear").ToString())
218                 Возвращает EMovieScene2DTransformChannel::Shear
220               Иначе
220                 Если (InName == TEXT("Shear.X"))
222                   Возвращает EMovieScene2DTransformChannel::ShearX
224                 Иначе
224                   Если (InName == TEXT("Shear.Y"))
226                     Возвращает EMovieScene2DTransformChannel::ShearY
229 Возвращает EMovieScene2DTransformChannel::AllTransform
```

<a id="sym-1584268"></a>

## UMovieScene2DTransformSection::GetCurrentValue

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 232 · function

```
FWidgetTransform UMovieScene2DTransformSection::GetCurrentValue(const UObject * Object) const
```

AST · строки 232–236

```
234 Объявляет — UMovieScene2DTransformTrack* Track = GetTypedOuter<UMovieScene2DTransformTrack>();
235 Возвращает Track->GetCurrentValue<FWidgetTransform>(Object).Get(FWidgetTransform{})
```

<a id="sym-1584269"></a>

## UMovieScene2DTransformSection::ImportEntityImpl

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformSection.cpp, строка 238 · function

```
void UMovieScene2DTransformSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 238–279

```
240 Объявляет — using namespace UE::MovieScene;
242 Объявляет — EMovieScene2DTransformChannel Channels = (EMovieScene2DTransformChannel)TransformMask.GetChannels();
243 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
244 Объявляет — FMovieSceneUMGComponentTypes* UMGComponents = FMovieSceneUMGComponentTypes::Get();
246 Объявляет — UMovieScene2DTransformTrack* Track = GetTypedOuter<UMovieScene2DTransformTrack>();
248 Объявляет — const bool ActiveChannelsMask[] = { EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::TranslationX) && Translation[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::TranslationY) && Translation[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::Rotation) && Rotation.HasAnyData(), EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::ScaleX) && Scale[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::ScaleY) && Scale[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::ShearX) && Shear[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieScene2DTransformChannel::ShearY) && Shear[1].HasAnyData(), };
258 Если (!Algo::AnyOf(ActiveChannelsMask))
260   Завершает вызов без значения
263 Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
266 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(Components->PropertyBinding, Track->GetPropertyBinding()) .AddConditional(Components->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddConditional(Components->FloatChannel[0], &Translation[0], ActiveChannelsMask[0]) .AddConditional(Components->FloatChannel[1], &Translation[1], ActiveChannelsMask[1]) .AddConditional(Components->FloatChannel[2], &Rotation, ActiveChannelsMask[2]) .AddConditional(Components->FloatChannel[3], &Scale[0], ActiveChannelsMask[3]) .AddConditional(Components->FloatChannel[4], &Scale[1], ActiveChannelsMask[4]) .AddConditional(Components->FloatChannel[5], &Shear[0], ActiveChannelsMask[5]) .AddConditional(Components->FloatChannel[6], &Shear[1], ActiveChannelsMask[6]) .AddTag(UMGComponents->WidgetTransform.PropertyTag) )
```

<a id="sym-1584270"></a>

## UMovieScene2DTransformTrack::UMovieScene2DTransformTrack

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformTrack.cpp, строка 9 · function

```
UMovieScene2DTransformTrack::UMovieScene2DTransformTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–18

```
10 Инициализирует — : Super(ObjectInitializer)
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в TrackTint значение FColor(48, 227, 255, 65)
16 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
17 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1584271"></a>

## UMovieScene2DTransformTrack::SupportsType

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformTrack.cpp, строка 20 · function

```
bool UMovieScene2DTransformTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 20–23

```
22 Возвращает SectionClass == UMovieScene2DTransformSection::StaticClass()
```

<a id="sym-1584272"></a>

## UMovieScene2DTransformTrack::CreateNewSection

Source/Runtime/UMG/Private/Animation/MovieScene2DTransformTrack.cpp, строка 25 · function

```
UMovieSceneSection * UMovieScene2DTransformTrack::CreateNewSection()
```

AST · строки 25–28

```
27 Возвращает NewObject<UMovieScene2DTransformSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1584273"></a>

## UMovieSceneMarginPropertySystem::UMovieSceneMarginPropertySystem

Source/Runtime/UMG/Private/Animation/MovieSceneMarginPropertySystem.cpp, строка 11 · function

```
UMovieSceneMarginPropertySystem::UMovieSceneMarginPropertySystem(const FObjectInitializer & ObjInit)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjInit)
14 Вызывает BindToProperty(UE::MovieScene::FMovieSceneUMGComponentTypes::Get()->Margin)
16 Если (HasAnyFlags(RF_ClassDefaultObject))
18   Вызывает DefineImplicitPrerequisite(UMovieScenePiecewiseDoubleBlenderSystem::StaticClass(), GetClass())
19   Вызывает DefineImplicitPrerequisite(UFloatChannelEvaluatorSystem::StaticClass(), GetClass())
```

<a id="sym-1584274"></a>

## UMovieSceneMarginPropertySystem::OnRun

Source/Runtime/UMG/Private/Animation/MovieSceneMarginPropertySystem.cpp, строка 23 · function

```
void UMovieSceneMarginPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

Передаёт управление Super::OnRun с аргументами InPrerequisites, Subsequents. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Super::OnRun(InPrerequisites, Subsequents)
```

<a id="sym-1584275"></a>

## Expose_TNameOf

Source/Runtime/UMG/Private/Animation/MovieSceneMarginPropertySystem.h, строка 9 · prototype

```
Expose_TNameOf(FMargin)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-1584276"></a>

## UMovieSceneMarginPropertySystem::UMovieSceneMarginPropertySystem

Source/Runtime/UMG/Private/Animation/MovieSceneMarginPropertySystem.h, строка 18 · prototype

```
UMovieSceneMarginPropertySystem::UMovieSceneMarginPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584273)

<a id="sym-1584277"></a>

## UMovieSceneMarginPropertySystem::OnRun

Source/Runtime/UMG/Private/Animation/MovieSceneMarginPropertySystem.h, строка 20 · prototype

```
void UMovieSceneMarginPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584274)

<a id="sym-1584278"></a>

## FMarginSectionEditorData::FMarginSectionEditorData

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 19 · function

```
FMarginSectionEditorData::FMarginSectionEditorData()
```

AST · строки 19–45

```
21 Вызывает MetaData[0].SetIdentifiers("Left", NSLOCTEXT("MovieSceneMarginSection", "LeftText", "Left"))
22 Записывает в MetaData[0].SubPropertyPath значение MetaData[0].Name
23 Записывает в MetaData[0].SortOrder значение 0
24 Записывает в MetaData[0].bCanCollapseToTrack значение false
26 Вызывает MetaData[1].SetIdentifiers("Top", NSLOCTEXT("MovieSceneMarginSection", "TopText", "Top"))
27 Записывает в MetaData[1].SubPropertyPath значение MetaData[1].Name
28 Записывает в MetaData[1].SortOrder значение 1
29 Записывает в MetaData[1].bCanCollapseToTrack значение false
31 Вызывает MetaData[2].SetIdentifiers("Right", NSLOCTEXT("MovieSceneMarginSection", "RightText", "Right"))
32 Записывает в MetaData[2].SubPropertyPath значение MetaData[2].Name
33 Записывает в MetaData[2].SortOrder значение 2
34 Записывает в MetaData[2].bCanCollapseToTrack значение false
36 Вызывает MetaData[3].SetIdentifiers("Bottom", NSLOCTEXT("MovieSceneMarginSection", "BottomText", "Bottom"))
37 Записывает в MetaData[3].SubPropertyPath значение MetaData[3].Name
38 Записывает в MetaData[3].SortOrder значение 3
39 Записывает в MetaData[3].bCanCollapseToTrack значение false
41 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractLeftChannel
42 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractTopChannel
43 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractRightChannel
44 Записывает в ExternalValues[3].OnGetExternalValue значение ExtractBottomChannel
```

<a id="sym-1584279"></a>

## FMarginSectionEditorData::ExtractLeftChannel

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 47 · function

```
TOptional<float> FMarginSectionEditorData::ExtractLeftChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 47–50

```
49 Возвращает Bindings ? Bindings->GetCurrentValue<FMargin>(InObject).Left : TOptional<float>()
```

<a id="sym-1584280"></a>

## FMarginSectionEditorData::ExtractTopChannel

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 51 · function

```
TOptional<float> FMarginSectionEditorData::ExtractTopChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 51–54

```
53 Возвращает Bindings ? Bindings->GetCurrentValue<FMargin>(InObject).Top : TOptional<float>()
```

<a id="sym-1584281"></a>

## FMarginSectionEditorData::ExtractRightChannel

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 55 · function

```
TOptional<float> FMarginSectionEditorData::ExtractRightChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 55–58

```
57 Возвращает Bindings ? Bindings->GetCurrentValue<FMargin>(InObject).Right : TOptional<float>()
```

<a id="sym-1584282"></a>

## FMarginSectionEditorData::ExtractBottomChannel

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 59 · function

```
TOptional<float> FMarginSectionEditorData::ExtractBottomChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 59–62

```
61 Возвращает Bindings ? Bindings->GetCurrentValue<FMargin>(InObject).Bottom : TOptional<float>()
```

<a id="sym-1584283"></a>

## UMovieSceneMarginSection::UMovieSceneMarginSection

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 70 · function

```
UMovieSceneMarginSection::UMovieSceneMarginSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–98

```
71 Инициализирует — : Super( ObjectInitializer )
73 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
75 Записывает в BlendType значение EMovieSceneBlendType::Absolute
77 Объявляет — FMovieSceneChannelProxyData Channels;
78 Записывает в bSupportsInfiniteRange значение true
80 Ветка препроцессора — #if WITH_EDITOR
82   Объявляет — static const FMarginSectionEditorData EditorData;
83   Вызывает Channels.Add(LeftCurve, EditorData.MetaData[0], EditorData.ExternalValues[0])
84   Вызывает Channels.Add(TopCurve, EditorData.MetaData[1], EditorData.ExternalValues[1])
85   Вызывает Channels.Add(RightCurve, EditorData.MetaData[2], EditorData.ExternalValues[2])
86   Вызывает Channels.Add(BottomCurve, EditorData.MetaData[3], EditorData.ExternalValues[3])
88   Ветка препроцессора — #else
90     Вызывает Channels.Add(LeftCurve)
91     Вызывает Channels.Add(TopCurve)
92     Вызывает Channels.Add(RightCurve)
93     Вызывает Channels.Add(BottomCurve)
97 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-1584284"></a>

## UMovieSceneMarginSection::PopulateEvaluationFieldImpl

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 100 · function

```
bool UMovieSceneMarginSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 100–104

```
102 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
103 Возвращает true
```

<a id="sym-1584285"></a>

## UMovieSceneMarginSection::ImportEntityImpl

Source/Runtime/UMG/Private/Animation/MovieSceneMarginSection.cpp, строка 106 · function

```
void UMovieSceneMarginSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 106–119

```
108 Объявляет — using namespace UE::MovieScene;
110 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
111 Объявляет — const FMovieSceneUMGComponentTypes* UMGComponents = FMovieSceneUMGComponentTypes::Get();
113 Вызывает FPropertyTrackEntityImportHelper(UMGComponents->Margin) .AddConditional(Components->FloatChannel[0], &LeftCurve, LeftCurve.HasAnyData()) .AddConditional(Components->FloatChannel[1], &TopCurve, TopCurve.HasAnyData()) .AddConditional(Components->FloatChannel[2], &RightCurve, RightCurve.HasAnyData()) .AddConditional(Components->FloatChannel[3], &BottomCurve, BottomCurve.HasAnyData()) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1584286"></a>

## UMovieSceneMarginTrack::UMovieSceneMarginTrack

Source/Runtime/UMG/Private/Animation/MovieSceneMarginTrack.cpp, строка 9 · function

```
UMovieSceneMarginTrack::UMovieSceneMarginTrack(const FObjectInitializer & Init)
```

AST · строки 9–14

```
10 Инициализирует — : Super(Init)
12 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
13 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1584287"></a>

## UMovieSceneMarginTrack::SupportsType

Source/Runtime/UMG/Private/Animation/MovieSceneMarginTrack.cpp, строка 16 · function

```
bool UMovieSceneMarginTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 16–19

```
18 Возвращает SectionClass == UMovieSceneMarginSection::StaticClass()
```

<a id="sym-1584288"></a>

## UMovieSceneMarginTrack::CreateNewSection

Source/Runtime/UMG/Private/Animation/MovieSceneMarginTrack.cpp, строка 21 · function

```
UMovieSceneSection * UMovieSceneMarginTrack::CreateNewSection()
```

AST · строки 21–24

```
23 Возвращает NewObject<UMovieSceneMarginSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1584289"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 26 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediateMargin & In,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST с фрагментами · строки 26–32

```
28 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(decltype(UMovieSceneMarginSection::LeftCurve) , 0, In, Left ))
29 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(decltype(UMovieSceneMarginSection::TopCurve) , 1, In, Top ))
30 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(decltype(UMovieSceneMarginSection::RightCurve) , 2, In, Right ))
31 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(decltype(UMovieSceneMarginSection::BottomCurve) , 3, In, Bottom))
```

<a id="sym-1584290"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 34 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediateWidgetTransform & In,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 34–43

```
36 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<TDecay<decltype(UMovieScene2DTransformSection::Translation[0])>::Type>(In.TranslationX, 0), FName("Translation.X")))
37 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<TDecay<decltype(UMovieScene2DTransformSection::Translation[1])>::Type>(In.TranslationY, 1), FName("Translation.Y")))
38 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<decltype(UMovieScene2DTransformSection::Rotation)>( In.Rotation, 2), FName("Rotation")))
39 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<TDecay<decltype(UMovieScene2DTransformSection::Scale[0])>::Type>( In.ScaleX, 3), FName("Scale.X")))
40 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<TDecay<decltype(UMovieScene2DTransformSection::Scale[1])>::Type>( In.ScaleY, 4), FName("Scale.Y")))
41 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<TDecay<decltype(UMovieScene2DTransformSection::Shear[0])>::Type>( In.ShearX, 5), FName("Shear.X")))
42 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<TDecay<decltype(UMovieScene2DTransformSection::Shear[1])>::Type>( In.ShearY, 6), FName("Shear.Y")))
```

<a id="sym-1584291"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 45 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateWidgetTransform & In,FWidgetTransform & Out)
```

AST · строки 45–54

```
47 Записывает в Out.Translation.X значение In.TranslationX
48 Записывает в Out.Translation.Y значение In.TranslationY
49 Записывает в Out.Angle значение static_cast<float>(In.Rotation)
50 Записывает в Out.Scale.X значение In.ScaleX
51 Записывает в Out.Scale.Y значение In.ScaleY
52 Записывает в Out.Shear.X значение In.ShearX
53 Записывает в Out.Shear.Y значение In.ShearY
```

<a id="sym-1584292"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 55 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FWidgetTransform & In,FIntermediateWidgetTransform & Out)
```

AST · строки 55–64

```
57 Записывает в Out.TranslationX значение In.Translation.X
58 Записывает в Out.TranslationY значение In.Translation.Y
59 Записывает в Out.Rotation значение In.Angle
60 Записывает в Out.ScaleX значение In.Scale.X
61 Записывает в Out.ScaleY значение In.Scale.Y
62 Записывает в Out.ShearX значение In.Shear.X
63 Записывает в Out.ShearY значение In.Shear.Y
```

<a id="sym-1584293"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 66 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateMargin & In,FMargin & Out)
```

AST · строки 66–72

```
68 Записывает в Out.Top значение static_cast<float>(In.Top)
69 Записывает в Out.Right значение static_cast<float>(In.Right)
70 Записывает в Out.Bottom значение static_cast<float>(In.Bottom)
71 Записывает в Out.Left значение static_cast<float>(In.Left)
```

<a id="sym-1584294"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 74 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FMargin & In,FIntermediateMargin & Out)
```

AST · строки 74–80

```
76 Записывает в Out.Top значение In.Top
77 Записывает в Out.Right значение In.Right
78 Записывает в Out.Bottom значение In.Bottom
79 Записывает в Out.Left значение In.Left
```

<a id="sym-1584295"></a>

## UE::MovieScene::GetRenderOpacity

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 82 · function

```
float UE::MovieScene::GetRenderOpacity(const UObject * Object)
```

AST · строки 82–85

```
84 Возвращает CastChecked<const UWidget>(Object)->GetRenderOpacity()
```

<a id="sym-1584296"></a>

## UE::MovieScene::SetRenderOpacity

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 87 · function

```
void UE::MovieScene::SetRenderOpacity(UObject * Object,float InRenderOpacity)
```

AST · строки 87–90

```
89 Вызывает CastChecked<UWidget>(Object)->SetRenderOpacity(InRenderOpacity)
```

<a id="sym-1584297"></a>

## UE::MovieScene::GetRenderTransform

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 92 · function

```
FIntermediateWidgetTransform UE::MovieScene::GetRenderTransform(const UObject * Object)
```

AST · строки 92–99

```
94 Объявляет — FWidgetTransform Transform = CastChecked<const UWidget>(Object)->GetRenderTransform();
96 Объявляет — FIntermediateWidgetTransform IntermediateTransform{};
97 Вызывает ConvertOperationalProperty(Transform, IntermediateTransform)
98 Возвращает IntermediateTransform
```

<a id="sym-1584298"></a>

## UE::MovieScene::SetRenderTransform

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 101 · function

```
void UE::MovieScene::SetRenderTransform(UObject * Object,const FIntermediateWidgetTransform & InRenderTransform)
```

AST · строки 101–107

```
103 Объявляет — FWidgetTransform Transform{};
104 Вызывает ConvertOperationalProperty(InRenderTransform, Transform)
106 Вызывает CastChecked<UWidget>(Object)->SetRenderTransform(Transform)
```

<a id="sym-1584299"></a>

## UE::MovieScene::GetLayoutDataOffsets

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 109 · function

```
FIntermediateMargin UE::MovieScene::GetLayoutDataOffsets(const UObject * Object)
```

AST · строки 109–114

```
111 Объявляет — FIntermediateMargin Margin;
112 Вызывает ConvertOperationalProperty(CastChecked<UCanvasPanelSlot>(Object)->GetOffsets(), Margin)
113 Возвращает Margin
```

<a id="sym-1584300"></a>

## UE::MovieScene::SetLayoutDataOffsets

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 115 · function

```
void UE::MovieScene::SetLayoutDataOffsets(UObject * Object,const FIntermediateMargin & InOffsets)
```

AST · строки 115–120

```
117 Объявляет — FMargin Margin;
118 Вызывает ConvertOperationalProperty(InOffsets, Margin)
119 Вызывает CastChecked<UCanvasPanelSlot>(Object)->SetOffsets(Margin)
```

<a id="sym-1584301"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 123 · function

```
UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes()
```

AST · строки 123–193

```
125 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
126 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
128 Вызывает ComponentRegistry->NewPropertyType(Margin, TEXT("FMargin Property"))
130 Вызывает ComponentRegistry->NewPropertyType(WidgetTransform, TEXT("FWidgetTransform Property"))
132 Вызывает ComponentRegistry->NewComponentType(&WidgetMaterialPath, TEXT("Widget Material Path"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
133 Вызывает ComponentRegistry->NewComponentType(&WidgetMaterialHandle, TEXT("Widget Material Handle"), EComponentTypeFlags::CopyToOutput)
136 Операция — struct FWidgetMaterialHandleInitializer : TChildEntityInitializer<FWidgetMaterialPath, FWidgetMaterialHandle> { explicit FWidgetMaterialHandleInitializer(TComponentTypeID<FWidgetMaterialPath> Path, TComponentTypeID<FWidgetMaterialHandle> Handle) : TChildEntityInitializer<FWidgetMaterialPath, FWidgetMaterialHandle>(Path, Handle) {} virtual void Run(const FEntityRange& ChildRange, const FEntityAllocation* ParentAllocation, TArrayView<const int32> ParentAllocationOffsets) { TComponentReader<FWidgetMaterialPath> PathComponents = ParentAllocation->ReadComponents(this->GetParentComponent()); TComponentWriter<FWidgetMaterialHandle> HandleComponents = ChildRange.Allocation->WriteComponents(this->GetChildComponent(), FEntityAllocationWriteContext::NewAllocation()); TOptionalComponentReader<UObject*> BoundObjectComponents = ChildRange.Allocation->TryReadComponents(FBuiltInComponentTypes::Get()->BoundObject); if (!ensure(BoundObjectComponents)) { return; } for (int32 Index = 0; Index < ChildRange.Num; ++Index) { const int32 ParentIndex = ParentAllocationOffsets[Index]; const int32 ChildIndex = ChildRange.ComponentStartOffset + Index; UWidget* Widget = Cast<UWidget>(BoundObjectComponents[ChildIndex]); if (Widget) { HandleComponents[ChildIndex] = WidgetMaterialTrackUtilities::GetMaterialHandle(Widget, PathComponents[ParentIndex].Path); } } } }
166 Вызывает ComponentRegistry->Factories.DefineChildComponent(FWidgetMaterialHandleInitializer(WidgetMaterialPath, WidgetMaterialHandle))
168 Вызывает FMovieSceneTracksComponentTypes::Get()->Accessors.Float.Add(UWidget::StaticClass(), "RenderOpacity", &GetRenderOpacity, &SetRenderOpacity)
170 Вызывает CustomWidgetTransformAccessors.Add(UWidget::StaticClass(), "RenderTransform", &GetRenderTransform, &SetRenderTransform)
171 Вызывает CustomMarginAccessors.Add(UCanvasPanelSlot::StaticClass(), "LayoutData.Offsets", &GetLayoutDataOffsets, &SetLayoutDataOffsets)
173 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Margin, TEXT("Apply FMargin Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediateMargin::Left) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediateMargin::Top) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediateMargin::Right) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediateMargin::Bottom) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&CustomMarginAccessors) .Commit()
182 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(WidgetTransform, TEXT("Call UUserWidget::SetRenderTransform")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediateWidgetTransform::TranslationX) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediateWidgetTransform::TranslationY) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediateWidgetTransform::Rotation) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediateWidgetTransform::ScaleX) .AddComposite(BuiltInComponents->DoubleResult[4], &FIntermediateWidgetTransform::ScaleY) .AddComposite(BuiltInComponents->DoubleResult[5], &FIntermediateWidgetTransform::ShearX) .AddComposite(BuiltInComponents->DoubleResult[6], &FIntermediateWidgetTransform::ShearY) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&CustomWidgetTransformAccessors) .Commit()
```

<a id="sym-1584302"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes::FWidgetMaterialHandleInitializer::FWidgetMaterialHandleInitializer

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 138 · function

```
UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes::FWidgetMaterialHandleInitializer::FWidgetMaterialHandleInitializer(TComponentTypeID<FWidgetMaterialPath> Path,TComponentTypeID<FWidgetMaterialHandle> Handle)
```

AST · строки 138–140

```
139 Инициализирует — : TChildEntityInitializer<FWidgetMaterialPath, FWidgetMaterialHandle>(Path, Handle)
140 Пустое тело функции.
```

<a id="sym-1584303"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes::FWidgetMaterialHandleInitializer::Run

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 142 · function

```
void UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes::FWidgetMaterialHandleInitializer::Run(const FEntityRange & ChildRange,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets)
```

AST · строки 142–163

```
144 Объявляет — TComponentReader<FWidgetMaterialPath> PathComponents = ParentAllocation->ReadComponents(this->GetParentComponent());
145 Объявляет — TComponentWriter<FWidgetMaterialHandle> HandleComponents = ChildRange.Allocation->WriteComponents(this->GetChildComponent(), FEntityAllocationWriteContext::NewAllocation());
146 Объявляет — TOptionalComponentReader<UObject*> BoundObjectComponents = ChildRange.Allocation->TryReadComponents(FBuiltInComponentTypes::Get()->BoundObject);
147 Если (!ensure(BoundObjectComponents))
149   Завершает вызов без значения
152 Цикл — for (int32 Index = 0; Index < ChildRange.Num; ++Index)
154   Объявляет — const int32 ParentIndex = ParentAllocationOffsets[Index];
155   Объявляет — const int32 ChildIndex = ChildRange.ComponentStartOffset + Index;
157   Объявляет — UWidget* Widget = Cast<UWidget>(BoundObjectComponents[ChildIndex]);
158   Если (Widget)
160     Записывает в HandleComponents[ChildIndex] значение WidgetMaterialTrackUtilities::GetMaterialHandle(Widget, PathComponents[ParentIndex].Path)
```

<a id="sym-1584304"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::~FMovieSceneUMGComponentTypes

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 195 · function

```
UE::MovieScene::FMovieSceneUMGComponentTypes::~FMovieSceneUMGComponentTypes()
```

AST · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-1584305"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::Destroy

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 199 · function

```
void UE::MovieScene::FMovieSceneUMGComponentTypes::Destroy()
```

AST · строки 199–203

```
201 Вызывает GMovieSceneUMGComponentTypes.Reset()
202 Записывает в GMovieSceneUMGComponentTypesDestroyed значение true
```

<a id="sym-1584306"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::Get

Source/Runtime/UMG/Private/Animation/MovieSceneUMGComponentTypes.cpp, строка 205 · function

```
FMovieSceneUMGComponentTypes * UE::MovieScene::FMovieSceneUMGComponentTypes::Get()
```

AST · строки 205–213

```
207 Если (!GMovieSceneUMGComponentTypes.IsValid())
209   Вызывает check(!GMovieSceneUMGComponentTypesDestroyed)
210   Вызывает GMovieSceneUMGComponentTypes.Reset(new FMovieSceneUMGComponentTypes)
212 Возвращает GMovieSceneUMGComponentTypes.Get()
```

<a id="sym-1584307"></a>

## UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 26 · function

```
UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor(const FWidgetMaterialKey & InKey)
```

AST · строки 26–35

```
27 Инициализирует — : Widget(CastChecked<UWidget>(InKey.Object.ResolveObjectPtr(), ECastCheckedType::NullAllowed))
31 Если (Widget)
33   Записывает в WidgetMaterialHandle значение InKey.WidgetMaterialHandle
```

<a id="sym-1584308"></a>

## UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 37 · function

```
UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor(UObject * InObject,FWidgetMaterialHandle InWidgetMaterialHandle)
```

AST · строки 37–48

```
38 Инициализирует — : Widget(Cast<UWidget>(InObject)) , WidgetMaterialHandle(MoveTemp(InWidgetMaterialHandle))
42 Если (InObject && !Widget)
44   Вызывает UE_LOGF(LogUMG, Warning, "Cannot animate widget material on object %ls of type %ls", *InObject->GetName(), *InObject->GetClass()->GetName() )
```

<a id="sym-1584309"></a>

## UE::MovieScene::FWidgetMaterialAccessor::operator bool

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 50 · function

```
UE::MovieScene::FWidgetMaterialAccessor::operator bool() const
```

Результат определяет оператор != для левого операнда Widget и правого операнда nullptr.

Границы Ctags · строки 50–53

```
52 Возвращает Widget != nullptr
```

<a id="sym-1584310"></a>

## UE::MovieScene::FWidgetMaterialAccessor::ToString

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 55 · function

```
FString UE::MovieScene::FWidgetMaterialAccessor::ToString() const
```

AST · строки 55–58

```
57 Возвращает FString::Printf(TEXT("Brush on widget %s"), *Widget->GetPathName())
```

<a id="sym-1584311"></a>

## UE::MovieScene::FWidgetMaterialAccessor::GetMaterial

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 60 · function

```
UMaterialInterface * UE::MovieScene::FWidgetMaterialAccessor::GetMaterial() const
```

AST · строки 60–68

```
62 Если (WidgetMaterialHandle.IsValid())
64   Возвращает WidgetMaterialHandle.GetMaterial()
67 Возвращает nullptr
```

<a id="sym-1584312"></a>

## UE::MovieScene::FWidgetMaterialAccessor::SetMaterial

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 70 · function

```
void UE::MovieScene::FWidgetMaterialAccessor::SetMaterial(UMaterialInterface * InMaterial)
```

AST · строки 70–76

```
72 Если (WidgetMaterialHandle.IsValid())
74   Вызывает WidgetMaterialHandle.SetMaterial(InMaterial, Widget)
```

<a id="sym-1584313"></a>

## UE::MovieScene::FWidgetMaterialAccessor::CreateDynamicMaterial

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 78 · function

```
UMaterialInstanceDynamic * UE::MovieScene::FWidgetMaterialAccessor::CreateDynamicMaterial(UMaterialInterface * InMaterial)
```

AST · строки 78–89

```
81 Объявляет — TStringBuilder<128> DynamicName;
82 Вызывает InMaterial->GetFName().ToString(DynamicName)
83 Вызывает DynamicName.Append(TEXT("_Animated"))
84 Объявляет — FName UniqueDynamicName = MakeUniqueObjectName(Widget, UMaterialInstanceDynamic::StaticClass() , DynamicName.ToString());
86 Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create(InMaterial, Widget, UniqueDynamicName);
87 Вызывает SetMaterial(MID)
88 Возвращает MID
```

<a id="sym-1584314"></a>

## UMovieSceneWidgetMaterialSystem::UMovieSceneWidgetMaterialSystem

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 96 · function

```
UMovieSceneWidgetMaterialSystem::UMovieSceneWidgetMaterialSystem(const FObjectInitializer & ObjInit)
```

AST · строки 96–115

```
97 Инициализирует — : Super(ObjInit)
99 Объявляет — using namespace UE::MovieScene;
101 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
102 Объявляет — FMovieSceneUMGComponentTypes* WidgetComponents = FMovieSceneUMGComponentTypes::Get();
103 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
105 Записывает в RelevantComponent значение WidgetComponents->WidgetMaterialHandle
106 Записывает в Phase значение ESystemPhase::Instantiation
108 Если (HasAnyFlags(RF_ClassDefaultObject))
110   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->ObjectResult)
111   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObject)
112   Вызывает DefineComponentProducer(GetClass(), TracksComponents->BoundMaterial)
113   Вызывает DefineImplicitPrerequisite(UMovieSceneCachePreAnimatedStateSystem::StaticClass(), GetClass())
```

<a id="sym-1584315"></a>

## UMovieSceneWidgetMaterialSystem::OnLink

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 117 · function

```
void UMovieSceneWidgetMaterialSystem::OnLink()
```

AST · строки 117–128

```
119 Объявляет — using namespace UE::MovieScene;
121 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
122 Объявляет — FMovieSceneUMGComponentTypes* WidgetComponents = FMovieSceneUMGComponentTypes::Get();
124 Записывает в SystemImpl.MaterialSwitcherStorage значение Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedWidgetMaterialSwitcherStorage>()
125 Записывает в SystemImpl.MaterialParameterStorage значение Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedWidgetMaterialParameterStorage>()
127 Вызывает SystemImpl.OnLink(Linker, BuiltInComponents->BoundObject, WidgetComponents->WidgetMaterialHandle)
```

<a id="sym-1584316"></a>

## UMovieSceneWidgetMaterialSystem::OnUnlink

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 130 · function

```
void UMovieSceneWidgetMaterialSystem::OnUnlink()
```

Передаёт управление SystemImpl.OnUnlink с аргументами Linker. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает SystemImpl.OnUnlink(Linker)
```

<a id="sym-1584317"></a>

## UMovieSceneWidgetMaterialSystem::OnRun

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 135 · function

```
void UMovieSceneWidgetMaterialSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 135–143

```
137 Объявляет — using namespace UE::MovieScene;
139 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
140 Объявляет — FMovieSceneUMGComponentTypes* WidgetComponents = FMovieSceneUMGComponentTypes::Get();
142 Вызывает SystemImpl.OnRun(Linker, BuiltInComponents->BoundObject, WidgetComponents->WidgetMaterialHandle, InPrerequisites, Subsequents)
```

<a id="sym-1584318"></a>

## UMovieSceneWidgetMaterialSystem::SavePreAnimatedState

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialSystem.cpp, строка 145 · function

```
void UMovieSceneWidgetMaterialSystem::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

AST · строки 145–153

```
147 Объявляет — using namespace UE::MovieScene;
149 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
150 Объявляет — FMovieSceneUMGComponentTypes* WidgetComponents = FMovieSceneUMGComponentTypes::Get();
152 Вызывает SystemImpl.SavePreAnimatedState(Linker, BuiltInComponents->BoundObject, WidgetComponents->WidgetMaterialHandle, InParameters)
```

<a id="sym-1584319"></a>

## UMovieSceneWidgetMaterialTrack::UMovieSceneWidgetMaterialTrack

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 10 · function

```
UMovieSceneWidgetMaterialTrack::UMovieSceneWidgetMaterialTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1584320"></a>

## UMovieSceneWidgetMaterialTrack::CreateNewSection

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneWidgetMaterialTrack::CreateNewSection()
```

AST · строки 16–22

```
18 Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneParameterSection>(this, NAME_None, RF_Transactional);
19 Вызывает NewSection->SetBlendType(EMovieSceneBlendType::Absolute)
20 Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
21 Возвращает NewSection
```

<a id="sym-1584321"></a>

## UMovieSceneWidgetMaterialTrack::SupportsType

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 24 · function

```
bool UMovieSceneWidgetMaterialTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 24–27

```
26 Возвращает SectionClass == UMovieSceneParameterSection::StaticClass()
```

<a id="sym-1584322"></a>

## UMovieSceneWidgetMaterialTrack::ImportEntityImpl

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 29 · function

```
void UMovieSceneWidgetMaterialTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 29–33

```
32 Вызывает checkf(false, TEXT("This track should never have created entities for itself - this assertion indicates an error in the entity-component field"))
```

<a id="sym-1584323"></a>

## UMovieSceneWidgetMaterialTrack::ExtendEntityImpl

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 35 · function

```
void UMovieSceneWidgetMaterialTrack::ExtendEntityImpl(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 35–49

```
37 Объявляет — using namespace UE::MovieScene;
39 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
40 Объявляет — FMovieSceneUMGComponentTypes* WidgetComponents = FMovieSceneUMGComponentTypes::Get();
42 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(WidgetComponents->WidgetMaterialPath, FWidgetMaterialPath(BrushPropertyNamePath)) // If the section has no valid blend type (legacy data), make it use absolute blending. // Otherwise, the base section class will add the appropriate blend type tag in BuildDefaultComponents. .AddTagConditional(BuiltInComponents->Tags.AbsoluteBlend, !Section->GetBlendType().IsValid()) )
```

<a id="sym-1584324"></a>

## UMovieSceneWidgetMaterialTrack::PopulateEvaluationFieldImpl

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 51 · function

```
bool UMovieSceneWidgetMaterialTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 51–76

```
53 Объявляет — const FMovieSceneTrackEvaluationField& LocalEvaluationField = GetEvaluationField();
56 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : LocalEvaluationField.Entries)
58   Объявляет — UMovieSceneParameterSection* ParameterSection = Cast<UMovieSceneParameterSection>(Entry.Section);
59   Если (!ParameterSection || IsRowEvalDisabled(ParameterSection->GetRowIndex()))
61     Переходит к следующей итерации — continue;
64   Объявляет — TRange<FFrameNumber> SectionEffectiveRange = TRange<FFrameNumber>::Intersection(EffectiveRange, Entry.Range);
65   Если (!SectionEffectiveRange.IsEmpty())
67     Объявляет — FMovieSceneEvaluationFieldEntityMetaData SectionMetaData = InMetaData;
68     Записывает в SectionMetaData.Flags значение Entry.Flags
69     Записывает в SectionMetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(this, ParameterSection, true)
71     Вызывает ParameterSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
75 Возвращает true
```

<a id="sym-1584325"></a>

## UMovieSceneWidgetMaterialTrack::GetTrackName

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 79 · function

```
FName UMovieSceneWidgetMaterialTrack::GetTrackName() const
```

AST · строки 79–82

```
81 Возвращает TrackName
```

<a id="sym-1584326"></a>

## UMovieSceneWidgetMaterialTrack::GetDefaultDisplayName

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 86 · function

```
FText UMovieSceneWidgetMaterialTrack::GetDefaultDisplayName() const
```

AST · строки 86–89

```
88 Возвращает FText::Format(NSLOCTEXT("UMGAnimation", "MaterialTrackFormat", "{0} Material"), FText::FromName( TrackName ) )
```

<a id="sym-1584327"></a>

## UMovieSceneWidgetMaterialTrack::SetBrushPropertyNamePath

Source/Runtime/UMG/Private/Animation/MovieSceneWidgetMaterialTrack.cpp, строка 93 · function

```
void UMovieSceneWidgetMaterialTrack::SetBrushPropertyNamePath(TArray<FName> InBrushPropertyNamePath)
```

AST · строки 93–97

```
95 Записывает в BrushPropertyNamePath значение InBrushPropertyNamePath
96 Записывает в TrackName значение WidgetMaterialTrackUtilities::GetTrackNameFromPropertyNamePath( BrushPropertyNamePath )
```

<a id="sym-1584328"></a>

## UUMGSequencePlayer::UUMGSequencePlayer

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 15 · function

```
UUMGSequencePlayer::UUMGSequencePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1584329"></a>

## UUMGSequencePlayer::InitSequencePlayer

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 20 · function

```
void UUMGSequencePlayer::InitSequencePlayer(FWidgetAnimationState & InState)
```

AST · строки 20–25

```
22 Записывает в WidgetAnimationHandle значение InState.GetAnimationHandle()
24 Вызывает RootTemplateInstance.Initialize(InState.GetSharedPlaybackState().ToSharedRef())
```

<a id="sym-1584330"></a>

## UUMGSequencePlayer::InitSequencePlayer

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 27 · function

```
void UUMGSequencePlayer::InitSequencePlayer(UWidgetAnimation & InAnimation,UUserWidget & InUserWidget)
```

AST · строки 27–31

```
30 Вызывает ensureMsgf(false, TEXT("UUMGSequencePlayer shouldn't be doing anything except wrap a widget animation runner."))
```

<a id="sym-1584331"></a>

## UUMGSequencePlayer::Tick

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 33 · function

```
void UUMGSequencePlayer::Tick(float DeltaTime)
```

AST · строки 33–39

```
35 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
37   Вызывает AnimState->Tick(DeltaTime)
```

<a id="sym-1584332"></a>

## UUMGSequencePlayer::Play

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 41 · function

```
void UUMGSequencePlayer::Play(float StartAtTime,int32 InNumLoopsToPlay,EUMGSequencePlayMode::Type InPlayMode,float InPlaybackSpeed,bool bInRestoreState)
```

AST · строки 41–53

```
43 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
45   Объявляет — FWidgetAnimationStatePlayParams PlayParams;
46   Записывает в PlayParams.StartAtTime значение StartAtTime
47   Записывает в PlayParams.NumLoopsToPlay значение InNumLoopsToPlay
48   Записывает в PlayParams.PlayMode значение InPlayMode
49   Записывает в PlayParams.PlaybackSpeed значение InPlaybackSpeed
50   Записывает в PlayParams.bRestoreState значение bInRestoreState
51   Вызывает AnimState->Play(PlayParams)
```

<a id="sym-1584333"></a>

## UUMGSequencePlayer::PlayTo

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 55 · function

```
void UUMGSequencePlayer::PlayTo(float StartAtTime,float EndAtTime,int32 InNumLoopsToPlay,EUMGSequencePlayMode::Type InPlayMode,float InPlaybackSpeed,bool bInRestoreState)
```

AST · строки 55–68

```
57 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
59   Объявляет — FWidgetAnimationStatePlayParams PlayParams;
60   Записывает в PlayParams.StartAtTime значение StartAtTime
61   Записывает в PlayParams.EndOffset значение EndAtTime
62   Записывает в PlayParams.NumLoopsToPlay значение InNumLoopsToPlay
63   Записывает в PlayParams.PlayMode значение InPlayMode
64   Записывает в PlayParams.PlaybackSpeed значение InPlaybackSpeed
65   Записывает в PlayParams.bRestoreState значение bInRestoreState
66   Вызывает AnimState->Play(PlayParams)
```

<a id="sym-1584334"></a>

## UUMGSequencePlayer::Pause

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 70 · function

```
void UUMGSequencePlayer::Pause()
```

AST · строки 70–76

```
72 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
74   Вызывает AnimState->Pause()
```

<a id="sym-1584335"></a>

## UUMGSequencePlayer::Reverse

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 78 · function

```
void UUMGSequencePlayer::Reverse()
```

AST · строки 78–84

```
80 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
82   Вызывает AnimState->Reverse()
```

<a id="sym-1584336"></a>

## UUMGSequencePlayer::Stop

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 86 · function

```
void UUMGSequencePlayer::Stop()
```

AST · строки 86–92

```
88 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
90   Вызывает AnimState->Stop()
```

<a id="sym-1584337"></a>

## UUMGSequencePlayer::SetCurrentTime

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 94 · function

```
void UUMGSequencePlayer::SetCurrentTime(float InTime)
```

AST · строки 94–100

```
96 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
98   Вызывает AnimState->SetCurrentTime(InTime)
```

<a id="sym-1584338"></a>

## UUMGSequencePlayer::GetCurrentTime

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 102 · function

```
FQualifiedFrameTime UUMGSequencePlayer::GetCurrentTime() const
```

AST · строки 102–109

```
104 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
106   Возвращает AnimState->GetCurrentTime()
108 Возвращает FQualifiedFrameTime()
```

<a id="sym-1584339"></a>

## UUMGSequencePlayer::GetAnimation

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 111 · function

```
const UWidgetAnimation * UUMGSequencePlayer::GetAnimation() const
```

AST · строки 111–118

```
113 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
115   Возвращает AnimState->GetAnimation()
117 Возвращает nullptr
```

<a id="sym-1584340"></a>

## UUMGSequencePlayer::GetUserTag

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 120 · function

```
FName UUMGSequencePlayer::GetUserTag() const
```

AST · строки 120–127

```
122 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
124   Возвращает AnimState->GetUserTag()
126 Возвращает NAME_None
```

<a id="sym-1584341"></a>

## UUMGSequencePlayer::SetUserTag

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 129 · function

```
void UUMGSequencePlayer::SetUserTag(FName InUserTag)
```

AST · строки 129–135

```
131 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
133   Возвращает AnimState->SetUserTag(InUserTag)
```

<a id="sym-1584342"></a>

## UUMGSequencePlayer::SetNumLoopsToPlay

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 137 · function

```
void UUMGSequencePlayer::SetNumLoopsToPlay(int32 InNumLoopsToPlay)
```

AST · строки 137–143

```
139 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
141   Вызывает AnimState->SetNumLoopsToPlay(InNumLoopsToPlay)
```

<a id="sym-1584343"></a>

## UUMGSequencePlayer::SetPlaybackSpeed

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 145 · function

```
void UUMGSequencePlayer::SetPlaybackSpeed(float InPlaybackSpeed)
```

AST · строки 145–151

```
147 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
149   Вызывает AnimState->SetPlaybackSpeed(InPlaybackSpeed)
```

<a id="sym-1584344"></a>

## UUMGSequencePlayer::IsPlayingForward

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 153 · function

```
bool UUMGSequencePlayer::IsPlayingForward() const
```

AST · строки 153–160

```
155 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
157   Возвращает AnimState->IsPlayingForward()
159 Возвращает true
```

<a id="sym-1584345"></a>

## UUMGSequencePlayer::IsStopping

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 162 · function

```
bool UUMGSequencePlayer::IsStopping() const
```

AST · строки 162–169

```
164 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
166   Возвращает AnimState->IsStopping()
168 Возвращает false
```

<a id="sym-1584346"></a>

## UUMGSequencePlayer::GetEvaluationTemplate

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 171 · function

```
FMovieSceneRootEvaluationTemplateInstance & UUMGSequencePlayer::GetEvaluationTemplate()
```

Границы Ctags · строки 171–174

```
173 Возвращает RootTemplateInstance
```

<a id="sym-1584347"></a>

## UUMGSequencePlayer::ConstructEntitySystemLinker

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 176 · function

```
UMovieSceneEntitySystemLinker * UUMGSequencePlayer::ConstructEntitySystemLinker()
```

AST · строки 176–180

```
178 Вызывает ensureMsgf(false, TEXT("This legacy player should never have to construct a linker."))
179 Возвращает nullptr
```

<a id="sym-1584348"></a>

## UUMGSequencePlayer::AsUObject

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 182 · function

```
UObject * UUMGSequencePlayer::AsUObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 182–185

```
184 Возвращает this
```

<a id="sym-1584349"></a>

## UUMGSequencePlayer::GetPlaybackStatus

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 187 · function

```
EMovieScenePlayerStatus::Type UUMGSequencePlayer::GetPlaybackStatus() const
```

AST · строки 187–194

```
189 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
191   Возвращает AnimState->GetPlaybackStatus()
193 Возвращает EMovieScenePlayerStatus::Stopped
```

<a id="sym-1584350"></a>

## UUMGSequencePlayer::SetPlaybackStatus

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 196 · function

```
void UUMGSequencePlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 196–202

```
198 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
200   Вызывает AnimState->SetPlaybackStatus(InPlaybackStatus)
```

<a id="sym-1584351"></a>

## UUMGSequencePlayer::GetPlaybackClient

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 204 · function

```
IMovieScenePlaybackClient * UUMGSequencePlayer::GetPlaybackClient()
```

AST · строки 204–211

```
206 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
208   Возвращает AnimState->GetSharedPlaybackState()->FindCapability<IMovieScenePlaybackClient>()
210 Возвращает nullptr
```

<a id="sym-1584352"></a>

## UUMGSequencePlayer::GetSpawnRegister

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 213 · function

```
FMovieSceneSpawnRegister & UUMGSequencePlayer::GetSpawnRegister()
```

Границы Ctags · строки 213–223

```
215 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
217   Если (FMovieSceneSpawnRegister* SpawnRegister = AnimState->GetSharedPlaybackState()->FindCapability<FMovieSceneSpawnRegister>())
219     Возвращает *SpawnRegister
222 Возвращает IMovieScenePlayer::GetSpawnRegister()
```

<a id="sym-1584353"></a>

## UUMGSequencePlayer::GetPlaybackContext

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 225 · function

```
UObject * UUMGSequencePlayer::GetPlaybackContext() const
```

AST · строки 225–232

```
227 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
229   Возвращает AnimState->GetUserWidget()
231 Возвращает nullptr
```

<a id="sym-1584354"></a>

## UUMGSequencePlayer::InitializeRootInstance

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 234 · function

```
void UUMGSequencePlayer::InitializeRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

AST · строки 234–237

```
236 Вызывает ensureMsgf(false, TEXT("The legacy player should never initialize sequences: it only wraps already initialized ones."))
```

<a id="sym-1584355"></a>

## UUMGSequencePlayer::RemoveEvaluationData

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 239 · function

```
void UUMGSequencePlayer::RemoveEvaluationData()
```

AST · строки 239–245

```
241 Если (FWidgetAnimationState* AnimState = WidgetAnimationHandle.GetAnimationState())
243   Возвращает AnimState->RemoveEvaluationData()
```

<a id="sym-1584356"></a>

## UUMGSequencePlayer::TearDown

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 247 · function

```
void UUMGSequencePlayer::TearDown()
```

AST · строки 247–249

```
248 Пустое тело функции.
```

<a id="sym-1584357"></a>

## UUMGSequencePlayer::BeginDestroy

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 251 · function

```
void UUMGSequencePlayer::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Super::BeginDestroy()
```

<a id="sym-1584358"></a>

## UUMGSequencePlayer::OnSequenceFinishedPlaying

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 256 · function

```
UUMGSequencePlayer::FOnSequenceFinishedPlaying & UUMGSequencePlayer::OnSequenceFinishedPlaying()
```

Границы Ctags · строки 256–259

```
258 Возвращает OnSequenceFinishedPlayingEvent
```

<a id="sym-1584359"></a>

## UUMGSequencePlayer::BroadcastSequenceFinishedPlaying

Source/Runtime/UMG/Private/Animation/UMGSequencePlayer.cpp, строка 261 · function

```
void UUMGSequencePlayer::BroadcastSequenceFinishedPlaying()
```

Передаёт управление OnSequenceFinishedPlayingEvent.Broadcast с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает OnSequenceFinishedPlayingEvent.Broadcast(*this)
```

<a id="sym-1584360"></a>

## UUMGSequenceTickManager::UUMGSequenceTickManager

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 43 · function

```
UUMGSequenceTickManager::UUMGSequenceTickManager(const FObjectInitializer & Init)
```

AST · строки 43–47

```
44 Инициализирует — : Super(Init) , bIsTicking(false)
46 Пустое тело функции.
```

<a id="sym-1584361"></a>

## UUMGSequenceTickManager::Initialize

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 49 · function

```
void UUMGSequenceTickManager::Initialize(UObject * Owner)
```

AST · строки 49–63

```
51 Записывает в Linker значение UMovieSceneEntitySystemLinker::FindOrCreateLinker(Owner, UE::MovieScene::EEntitySystemLinkerRole::UMG, TEXT("UMGAnimationEntitySystemLinker"))
52 Вызывает check(Linker)
53 Записывает в Runner значение Linker->GetRunner()
55 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
56 Объявляет — FDelegateHandle PreTickHandle = SlateApp.OnPreTick().AddUObject(this, &UUMGSequenceTickManager::TickWidgetAnimations);
57 Вызывает check(PreTickHandle.IsValid())
58 Записывает в SlateApplicationPreTickHandle значение PreTickHandle
60 Объявляет — FDelegateHandle PostTickHandle = SlateApp.OnPostTick().AddUObject(this, &UUMGSequenceTickManager::HandleSlatePostTick);
61 Вызывает check(PostTickHandle.IsValid())
62 Записывает в SlateApplicationPostTickHandle значение PostTickHandle
```

<a id="sym-1584362"></a>

## UUMGSequenceTickManager::AddWidget

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 65 · function

```
void UUMGSequenceTickManager::AddWidget(UUserWidget * InWidget)
```

AST · строки 65–83

```
69 Объявляет — TWeakObjectPtr<UUserWidget> WeakWidget = InWidget;
71 Если (FSequenceTickManagerWidgetData* WidgetData = WeakUserWidgetData.Find(WeakWidget))
73   Записывает в WidgetData->bIsTicking значение true
75 Иначе
75   Если (bIsTicking)
77     Вызывает PendingUserWidgets.Add(InWidget)
79   Иначе
81     Вызывает WeakUserWidgetData.Add(WeakWidget, FSequenceTickManagerWidgetData())
```

<a id="sym-1584363"></a>

## UUMGSequenceTickManager::RemoveWidget

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 85 · function

```
void UUMGSequenceTickManager::RemoveWidget(UUserWidget * InWidget)
```

AST · строки 85–90

```
87 Вызывает ClearLatentActions(InWidget)
88 Объявляет — TWeakObjectPtr<UUserWidget> WeakWidget = InWidget;
89 Вызывает WeakUserWidgetData.Remove(WeakWidget)
```

<a id="sym-1584364"></a>

## UUMGSequenceTickManager::OnWidgetTicked

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 92 · function

```
void UUMGSequenceTickManager::OnWidgetTicked(UUserWidget * InWidget)
```

AST · строки 92–106

```
94 Если (FSequenceTickManagerWidgetData* WidgetData = WeakUserWidgetData.Find(InWidget))
96   Записывает в WidgetData->bIsTicking значение true
98 Иначе
98   Если (bIsTicking)
100     Вызывает PendingUserWidgets.Add(InWidget)
102   Иначе
104     Вызывает WeakUserWidgetData.Add(InWidget, FSequenceTickManagerWidgetData())
```

<a id="sym-1584365"></a>

## UUMGSequenceTickManager::BeginDestroy

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 108 · function

```
void UUMGSequenceTickManager::BeginDestroy()
```

AST · строки 108–124

```
110 Если (SlateApplicationPreTickHandle.IsValid())
112   Если (FSlateApplication::IsInitialized())
114     Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
115     Вызывает SlateApp.OnPreTick().Remove(SlateApplicationPreTickHandle)
116     Вызывает SlateApplicationPreTickHandle.Reset()
118     Вызывает SlateApp.OnPostTick().Remove(SlateApplicationPostTickHandle)
119     Вызывает SlateApplicationPostTickHandle.Reset()
123 Вызывает Super::BeginDestroy()
```

<a id="sym-1584366"></a>

## UUMGSequenceTickManager::TickWidgetAnimations

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 126 · function

```
void UUMGSequenceTickManager::TickWidgetAnimations(float DeltaSeconds)
```

AST · строки 126–221

```
128 Если (bIsTicking)
130   Завершает вызов без значения
133 Если (IsUnreachable() || HasAnyFlags(RF_BeginDestroyed) || Linker == nullptr || Linker->IsUnreachable() || Linker->HasAnyFlags(RF_BeginDestroyed))
136   Завершает вызов без значения
140 Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
142   Завершает вызов без значения
145 Объявляет — TGuardValue<bool> IsTickingGuard(bIsTicking, true);
155 Объявляет — const bool bIsCurrentlyEvaluating = Runner->IsCurrentlyEvaluating();
157 Вызывает SCOPE_CYCLE_UOBJECT(ContextScope, this)
160 Цикл — for (auto WidgetIter = WeakUserWidgetData.CreateIterator(); WidgetIter; ++WidgetIter)
162   Объявляет — UUserWidget* UserWidget = WidgetIter.Key().Get();
163   Объявляет — FSequenceTickManagerWidgetData& WidgetData = WidgetIter.Value();
165   Объявляет — const bool bRemoveWidget = TickWidgetAnimations(DeltaSeconds, UserWidget, WidgetData, bIsCurrentlyEvaluating);
166   Если (bRemoveWidget)
168     Вызывает WidgetIter.RemoveCurrent()
176 Цикл с условием — while (PendingUserWidgets.Num() > 0)
178   Объявляет — TArray<TObjectPtr<UUserWidget>> NewUserWidgets;
179   Вызывает Swap(PendingUserWidgets, NewUserWidgets)
181   Перебор — for (TObjectPtr<UUserWidget> NewWidget : NewUserWidgets)
183     Объявляет — FSequenceTickManagerWidgetData NewWidgetData;
185     Объявляет — const bool bRemoveWidget = TickWidgetAnimations(DeltaSeconds, NewWidget, NewWidgetData, bIsCurrentlyEvaluating);
186     Если (!bRemoveWidget)
188       Вызывает WeakUserWidgetData.Add(NewWidget, NewWidgetData)
192 Вызывает ensure(PendingUserWidgets.IsEmpty())
194 Вызывает ForceFlush()
196 Если (!Runner->IsCurrentlyEvaluating())
198   Цикл — for (auto WidgetIter = WeakUserWidgetData.CreateIterator(); WidgetIter; ++WidgetIter)
200     Объявляет — UUserWidget* UserWidget = WidgetIter.Key().Get();
201     Вызывает ensureMsgf(UserWidget, TEXT("Widget became null during animation tick!"))
203     Если (UserWidget)
206       Если (!UserWidget->IsAnyAnimationPlaying())
208         Вызывает UserWidget->UpdateCanTick()
209         Записывает в UserWidget->AnimationTickManager значение nullptr
210         Вызывает WidgetIter.RemoveCurrent()
213     Иначе
215       Вызывает WidgetIter.RemoveCurrent()
220 Вызывает WeakUserWidgetData.Shrink()
```

<a id="sym-1584367"></a>

## UUMGSequenceTickManager::TickWidgetAnimations

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 223 · function

```
bool UUMGSequenceTickManager::TickWidgetAnimations(float DeltaSeconds,UUserWidget * UserWidget,FSequenceTickManagerWidgetData & UserWidgetData,bool bIsCurrentlyEvaluating)
```

AST · строки 223–298

```
229 Записывает в UserWidgetData.bActionsAndAnimationTicked значение false
231 Если (!UserWidget)
234   Возвращает true
236 Иначе
236   Если (!UserWidget->IsConstructed())
238     Если (!bIsCurrentlyEvaluating)
241       Вызывает UserWidget->ConditionalTearDownAnimations()
242       Вызывает UserWidget->UpdateCanTick()
245       Если (!UserWidget->IsAnyAnimationPlaying())
249         Записывает в UserWidget->AnimationTickManager значение nullptr
252         Возвращает true
256   Иначе
256     Если (!UserWidgetData.bIsTicking)
264       Если (!bIsCurrentlyEvaluating)
266         Вызывает UserWidget->DisableAnimations()
274         Возвращает true
277     Иначе
279       Вызывает SCOPE_CYCLE_UOBJECT(WidgetContextScope, UserWidget)
281       Ветка препроцессора — #if WITH_EDITOR
282         Объявляет — const bool bTickAnimations = !UserWidget->IsDesignTime();
283         Ветка препроцессора — #else
284           Объявляет — const bool bTickAnimations = true;
286       Если (bTickAnimations && UserWidget->IsVisible())
288         Вызывает UserWidget->TickActionsAndAnimation(DeltaSeconds)
289         Записывает в UserWidgetData.bActionsAndAnimationTicked значение true
293       Записывает в UserWidgetData.bIsTicking значение false
297 Возвращает false
```

<a id="sym-1584368"></a>

## UUMGSequenceTickManager::ForceFlush

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 300 · function

```
void UUMGSequenceTickManager::ForceFlush()
```

AST · строки 300–304

```
302 Вызывает Runner->Flush(UE::UMG::GAnimationBudgetMs)
303 Вызывает RunLatentActions()
```

<a id="sym-1584369"></a>

## UUMGSequenceTickManager::HandleSlatePostTick

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 306 · function

```
void UUMGSequenceTickManager::HandleSlatePostTick(float DeltaSeconds)
```

AST · строки 306–322

```
309 Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
311   Завершает вызов без значения
315 Если (UE::UMG::GFlushUMGAnimationsAtEndOfFrame && Runner->HasQueuedUpdates() && !Runner->IsCurrentlyEvaluating())
317   Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_FlushEndOfFrameAnimations)
319   Вызывает Runner->Flush()
320   Вызывает RunLatentActions()
```

<a id="sym-1584370"></a>

## UUMGSequenceTickManager::AddLatentAction

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 324 · function

```
void UUMGSequenceTickManager::AddLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

Передаёт управление LatentActionManager.AddLatentAction с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает LatentActionManager.AddLatentAction(Delegate)
```

<a id="sym-1584371"></a>

## UUMGSequenceTickManager::ClearLatentActions

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 329 · function

```
void UUMGSequenceTickManager::ClearLatentActions(UObject * Object)
```

Передаёт управление LatentActionManager.ClearLatentActions с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает LatentActionManager.ClearLatentActions(Object)
```

<a id="sym-1584372"></a>

## UUMGSequenceTickManager::RunLatentActions

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 334 · function

```
void UUMGSequenceTickManager::RunLatentActions()
```

AST · строки 334–354

```
336 Если (!this->Runner->IsCurrentlyEvaluating())
338   Объявляет — int32 UpdateCount = this->Runner->GetQueuedUpdateCount();
339   Объявляет — uint64 SystemSerial = this->Linker->EntityManager.GetSystemSerial();
341   Вызывает LatentActionManager.RunLatentActions([this, &SystemSerial, &UpdateCount] { int32 NewUpdateCount = this->Runner->GetQueuedUpdateCount(); uint64 NewSystemSerial = this->Linker->EntityManager.GetSystemSerial(); if (NewUpdateCount != UpdateCount || NewSystemSerial != SystemSerial) { UpdateCount = NewUpdateCount; SystemSerial = NewSystemSerial; this->Runner->Flush(); } })
```

<a id="sym-1584373"></a>

## UUMGSequenceTickManager::RunLatentActions::__anon73d3a7820102

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 342 · function

```
UUMGSequenceTickManager::RunLatentActions::__anon73d3a7820102
```

Лямбда AST · строки 342–352

```
341 Захват лямбды — [this, &SystemSerial, &UpdateCount]
343 Объявляет — int32 NewUpdateCount = this->Runner->GetQueuedUpdateCount();
344 Объявляет — uint64 NewSystemSerial = this->Linker->EntityManager.GetSystemSerial();
345 Если (NewUpdateCount != UpdateCount || NewSystemSerial != SystemSerial)
347   Записывает в UpdateCount значение NewUpdateCount
348   Записывает в SystemSerial значение NewSystemSerial
350   Вызывает this->Runner->Flush()
```

<a id="sym-1584374"></a>

## UUMGSequenceTickManager::Get

Source/Runtime/UMG/Private/Animation/UMGSequenceTickManager.cpp, строка 356 · function

```
UUMGSequenceTickManager * UUMGSequenceTickManager::Get(UObject * PlaybackContext)
```

AST · строки 356–380

```
358 Объявляет — const TCHAR* TickManagerName = TEXT("GlobalUMGSequenceTickManager");
364 Объявляет — UObject* Owner = GEngine;
365 Если (!ensure(Owner))
369   Вызывает check(PlaybackContext != nullptr && PlaybackContext->GetWorld() != nullptr)
370   Записывает в Owner значение PlaybackContext->GetWorld()
373 Объявляет — UUMGSequenceTickManager* TickManager = FindObject<UUMGSequenceTickManager>(Owner, TickManagerName);
374 Если (!TickManager)
376   Записывает в TickManager значение NewObject<UUMGSequenceTickManager>(Owner, TickManagerName)
377   Вызывает TickManager->Initialize(Owner)
379 Возвращает TickManager
```

<a id="sym-1584375"></a>

## UWidgetAnimation::UWidgetAnimation

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 32 · function

```
UWidgetAnimation::UWidgetAnimation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–38

```
33 Инициализирует — : Super(ObjectInitializer) , MovieScene(nullptr)
36 Записывает в bParentContextsAreSignificant значение false
37 Записывает в bLegacyFinishOnStop значение true
```

<a id="sym-1584376"></a>

## UWidgetAnimation::PostLoad

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 43 · function

```
void UWidgetAnimation::PostLoad()
```

AST · строки 43–80

```
45 Если (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::FinishUMGEvaluation)
47   Записывает в bLegacyFinishOnStop значение false
50 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LevelSequenceUpgradeDynamicBindings)
52   Объявляет — bool bConvertedDynamicBinding = false;
53   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
55     Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
56     Если (Possessable.DynamicBinding_DEPRECATED.Function)
58       Записывает в bConvertedDynamicBinding значение true
60       Перебор — for (FWidgetAnimationBinding& Binding : AnimationBindings)
62         Если (Binding.AnimationGuid == Possessable.GetGuid())
64           Записывает в Binding.DynamicBinding значение Possessable.DynamicBinding_DEPRECATED
65           Записывает в Possessable.DynamicBinding_DEPRECATED значение FMovieSceneDynamicBinding()
66           Выходит из ближайшего цикла или switch — break;
71   Ветка препроцессора — #if WITH_EDITOR
72     Если (bConvertedDynamicBinding && FixupWidgetDynamicBindingsEvent.IsBound())
74       Вызывает FixupWidgetDynamicBindingsEvent.Broadcast(this)
79 Вызывает Super::PostLoad()
```

<a id="sym-1584377"></a>

## UWidgetAnimation::GetNullAnimation

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 88 · function

```
UWidgetAnimation * UWidgetAnimation::GetNullAnimation()
```

AST · строки 88–103

```
90 Объявляет — static UWidgetAnimation* NullAnimation = nullptr;
92 Если (!NullAnimation)
94   Записывает в NullAnimation значение NewObject<UWidgetAnimation>(GetTransientPackage(), NAME_None)
95   Вызывает NullAnimation->AddToRoot()
96   Записывает в NullAnimation->MovieScene значение NewObject<UMovieScene>(NullAnimation, FName("No Animation"))
97   Вызывает NullAnimation->MovieScene->AddToRoot()
99   Вызывает NullAnimation->MovieScene->SetDisplayRate(FFrameRate(20, 1))
102 Возвращает NullAnimation
```

<a id="sym-1584378"></a>

## UWidgetAnimation::SetDisplayLabel

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 105 · function

```
void UWidgetAnimation::SetDisplayLabel(const FString & InDisplayLabel)
```

Выполняет присваивание DisplayLabel из InDisplayLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в DisplayLabel значение InDisplayLabel
```

<a id="sym-1584379"></a>

## UWidgetAnimation::GetDisplayName

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 110 · function

```
FText UWidgetAnimation::GetDisplayName() const
```

AST · строки 110–114

```
112 Объявляет — const bool bHasDisplayLabel = !DisplayLabel.IsEmpty();
113 Возвращает bHasDisplayLabel ? FText::FromString(DisplayLabel) : Super::GetDisplayName()
```

<a id="sym-1584380"></a>

## UWidgetAnimation::IsTrackSupportedImpl

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 116 · function

```
ETrackSupport UWidgetAnimation::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 116–127

```
118 Если (InTrackClass == UMovieSceneAudioTrack::StaticClass() || InTrackClass == UMovieSceneEventTrack::StaticClass() || InTrackClass == UMovieSceneMaterialParameterCollectionTrack::StaticClass() || InTrackClass == UMovieSceneTimeWarpTrack::StaticClass())
123   Возвращает ETrackSupport::Supported
126 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-1584381"></a>

## UWidgetAnimation::IsFilterSupportedImpl

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 129 · function

```
bool UWidgetAnimation::IsFilterSupportedImpl(const FString & InFilterName) const
```

AST · строки 129–142

```
131 Объявляет — static const TArray<FString> SupportedFilters = { TEXT("Audio"), TEXT("Event"), TEXT("Keyed"), TEXT("Folder"), TEXT("Group"), TEXT("TimeDilation"), TEXT("TimeWarp"), TEXT("Unbound") };
141 Возвращает SupportedFilters.Contains(InFilterName)
```

<a id="sym-1584382"></a>

## UWidgetAnimation::GetCustomBrushForBinding

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 144 · function

```
const FSlateBrush * UWidgetAnimation::GetCustomBrushForBinding(FGuid BindingID) const
```

AST · строки 144–157

```
146 Перебор — for (const FWidgetAnimationBinding& Binding : AnimationBindings)
148   Если (Binding.AnimationGuid == BindingID)
150     Если (Binding.DynamicBinding.Function)
152       Возвращает FAppStyle::GetBrush("Sequencer.DynamicBindingIconOverlay")
156 Возвращает nullptr
```

<a id="sym-1584383"></a>

## UWidgetAnimation::IterateDynamicBindings

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 160 · function

```
void UWidgetAnimation::IterateDynamicBindings(TFunction<void (const FGuid &,FMovieSceneDynamicBinding &)> InCallback)
```

AST · строки 160–166

```
162 Перебор — for (FWidgetAnimationBinding& AnimationBinding : AnimationBindings)
164   Вызывает InCallback(AnimationBinding.AnimationGuid, AnimationBinding.DynamicBinding)
```

<a id="sym-1584384"></a>

## UWidgetAnimation::GetStartTime

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 170 · function

```
float UWidgetAnimation::GetStartTime() const
```

AST · строки 170–173

```
172 Возвращает static_cast<float>(MovieScene->GetPlaybackRange().GetLowerBoundValue() / MovieScene->GetTickResolution())
```

<a id="sym-1584385"></a>

## UWidgetAnimation::GetEndTime

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 175 · function

```
float UWidgetAnimation::GetEndTime() const
```

AST · строки 175–178

```
177 Возвращает static_cast<float>(MovieScene->GetPlaybackRange().GetUpperBoundValue() / MovieScene->GetTickResolution())
```

<a id="sym-1584386"></a>

## UWidgetAnimation::BindToAnimationStarted

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 180 · function

```
void UWidgetAnimation::BindToAnimationStarted(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

AST · строки 180–186

```
182 Если (ensure(Widget))
184   Вызывает Widget->BindToAnimationStarted(this, Delegate)
```

<a id="sym-1584387"></a>

## UWidgetAnimation::UnbindFromAnimationStarted

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 188 · function

```
void UWidgetAnimation::UnbindFromAnimationStarted(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

AST · строки 188–194

```
190 Если (ensure(Widget))
192   Вызывает Widget->UnbindFromAnimationStarted(this, Delegate)
```

<a id="sym-1584388"></a>

## UWidgetAnimation::UnbindAllFromAnimationStarted

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 196 · function

```
void UWidgetAnimation::UnbindAllFromAnimationStarted(UUserWidget * Widget)
```

AST · строки 196–202

```
198 Если (ensure(Widget))
200   Вызывает Widget->UnbindAllFromAnimationStarted(this)
```

<a id="sym-1584389"></a>

## UWidgetAnimation::BindToAnimationFinished

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 204 · function

```
void UWidgetAnimation::BindToAnimationFinished(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

AST · строки 204–210

```
206 Если (ensure(Widget))
208   Вызывает Widget->BindToAnimationFinished(this, Delegate)
```

<a id="sym-1584390"></a>

## UWidgetAnimation::UnbindFromAnimationFinished

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 212 · function

```
void UWidgetAnimation::UnbindFromAnimationFinished(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

AST · строки 212–218

```
214 Если (ensure(Widget))
216   Вызывает Widget->UnbindFromAnimationFinished(this, Delegate)
```

<a id="sym-1584391"></a>

## UWidgetAnimation::UnbindAllFromAnimationFinished

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 220 · function

```
void UWidgetAnimation::UnbindAllFromAnimationFinished(UUserWidget * Widget)
```

AST · строки 220–226

```
222 Если (ensure(Widget))
224   Вызывает Widget->UnbindAllFromAnimationFinished(this)
```

<a id="sym-1584392"></a>

## UWidgetAnimation::BindPossessableObject

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 233 · function

```
void UWidgetAnimation::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 233–278

```
235 Объявляет — UUserWidget* PreviewWidget = CastChecked<UUserWidget>(Context);
238 Если (&PossessedObject == PreviewWidget)
240   Объявляет — FWidgetAnimationBinding NewBinding;
242   Записывает в NewBinding.AnimationGuid значение ObjectId
243   Записывает в NewBinding.WidgetName значение PossessedObject.GetFName()
244   Записывает в NewBinding.bIsRootWidget значение true
247   Вызывает AnimationBindings.Add(NewBinding)
248   Завершает вызов без значения
251 Объявляет — UPanelSlot* PossessedSlot = Cast<UPanelSlot>(&PossessedObject);
253 Если ((PossessedSlot != nullptr) && (PossessedSlot->Content != nullptr))
257   Объявляет — FWidgetAnimationBinding NewBinding;
259   Записывает в NewBinding.AnimationGuid значение ObjectId
260   Записывает в NewBinding.SlotWidgetName значение PossessedSlot->GetFName()
261   Записывает в NewBinding.WidgetName значение PossessedSlot->Content->GetFName()
262   Записывает в NewBinding.bIsRootWidget значение false
265   Вызывает AnimationBindings.Add(NewBinding)
267 Иначе
267   Если (PossessedSlot == nullptr)
269     Объявляет — FWidgetAnimationBinding NewBinding;
271     Записывает в NewBinding.AnimationGuid значение ObjectId
272     Записывает в NewBinding.WidgetName значение PossessedObject.GetFName()
273     Записывает в NewBinding.bIsRootWidget значение false
276     Вызывает AnimationBindings.Add(NewBinding)
```

<a id="sym-1584393"></a>

## UWidgetAnimation::CanPossessObject

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 281 · function

```
bool UWidgetAnimation::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

AST · строки 281–304

```
283 Если (InPlaybackContext == nullptr)
285   Возвращает false
288 Объявляет — UUserWidget* PreviewWidget = CastChecked<UUserWidget>(InPlaybackContext);
290 Если (&Object == PreviewWidget)
292   Возвращает true
295 Объявляет — UPanelSlot* Slot = Cast<UPanelSlot>(&Object);
297 Если ((Slot != nullptr) && (Slot->Content == nullptr))
300   Возвращает false
303 Возвращает (Object.IsA<UVisual>() && Object.IsIn(PreviewWidget))
```

<a id="sym-1584394"></a>

## UWidgetAnimation::LocateBoundObjects

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 306 · function

```
void UWidgetAnimation::LocateBoundObjects(const FGuid & ObjectId,const UE::UniversalObjectLocator::FResolveParams & ResolveParams,TSharedPtr<const FSharedPlaybackState> SharedPlaybackState,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 306–331

```
308 Если (ResolveParams.Context == nullptr)
310   Завершает вызов без значения
313 Объявляет — UUserWidget* PreviewWidget = CastChecked<UUserWidget>(ResolveParams.Context);
314 Если (PreviewWidget->WidgetTree == nullptr)
316   Завершает вызов без значения
319 Перебор — for (const FWidgetAnimationBinding& Binding : AnimationBindings)
321   Если (Binding.AnimationGuid == ObjectId)
323     Объявляет — UObject* FoundObject = Binding.FindRuntimeObject(*PreviewWidget->WidgetTree, *PreviewWidget, this, SharedPlaybackState);
325     Если (FoundObject)
327       Вызывает OutObjects.Add(FoundObject)
```

<a id="sym-1584395"></a>

## UWidgetAnimation::GetMovieScene

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 333 · function

```
UMovieScene * UWidgetAnimation::GetMovieScene() const
```

AST · строки 333–336

```
335 Возвращает MovieScene
```

<a id="sym-1584396"></a>

## UWidgetAnimation::CreateDirectorInstance

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 338 · function

```
UObject * UWidgetAnimation::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

AST · строки 338–348

```
341 Объявляет — UUserWidget* WidgetContext = CastChecked<UUserWidget>(SharedPlaybackState->GetPlaybackContext(), ECastCheckedType::NullAllowed);
342 Если (!WidgetContext)
344   Возвращает nullptr
347 Возвращает WidgetContext
```

<a id="sym-1584397"></a>

## UWidgetAnimation::GetParentObject

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 350 · function

```
UObject * UWidgetAnimation::GetParentObject(UObject * Object) const
```

AST · строки 350–363

```
352 Объявляет — UPanelSlot* Slot = Cast<UPanelSlot>(Object);
354 Если (Slot != nullptr)
359   Возвращает Slot->Content
362 Возвращает nullptr
```

<a id="sym-1584398"></a>

## UWidgetAnimation::UnbindPossessableObjects

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 365 · function

```
void UWidgetAnimation::UnbindPossessableObjects(const FGuid & ObjectId)
```

AST · строки 365–374

```
368 Вызывает Modify()
371 Вызывает AnimationBindings.RemoveAll([&](const FWidgetAnimationBinding& Binding) { return Binding.AnimationGuid == ObjectId; })
```

<a id="sym-1584399"></a>

## UWidgetAnimation::UnbindPossessableObjects::__anon1e1774fe0102

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 371 · function

```
UWidgetAnimation::UnbindPossessableObjects::__anon1e1774fe0102(const FWidgetAnimationBinding& Binding)
```

Лямбда AST · строки 371–373

```
371 Захват лямбды — [&]
372 Возвращает Binding.AnimationGuid == ObjectId
```

<a id="sym-1584400"></a>

## UWidgetAnimation::RemoveBinding

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 376 · function

```
void UWidgetAnimation::RemoveBinding(const UObject & PossessedObject)
```

AST · строки 376–394

```
378 Вызывает Modify()
380 Объявляет — FName WidgetName = PossessedObject.GetFName();
381 Объявляет — FName SlotWidgetName = NAME_None;
383 Объявляет — const UPanelSlot* PossessedSlot = Cast<UPanelSlot>(&PossessedObject);
385 Если ((PossessedSlot != nullptr) && (PossessedSlot->Content != nullptr))
387   Записывает в SlotWidgetName значение PossessedSlot->GetFName()
388   Записывает в WidgetName значение PossessedSlot->Content->GetFName()
391 Вызывает AnimationBindings.RemoveAll([&](const FWidgetAnimationBinding& Binding) { return Binding.WidgetName.IsEqual(WidgetName) && Binding.SlotWidgetName.IsEqual(SlotWidgetName); })
```

<a id="sym-1584401"></a>

## UWidgetAnimation::RemoveBinding::__anon1e1774fe0202

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 391 · function

```
UWidgetAnimation::RemoveBinding::__anon1e1774fe0202(const FWidgetAnimationBinding& Binding)
```

Лямбда AST · строки 391–393

```
391 Захват лямбды — [&]
392 Возвращает Binding.WidgetName.IsEqual(WidgetName) && Binding.SlotWidgetName.IsEqual(SlotWidgetName)
```

<a id="sym-1584402"></a>

## UWidgetAnimation::RemoveBinding

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 396 · function

```
void UWidgetAnimation::RemoveBinding(const FWidgetAnimationBinding & Binding)
```

AST · строки 396–401

```
398 Вызывает Modify()
400 Вызывает AnimationBindings.Remove(Binding)
```

<a id="sym-1584403"></a>

## UWidgetAnimation::IsPostLoadThreadSafe

Source/Runtime/UMG/Private/Animation/WidgetAnimation.cpp, строка 403 · function

```
bool UWidgetAnimation::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–406

```
405 Возвращает true
```

<a id="sym-1584404"></a>

## FWidgetAnimationBinding::FindRuntimeObject

Source/Runtime/UMG/Private/Animation/WidgetAnimationBinding.cpp, строка 15 · function

```
UObject * FWidgetAnimationBinding::FindRuntimeObject(const UWidgetTree & WidgetTree,UUserWidget & UserWidget) const
```

Возвращает результат FindRuntimeObject с аргументами WidgetTree, UserWidget, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FindRuntimeObject(WidgetTree, UserWidget, nullptr, nullptr)
```

<a id="sym-1584405"></a>

## FWidgetAnimationBinding::FindRuntimeObject

Source/Runtime/UMG/Private/Animation/WidgetAnimationBinding.cpp, строка 20 · function

```
UObject * FWidgetAnimationBinding::FindRuntimeObject(const UWidgetTree & WidgetTree,UUserWidget & UserWidget,const UMovieSceneSequence * Sequence,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 20–53

```
22 Если (Sequence && SharedPlaybackState && DynamicBinding.Function)
24   Объявляет — FMovieSceneDynamicBindingResolveResult ResolveResult = FMovieSceneDynamicBindingInvoker::ResolveDynamicBinding(SharedPlaybackState.ToSharedRef(), const_cast<UMovieSceneSequence*>(Sequence), MovieSceneSequenceID::Root, AnimationGuid, DynamicBinding);
25   Перебор — for (TObjectPtr<UObject> Object : ResolveResult.Objects)
27     Если (Object.Get())
29       Возвращает Object.Get()
34 Если (bIsRootWidget)
36   Возвращает &UserWidget
39 Объявляет — UObject* FoundObject = WidgetTree.FindWidget(*WidgetName.ToString());
41 Если (FoundObject && (SlotWidgetName != NAME_None))
44   Объявляет — UWidget* WidgetObject = CastChecked<UWidget>(FoundObject);
46   Если (WidgetObject->Slot)
48     Записывает в FoundObject значение WidgetObject->Slot
52 Возвращает FoundObject
```

<a id="sym-1584406"></a>

## UWidgetAnimationDelegateBinding::UWidgetAnimationDelegateBinding

Source/Runtime/UMG/Private/Animation/WidgetAnimationDelegateBinding.cpp, строка 11 · function

```
UWidgetAnimationDelegateBinding::UWidgetAnimationDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1584407"></a>

## UWidgetAnimationDelegateBinding::BindDynamicDelegates

Source/Runtime/UMG/Private/Animation/WidgetAnimationDelegateBinding.cpp, строка 16 · function

```
void UWidgetAnimationDelegateBinding::BindDynamicDelegates(UObject * InInstance) const
```

AST · строки 16–42

```
18 Если (UUserWidget* InUserWidget = Cast<UUserWidget>(InInstance))
20   Цикл — for (int32 BindIndex = 0; BindIndex < WidgetAnimationDelegateBindings.Num(); ++BindIndex)
22     Объявляет — const FBlueprintWidgetAnimationDelegateBinding& Binding = WidgetAnimationDelegateBindings[BindIndex];
24     Объявляет — FObjectProperty* AnimationProp = FindFProperty<FObjectProperty>(InUserWidget->GetClass(), Binding.AnimationToBind);
25     Если (AnimationProp)
27       Объявляет — UWidgetAnimation* AnimationPropData = Cast<UWidgetAnimation>(AnimationProp->GetObjectPropertyValue_InContainer(InUserWidget));
28       Если (ensure(AnimationPropData))
30         Объявляет — FWidgetAnimationDynamicEvent Delegate;
31         Вызывает Delegate.BindUFunction(InUserWidget, Binding.FunctionNameToBind)
33         Вызывает InUserWidget->BindToAnimationEvent(AnimationPropData, Delegate, Binding.Action, Binding.UserTag)
36     Иначе
38       Вызывает UE_LOGF(LogUMG, Error, "Unable to find Animation %ls on Widget Class '%ls', was the animation deleted?", *Binding.AnimationToBind.ToString(), *InUserWidget->GetClass()->GetName())
```

<a id="sym-1584408"></a>

## FWidgetAnimationHandle::FWidgetAnimationHandle

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 13 · function

```
FWidgetAnimationHandle::FWidgetAnimationHandle()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1584409"></a>

## FWidgetAnimationHandle::FWidgetAnimationHandle

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 17 · function

```
FWidgetAnimationHandle::FWidgetAnimationHandle(TSharedPtr<FWidgetAnimationState> InState)
```

AST · строки 17–20

```
18 Инициализирует — : WeakState(InState)
19 Пустое тело функции.
```

<a id="sym-1584410"></a>

## FWidgetAnimationHandle::IsValid

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 22 · function

```
bool FWidgetAnimationHandle::IsValid() const
```

Возвращает результат WeakState.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает WeakState.IsValid()
```

<a id="sym-1584411"></a>

## FWidgetAnimationHandle::GetSequencePlayer

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 27 · function

```
UUMGSequencePlayer * FWidgetAnimationHandle::GetSequencePlayer() const
```

AST · строки 27–34

```
29 Если (FWidgetAnimationState* State = GetAnimationState())
31   Возвращает State->GetOrCreateLegacyPlayer()
33 Возвращает nullptr
```

<a id="sym-1584412"></a>

## FWidgetAnimationHandle::GetAnimationState

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 36 · function

```
FWidgetAnimationState * FWidgetAnimationHandle::GetAnimationState() const
```

AST · строки 36–39

```
38 Возвращает WeakState.Pin().Get()
```

<a id="sym-1584413"></a>

## FWidgetAnimationHandle::PinAnimationState

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 41 · function

```
TSharedPtr<FWidgetAnimationState> FWidgetAnimationHandle::PinAnimationState() const
```

Возвращает результат WeakState.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает WeakState.Pin()
```

<a id="sym-1584414"></a>

## FWidgetAnimationHandle::GetUserTag

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 46 · function

```
FName FWidgetAnimationHandle::GetUserTag() const
```

AST · строки 46–53

```
48 Если (FWidgetAnimationState* State = GetAnimationState())
50   Возвращает State->GetUserTag()
52 Возвращает NAME_None
```

<a id="sym-1584415"></a>

## FWidgetAnimationHandle::SetUserTag

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 55 · function

```
void FWidgetAnimationHandle::SetUserTag(FName InUserTag)
```

AST · строки 55–61

```
57 Если (FWidgetAnimationState* State = GetAnimationState())
59   Вызывает State->SetUserTag(InUserTag)
```

<a id="sym-1584416"></a>

## UWidgetAnimationHandleFunctionLibrary::GetUserTag

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 63 · function

```
FName UWidgetAnimationHandleFunctionLibrary::GetUserTag(const FWidgetAnimationHandle & Target)
```

Возвращает результат Target.GetUserTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Target.GetUserTag()
```

<a id="sym-1584417"></a>

## UWidgetAnimationHandleFunctionLibrary::SetUserTag

Source/Runtime/UMG/Private/Animation/WidgetAnimationHandle.cpp, строка 68 · function

```
void UWidgetAnimationHandleFunctionLibrary::SetUserTag(FWidgetAnimationHandle & Target,FName InUserTag)
```

Передаёт управление Target.SetUserTag с аргументами InUserTag. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Target.SetUserTag(InUserTag)
```

<a id="sym-1584418"></a>

## UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationProxyObject

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 14 · function

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationProxyObject(UUMGSequencePlayer * & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

AST · строки 14–27

```
23 Объявляет — FWidgetAnimationHandle Unused;
24 Объявляет — UWidgetAnimationPlayCallbackProxy* Proxy = NewPlayAnimationProxyObject(Unused, Widget, InAnimation, StartAtTime, NumLoopsToPlay, PlayMode, PlaybackSpeed);
25 Записывает в Result значение Proxy->WidgetAnimationHandle.GetSequencePlayer()
26 Возвращает Proxy
```

<a id="sym-1584419"></a>

## UWidgetAnimationPlayCallbackProxy::NewPlayAnimationProxyObject

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 29 · function

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::NewPlayAnimationProxyObject(FWidgetAnimationHandle & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

AST · строки 29–43

```
38 Объявляет — UWidgetAnimationPlayCallbackProxy* Proxy = NewObject<UWidgetAnimationPlayCallbackProxy>();
39 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
40 Вызывает Proxy->ExecutePlayAnimation(Widget, InAnimation, StartAtTime, NumLoopsToPlay, PlayMode, PlaybackSpeed)
41 Записывает в Result значение Proxy->WidgetAnimationHandle
42 Возвращает Proxy
```

<a id="sym-1584420"></a>

## UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationTimeRangeProxyObject

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 45 · function

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationTimeRangeProxyObject(UUMGSequencePlayer * & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,float EndAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

AST · строки 45–59

```
55 Объявляет — FWidgetAnimationHandle Unused;
56 Объявляет — UWidgetAnimationPlayCallbackProxy* Proxy = NewPlayAnimationTimeRangeProxyObject(Unused, Widget, InAnimation, StartAtTime, EndAtTime, NumLoopsToPlay, PlayMode, PlaybackSpeed);
57 Записывает в Result значение Proxy->WidgetAnimationHandle.GetSequencePlayer()
58 Возвращает Proxy
```

<a id="sym-1584421"></a>

## UWidgetAnimationPlayCallbackProxy::NewPlayAnimationTimeRangeProxyObject

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 61 · function

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::NewPlayAnimationTimeRangeProxyObject(FWidgetAnimationHandle & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,float EndAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

AST · строки 61–76

```
71 Объявляет — UWidgetAnimationPlayCallbackProxy* Proxy = NewObject<UWidgetAnimationPlayCallbackProxy>();
72 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
73 Вызывает Proxy->ExecutePlayAnimationTimeRange(Widget, InAnimation, StartAtTime, EndAtTime, NumLoopsToPlay, PlayMode, PlaybackSpeed)
74 Записывает в Result значение Proxy->WidgetAnimationHandle
75 Возвращает Proxy
```

<a id="sym-1584422"></a>

## UWidgetAnimationPlayCallbackProxy::UWidgetAnimationPlayCallbackProxy

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 78 · function

```
UWidgetAnimationPlayCallbackProxy::UWidgetAnimationPlayCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 78–81

```
79 Инициализирует — : Super(ObjectInitializer)
80 Пустое тело функции.
```

<a id="sym-1584423"></a>

## UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimation

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 83 · function

```
void UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimation(UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

AST · строки 83–96

```
85 Если (!Widget)
87   Завершает вызов без значения
90 Записывает в WidgetAnimationHandle значение Widget->PlayAnimation(InAnimation, StartAtTime, NumLoopsToPlay, PlayMode, PlaybackSpeed)
91 Объявляет — FWidgetAnimationState* State = WidgetAnimationHandle.GetAnimationState();
92 Если (State)
94   Записывает в OnFinishedHandle значение State->GetOnWidgetAnimationFinished().AddUObject(this, &UWidgetAnimationPlayCallbackProxy::OnSequenceFinished)
```

<a id="sym-1584424"></a>

## UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimationTimeRange

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 98 · function

```
void UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimationTimeRange(UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,float EndAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

AST · строки 98–111

```
100 Если (!Widget)
102   Завершает вызов без значения
105 Записывает в WidgetAnimationHandle значение Widget->PlayAnimationTimeRange(InAnimation, StartAtTime, EndAtTime, NumLoopsToPlay, PlayMode, PlaybackSpeed)
106 Объявляет — FWidgetAnimationState* State = WidgetAnimationHandle.GetAnimationState();
107 Если (State)
109   Записывает в OnFinishedHandle значение State->GetOnWidgetAnimationFinished().AddUObject(this, &UWidgetAnimationPlayCallbackProxy::OnSequenceFinished)
```

<a id="sym-1584425"></a>

## UWidgetAnimationPlayCallbackProxy::OnSequenceFinished

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 113 · function

```
void UWidgetAnimationPlayCallbackProxy::OnSequenceFinished(FWidgetAnimationState & State)
```

AST · строки 113–119

```
115 Вызывает State.GetOnWidgetAnimationFinished().Remove(OnFinishedHandle)
118 Объявляет — FTSTicker::FDelegateHandle TickerHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UWidgetAnimationPlayCallbackProxy::OnAnimationFinished));
```

<a id="sym-1584426"></a>

## UWidgetAnimationPlayCallbackProxy::OnAnimationFinished

Source/Runtime/UMG/Private/Animation/WidgetAnimationPlayCallbackProxy.cpp, строка 122 · function

```
bool UWidgetAnimationPlayCallbackProxy::OnAnimationFinished(float)
```

AST · строки 122–128

```
124 Вызывает Finished.Broadcast()
127 Возвращает false
```

<a id="sym-1584427"></a>

## UE::UMG::FUMGLegacyPlayerProvider::FUMGLegacyPlayerProvider

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 44 · function

```
UE::UMG::FUMGLegacyPlayerProvider::FUMGLegacyPlayerProvider(FWidgetAnimationState * InState)
```

AST · строки 44–48

```
45 Инициализирует — : State(InState)
47 Вызывает check(State)
```

<a id="sym-1584428"></a>

## UE::UMG::FUMGLegacyPlayerProvider::CreateLegacyPlayer

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 50 · function

```
IMovieScenePlayer * UE::UMG::FUMGLegacyPlayerProvider::CreateLegacyPlayer(TSharedRef<UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

Возвращает результат State->GetOrCreateLegacyPlayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает State->GetOrCreateLegacyPlayer()
```

<a id="sym-1584429"></a>

## FWidgetAnimationState::FWidgetAnimationState

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 58 · function

```
FWidgetAnimationState::FWidgetAnimationState()
```

AST · строки 58–66

```
60 Записывает в UserTag значение NAME_None
61 Записывает в BlockedDeltaTimeCompensation значение 0.f
62 Записывает в bRestoreState значение false
63 Записывает в bIsBeginningPlay значение false
64 Записывает в bIsStopping значение false
65 Записывает в bIsPendingDelete значение false
```

<a id="sym-1584430"></a>

## FWidgetAnimationState::Initialize

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 68 · function

```
void FWidgetAnimationState::Initialize(UWidgetAnimation * InAnimation,UUserWidget * InUserWidget)
```

AST · строки 68–129

```
70 Объявляет — using namespace UE::UMG;
71 Объявляет — using namespace UE::MovieScene;
73 Вызывает check(InAnimation && InUserWidget)
75 Записывает в Animation значение InAnimation
76 Записывает в WeakUserWidget значение InUserWidget
78 Вызывает check(InUserWidget->AnimationTickManager)
80 Объявляет — const bool bNeedsLegacyPlayer = NeedsLegacyPlayer();
81 Объявляет — const bool bNeedsPrivateLinker = EnumHasAnyFlags(InAnimation->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation);
83 Объявляет — UMovieSceneEntitySystemLinker* Linker = InUserWidget->AnimationTickManager->GetLinker();
84 Если (bNeedsPrivateLinker)
86   Записывает в Linker значение UMovieSceneEntitySystemLinker::CreateLinker(InUserWidget->GetWorld(), UE::MovieScene::EEntitySystemLinkerRole::UMG)
87   Записывает в PrivateLinker значение Linker
90 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
91 Объявляет — FRootInstanceHandle RootInstanceHandle = InstanceRegistry->AllocateRootInstance(*InAnimation, InUserWidget);
93 Объявляет — FSequenceInstance& RootInstance = InstanceRegistry->MutateInstance(RootInstanceHandle);
94 Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = RootInstance.GetSharedPlaybackState();
95 Записывает в WeakPlaybackState значение SharedPlaybackState
97 Вызывает SharedPlaybackState->AddCapability<FMovieSceneEvaluationState>()
101 Объявляет — const bool bUseStrongDirectorCache = false;
102 Вызывает SharedPlaybackState->AddCapability<FSequenceDirectorPlaybackCapability>(bUseStrongDirectorCache)
104 Если (bNeedsLegacyPlayer)
106   Вызывает GetOrCreateLegacyPlayer()
107   Вызывает check(LegacyPlayer)
108   Вызывает SharedPlaybackState->AddCapability<FPlayerIndexPlaybackCapability>(LegacyPlayer->GetUniqueIndex())
110 Иначе
112   Вызывает SharedPlaybackState->AddCapability<FUMGLegacyPlayerProvider>(this)
115 Вызывает RootInstance.Initialize()
118 Вызывает PlaybackManager.Initialize(InAnimation)
119 Вызывает PlaybackManager.SetDissectLooping(EMovieSceneLoopDissection::DissectOne)
121 Ветка препроцессора — #if !NO_LOGGING
122   Если (UE::UMG::GVarAnimationDetailedLogging)
124     Вызывает UE_LOGF(LogUMG, Log, "Animation: Initializing '%ls' playing on '%ls' (%p), instance [%d]%ls", *GetNameSafe(Animation), *GetNameSafe(InUserWidget), InUserWidget, RootInstanceHandle.InstanceID, (LegacyPlayer ? TEXT(", with legacy player") : TEXT("")))
```

<a id="sym-1584431"></a>

## FWidgetAnimationState::NeedsLegacyPlayer

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 131 · function

```
bool FWidgetAnimationState::NeedsLegacyPlayer() const
```

AST · строки 131–164

```
133 Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
134 Если (!UserWidget)
136   Возвращает false
139 Объявляет — const ERequiresLegacyPlayer Requirement = UserWidget->GetLegacyPlayerRequirement();
140 Если (Requirement == ERequiresLegacyPlayer::AutoDetect)
147   Объявляет — UClass* CurrentClass = UserWidget->GetClass();
148   Цикл с условием — while (CurrentClass && CurrentClass != UUserWidget::StaticClass())
150     Если (EnumHasAnyFlags(CurrentClass->GetClassFlags(), CLASS_Native))
152       Возвращает true
155     Записывает в CurrentClass значение CurrentClass->GetSuperClass()
158   Возвращает false
160 Иначе
162   Возвращает Requirement == ERequiresLegacyPlayer::Yes
```

<a id="sym-1584432"></a>

## FWidgetAnimationState::FlushIfPrivateLinker

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 166 · function

```
void FWidgetAnimationState::FlushIfPrivateLinker()
```

AST · строки 166–175

```
168 Объявляет — using namespace UE::MovieScene;
170 Если (PrivateLinker)
172   Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> EntitySystemRunner = PrivateLinker->GetRunner();
173   Вызывает EntitySystemRunner->Flush()
```

<a id="sym-1584433"></a>

## FWidgetAnimationState::Tick

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 177 · function

```
void FWidgetAnimationState::Tick(float InDeltaSeconds)
```

AST · строки 177–289

```
179 Объявляет — using namespace UE::MovieScene;
181 Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
182 Объявляет — TSharedPtr<FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin();
183 Если (!UserWidget || !SharedPlaybackState)
185   Ветка препроцессора — #if !NO_LOGGING
186     Если (UE::UMG::GVarAnimationDetailedLogging)
188       Вызывает UE_LOGF(LogUMG, Log, "Animation: Ticking '%ls' on '%ls' (%p) aborted, invalid state.", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
192   Завершает вызов без значения
195 Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> EntitySystemRunner = SharedPlaybackState->GetRunner();
196 Если (!EntitySystemRunner)
198   Ветка препроцессора — #if !NO_LOGGING
199     Если (UE::UMG::GVarAnimationDetailedLogging)
201       Вызывает UE_LOGF(LogUMG, Log, "Animation: Ticking '%ls' on '%ls' (%p) aborted, shared playback state has no runner.", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
205   Завершает вызов без значения
208 Если (bIsStopping || bIsBeginningPlay)
210   Завершает вызов без значения
213 Если (EntitySystemRunner->IsCurrentlyEvaluating())
215   Обновляет BlockedDeltaTimeCompensation операцией += с InDeltaSeconds
216   Завершает вызов без значения
219 Объявляет — const EMovieScenePlayerStatus::Type PreviousPlaybackStatus = PlaybackManager.GetPlaybackStatus();
220 Если (PreviousPlaybackStatus == EMovieScenePlayerStatus::Playing)
223   Если (const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy())
225     Вызывает PlaybackManager.SetPlaybackTimeTransform(Hierarchy->GetRootTransform())
229   Объявляет — FMovieScenePlaybackManager::FContexts TickContexts;
230   Вызывает PlaybackManager.Update(InDeltaSeconds, TickContexts)
232   Объявляет — const EMovieScenePlayerStatus::Type NextPlaybackStatus = PlaybackManager.GetPlaybackStatus();
233   Объявляет — const bool bNeedsFinalUpdate = (NextPlaybackStatus == EMovieScenePlayerStatus::Stopped);
237   Цикл — for (int32 Index = 0; Index < TickContexts.Num(); ++Index)
239     Объявляет — FMovieSceneContext& TickContext(TickContexts[Index]);
241     Объявляет — FSimpleDelegate OnFlushDelegate;
242     Объявляет — ERunnerUpdateFlags UpdateFlags = ERunnerUpdateFlags::None;
243     Если (bNeedsFinalUpdate && Index == TickContexts.Num() - 1)
245       Записывает в OnFlushDelegate значение FSimpleDelegate::CreateSP(this, &FWidgetAnimationState::OnStopped)
246       Записывает в UpdateFlags значение ERunnerUpdateFlags::Flush
247       Записывает в bIsStopping значение true
249     Вызывает EntitySystemRunner->QueueUpdate( TickContext, SharedPlaybackState->GetRootInstanceHandle(), MoveTemp(OnFlushDelegate), UpdateFlags)
254     Ветка препроцессора — #if !NO_LOGGING
255       Если (UE::UMG::GVarAnimationDetailedLogging)
257         Вызывает UE_LOGF(LogUMG, Log, "Animation: Ticking '%ls' on '%ls' (%p), Time=%ls, Status=%ls, Direction=%ls (update %d)", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget, *LexToString(TickContext.GetTime()), *UEnum::GetValueAsString(TickContext.GetStatus()), ((TickContext.GetDirection() == EPlayDirection::Forwards) ? TEXT("Forwards") : TEXT("Backwards")), Index)
267   Ветка препроцессора — #if !NO_LOGGING
268     Если (UE::UMG::GVarAnimationDetailedLogging)
270       Вызывает UE_LOGF(LogUMG, Log, "Animation: Ticking done '%ls' on '%ls' (%p), NumLoopsCompleted=%d, PlaybackSpeed=%f", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget, PlaybackManager.GetNumLoopsCompleted(), PlaybackManager.GetPlayRate())
277   Вызывает FlushIfPrivateLinker()
279 Иначе
281   Ветка препроцессора — #if !NO_LOGGING
282     Если (UE::UMG::GVarAnimationDetailedLogging)
284       Вызывает UE_LOGF(LogUMG, Log, "Animation: Ticking '%ls' on '%ls' (%p) skipped, state not playing.", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
```

<a id="sym-1584434"></a>

## FWidgetAnimationState::OnBegunPlay

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 291 · function

```
void FWidgetAnimationState::OnBegunPlay()
```

AST · строки 291–305

```
293 Объявляет — using namespace UE::MovieScene;
295 Записывает в bIsBeginningPlay значение false
297 Ветка препроцессора — #if !NO_LOGGING
298   Если (UE::UMG::GVarAnimationDetailedLogging)
300     Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
301     Вызывает UE_LOGF(LogUMG, Log, "Animation: OnBegunPlay '%ls' on '%ls' (%p)", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
```

<a id="sym-1584435"></a>

## FWidgetAnimationState::OnStopped

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 307 · function

```
void FWidgetAnimationState::OnStopped()
```

AST с фрагментами · строки 307–365

```
309 Объявляет — using namespace UE::MovieScene;
311 Объявляет — TSharedPtr<FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin();
312 Если (SharedPlaybackState)
314   Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> EntitySystemRunner = SharedPlaybackState->GetRunner();
315   Объявляет — const bool bNeedsFinalFlush = EntitySystemRunner->QueueFinalUpdate(SharedPlaybackState->GetRootInstanceHandle());
321   Если (bNeedsFinalFlush)
323     Вызывает FlushIfPrivateLinker()
327 Если (SharedPlaybackState && bRestoreState)
329   Вызывает SharedPlaybackState->GetPreAnimatedState().RestorePreAnimatedState()
332 Записывает в bIsStopping значение false
333 Записывает в bIsPendingDelete значение true
335 Ветка препроцессора — #if !NO_LOGGING
336   Если (UE::UMG::GVarAnimationDetailedLogging)
338     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UUserWidget* UserWidget = WeakUserWidget.Get();
340     Вызывает UE_LOGF(LogUMG, Log, "Animation: OnStopped '%ls' on '%ls' (%p) %ls%ls", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget, OnWidgetAnimationFinishedEvent.IsBound() ? TEXT(", OnWidgetAnimationFinishedEvent bound") : TEXT(""), (LegacyPlayer && LegacyPlayer->OnSequenceFinishedPlaying().IsBound()) ? TEXT(", OnSequenceFinishedPlaying bound") : TEXT(""))
344     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
348 Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
349 Если (UserWidget)
351   Если (UE::UMG::GVarAnimationMarkers && Animation)
353     Вызывает CSV_EVENT_GLOBAL(TEXT("Stop Animation [%s::%s]"), *GetNameSafe(UserWidget), *GetNameSafe(Animation))
356   Вызывает UserWidget->BroadcastAnimationFinishedPlaying(*this)
359 Вызывает OnWidgetAnimationFinishedEvent.Broadcast(*this)
361 Если (LegacyPlayer)
363   Вызывает LegacyPlayer->BroadcastSequenceFinishedPlaying()
```

<a id="sym-1584436"></a>

## FWidgetAnimationState::GetOrCreateLegacyPlayer

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 367 · function

```
UUMGSequencePlayer * FWidgetAnimationState::GetOrCreateLegacyPlayer()
```

AST · строки 367–378

```
369 Если (!LegacyPlayer)
371   Если (UUserWidget* UserWidget = WeakUserWidget.Get())
373     Записывает в LegacyPlayer значение NewObject<UUMGSequencePlayer>(UserWidget)
374     Вызывает LegacyPlayer->InitSequencePlayer(*this)
377 Возвращает LegacyPlayer
```

<a id="sym-1584437"></a>

## FWidgetAnimationState::GetLegacyPlayer

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 380 · function

```
UUMGSequencePlayer * FWidgetAnimationState::GetLegacyPlayer() const
```

AST · строки 380–383

```
382 Возвращает LegacyPlayer
```

<a id="sym-1584438"></a>

## FWidgetAnimationState::GetAnimationHandle

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 385 · function

```
FWidgetAnimationHandle FWidgetAnimationState::GetAnimationHandle() const
```

AST · строки 385–389

```
387 Объявляет — FWidgetAnimationState* MutableThis = const_cast<FWidgetAnimationState*>(this);
388 Возвращает FWidgetAnimationHandle(SharedThis(MutableThis))
```

<a id="sym-1584439"></a>

## FWidgetAnimationState::IsPlayingForward

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 391 · function

```
bool FWidgetAnimationState::IsPlayingForward() const
```

Возвращает результат PlaybackManager.IsPlayingForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает PlaybackManager.IsPlayingForward()
```

<a id="sym-1584440"></a>

## FWidgetAnimationState::GetPlaybackStatus

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 396 · function

```
EMovieScenePlayerStatus::Type FWidgetAnimationState::GetPlaybackStatus() const
```

Возвращает результат PlaybackManager.GetPlaybackStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает PlaybackManager.GetPlaybackStatus()
```

<a id="sym-1584441"></a>

## FWidgetAnimationState::SetPlaybackStatus

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 401 · function

```
void FWidgetAnimationState::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

Передаёт управление PlaybackManager.SetPlaybackStatus с аргументами InPlaybackStatus. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает PlaybackManager.SetPlaybackStatus(InPlaybackStatus)
```

<a id="sym-1584442"></a>

## FWidgetAnimationState::GetCurrentTime

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 406 · function

```
FQualifiedFrameTime FWidgetAnimationState::GetCurrentTime() const
```

AST · строки 406–410

```
408 Объявляет — const FFrameTime CurrentPosition = PlaybackManager.GetCurrentTime();
409 Возвращает FQualifiedFrameTime(CurrentPosition, PlaybackManager.GetDisplayRate())
```

<a id="sym-1584443"></a>

## FWidgetAnimationState::SetCurrentTime

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 412 · function

```
void FWidgetAnimationState::SetCurrentTime(float InTime)
```

AST · строки 412–416

```
414 Объявляет — const FFrameTime JumpFrameTime = PlaybackManager.GetDisplayRate().AsFrameTime(InTime);
415 Вызывает PlaybackManager.SetCurrentTime(JumpFrameTime)
```

<a id="sym-1584444"></a>

## FWidgetAnimationState::SetNumLoopsToPlay

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 418 · function

```
void FWidgetAnimationState::SetNumLoopsToPlay(int32 InNumLoopsToPlay)
```

AST · строки 418–429

```
421 Если (PlayMode == EUMGSequencePlayMode::PingPong)
423   Вызывает PlaybackManager.SetNumLoopsToPlay(2 * InNumLoopsToPlay)
425 Иначе
427   Вызывает PlaybackManager.SetNumLoopsToPlay(InNumLoopsToPlay)
```

<a id="sym-1584445"></a>

## FWidgetAnimationState::SetPlaybackSpeed

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 431 · function

```
void FWidgetAnimationState::SetPlaybackSpeed(float InPlaybackSpeed)
```

Передаёт управление PlaybackManager.SetPlayRate с аргументами InPlaybackSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает PlaybackManager.SetPlayRate(InPlaybackSpeed)
```

<a id="sym-1584446"></a>

## FWidgetAnimationState::Play

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 436 · function

```
void FWidgetAnimationState::Play(const FWidgetAnimationStatePlayParams & PlayParams)
```

AST · строки 436–562

```
438 Объявляет — using namespace UE::MovieScene;
440 Объявляет — TSharedPtr<FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin();
441 Если (!ensure(SharedPlaybackState))
443   Завершает вызов без значения
446 Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
448 Если (UE::UMG::GVarAnimationMarkers && Animation && UserWidget)
450   Вызывает CSV_EVENT_GLOBAL(TEXT("Play Animation [%s::%s]"), *GetNameSafe(UserWidget), *GetNameSafe(Animation))
453 Записывает в bRestoreState значение PlayParams.bRestoreState
454 Если (bRestoreState)
456   Вызывает SharedPlaybackState->GetPreAnimatedState().EnableGlobalPreAnimatedStateCapture()
459 Записывает в bIsBeginningPlay значение true
461 Объявляет — const FFrameRate DisplayRate = PlaybackManager.GetDisplayRate();
463 Вызывает PlaybackManager.SetStartOffset(FFrameTime(0))
464 Если (PlayParams.StartOffset.IsSet())
466   Объявляет — const FFrameTime StartOffsetTime = DisplayRate.AsFrameTime(PlayParams.StartOffset.GetValue());
467   Вызывает PlaybackManager.SetStartOffset(StartOffsetTime)
470 Вызывает PlaybackManager.SetEndOffset(FFrameTime(0))
471 Если (PlayParams.EndOffset.IsSet())
473   Объявляет — const FFrameTime EndOffsetTime = DisplayRate.AsFrameTime(PlayParams.EndOffset.GetValue());
474   Вызывает PlaybackManager.SetEndOffset(PlaybackManager.GetEndOffset() + EndOffsetTime)
477 Вызывает PlaybackManager.ClearPlaybackEndTime()
478 Если (PlayParams.EndAtTime.IsSet())
480   Объявляет — const FFrameTime EndFrameTime = DisplayRate.AsFrameTime(PlayParams.EndAtTime.GetValue());
481   Вызывает PlaybackManager.SetPlaybackEndTime(EndFrameTime)
484 Записывает в PlayMode значение PlayParams.PlayMode
485 Если (PlayMode == EUMGSequencePlayMode::Reverse)
488   Объявляет — const FFrameTime StartFrameTime = DisplayRate.AsFrameTime(PlayParams.StartAtTime);
489   Объявляет — const FFrameTime ReverseStartFrameTime = PlaybackManager.GetEffectiveEndTime() - StartFrameTime;
490   Вызывает PlaybackManager.SetCurrentTime(ReverseStartFrameTime)
492 Иначе
494   Объявляет — const FFrameTime StartFrameTime = DisplayRate.AsFrameTime(PlayParams.StartAtTime);
495   Вызывает PlaybackManager.SetCurrentTime(StartFrameTime)
498 Вызывает PlaybackManager.SetPlayDirection(EPlayDirection::Forwards)
499 Вызывает PlaybackManager.SetPingPongPlayback(false)
500 Выбор ветви — switch (PlayMode)
502   Ветка EUMGSequencePlayMode::Forward
503     Выходит из ближайшего цикла или switch — break;
504   Ветка EUMGSequencePlayMode::PingPong
505     Вызывает PlaybackManager.SetPingPongPlayback(true)
506     Выходит из ближайшего цикла или switch — break;
507   Ветка EUMGSequencePlayMode::Reverse
508     Вызывает PlaybackManager.SetPlayDirection(EPlayDirection::Backwards)
509     Выходит из ближайшего цикла или switch — break;
513 Вызывает PlaybackManager.SetNumLoopsToPlay( (PlayMode == EUMGSequencePlayMode::PingPong) ? 2 * PlayParams.NumLoopsToPlay : PlayParams.NumLoopsToPlay)
517 Вызывает PlaybackManager.ResetNumLoopsCompleted()
519 Вызывает PlaybackManager.SetPlayRate(PlayParams.PlaybackSpeed)
520 Вызывает PlaybackManager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
523 Если (const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy())
525   Вызывает PlaybackManager.SetPlaybackTimeTransform(Hierarchy->GetRootTransform())
526   Вызывает PlaybackManager.SetTransformPlaybackTime(true)
528 Иначе
530   Вызывает PlaybackManager.SetTransformPlaybackTime(false)
534 Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = SharedPlaybackState->GetRunner();
535 Если (Runner)
539   Объявляет — const FMovieSceneContext FirstContext = PlaybackManager.UpdateToNextTick();
541   Вызывает Runner->QueueUpdate( FirstContext, SharedPlaybackState->GetRootInstanceHandle(), FSimpleDelegate::CreateSP(this, &FWidgetAnimationState::OnBegunPlay), ERunnerUpdateFlags::Flush)
548 Ветка препроцессора — #if !NO_LOGGING
549   Если (UE::UMG::GVarAnimationDetailedLogging)
551     Вызывает UE_LOGF(LogUMG, Log, "Animation: Play '%ls' on '%ls' (%p), StartTime=%ls, NumLoopsToPlay=%d, PlaybackSpeed=%f, PlayMode=%ls%ls", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget, *LexToString(PlaybackManager.GetCurrentTime()), PlaybackManager.GetNumLoopsToPlay(), PlaybackManager.GetPlayRate(), PlaybackManager.GetPlayDirection() == EPlayDirection::Forwards ? TEXT("Forwards") : TEXT("Backwards"), PlaybackManager.IsPingPongPlayback() ? TEXT(", PingPong") : TEXT(""))
561 Вызывает FlushIfPrivateLinker()
```

<a id="sym-1584447"></a>

## FWidgetAnimationState::Stop

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 564 · function

```
void FWidgetAnimationState::Stop()
```

AST · строки 564–621

```
566 Объявляет — using namespace UE::MovieScene;
568 Если (PlaybackManager.GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped)
570   Завершает вызов без значения
573 Вызывает PlaybackManager.SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
575 Вызывает PlaybackManager.SetCurrentTimeOffset(0)
577 Объявляет — bool bFlushPrivateLinker = false;
579 Если (TSharedPtr<FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin())
581   Объявляет — const FRootInstanceHandle& RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
582   Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
583   Объявляет — const FSequenceInstance& RootInstance = Linker->GetInstanceRegistry()->GetInstance(RootInstanceHandle);
584   Если (RootInstance.HasEverUpdated())
586     Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = SharedPlaybackState->GetRunner();
588     Объявляет — const FMovieSceneContext ReturnToStartContext = PlaybackManager.UpdateAtCurrentTime();
589     Вызывает Runner->QueueUpdate( ReturnToStartContext, SharedPlaybackState->GetRootInstanceHandle(), FSimpleDelegate::CreateSP(this, &FWidgetAnimationState::OnStopped), ERunnerUpdateFlags::Flush)
595     Записывает в bIsStopping значение true
596     Записывает в bFlushPrivateLinker значение true
598   Иначе
600     Вызывает OnStopped()
603 Иначе
605   Вызывает OnStopped()
608 Ветка препроцессора — #if !NO_LOGGING
609   Если (UE::UMG::GVarAnimationDetailedLogging)
611     Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
612     Вызывает UE_LOGF(LogUMG, Log, "Animation: Stop '%ls' on '%ls' (%p)", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
617 Если (bFlushPrivateLinker)
619   Вызывает FlushIfPrivateLinker()
```

<a id="sym-1584448"></a>

## FWidgetAnimationState::Pause

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 623 · function

```
void FWidgetAnimationState::Pause()
```

AST · строки 623–654

```
625 Объявляет — using namespace UE::MovieScene;
628 Вызывает PlaybackManager.SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
632 Если (TSharedPtr<FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin())
634   Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = SharedPlaybackState->GetRunner();
636   Объявляет — const FMovieSceneContext PauseContext = PlaybackManager.UpdateAtCurrentTime();
637   Вызывает Runner->QueueUpdate( PauseContext, SharedPlaybackState->GetRootInstanceHandle(), ERunnerUpdateFlags::Flush)
643 Ветка препроцессора — #if !NO_LOGGING
644   Если (UE::UMG::GVarAnimationDetailedLogging)
646     Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
647     Вызывает UE_LOGF(LogUMG, Log, "Animation: Pause '%ls' on '%ls' (%p), PauseTime=%ls", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget, *LexToString(PlaybackManager.GetCurrentTime()))
653 Вызывает FlushIfPrivateLinker()
```

<a id="sym-1584449"></a>

## FWidgetAnimationState::Reverse

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 656 · function

```
void FWidgetAnimationState::Reverse()
```

Передаёт управление PlaybackManager.ReversePlayDirection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает PlaybackManager.ReversePlayDirection()
```

<a id="sym-1584450"></a>

## FWidgetAnimationState::RemoveEvaluationData

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 661 · function

```
void FWidgetAnimationState::RemoveEvaluationData()
```

AST с фрагментами · строки 661–696

```
663 Объявляет — using namespace UE::MovieScene;
665 Если (TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin())
667   Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
668   Объявляет — FRootInstanceHandle RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
669   Объявляет — FSequenceInstance& RootInstance = Linker->GetInstanceRegistry()->MutateInstance(RootInstanceHandle);
671   Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
672   Если (Runner->IsCurrentlyEvaluating())
674     Вызывает Runner->FlushOutstanding()
677   Вызывает RootInstance.Ledger.UnlinkEverything(Linker)
678   Вызывает RootInstance.InvalidateCachedData()
681 Если (LegacyPlayer)
683   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LegacyPlayer->GetEvaluationTemplate().ResetDirectorInstances();
685   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
688 Ветка препроцессора — #if !NO_LOGGING
689   Если (UE::UMG::GVarAnimationDetailedLogging)
691     Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
692     Вызывает UE_LOGF(LogUMG, Log, "Animation: RemoveEvaluationData '%ls' on '%ls' (%p)", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
```

<a id="sym-1584451"></a>

## FWidgetAnimationState::TearDown

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 698 · function

```
void FWidgetAnimationState::TearDown()
```

AST с фрагментами · строки 698–735

```
700 Объявляет — using namespace UE::MovieScene;
702 Объявляет — FRootInstanceHandle RootInstanceHandle;
703 Объявляет — UMovieSceneEntitySystemLinker* EntitySystemLinker = nullptr;
705 Если (TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = WeakPlaybackState.Pin())
707   Записывает в RootInstanceHandle значение SharedPlaybackState->GetRootInstanceHandle()
708   Записывает в EntitySystemLinker значение SharedPlaybackState->GetLinker()
711 Если (LegacyPlayer)
713   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FMovieSceneRootEvaluationTemplateInstance
714   Записывает в & EvaluationTemplate значение LegacyPlayer->GetEvaluationTemplate()
715   Вызывает EvaluationTemplate.TearDown()
716   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
718 Записывает в LegacyPlayer значение nullptr
720 Вызывает WeakPlaybackState.Reset()
722 Если (EntitySystemLinker && RootInstanceHandle.IsValid())
724   Вызывает EntitySystemLinker->DestroyInstanceImmediately(RootInstanceHandle)
727 Ветка препроцессора — #if !NO_LOGGING
728   Если (UE::UMG::GVarAnimationDetailedLogging)
730     Объявляет — UUserWidget* UserWidget = WeakUserWidget.Get();
731     Вызывает UE_LOGF(LogUMG, Log, "Animation: TearDown '%ls' on '%ls' (%p)", *GetNameSafe(Animation), *GetNameSafe(UserWidget), UserWidget)
```

<a id="sym-1584452"></a>

## FWidgetAnimationState::IsValid

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 737 · function

```
bool FWidgetAnimationState::IsValid() const
```

Возвращает результат WeakPlaybackState.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает WeakPlaybackState.IsValid()
```

<a id="sym-1584453"></a>

## FWidgetAnimationState::AddReferencedObjects

Source/Runtime/UMG/Private/Animation/WidgetAnimationState.cpp, строка 742 · function

```
void FWidgetAnimationState::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 742–747

```
744 Вызывает Collector.AddReferencedObject(Animation)
745 Вызывает Collector.AddReferencedObject(LegacyPlayer)
746 Вызывает Collector.AddReferencedObject(PrivateLinker)
```

<a id="sym-1584454"></a>

## TMaterialStructType::GetTypeName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 15 · function

```
FName TMaterialStructType::GetTypeName()
```

AST · строки 15–19

```
17 Операция — static_assert(!sizeof(T), "TMaterialStructType trait must be specialized for this type.");
18 Возвращает NAME_None
```

<a id="sym-1584455"></a>

## TMaterialStructType::GetTypeName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 25 · function

```
FName TMaterialStructType::GetTypeName()
```

AST · строки 25–29

```
27 Объявляет — static const FName TypeName = "SlateBrush";
28 Возвращает TypeName
```

<a id="sym-1584456"></a>

## TMaterialStructType::GetPropertyName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 31 · function

```
FString TMaterialStructType::GetPropertyName()
```

AST · строки 31–35

```
34 Возвращает NSLOCTEXT("WidgetMaterialTrackUtilities", "BrushMaterialName", "Brush Material").ToString()
```

<a id="sym-1584457"></a>

## TMaterialStructType::GetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 37 · function

```
UMaterialInterface * TMaterialStructType::GetMaterial(void * Data)
```

AST · строки 37–41

```
39 Объявляет — FSlateBrush* Brush = (FSlateBrush*)Data;
40 Возвращает Cast<UMaterialInterface>(Brush->GetResourceObject())
```

<a id="sym-1584458"></a>

## TMaterialStructType::SetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 43 · function

```
void TMaterialStructType::SetMaterial(void * Data,UMaterialInterface * Material)
```

AST · строки 43–47

```
45 Объявляет — FSlateBrush* Brush = (FSlateBrush*)Data;
46 Вызывает Brush->SetResourceObject(Material)
```

<a id="sym-1584459"></a>

## TMaterialStructType::GetTypeName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 52 · function

```
FName TMaterialStructType::GetTypeName()
```

AST · строки 52–56

```
54 Объявляет — static const FName TypeName = "SlateFontInfo";
55 Возвращает TypeName
```

<a id="sym-1584460"></a>

## TMaterialStructType::GetPropertyName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 58 · function

```
FString TMaterialStructType::GetPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами FSlateFontInfo, FontMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GET_MEMBER_NAME_STRING_CHECKED(FSlateFontInfo, FontMaterial)
```

<a id="sym-1584461"></a>

## TMaterialStructType::GetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 63 · function

```
UMaterialInterface * TMaterialStructType::GetMaterial(void * Data)
```

AST · строки 63–67

```
65 Объявляет — FSlateFontInfo* Font = (FSlateFontInfo*)Data;
66 Возвращает Cast<UMaterialInterface>(Font->FontMaterial)
```

<a id="sym-1584462"></a>

## TMaterialStructType::SetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 69 · function

```
void TMaterialStructType::SetMaterial(void * Data,UMaterialInterface * Material)
```

AST · строки 69–73

```
71 Объявляет — FSlateFontInfo* Font = (FSlateFontInfo*)Data;
72 Записывает в Font->FontMaterial значение Material
```

<a id="sym-1584463"></a>

## TMaterialStructType::GetTypeName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 78 · function

```
FName TMaterialStructType::GetTypeName()
```

AST · строки 78–82

```
80 Объявляет — static const FName TypeName = "FontOutlineSettings";
81 Возвращает TypeName
```

<a id="sym-1584464"></a>

## TMaterialStructType::GetPropertyName

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 84 · function

```
FString TMaterialStructType::GetPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами FFontOutlineSettings, OutlineMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает GET_MEMBER_NAME_STRING_CHECKED(FFontOutlineSettings, OutlineMaterial)
```

<a id="sym-1584465"></a>

## TMaterialStructType::GetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 89 · function

```
UMaterialInterface * TMaterialStructType::GetMaterial(void * Data)
```

AST · строки 89–93

```
91 Объявляет — FFontOutlineSettings* OutlineSettings = (FFontOutlineSettings*)Data;
92 Возвращает Cast<UMaterialInterface>(OutlineSettings->OutlineMaterial)
```

<a id="sym-1584466"></a>

## TMaterialStructType::SetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 95 · function

```
void TMaterialStructType::SetMaterial(void * Data,UMaterialInterface * Material)
```

AST · строки 95–99

```
97 Объявляет — FFontOutlineSettings* OutlineSettings = (FFontOutlineSettings*)Data;
98 Записывает в OutlineSettings->OutlineMaterial значение Material
```

<a id="sym-1584467"></a>

## FWidgetMaterialHandle::GetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 102 · function

```
UMaterialInterface * FWidgetMaterialHandle::GetMaterial() const
```

AST · строки 102–120

```
104 Если (TypeName == TMaterialStructType<FSlateFontInfo>::GetTypeName())
106   Возвращает TMaterialStructType<FSlateFontInfo>::GetMaterial(Data)
108 Иначе
108   Если (TypeName == TMaterialStructType<FSlateBrush>::GetTypeName())
110     Возвращает TMaterialStructType<FSlateBrush>::GetMaterial(Data)
112   Иначе
112     Если (TypeName == TMaterialStructType<FFontOutlineSettings>::GetTypeName())
114       Возвращает TMaterialStructType<FFontOutlineSettings>::GetMaterial(Data)
116     Иначе
118       Возвращает nullptr
```

<a id="sym-1584468"></a>

## FWidgetMaterialHandle::SetMaterial

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 122 · function

```
void FWidgetMaterialHandle::SetMaterial(UMaterialInterface * InMaterial,UWidget * OwnerWidget)
```

AST · строки 122–143

```
124 Если (TypeName == TMaterialStructType<FSlateFontInfo>::GetTypeName())
126   Вызывает TMaterialStructType<FSlateFontInfo>::SetMaterial(Data, InMaterial)
128 Иначе
128   Если (TypeName == TMaterialStructType<FSlateBrush>::GetTypeName())
130     Вызывает TMaterialStructType<FSlateBrush>::SetMaterial(Data, InMaterial)
132   Иначе
132     Если (TypeName == TMaterialStructType<FFontOutlineSettings>::GetTypeName())
134       Вызывает TMaterialStructType<FFontOutlineSettings>::SetMaterial(Data, InMaterial)
137 Объявляет — TSharedPtr<SWidget> RawWidget = OwnerWidget->GetCachedWidget();
138 Если (RawWidget.IsValid())
140   Вызывает RawWidget->Invalidate(EInvalidateWidget::LayoutAndVolatility)
141   Вызывает OwnerWidget->SynchronizeProperties()
```

<a id="sym-1584469"></a>

## GetPropertyValueByPath

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 146 · function

```
FWidgetMaterialHandle GetPropertyValueByPath(void * DataObject,UStruct * PropertySource,TArrayView<const FName> PropertyPath,int32 PathIndex)
```

AST · строки 146–185

```
148 Если ( DataObject != nullptr && PathIndex < PropertyPath.Num() )
150   Цикл — for ( TFieldIterator<FProperty> PropertyIterator( PropertySource ); PropertyIterator; ++PropertyIterator )
152     Объявляет — FProperty* Property = *PropertyIterator;
153     Если ( Property != nullptr && Property->GetFName() == PropertyPath[PathIndex] )
156       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>( Property );
157       Если ( StructProperty == nullptr )
159         Возвращает FWidgetMaterialHandle()
162       Если ( PathIndex == PropertyPath.Num() - 1 )
164         Объявляет — const FName StructName = StructProperty->Struct->GetFName();
165         Если (StructName == TMaterialStructType<FSlateFontInfo>::GetTypeName() || StructName == TMaterialStructType<FSlateBrush>::GetTypeName() || StructName == TMaterialStructType<FFontOutlineSettings>::GetTypeName() )
169           Объявляет — FWidgetMaterialHandle Handle(StructName, StructProperty->ContainerPtrToValuePtr<void>(DataObject));
170           Возвращает Handle
172         Иначе
174           Возвращает FWidgetMaterialHandle()
177       Иначе
179         Возвращает GetPropertyValueByPath(Property->ContainerPtrToValuePtr<void>( DataObject ), StructProperty->Struct, PropertyPath, PathIndex + 1 )
184 Возвращает FWidgetMaterialHandle()
```

<a id="sym-1584470"></a>

## WidgetMaterialTrackUtilities::GetMaterialHandle

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 187 · function

```
FWidgetMaterialHandle WidgetMaterialTrackUtilities::GetMaterialHandle(UWidget * Widget,TArrayView<const FName> BrushPropertyNamePath)
```

AST · строки 187–190

```
189 Возвращает GetPropertyValueByPath(Widget, Widget->GetClass(), BrushPropertyNamePath, 0)
```

<a id="sym-1584471"></a>

## GetMaterialBrushPropertyPathsRecursive

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 192 · function

```
void GetMaterialBrushPropertyPathsRecursive(void * DataObject,UStruct * PropertySource,TArray<FProperty * > & PropertyPath,TArray<FWidgetMaterialPropertyPath> & MaterialBrushPropertyPaths)
```

AST · строки 192–241

```
194 Если ( DataObject != nullptr )
196   Цикл — for ( TFieldIterator<FProperty> PropertyIterator( PropertySource ); PropertyIterator; ++PropertyIterator )
198     Объявляет — FProperty* Property = *PropertyIterator;
199     Если ( Property != nullptr && Property->HasAnyPropertyFlags( CPF_Deprecated ) == false )
201       Вызывает PropertyPath.Add( Property )
203       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>( Property );
204       Если ( StructProperty != nullptr )
206         Объявляет — const FName StructName = StructProperty->Struct->GetFName();
207         Объявляет — void* Data = Property->ContainerPtrToValuePtr<void>(DataObject);
209         Объявляет — UMaterialInterface* MaterialInterface = nullptr;
211         Объявляет — FString PropertyName;
212         Если (StructName == TMaterialStructType<FSlateFontInfo>::GetTypeName())
214           Записывает в MaterialInterface значение TMaterialStructType<FSlateFontInfo>::GetMaterial(Data)
215           Записывает в PropertyName значение TMaterialStructType<FSlateFontInfo>::GetPropertyName()
217         Иначе
217           Если (StructName == TMaterialStructType<FSlateBrush>::GetTypeName())
219             Записывает в MaterialInterface значение TMaterialStructType<FSlateBrush>::GetMaterial(Data)
220             Записывает в PropertyName значение TMaterialStructType<FSlateBrush>::GetPropertyName()
222           Иначе
222             Если (StructName == TMaterialStructType<FFontOutlineSettings>::GetTypeName())
224               Записывает в MaterialInterface значение TMaterialStructType<FFontOutlineSettings>::GetMaterial(Data)
225               Записывает в PropertyName значение TMaterialStructType<FFontOutlineSettings>::GetPropertyName()
229         Если (MaterialInterface)
231           Вызывает MaterialBrushPropertyPaths.Emplace(PropertyPath, PropertyName)
234         Вызывает GetMaterialBrushPropertyPathsRecursive( StructProperty->ContainerPtrToValuePtr<void>( DataObject ), StructProperty->Struct, PropertyPath, MaterialBrushPropertyPaths)
237       Вызывает PropertyPath.RemoveAt( PropertyPath.Num() - 1 )
```

<a id="sym-1584472"></a>

## WidgetMaterialTrackUtilities::GetMaterialBrushPropertyPaths

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 244 · function

```
void WidgetMaterialTrackUtilities::GetMaterialBrushPropertyPaths(UWidget * Widget,TArray<FWidgetMaterialPropertyPath> & MaterialBrushPropertyPaths)
```

AST · строки 244–248

```
246 Объявляет — TArray<FProperty*> PropertyPath;
247 Вызывает GetMaterialBrushPropertyPathsRecursive( Widget, Widget->GetClass(), PropertyPath, MaterialBrushPropertyPaths )
```

<a id="sym-1584473"></a>

## WidgetMaterialTrackUtilities::GetTrackNameFromPropertyNamePath

Source/Runtime/UMG/Private/Animation/WidgetMaterialTrackUtilities.cpp, строка 250 · function

```
FName WidgetMaterialTrackUtilities::GetTrackNameFromPropertyNamePath(TArrayView<const FName> PropertyNamePath)
```

AST · строки 250–265

```
252 Если ( PropertyNamePath.Num() == 0 )
254   Возвращает FName()
257 Объявляет — FString TrackName = PropertyNamePath[0].ToString();
258 Цикл — for ( int32 i = 1; i < PropertyNamePath.Num(); i++ )
260   Вызывает TrackName.AppendChar( '.' )
261   Вызывает TrackName.Append( PropertyNamePath[i].ToString() )
264 Возвращает FName( *TrackName )
```

<a id="sym-1584474"></a>

## UBoolBinding::UBoolBinding

Source/Runtime/UMG/Private/Binding/BoolBinding.cpp, строка 9 · function

```
UBoolBinding::UBoolBinding()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1584475"></a>

## UBoolBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/BoolBinding.cpp, строка 13 · function

```
bool UBoolBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 13–16

```
15 Возвращает IsConcreteTypeCompatibleWithReflectedType<bool>(Property)
```

<a id="sym-1584476"></a>

## UBoolBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/BoolBinding.cpp, строка 18 · function

```
bool UBoolBinding::IsSupportedDestination(FProperty * Property) const
```

AST · строки 18–21

```
20 Возвращает IsConcreteTypeCompatibleWithReflectedType<bool>(Property)
```

<a id="sym-1584477"></a>

## UBoolBinding::GetValue

Source/Runtime/UMG/Private/Binding/BoolBinding.cpp, строка 23 · function

```
bool UBoolBinding::GetValue() const
```

AST · строки 23–37

```
27 Если ( UObject* Source = SourceObject.Get() )
29   Объявляет — bool Value = false;
30   Если ( SourcePath.GetValue<bool>(Source, Value) )
32     Возвращает Value
36 Возвращает false
```

<a id="sym-1584478"></a>

## UBrushBinding::UBrushBinding

Source/Runtime/UMG/Private/Binding/BrushBinding.cpp, строка 12 · function

```
UBrushBinding::UBrushBinding()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1584479"></a>

## UBrushBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/BrushBinding.cpp, строка 16 · function

```
bool UBrushBinding::IsSupportedDestination(FProperty * Property) const
```

AST · строки 16–19

```
18 Возвращает IsConcreteTypeCompatibleWithReflectedType<FSlateBrush>(Property)
```

<a id="sym-1584480"></a>

## UBrushBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/BrushBinding.cpp, строка 21 · function

```
bool UBrushBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 21–32

```
23 Если ( IsConcreteTypeCompatibleWithReflectedType<UObject*>(Property) )
25   Если ( FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property) )
27     Возвращает ObjectProperty->PropertyClass->IsChildOf(UTexture2D::StaticClass())
31 Возвращает IsConcreteTypeCompatibleWithReflectedType<FSlateBrush>(Property)
```

<a id="sym-1584481"></a>

## UBrushBinding::GetValue

Source/Runtime/UMG/Private/Binding/BrushBinding.cpp, строка 34 · function

```
FSlateBrush UBrushBinding::GetValue() const
```

AST · строки 34–65

```
38 Если ( UObject* Source = SourceObject.Get() )
40   Если ( bConversion.Get(EConversion::None) == EConversion::None )
42     Объявляет — FSlateBrush Value;
43     Если ( SourcePath.GetValue<FSlateBrush>(Source, Value) )
45       Записывает в bConversion значение EConversion::None
46       Возвращает Value
50   Если ( bConversion.Get(EConversion::Texture) == EConversion::Texture )
52     Объявляет — UObject* Value;
53     Если ( SourcePath.GetValue<UObject*>(Source, Value) )
55       Если ( UTexture2D* Texture = Cast<UTexture2D>(Value) )
57         Записывает в bConversion значение EConversion::Texture
58         Возвращает GetDefault<UWidgetBlueprintLibrary>()->MakeBrushFromTexture(Texture)
64 Возвращает FSlateNoResource()
```

<a id="sym-1584482"></a>

## UCheckedStateBinding::UCheckedStateBinding

Source/Runtime/UMG/Private/Binding/CheckedStateBinding.cpp, строка 10 · function

```
UCheckedStateBinding::UCheckedStateBinding()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1584483"></a>

## UCheckedStateBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/CheckedStateBinding.cpp, строка 14 · function

```
bool UCheckedStateBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 14–17

```
16 Возвращает IsSupportedDestination(Property) || IsConcreteTypeCompatibleWithReflectedType<bool>(Property)
```

<a id="sym-1584484"></a>

## UCheckedStateBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/CheckedStateBinding.cpp, строка 19 · function

```
bool UCheckedStateBinding::IsSupportedDestination(FProperty * Property) const
```

AST · строки 19–36

```
21 Объявляет — static const FName CheckBoxStateEnum("ECheckBoxState");
23 Если ( FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property) )
25   Возвращает EnumProperty->GetEnum()->GetFName() == CheckBoxStateEnum
27 Иначе
27   Если ( FByteProperty* ByteProperty = CastField<FByteProperty>(Property) )
29     Если ( ByteProperty->IsEnum() )
31       Возвращает ByteProperty->Enum->GetFName() == CheckBoxStateEnum
35 Возвращает false
```

<a id="sym-1584485"></a>

## UCheckedStateBinding::GetValue

Source/Runtime/UMG/Private/Binding/CheckedStateBinding.cpp, строка 38 · function

```
ECheckBoxState UCheckedStateBinding::GetValue() const
```

AST · строки 38–66

```
42 Если ( UObject* Source = SourceObject.Get() )
44   Если ( bConversion.Get(EConversion::None) == EConversion::None )
46     Объявляет — uint8 Value = 0;
47     Если ( SourcePath.GetValue<uint8>(Source, Value) )
49       Записывает в bConversion значение EConversion::None
50       Возвращает static_cast<ECheckBoxState>(Value)
54   Если ( bConversion.Get(EConversion::Bool) == EConversion::Bool )
56     Объявляет — bool Value = false;
57     Если ( SourcePath.GetValue<bool>(Source, Value) )
59       Записывает в bConversion значение EConversion::Bool
60       Возвращает Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
65 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1584486"></a>

## UColorBinding::UColorBinding

Source/Runtime/UMG/Private/Binding/ColorBinding.cpp, строка 9 · function

```
UColorBinding::UColorBinding()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1584487"></a>

## UColorBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/ColorBinding.cpp, строка 13 · function

```
bool UColorBinding::IsSupportedDestination(FProperty * Property) const
```

Возвращает результат IsSupportedSource с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает IsSupportedSource(Property)
```

<a id="sym-1584488"></a>

## UColorBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/ColorBinding.cpp, строка 18 · function

```
bool UColorBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 18–23

```
20 Возвращает IsConcreteTypeCompatibleWithReflectedType<FSlateColor>(Property) || IsConcreteTypeCompatibleWithReflectedType<FLinearColor>(Property)
```

<a id="sym-1584489"></a>

## UColorBinding::Bind

Source/Runtime/UMG/Private/Binding/ColorBinding.cpp, строка 25 · function

```
void UColorBinding::Bind(FProperty * Property,FScriptDelegate * Delegate)
```

AST · строки 25–37

```
27 Если ( IsConcreteTypeCompatibleWithReflectedType<FSlateColor>(Property) )
29   Объявляет — static const FName BinderFunction("GetSlateValue");
30   Вызывает Delegate->BindUFunction(this, BinderFunction)
32 Иначе
32   Если (IsConcreteTypeCompatibleWithReflectedType<FLinearColor>(Property))
34     Объявляет — static const FName BinderFunction("GetLinearValue");
35     Вызывает Delegate->BindUFunction(this, BinderFunction)
```

<a id="sym-1584490"></a>

## UColorBinding::GetSlateValue

Source/Runtime/UMG/Private/Binding/ColorBinding.cpp, строка 39 · function

```
FSlateColor UColorBinding::GetSlateValue() const
```

AST · строки 39–67

```
43 Если ( UObject* Source = SourceObject.Get() )
45   Если ( !bNeedsConversion.Get(false) )
47     Объявляет — FSlateColor SlateColor;
48     Если ( SourcePath.GetValue<FSlateColor>(Source, SlateColor) )
50       Записывает в bNeedsConversion значение false
51       Возвращает SlateColor
55   Если ( bNeedsConversion.Get(true) )
57     Объявляет — FLinearColor LinearValue(ForceInitToZero);
58     Если ( SourcePath.GetValue<FLinearColor>(Source, LinearValue) )
60       Записывает в bNeedsConversion значение true
61       Возвращает FSlateColor(LinearValue)
66 Возвращает FSlateColor()
```

<a id="sym-1584491"></a>

## UColorBinding::GetLinearValue

Source/Runtime/UMG/Private/Binding/ColorBinding.cpp, строка 69 · function

```
FLinearColor UColorBinding::GetLinearValue() const
```

AST · строки 69–97

```
73 Если ( UObject* Source = SourceObject.Get() )
75   Если ( !bNeedsConversion.Get(false) )
77     Объявляет — FLinearColor LinearValue(ForceInitToZero);
78     Если ( SourcePath.GetValue<FLinearColor>(Source, LinearValue) )
80       Записывает в bNeedsConversion значение false
81       Возвращает LinearValue
85   Если ( bNeedsConversion.Get(true) )
87     Объявляет — FSlateColor SlateColor;
88     Если ( SourcePath.GetValue<FSlateColor>(Source, SlateColor) )
90       Записывает в bNeedsConversion значение true
91       Возвращает SlateColor.GetSpecifiedColor()
96 Возвращает FLinearColor()
```

<a id="sym-1584492"></a>

## FDynamicPropertyPath::FDynamicPropertyPath

Source/Runtime/UMG/Private/Binding/DynamicPropertyPath.cpp, строка 8 · function

```
FDynamicPropertyPath::FDynamicPropertyPath()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1584493"></a>

## FDynamicPropertyPath::FDynamicPropertyPath

Source/Runtime/UMG/Private/Binding/DynamicPropertyPath.cpp, строка 12 · function

```
FDynamicPropertyPath::FDynamicPropertyPath(const FString & Path)
```

AST · строки 12–15

```
13 Инициализирует — : FCachedPropertyPath(Path)
14 Пустое тело функции.
```

<a id="sym-1584494"></a>

## FDynamicPropertyPath::FDynamicPropertyPath

Source/Runtime/UMG/Private/Binding/DynamicPropertyPath.cpp, строка 17 · function

```
FDynamicPropertyPath::FDynamicPropertyPath(const TArray<FString> & PropertyChain)
```

AST · строки 17–20

```
18 Инициализирует — : FCachedPropertyPath(PropertyChain)
19 Пустое тело функции.
```

<a id="sym-1584495"></a>

## UFloatBinding::UFloatBinding

Source/Runtime/UMG/Private/Binding/FloatBinding.cpp, строка 9 · function

```
UFloatBinding::UFloatBinding()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1584496"></a>

## UFloatBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/FloatBinding.cpp, строка 13 · function

```
bool UFloatBinding::IsSupportedDestination(FProperty * Property) const
```

Возвращает результат IsSupportedSource с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает IsSupportedSource(Property)
```

<a id="sym-1584497"></a>

## UFloatBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/FloatBinding.cpp, строка 18 · function

```
bool UFloatBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 18–21

```
20 Возвращает IsConcreteTypeCompatibleWithReflectedType<float>(Property) || IsConcreteTypeCompatibleWithReflectedType<double>(Property)
```

<a id="sym-1584498"></a>

## UFloatBinding::GetValue

Source/Runtime/UMG/Private/Binding/FloatBinding.cpp, строка 23 · function

```
float UFloatBinding::GetValue() const
```

AST · строки 23–50

```
27 Если ( UObject* Source = SourceObject.Get() )
32   Объявляет — float FloatValue = 0.0f;
34   Если (SourcePath.Resolve(Source))
36     Объявляет — double DoubleValue = 0.0;
37     Если (SourcePath.GetValue<float>(Source, FloatValue))
39       Возвращает FloatValue
41     Иначе
41       Если (SourcePath.GetValue<double>(Source, DoubleValue))
43         Записывает в FloatValue значение static_cast<float>(DoubleValue)
44         Возвращает FloatValue
49 Возвращает 0.0f
```

<a id="sym-1584499"></a>

## UInt32Binding::UInt32Binding

Source/Runtime/UMG/Private/Binding/Int32Binding.cpp, строка 9 · function

```
UInt32Binding::UInt32Binding()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1584500"></a>

## UInt32Binding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/Int32Binding.cpp, строка 13 · function

```
bool UInt32Binding::IsSupportedDestination(FProperty * Property) const
```

Возвращает результат IsSupportedSource с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает IsSupportedSource(Property)
```

<a id="sym-1584501"></a>

## UInt32Binding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/Int32Binding.cpp, строка 18 · function

```
bool UInt32Binding::IsSupportedSource(FProperty * Property) const
```

AST · строки 18–21

```
20 Возвращает IsConcreteTypeCompatibleWithReflectedType<int32>(Property)
```

<a id="sym-1584502"></a>

## UInt32Binding::GetValue

Source/Runtime/UMG/Private/Binding/Int32Binding.cpp, строка 23 · function

```
int32 UInt32Binding::GetValue() const
```

AST · строки 23–37

```
27 Если ( UObject* Source = SourceObject.Get() )
29   Объявляет — int32 Value = 0;
30   Если ( SourcePath.GetValue<int32>(Source, Value) )
32     Возвращает Value
36 Возвращает 0
```

<a id="sym-1584503"></a>

## UMouseCursorBinding::UMouseCursorBinding

Source/Runtime/UMG/Private/Binding/MouseCursorBinding.cpp, строка 9 · function

```
UMouseCursorBinding::UMouseCursorBinding()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1584504"></a>

## UMouseCursorBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/MouseCursorBinding.cpp, строка 13 · function

```
bool UMouseCursorBinding::IsSupportedSource(FProperty * Property) const
```

Возвращает результат IsSupportedDestination с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает IsSupportedDestination(Property)
```

<a id="sym-1584505"></a>

## UMouseCursorBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/MouseCursorBinding.cpp, строка 18 · function

```
bool UMouseCursorBinding::IsSupportedDestination(FProperty * Property) const
```

AST · строки 18–35

```
20 Объявляет — static const FName MouseCursorEnum("EMouseCursor");
22 Если ( FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property) )
24   Возвращает EnumProperty->GetEnum()->GetFName() == MouseCursorEnum
26 Иначе
26   Если ( FByteProperty* ByteProperty = CastField<FByteProperty>(Property) )
28     Если ( ByteProperty->IsEnum() )
30       Возвращает ByteProperty->Enum->GetFName() == MouseCursorEnum
34 Возвращает false
```

<a id="sym-1584506"></a>

## UMouseCursorBinding::GetValue

Source/Runtime/UMG/Private/Binding/MouseCursorBinding.cpp, строка 37 · function

```
EMouseCursor::Type UMouseCursorBinding::GetValue() const
```

AST · строки 37–51

```
41 Если ( UObject* Source = SourceObject.Get() )
43   Объявляет — uint8 Value = 0;
44   Если ( SourcePath.GetValue<uint8>(Source, Value) )
46     Возвращает static_cast<EMouseCursor::Type>( Value )
50 Возвращает EMouseCursor::Default
```

<a id="sym-1584507"></a>

## DEFINE_STAT

Source/Runtime/UMG/Private/Binding/PropertyBinding.cpp, строка 9 · prototype

```
DEFINE_STAT(STAT_UMGBinding)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1584508"></a>

## UPropertyBinding::UPropertyBinding

Source/Runtime/UMG/Private/Binding/PropertyBinding.cpp, строка 11 · function

```
UPropertyBinding::UPropertyBinding()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1584509"></a>

## UPropertyBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/PropertyBinding.cpp, строка 15 · function

```
bool UPropertyBinding::IsSupportedSource(FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-1584510"></a>

## UPropertyBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/PropertyBinding.cpp, строка 20 · function

```
bool UPropertyBinding::IsSupportedDestination(FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-1584511"></a>

## UPropertyBinding::Bind

Source/Runtime/UMG/Private/Binding/PropertyBinding.cpp, строка 25 · function

```
void UPropertyBinding::Bind(FProperty * Property,FScriptDelegate * Delegate)
```

AST · строки 25–29

```
27 Объявляет — static const FName BinderFunction("GetValue");
28 Вызывает Delegate->BindUFunction(this, BinderFunction)
```

<a id="sym-1584512"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/UMG/Private/Binding/States/Tests/WidgetStateBitfieldTests.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWidgetStateBitfieldTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1584513"></a>

## FOperatorBoolTest::RunTest

Source/Runtime/UMG/Private/Binding/States/Tests/WidgetStateBitfieldTests.cpp, строка 30 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOperatorBoolTest,"Slate.WidgetState.OperatorBoolTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FOperatorBoolTest::RunTest(const FString & Parameters)
```

AST · строки 30–54

```
32 Объявляет — bool GPassing = true;
35 Объявляет — FWidgetStateBitfield Test = {};
36 Обновляет GPassing операцией &= с TestEqual(TEXT("Unset is false"), Test, false)
40 Объявляет — FWidgetStateBitfield Test = {};
42 Вызывает Test.SetBinaryStateSlow(FName("Pressed"), true)
43 Обновляет GPassing операцией &= с TestEqual(TEXT("Any binary is true"), Test, true)
45 Обновляет GPassing операцией &= с TestEqual(TEXT("Has binary is true"), Test.HasBinaryStates(), true)
47 Вызывает Test.SetBinaryStateSlow(FName("Pressed"), false)
48 Обновляет GPassing операцией &= с TestEqual(TEXT("No binary is false"), Test, false)
50 Обновляет GPassing операцией &= с TestEqual(TEXT("Has binary is false"), Test.HasBinaryStates(), false)
53 Возвращает GPassing
```

<a id="sym-1584514"></a>

## FOperatorBitwiseAndTest::RunTest

Source/Runtime/UMG/Private/Binding/States/Tests/WidgetStateBitfieldTests.cpp, строка 57 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOperatorBitwiseAndTest,"Slate.WidgetState.OperatorBitwiseAndTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FOperatorBitwiseAndTest::RunTest(const FString & Parameters)
```

AST · строки 57–94

```
59 Объявляет — bool GPassing = true;
62 Объявляет — FWidgetStateBitfield Pressed = {};
63 Объявляет — FWidgetStateBitfield Hovered = {};
64 Объявляет — FWidgetStateBitfield PressedHovered = {};
66 Вызывает Pressed.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
67 Вызывает Hovered.SetBinaryState(UWidgetHoveredStateRegistration::Bit, true)
68 Вызывает PressedHovered.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
69 Вызывает PressedHovered.SetBinaryState(UWidgetHoveredStateRegistration::Bit, true)
71 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed & Hovered is false"), Pressed.Intersect(Hovered), false)
72 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered & Pressed is false"), Hovered.Intersect(Pressed), false)
74 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered & Pressed is true"), PressedHovered.Intersect(Pressed), true)
75 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed & PressedHovered is true"), Pressed.Intersect(PressedHovered), true)
77 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered & Hovered is true"), PressedHovered.Intersect(Hovered), true)
78 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered & PressedHovered is true"), Hovered.Intersect(PressedHovered), true)
80 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered & PressedHovered is true"), PressedHovered.Intersect(PressedHovered), true)
81 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered & PressedHovered is true"), PressedHovered.Intersect(PressedHovered), true)
83 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: Pressed & Hovered is false"), UWidgetPressedStateRegistration::Bit.Intersect(UWidgetHoveredStateRegistration::Bit), false)
84 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: Hovered & Pressed is false"), UWidgetHoveredStateRegistration::Bit.Intersect(UWidgetPressedStateRegistration::Bit), false)
86 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: PressedHovered & Pressed is true"), PressedHovered.Intersect(UWidgetPressedStateRegistration::Bit), true)
87 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: Pressed & PressedHovered is true"), UWidgetPressedStateRegistration::Bit.Intersect(PressedHovered), true)
89 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: PressedHovered & Hovered is true"), PressedHovered.Intersect(UWidgetHoveredStateRegistration::Bit), true)
90 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: Hovered & PressedHovered is true"), UWidgetHoveredStateRegistration::Bit.Intersect(PressedHovered), true)
93 Возвращает GPassing
```

<a id="sym-1584515"></a>

## FOperatorBitwiseOrTest::RunTest

Source/Runtime/UMG/Private/Binding/States/Tests/WidgetStateBitfieldTests.cpp, строка 97 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOperatorBitwiseOrTest,"Slate.WidgetState.OperatorBitwiseOrTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FOperatorBitwiseOrTest::RunTest(const FString & Parameters)
```

AST · строки 97–125

```
99 Объявляет — bool GPassing = true;
102 Объявляет — FWidgetStateBitfield Pressed = {};
103 Объявляет — FWidgetStateBitfield Hovered = {};
104 Объявляет — FWidgetStateBitfield PressedHovered = {};
106 Вызывает Pressed.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
107 Вызывает Hovered.SetBinaryState(UWidgetHoveredStateRegistration::Bit, true)
108 Вызывает PressedHovered.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
109 Вызывает PressedHovered.SetBinaryState(UWidgetHoveredStateRegistration::Bit, true)
111 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed | Hovered is PressedHovered"), Pressed.Union(Hovered), PressedHovered)
112 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered | Pressed is PressedHovered"), Hovered.Union(Pressed), PressedHovered)
114 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered | Pressed is PressedHovered"), PressedHovered.Union(Pressed), PressedHovered)
115 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed | PressedHovered is PressedHovered"), Pressed.Union(PressedHovered), PressedHovered)
117 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered | Hovered is PressedHovered"), PressedHovered.Union(Hovered), PressedHovered)
118 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered | PressedHovered is PressedHovered"), Hovered.Union(PressedHovered), PressedHovered)
120 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: Pressed | Hovered is PressedHovered"), UWidgetPressedStateRegistration::Bit.Union(UWidgetHoveredStateRegistration::Bit), PressedHovered)
121 Обновляет GPassing операцией &= с TestEqual(TEXT("Bit: Hovered | Pressed is PressedHovered"), UWidgetHoveredStateRegistration::Bit.Union(UWidgetPressedStateRegistration::Bit), PressedHovered)
124 Возвращает GPassing
```

<a id="sym-1584516"></a>

## FOperatorBitwiseNotTest::RunTest

Source/Runtime/UMG/Private/Binding/States/Tests/WidgetStateBitfieldTests.cpp, строка 128 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOperatorBitwiseNotTest,"Slate.WidgetState.OperatorBitwiseNotTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FOperatorBitwiseNotTest::RunTest(const FString & Parameters)
```

AST · строки 128–149

```
130 Объявляет — bool GPassing = true;
132 Объявляет — FWidgetStateBitfield Test = {};
133 Обновляет GPassing операцией &= с TestEqual(TEXT("~{} is true"), ~Test, true)
137 Объявляет — FWidgetStateBitfield Pressed = {};
139 Вызывает Pressed.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
141 Обновляет GPassing операцией &= с TestEqual(TEXT("~Pressed is true"), ~Pressed, true)
143 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed & ~Pressed is false"), Pressed.Intersect(~Pressed), false)
144 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed does not have any flags ~Pressed"), Pressed.HasAnyFlags(~Pressed), false)
145 Обновляет GPassing операцией &= с TestEqual(TEXT("~Pressed does not have any flags Pressed"), (~Pressed).HasAnyFlags(Pressed), false)
148 Возвращает GPassing
```

<a id="sym-1584517"></a>

## FHasFlagTest::RunTest

Source/Runtime/UMG/Private/Binding/States/Tests/WidgetStateBitfieldTests.cpp, строка 152 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHasFlagTest,"Slate.WidgetState.HasFlagTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FHasFlagTest::RunTest(const FString & Parameters)
```

AST · строки 152–225

```
154 Объявляет — bool GPassing = true;
157 Объявляет — FWidgetStateBitfield Test = {};
159 Вызывает Test.SetBinaryStateSlow(FName("Pressed"), true)
160 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag true"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), true)
161 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag true"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), true)
162 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any binary flag true"), Test.HasAnyBinaryFlags(UWidgetPressedStateRegistration::Bit), true)
163 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all binary flag true"), Test.HasAllBinaryFlags(UWidgetPressedStateRegistration::Bit), true)
165 Вызывает Test.SetBinaryStateSlow(FName("Pressed"), false)
166 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag false"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), false)
167 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag false"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), false)
168 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any binary flag false"), Test.HasAnyBinaryFlags(UWidgetPressedStateRegistration::Bit), false)
169 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all binary flag false"), Test.HasAllBinaryFlags(UWidgetPressedStateRegistration::Bit), false)
171 Вызывает Test.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
172 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag true"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), true)
173 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag true"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), true)
174 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any binary flag true"), Test.HasAnyBinaryFlags(UWidgetPressedStateRegistration::Bit), true)
175 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all binary flag true"), Test.HasAllBinaryFlags(UWidgetPressedStateRegistration::Bit), true)
177 Вызывает Test.SetBinaryState(UWidgetPressedStateRegistration::Bit, false)
178 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag false"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), false)
179 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag false"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), false)
180 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any binary flag false"), Test.HasAnyBinaryFlags(UWidgetPressedStateRegistration::Bit), false)
181 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all binary flag false"), Test.HasAllBinaryFlags(UWidgetPressedStateRegistration::Bit), false)
184 Объявляет — uint8 PressedIndex = UWidgetStateSettings::Get()->GetBinaryStateIndex(FName("Pressed"));
186 Вызывает Test.SetBinaryState(PressedIndex, true)
187 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag true"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), true)
188 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag true"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), true)
189 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any binary flag true"), Test.HasAnyBinaryFlags(UWidgetPressedStateRegistration::Bit), true)
190 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all binary flag true"), Test.HasAllBinaryFlags(UWidgetPressedStateRegistration::Bit), true)
192 Вызывает Test.SetBinaryState(PressedIndex, false)
193 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag false"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), false)
194 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag false"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), false)
195 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any binary flag false"), Test.HasAnyBinaryFlags(UWidgetPressedStateRegistration::Bit), false)
196 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all binary flag false"), Test.HasAllBinaryFlags(UWidgetPressedStateRegistration::Bit), false)
200 Объявляет — FWidgetStateBitfield Test = {};
201 Объявляет — FWidgetStateBitfield PressedHovered = {};
203 Вызывает PressedHovered.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
204 Вызывает PressedHovered.SetBinaryState(UWidgetHoveredStateRegistration::Bit, true)
206 Вызывает Test.SetBinaryState(UWidgetPressedStateRegistration::Bit, true)
207 Вызывает Test.SetBinaryState(UWidgetHoveredStateRegistration::Bit, true)
208 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag true"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), true)
209 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag true"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), true)
210 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered any flag true"), Test.HasAnyFlags(UWidgetHoveredStateRegistration::Bit), true)
211 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered all flag true"), Test.HasAllFlags(UWidgetHoveredStateRegistration::Bit), true)
212 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered any flag true"), Test.HasAnyFlags(PressedHovered), true)
213 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered all flag true"), Test.HasAllFlags(PressedHovered), true)
215 Вызывает Test.SetBinaryState(UWidgetHoveredStateRegistration::Bit, false)
216 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed any flag true"), Test.HasAnyFlags(UWidgetPressedStateRegistration::Bit), true)
217 Обновляет GPassing операцией &= с TestEqual(TEXT("Pressed all flag true"), Test.HasAllFlags(UWidgetPressedStateRegistration::Bit), true)
218 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered any flag true"), Test.HasAnyFlags(UWidgetHoveredStateRegistration::Bit), false)
219 Обновляет GPassing операцией &= с TestEqual(TEXT("Hovered all flag true"), Test.HasAllFlags(UWidgetHoveredStateRegistration::Bit), false)
220 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered any flag true"), Test.HasAnyFlags(PressedHovered), true)
221 Обновляет GPassing операцией &= с TestEqual(TEXT("PressedHovered all flag true"), Test.HasAllFlags(PressedHovered), false)
224 Возвращает GPassing
```

<a id="sym-1584518"></a>

## FWidgetStateBitfield::FWidgetStateBitfield

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 9 · function

```
FWidgetStateBitfield::FWidgetStateBitfield()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1584519"></a>

## FWidgetStateBitfield::FWidgetStateBitfield

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 13 · function

```
FWidgetStateBitfield::FWidgetStateBitfield(const FName InStateName)
```

Передаёт управление SetBinaryStateSlow с аргументами InStateName, true. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetBinaryStateSlow(InStateName, true)
```

<a id="sym-1584520"></a>

## FWidgetStateBitfield::FWidgetStateBitfield

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 18 · function

```
FWidgetStateBitfield::FWidgetStateBitfield(const FName InStateName,const uint8 InValue)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1584521"></a>

## FWidgetStateBitfield::operator ~

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 22 · function

```
FWidgetStateBitfield FWidgetStateBitfield::operator ~() const
```

AST · строки 22–27

```
24 Объявляет — FWidgetStateBitfield Temp = *this;
25 Вызывает Temp.NegateStates()
26 Возвращает Temp
```

<a id="sym-1584522"></a>

## FWidgetStateBitfield::Intersect

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 29 · function

```
FWidgetStateBitfield FWidgetStateBitfield::Intersect(const FWidgetStateBitfield & Rhs) const
```

AST · строки 29–34

```
31 Объявляет — FWidgetStateBitfield Temp;
32 Записывает в Temp.BinaryStates значение BinaryStates & Rhs.BinaryStates
33 Возвращает Temp
```

<a id="sym-1584523"></a>

## FWidgetStateBitfield::Union

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 36 · function

```
FWidgetStateBitfield FWidgetStateBitfield::Union(const FWidgetStateBitfield & Rhs) const
```

AST · строки 36–41

```
38 Объявляет — FWidgetStateBitfield Temp;
39 Записывает в Temp.BinaryStates значение BinaryStates | Rhs.BinaryStates
40 Возвращает Temp
```

<a id="sym-1584524"></a>

## FWidgetStateBitfield::operator bool

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 43 · function

```
FWidgetStateBitfield::operator bool() const
```

Результат определяет оператор != для левого операнда BinaryStates и правого операнда 0.

Границы Ctags · строки 43–47

```
46 Возвращает BinaryStates != 0
```

<a id="sym-1584525"></a>

## FWidgetStateBitfield::HasBinaryStates

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 49 · function

```
bool FWidgetStateBitfield::HasBinaryStates() const
```

Результат определяет оператор != для левого операнда BinaryStates и правого операнда 0.

AST · строки 49–52

```
51 Возвращает BinaryStates != 0
```

<a id="sym-1584526"></a>

## FWidgetStateBitfield::HasEnumStates

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 54 · function

```
bool FWidgetStateBitfield::HasEnumStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1584527"></a>

## FWidgetStateBitfield::HasEmptyUsedEnumStates

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 59 · function

```
bool FWidgetStateBitfield::HasEmptyUsedEnumStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-1584528"></a>

## FWidgetStateBitfield::HasAnyFlags

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 64 · function

```
bool FWidgetStateBitfield::HasAnyFlags(const FWidgetStateBitfield & InBitfield) const
```

Возвращает результат HasAnyBinaryFlags с аргументами InBitfield. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает HasAnyBinaryFlags(InBitfield)
```

<a id="sym-1584529"></a>

## FWidgetStateBitfield::HasAllFlags

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 69 · function

```
bool FWidgetStateBitfield::HasAllFlags(const FWidgetStateBitfield & InBitfield) const
```

Возвращает результат HasAllBinaryFlags с аргументами InBitfield. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает HasAllBinaryFlags(InBitfield)
```

<a id="sym-1584530"></a>

## FWidgetStateBitfield::HasAnyBinaryFlags

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 74 · function

```
bool FWidgetStateBitfield::HasAnyBinaryFlags(const FWidgetStateBitfield & InBitfield) const
```

AST · строки 74–77

```
76 Возвращает (BinaryStates & InBitfield.BinaryStates) != 0
```

<a id="sym-1584531"></a>

## FWidgetStateBitfield::HasAllBinaryFlags

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 79 · function

```
bool FWidgetStateBitfield::HasAllBinaryFlags(const FWidgetStateBitfield & InBitfield) const
```

AST · строки 79–82

```
81 Возвращает (BinaryStates & InBitfield.BinaryStates) == InBitfield.BinaryStates
```

<a id="sym-1584532"></a>

## FWidgetStateBitfield::HasAnyEnumFlags

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 84 · function

```
bool FWidgetStateBitfield::HasAnyEnumFlags(const FWidgetStateBitfield & InBitfield) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–87

```
86 Возвращает false
```

<a id="sym-1584533"></a>

## FWidgetStateBitfield::HasAllEnumFlags

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 89 · function

```
bool FWidgetStateBitfield::HasAllEnumFlags(const FWidgetStateBitfield & InBitfield) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-1584534"></a>

## FWidgetStateBitfield::SetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 94 · function

```
void FWidgetStateBitfield::SetState(const FWidgetStateBitfield & InBitfield)
```

AST · строки 94–97

```
96 Записывает в *this значение InBitfield
```

<a id="sym-1584535"></a>

## FWidgetStateBitfield::NegateStates

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 99 · function

```
void FWidgetStateBitfield::NegateStates()
```

Передаёт управление NegateBinaryStates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает NegateBinaryStates()
```

<a id="sym-1584536"></a>

## FWidgetStateBitfield::SetBinaryState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 104 · function

```
void FWidgetStateBitfield::SetBinaryState(uint8 BinaryStateIndex,bool BinaryStateValue)
```

AST · строки 104–107

```
106 Записывает в BinaryStates значение (BinaryStates & ~(static_cast<uint64>(1) << BinaryStateIndex)) | (static_cast<uint64>(BinaryStateValue) << BinaryStateIndex)
```

<a id="sym-1584537"></a>

## FWidgetStateBitfield::SetBinaryState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 109 · function

```
void FWidgetStateBitfield::SetBinaryState(const FWidgetStateBitfield & BinaryStateBitfield,bool BinaryStateValue)
```

AST · строки 109–119

```
111 Если (BinaryStateValue)
113   Записывает в BinaryStates значение BinaryStates | BinaryStateBitfield.BinaryStates
115 Иначе
117   Записывает в BinaryStates значение BinaryStates & ~(BinaryStateBitfield.BinaryStates)
```

<a id="sym-1584538"></a>

## FWidgetStateBitfield::SetBinaryStateSlow

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 121 · function

```
void FWidgetStateBitfield::SetBinaryStateSlow(FName BinaryStateName,bool BinaryStateValue)
```

AST · строки 121–125

```
123 Объявляет — uint8 BinaryStateIndex = UWidgetStateSettings::Get()->GetBinaryStateIndex(BinaryStateName);
124 Вызывает SetBinaryState(BinaryStateIndex, BinaryStateValue)
```

<a id="sym-1584539"></a>

## FWidgetStateBitfield::NegateBinaryStates

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 127 · function

```
void FWidgetStateBitfield::NegateBinaryStates()
```

AST · строки 127–130

```
129 Записывает в BinaryStates значение ~BinaryStates
```

<a id="sym-1584540"></a>

## FWidgetStateBitfield::SetEnumState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 132 · function

```
void FWidgetStateBitfield::SetEnumState(uint8 EnumStateIndex,uint8 EnumStateValue)
```

AST · строки 132–134

```
133 Пустое тело функции.
```

<a id="sym-1584541"></a>

## FWidgetStateBitfield::SetEnumState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 136 · function

```
void FWidgetStateBitfield::SetEnumState(const FWidgetStateBitfield & EnumStateBitfield)
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-1584542"></a>

## FWidgetStateBitfield::SetEnumStateSlow

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 140 · function

```
void FWidgetStateBitfield::SetEnumStateSlow(FName EnumStateName,uint8 EnumStateValue)
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-1584543"></a>

## FWidgetStateBitfield::ClearEnumState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 144 · function

```
void FWidgetStateBitfield::ClearEnumState(const FWidgetStateBitfield & EnumStateBitfield)
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-1584544"></a>

## FWidgetStateBitfield::ClearEnumState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 148 · function

```
void FWidgetStateBitfield::ClearEnumState(uint8 EnumStateIndex)
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-1584545"></a>

## FWidgetStateBitfield::ClearEnumState

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 152 · function

```
void FWidgetStateBitfield::ClearEnumState(FName EnumStateName)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-1584546"></a>

## FWidgetStateBitfield::NegateEnumStates

Source/Runtime/UMG/Private/Binding/States/WidgetStateBitfield.cpp, строка 156 · function

```
void FWidgetStateBitfield::NegateEnumStates()
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-1584547"></a>

## UWidgetBinaryStateRegistration::GetStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 9 · function

```
FName UWidgetBinaryStateRegistration::GetStateName() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FName()
```

<a id="sym-1584548"></a>

## UWidgetBinaryStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 14 · function

```
bool UWidgetBinaryStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-1584549"></a>

## UWidgetBinaryStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 19 · function

```
void UWidgetBinaryStateRegistration::InitializeStaticBitfields() const
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1584550"></a>

## UWidgetHoveredStateRegistration::GetStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 25 · function

```
FName UWidgetHoveredStateRegistration::GetStateName() const
```

AST · строки 25–28

```
27 Возвращает StateName
```

<a id="sym-1584551"></a>

## UWidgetHoveredStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 30 · function

```
bool UWidgetHoveredStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-1584552"></a>

## UWidgetHoveredStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 35 · function

```
void UWidgetHoveredStateRegistration::InitializeStaticBitfields() const
```

AST · строки 35–38

```
37 Записывает в Bit значение FWidgetStateBitfield(GetStateName())
```

<a id="sym-1584553"></a>

## UWidgetPressedStateRegistration::GetStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 42 · function

```
FName UWidgetPressedStateRegistration::GetStateName() const
```

AST · строки 42–45

```
44 Возвращает StateName
```

<a id="sym-1584554"></a>

## UWidgetPressedStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 47 · function

```
bool UWidgetPressedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1584555"></a>

## UWidgetPressedStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 52 · function

```
void UWidgetPressedStateRegistration::InitializeStaticBitfields() const
```

AST · строки 52–55

```
54 Записывает в Bit значение FWidgetStateBitfield(GetStateName())
```

<a id="sym-1584556"></a>

## UWidgetDisabledStateRegistration::GetStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 59 · function

```
FName UWidgetDisabledStateRegistration::GetStateName() const
```

AST · строки 59–62

```
61 Возвращает StateName
```

<a id="sym-1584557"></a>

## UWidgetDisabledStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 64 · function

```
bool UWidgetDisabledStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

AST · строки 64–67

```
66 Возвращает !InWidget->GetIsEnabled()
```

<a id="sym-1584558"></a>

## UWidgetDisabledStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 69 · function

```
void UWidgetDisabledStateRegistration::InitializeStaticBitfields() const
```

AST · строки 69–72

```
71 Записывает в Bit значение FWidgetStateBitfield(GetStateName())
```

<a id="sym-1584559"></a>

## UWidgetSelectedStateRegistration::GetStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 76 · function

```
FName UWidgetSelectedStateRegistration::GetStateName() const
```

AST · строки 76–79

```
78 Возвращает StateName
```

<a id="sym-1584560"></a>

## UWidgetSelectedStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 81 · function

```
bool UWidgetSelectedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-1584561"></a>

## UWidgetSelectedStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 86 · function

```
void UWidgetSelectedStateRegistration::InitializeStaticBitfields() const
```

AST · строки 86–89

```
88 Записывает в Bit значение FWidgetStateBitfield(GetStateName())
```

<a id="sym-1584562"></a>

## UWidgetEnumStateRegistration::GetStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 91 · function

```
FName UWidgetEnumStateRegistration::GetStateName() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FName()
```

<a id="sym-1584563"></a>

## UWidgetEnumStateRegistration::GetRegisteredWidgetUsesState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 96 · function

```
bool UWidgetEnumStateRegistration::GetRegisteredWidgetUsesState(const UWidget * InWidget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-1584564"></a>

## UWidgetEnumStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 101 · function

```
uint8 UWidgetEnumStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

AST · строки 101–104

```
103 Возвращает 0
```

<a id="sym-1584565"></a>

## UWidgetEnumStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Binding/States/WidgetStateRegistration.cpp, строка 106 · function

```
void UWidgetEnumStateRegistration::InitializeStaticBitfields() const
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1584566"></a>

## UWidgetStateSettings::PostInitProperties

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 12 · function

```
void UWidgetStateSettings::PostInitProperties()
```

AST · строки 12–63

```
14 Вызывает Super::PostInitProperties()
17 Объявляет — TArray<UClass*> BinaryStateClasses;
18 Вызывает GetDerivedClasses(UWidgetBinaryStateRegistration::StaticClass(), BinaryStateClasses, false)
20 Вызывает BinaryStateRegistrationCDOs.Empty(BinaryStateClasses.Num())
21 Вызывает BinaryStateMap.Empty(BinaryStateClasses.Num())
22 Вызывает BinaryStates.Empty(BinaryStateClasses.Num())
24 Объявляет — uint8 BinaryStateIndex = 0;
25 Перебор — for (UClass* BinaryStateClass : BinaryStateClasses)
28   Объявляет — UWidgetBinaryStateRegistration* BinaryStateRegistrationCDO = CastChecked<UWidgetBinaryStateRegistration>(BinaryStateClass->GetDefaultObject());
29   Вызывает BinaryStateRegistrationCDOs.Add(BinaryStateRegistrationCDO)
31   Объявляет — FName BinaryStateName = BinaryStateRegistrationCDO->GetStateName();
32   Вызывает BinaryStateMap.Add(BinaryStateName, BinaryStateIndex)
33   Вызывает BinaryStates.Add(BinaryStateName)
34   Вызывает BinaryStateRegistrationCDO->InitializeStaticBitfields()
36   Операция — BinaryStateIndex++
41 Объявляет — TArray<UClass*> EnumStateClasses;
42 Вызывает GetDerivedClasses(UWidgetEnumStateRegistration::StaticClass(), EnumStateClasses, false)
44 Вызывает EnumStateRegistrationCDOs.Empty(EnumStateClasses.Num())
45 Вызывает EnumStateMap.Empty(EnumStateClasses.Num())
46 Вызывает EnumStates.Empty(EnumStateClasses.Num())
48 Объявляет — uint8 EnumStateIndex = 0;
49 Перебор — for (UClass* EnumStateClass : EnumStateClasses)
52   Объявляет — UWidgetEnumStateRegistration* EnumStateRegistrationCDO = CastChecked<UWidgetEnumStateRegistration>(EnumStateClass->GetDefaultObject());
53   Вызывает EnumStateRegistrationCDOs.Add(EnumStateRegistrationCDO)
55   Объявляет — FName EnumStateName = EnumStateRegistrationCDO->GetStateName();
56   Вызывает EnumStateMap.Add(EnumStateName, EnumStateIndex)
57   Вызывает EnumStates.Add(EnumStateName)
58   Вызывает EnumStateRegistrationCDO->InitializeStaticBitfields()
60   Операция — EnumStateIndex++
```

<a id="sym-1584567"></a>

## UWidgetStateSettings::GetAllStateNames

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 65 · function

```
void UWidgetStateSettings::GetAllStateNames(TArray<FName> & OutStateNames) const
```

AST · строки 65–70

```
67 Вызывает OutStateNames.Reset(BinaryStates.Num() + EnumStates.Num())
68 Вызывает OutStateNames.Append(BinaryStates)
69 Вызывает OutStateNames.Append(EnumStates)
```

<a id="sym-1584568"></a>

## UWidgetStateSettings::GetBinaryStateNames

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 72 · function

```
void UWidgetStateSettings::GetBinaryStateNames(TArray<FName> & OutBinaryStateNames) const
```

Выполняет присваивание OutBinaryStateNames из BinaryStates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в OutBinaryStateNames значение BinaryStates
```

<a id="sym-1584569"></a>

## UWidgetStateSettings::GetEnumStateNames

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 77 · function

```
void UWidgetStateSettings::GetEnumStateNames(TArray<FName> & OutEnumStateNames) const
```

Выполняет присваивание OutEnumStateNames из EnumStates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в OutEnumStateNames значение EnumStates
```

<a id="sym-1584570"></a>

## UWidgetStateSettings::GetBinaryStateIndex

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 82 · function

```
uint8 UWidgetStateSettings::GetBinaryStateIndex(const FName InBinaryStateName) const
```

Возвращает результат индексирования BinaryStateMap значением InBinaryStateName. Проверка допустимости индекса внутри оператора [] зависит от типа BinaryStateMap.

AST · строки 82–85

```
84 Возвращает BinaryStateMap[InBinaryStateName]
```

<a id="sym-1584571"></a>

## UWidgetStateSettings::GetEnumStateIndex

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 87 · function

```
uint8 UWidgetStateSettings::GetEnumStateIndex(const FName InEnumStateName) const
```

Возвращает результат индексирования EnumStateMap значением InEnumStateName. Проверка допустимости индекса внутри оператора [] зависит от типа EnumStateMap.

AST · строки 87–90

```
89 Возвращает EnumStateMap[InEnumStateName]
```

<a id="sym-1584572"></a>

## UWidgetStateSettings::GetBinaryStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 92 · function

```
FName UWidgetStateSettings::GetBinaryStateName(const uint8 InBinaryStateIndex) const
```

Возвращает результат индексирования BinaryStates значением InBinaryStateIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BinaryStates.

AST · строки 92–95

```
94 Возвращает BinaryStates[InBinaryStateIndex]
```

<a id="sym-1584573"></a>

## UWidgetStateSettings::GetEnumStateName

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 97 · function

```
FName UWidgetStateSettings::GetEnumStateName(const uint8 InEnumStateIndex) const
```

Возвращает результат индексирования EnumStates значением InEnumStateIndex. Проверка допустимости индекса внутри оператора [] зависит от типа EnumStates.

AST · строки 97–100

```
99 Возвращает EnumStates[InEnumStateIndex]
```

<a id="sym-1584574"></a>

## UWidgetStateSettings::GetInitialRegistrationBitfield

Source/Runtime/UMG/Private/Binding/States/WidgetStateSettings.cpp, строка 102 · function

```
FWidgetStateBitfield UWidgetStateSettings::GetInitialRegistrationBitfield(const UWidget * InWidget) const
```

AST с фрагментами · строки 102–137

```
104 Объявляет — FWidgetStateBitfield InitBitfield = {};
106 Объявляет — uint8 BinaryStateIndex = 0;
107 Перебор — for (const TObjectPtr<UWidgetBinaryStateRegistration>& BinaryStateRegistrationCDO : BinaryStateRegistrationCDOs)
109   Объявляет — bool InitBinaryState = BinaryStateRegistrationCDO->GetRegisteredWidgetState(InWidget);
110   Вызывает InitBitfield.SetBinaryState(BinaryStateIndex, InitBinaryState)
111   Операция — BinaryStateIndex++
113   Вызывает ensureMsgf(BinaryStateIndex <= 64, TEXT("Num Binary states should not exceed 64, as it is stored in a uint64. Remove 'UWidgetBinaryStateRegistration' subclasses from your project to address."))
116 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS uint8 EnumStateIndex = 0;
119 Перебор — for (const TObjectPtr<UWidgetEnumStateRegistration>& EnumStateRegistrationCDO : EnumStateRegistrationCDOs)
121   Объявляет — bool InitUsesEnumState = EnumStateRegistrationCDO->GetRegisteredWidgetUsesState(InWidget);
122   Если (InitUsesEnumState)
124     Объявляет — uint8 InitEnumState = EnumStateRegistrationCDO->GetRegisteredWidgetState(InWidget);
125     Вызывает InitBitfield.SetEnumState(EnumStateIndex, InitEnumState)
127   Иначе
129     Вызывает InitBitfield.ClearEnumState(EnumStateIndex)
131   Операция — EnumStateIndex++
134 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return InitBitfield;
```

<a id="sym-1584575"></a>

## UTextBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/TextBinding.cpp, строка 9 · function

```
bool UTextBinding::IsSupportedDestination(FProperty * Property) const
```

AST · строки 9–12

```
11 Возвращает IsConcreteTypeCompatibleWithReflectedType<FText>(Property)
```

<a id="sym-1584576"></a>

## UTextBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/TextBinding.cpp, строка 14 · function

```
bool UTextBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 14–21

```
16 Возвращает IsConcreteTypeCompatibleWithReflectedType<FText>(Property) || IsConcreteTypeCompatibleWithReflectedType<FString>(Property) || IsConcreteTypeCompatibleWithReflectedType<int32>(Property) || IsConcreteTypeCompatibleWithReflectedType<float>(Property)
```

<a id="sym-1584577"></a>

## UTextBinding::Bind

Source/Runtime/UMG/Private/Binding/TextBinding.cpp, строка 23 · function

```
void UTextBinding::Bind(FProperty * Property,FScriptDelegate * Delegate)
```

AST · строки 23–35

```
25 Если ( IsConcreteTypeCompatibleWithReflectedType<FText>(Property) )
27   Объявляет — static const FName BinderFunction("GetTextValue");
28   Вызывает Delegate->BindUFunction(this, BinderFunction)
30 Иначе
30   Если ( IsConcreteTypeCompatibleWithReflectedType<FString>(Property) )
32     Объявляет — static const FName BinderFunction("GetStringValue");
33     Вызывает Delegate->BindUFunction(this, BinderFunction)
```

<a id="sym-1584578"></a>

## UTextBinding::GetTextValue

Source/Runtime/UMG/Private/Binding/TextBinding.cpp, строка 37 · function

```
FText UTextBinding::GetTextValue() const
```

AST · строки 37–83

```
41 Если ( UObject* Source = SourceObject.Get() )
43   Если (NeedsConversion.Get(EConversion::None) == EConversion::None)
45     Объявляет — FText TextValue = FText::GetEmpty();
46     Если ( SourcePath.GetValue<FText>(Source, TextValue) )
48       Записывает в NeedsConversion значение EConversion::None
49       Возвращает TextValue
53   Если (NeedsConversion.Get(EConversion::String) == EConversion::String)
55     Объявляет — FString StringValue;
56     Если (SourcePath.GetValue<FString>(Source, StringValue))
58       Записывает в NeedsConversion значение EConversion::String
59       Возвращает FText::FromString(StringValue)
62   Если (NeedsConversion.Get(EConversion::Integer) == EConversion::Integer)
64     Объявляет — int32 IntegerValue;
65     Если (SourcePath.GetValue<int32>(Source, IntegerValue))
67       Записывает в NeedsConversion значение EConversion::Integer
68       Возвращает FText::AsNumber(IntegerValue)
71   Если (NeedsConversion.Get(EConversion::Float) == EConversion::Float)
73     Объявляет — float FloatValue;
74     Если (SourcePath.GetValue<float>(Source, FloatValue))
76       Записывает в NeedsConversion значение EConversion::Float
77       Возвращает FText::AsNumber(FloatValue)
82 Возвращает FText::GetEmpty()
```

<a id="sym-1584579"></a>

## UTextBinding::GetStringValue

Source/Runtime/UMG/Private/Binding/TextBinding.cpp, строка 85 · function

```
FString UTextBinding::GetStringValue() const
```

AST · строки 85–131

```
89 Если (UObject* Source = SourceObject.Get())
91   Если (NeedsConversion.Get(EConversion::None) == EConversion::None)
93     Объявляет — FString StringValue;
94     Если ( SourcePath.GetValue<FString>(Source, StringValue) )
96       Записывает в NeedsConversion значение EConversion::None
97       Возвращает StringValue
101   Если (NeedsConversion.Get(EConversion::Words) == EConversion::Words)
103     Объявляет — FText TextValue = FText::GetEmpty();
104     Если (SourcePath.GetValue<FText>(Source, TextValue))
106       Записывает в NeedsConversion значение EConversion::Words
107       Возвращает TextValue.ToString()
110   Если (NeedsConversion.Get(EConversion::Integer) == EConversion::Integer)
112     Объявляет — int32 IntegerValue;
113     Если (SourcePath.GetValue<int32>(Source, IntegerValue))
115       Записывает в NeedsConversion значение EConversion::Integer
116       Возвращает FString::FromInt(IntegerValue)
119   Если (NeedsConversion.Get(EConversion::Float) == EConversion::Float)
121     Объявляет — float FloatValue;
122     Если (SourcePath.GetValue<float>(Source, FloatValue))
124       Записывает в NeedsConversion значение EConversion::Float
125       Возвращает FString::SanitizeFloat(FloatValue)
130 Возвращает FString()
```

<a id="sym-1584580"></a>

## UVisibilityBinding::UVisibilityBinding

Source/Runtime/UMG/Private/Binding/VisibilityBinding.cpp, строка 10 · function

```
UVisibilityBinding::UVisibilityBinding()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1584581"></a>

## UVisibilityBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/VisibilityBinding.cpp, строка 14 · function

```
bool UVisibilityBinding::IsSupportedSource(FProperty * Property) const
```

Возвращает результат IsSupportedDestination с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает IsSupportedDestination(Property)
```

<a id="sym-1584582"></a>

## UVisibilityBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/VisibilityBinding.cpp, строка 19 · function

```
bool UVisibilityBinding::IsSupportedDestination(FProperty * Property) const
```

AST · строки 19–36

```
21 Объявляет — static const FName VisibilityEnum("ESlateVisibility");
23 Если ( FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property) )
25   Возвращает EnumProperty->GetEnum()->GetFName() == VisibilityEnum
27 Иначе
27   Если ( FByteProperty* ByteProperty = CastField<FByteProperty>(Property) )
29     Если ( ByteProperty->IsEnum() )
31       Возвращает ByteProperty->Enum->GetFName() == VisibilityEnum
35 Возвращает false
```

<a id="sym-1584583"></a>

## UVisibilityBinding::GetValue

Source/Runtime/UMG/Private/Binding/VisibilityBinding.cpp, строка 38 · function

```
ESlateVisibility UVisibilityBinding::GetValue() const
```

AST · строки 38–52

```
42 Если ( UObject* Source = SourceObject.Get() )
44   Объявляет — uint8 Value = 0;
45   Если ( SourcePath.GetValue<uint8>(Source, Value) )
47     Возвращает static_cast<ESlateVisibility>( Value )
51 Возвращает ESlateVisibility::Visible
```

<a id="sym-1584584"></a>

## UWidgetBinding::UWidgetBinding

Source/Runtime/UMG/Private/Binding/WidgetBinding.cpp, строка 10 · function

```
UWidgetBinding::UWidgetBinding()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1584585"></a>

## UWidgetBinding::IsSupportedDestination

Source/Runtime/UMG/Private/Binding/WidgetBinding.cpp, строка 14 · function

```
bool UWidgetBinding::IsSupportedDestination(FProperty * Property) const
```

Возвращает результат IsSupportedSource с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает IsSupportedSource(Property)
```

<a id="sym-1584586"></a>

## UWidgetBinding::IsSupportedSource

Source/Runtime/UMG/Private/Binding/WidgetBinding.cpp, строка 19 · function

```
bool UWidgetBinding::IsSupportedSource(FProperty * Property) const
```

AST · строки 19–30

```
21 Если ( IsConcreteTypeCompatibleWithReflectedType<UObject*>(Property) )
23   Если ( FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property) )
25     Возвращает ObjectProperty->PropertyClass->IsChildOf(UWidget::StaticClass())
29 Возвращает false
```

<a id="sym-1584587"></a>

## UWidgetBinding::GetValue

Source/Runtime/UMG/Private/Binding/WidgetBinding.cpp, строка 32 · function

```
UWidget * UWidgetBinding::GetValue() const
```

AST · строки 32–49

```
36 Если ( UObject* Source = SourceObject.Get() )
38   Объявляет — UObject* Value = nullptr;
39   Если ( SourcePath.GetValue<UObject*>(Source, Value) )
41     Если ( UWidget* Widget = Cast<UWidget>(Value) )
43       Возвращает Widget
48 Возвращает nullptr
```

<a id="sym-1584588"></a>

## UWidgetFieldNotificationExtension::AddFieldValueChangedDelegate

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 26 · function

```
FDelegateHandle UWidgetFieldNotificationExtension::AddFieldValueChangedDelegate(const UVisual * InObject,FFieldId InFieldId,FDelegate InNewDelegate)
```

AST · строки 26–29

```
28 Возвращает Delegates.Add(InObject, InFieldId, MoveTemp(InNewDelegate))
```

<a id="sym-1584589"></a>

## UWidgetFieldNotificationExtension::AddFieldValueChangedDelegate

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 31 · function

```
FDelegateHandle UWidgetFieldNotificationExtension::AddFieldValueChangedDelegate(const UVisual * InObject,FFieldId InFieldId,const FFieldValueChangedDynamicDelegate & InDelegate)
```

Возвращает результат Delegates.Add с аргументами InObject, InFieldId, InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Delegates.Add(InObject, InFieldId, InDelegate)
```

<a id="sym-1584590"></a>

## UWidgetFieldNotificationExtension::RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 36 · function

```
FRemoveFromResult UWidgetFieldNotificationExtension::RemoveFieldValueChangedDelegate(const UVisual * InObject,FFieldId InFieldId,FDelegateHandle InDelegateHandle)
```

Возвращает результат Delegates.RemoveFrom с аргументами InObject, InFieldId, InDelegateHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Delegates.RemoveFrom(InObject, InFieldId, InDelegateHandle)
```

<a id="sym-1584591"></a>

## UWidgetFieldNotificationExtension::RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 41 · function

```
FRemoveFromResult UWidgetFieldNotificationExtension::RemoveFieldValueChangedDelegate(const UVisual * InObject,FFieldId InFieldId,const FFieldValueChangedDynamicDelegate & InDelegate)
```

Возвращает результат Delegates.RemoveFrom с аргументами InObject, InFieldId, InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Delegates.RemoveFrom(InObject, InFieldId, InDelegate)
```

<a id="sym-1584592"></a>

## UWidgetFieldNotificationExtension::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 46 · function

```
FRemoveAllResult UWidgetFieldNotificationExtension::RemoveAllFieldValueChangedDelegates(const UVisual * InObject,FDelegateUserObjectConst InUserObject)
```

Возвращает результат Delegates.RemoveAll с аргументами InObject, InUserObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Delegates.RemoveAll(InObject, InUserObject)
```

<a id="sym-1584593"></a>

## UWidgetFieldNotificationExtension::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 51 · function

```
FRemoveAllResult UWidgetFieldNotificationExtension::RemoveAllFieldValueChangedDelegates(const UVisual * InObject,FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

Возвращает результат Delegates.RemoveAll с аргументами InObject, InFieldId, InUserObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Delegates.RemoveAll(InObject, InFieldId, InUserObject)
```

<a id="sym-1584594"></a>

## UWidgetFieldNotificationExtension::BroadcastFieldValueChanged

Source/Runtime/UMG/Private/Binding/WidgetFieldNotificationExtension.h, строка 56 · function

```
void UWidgetFieldNotificationExtension::BroadcastFieldValueChanged(UVisual * InObject,UE::FieldNotification::FFieldId InFieldId)
```

Передаёт управление Delegates.Broadcast с аргументами InObject, InFieldId. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Delegates.Broadcast(InObject, InFieldId)
```

<a id="sym-1584595"></a>

## UAsyncTaskDownloadImage::UAsyncTaskDownloadImage

Source/Runtime/UMG/Private/Blueprint/AsyncTaskDownloadImage.cpp, строка 21 · function

```
UAsyncTaskDownloadImage::UAsyncTaskDownloadImage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–28

```
22 Инициализирует — : Super(ObjectInitializer)
24 Если ( HasAnyFlags(RF_ClassDefaultObject) == false )
26   Вызывает AddToRoot()
```

<a id="sym-1584596"></a>

## UAsyncTaskDownloadImage::DownloadImage

Source/Runtime/UMG/Private/Blueprint/AsyncTaskDownloadImage.cpp, строка 30 · function

```
UAsyncTaskDownloadImage * UAsyncTaskDownloadImage::DownloadImage(FString URL)
```

AST · строки 30–36

```
32 Объявляет — UAsyncTaskDownloadImage* DownloadTask = NewObject<UAsyncTaskDownloadImage>();
33 Вызывает DownloadTask->Start(URL)
35 Возвращает DownloadTask
```

<a id="sym-1584597"></a>

## UAsyncTaskDownloadImage::Start

Source/Runtime/UMG/Private/Blueprint/AsyncTaskDownloadImage.cpp, строка 38 · function

```
void UAsyncTaskDownloadImage::Start(FString URL)
```

AST · строки 38–52

```
40 Ветка препроцессора — #if !UE_SERVER
42   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
44   Вызывает HttpRequest->OnProcessRequestComplete().BindUObject(this, &UAsyncTaskDownloadImage::HandleImageRequest)
45   Вызывает HttpRequest->SetURL(URL)
46   Вызывает HttpRequest->SetVerb(TEXT("GET"))
47   Вызывает HttpRequest->ProcessRequest()
48   Ветка препроцессора — #else
50     Вызывает RemoveFromRoot()
```

<a id="sym-1584598"></a>

## UAsyncTaskDownloadImage::HandleImageRequest

Source/Runtime/UMG/Private/Blueprint/AsyncTaskDownloadImage.cpp, строка 54 · function

```
void UAsyncTaskDownloadImage::HandleImageRequest(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 54–108

```
56 Ветка препроцессора — #if !UE_SERVER
58   Вызывает RemoveFromRoot()
60   Если ( bSucceeded && HttpResponse.IsValid() && EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()) && HttpResponse->GetContentLength() > 0 && HttpResponse->GetContent().Num() > 0 )
63     Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
64     Объявляет — TSharedPtr<IImageWrapper> ImageWrappers[3] = { ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG), ImageWrapperModule.CreateImageWrapper(EImageFormat::JPEG), ImageWrapperModule.CreateImageWrapper(EImageFormat::BMP), };
71     Перебор — for ( auto ImageWrapper : ImageWrappers )
73       Если ( ImageWrapper.IsValid() && ImageWrapper->SetCompressed(HttpResponse->GetContent().GetData(), HttpResponse->GetContent().Num()) && ImageWrapper->GetWidth() <= TNumericLimits<int32>::Max() && ImageWrapper->GetHeight() <= TNumericLimits<int32>::Max())
79         Объявляет — TArray64<uint8> RawData;
80         Объявляет — const ERGBFormat InFormat = ERGBFormat::BGRA;
81         Если ( ImageWrapper->GetRaw(InFormat, 8, RawData) )
83           Если ( UTexture2DDynamic* Texture = UTexture2DDynamic::Create(static_cast<int32>(ImageWrapper->GetWidth()), static_cast<int32>(ImageWrapper->GetHeight())) )
85             Записывает в Texture->SRGB значение true
86             Вызывает Texture->UpdateResource()
88             Объявляет — FTexture2DDynamicResource* TextureResource = static_cast<FTexture2DDynamicResource*>(Texture->GetResource());
89             Если (TextureResource)
91               Вызывает ENQUEUE_RENDER_COMMAND(FWriteRawDataToTexture)( [TextureResource, RawData = MoveTemp(RawData)](FRHICommandListImmediate& RHICmdList) { TextureResource->WriteRawToTexture_RenderThread(RawData); })
97             Вызывает OnSuccess.Broadcast(Texture)
98             Завершает вызов без значения
105   Вызывает OnFail.Broadcast(nullptr)
```

<a id="sym-1584599"></a>

## UAsyncTaskDownloadImage::HandleImageRequest::__anon89f3373b0102

Source/Runtime/UMG/Private/Blueprint/AsyncTaskDownloadImage.cpp, строка 93 · function

```
UAsyncTaskDownloadImage::HandleImageRequest::__anon89f3373b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [TextureResource, RawData = MoveTemp(RawData)]
94 Вызывает TextureResource->WriteRawToTexture_RenderThread(RawData)
```

<a id="sym-1584600"></a>

## UE::UMG::Private::CalculateOffsetArgument

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 21 · function

```
TPair<FMargin,bool> UE::UMG::Private::CalculateOffsetArgument(const FGameViewportWidgetSlot & Slot)
```

AST · строки 21–27

```
24 Объявляет — FVector2D FinalSize = FVector2D(Slot.Offsets.Right, Slot.Offsets.Bottom);
25 Объявляет — bool bUseAutoSize = FinalSize.IsZero() && !Slot.Anchors.IsStretchedVertical() && !Slot.Anchors.IsStretchedHorizontal();
26 Возвращает TPair<FMargin, bool>(Slot.Offsets, bUseAutoSize)
```

<a id="sym-1584601"></a>

## UGameViewportSubsystem::Initialize

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 33 · function

```
void UGameViewportSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 33–41

```
35 Вызывает Super::Initialize(Collection)
38 Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &ThisClass::HandleWorldCleanup)
39 Вызывает FWorldDelegates::OnWorldBeginTearDown.AddUObject(this, &ThisClass::HandleRemoveWorld)
40 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.AddUObject(this, &ThisClass::HandleRemoveWorld)
```

<a id="sym-1584602"></a>

## UGameViewportSubsystem::Deinitialize

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 43 · function

```
void UGameViewportSubsystem::Deinitialize()
```

AST · строки 43–75

```
46 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.RemoveAll(this)
47 Вызывает FWorldDelegates::OnWorldBeginTearDown.RemoveAll(this)
48 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
50 Если (ViewportWidgets.Num() > 0)
52   Операция — using FElement = TTuple<UWidget*, TWeakPtr<SConstraintCanvas>, TWeakObjectPtr<ULocalPlayer>>;
53   Объявляет — FMemMark Mark(FMemStack::Get());
54   Объявляет — TArray<FElement, TMemStackAllocator<>> TmpViewportWidgets;
55   Вызывает TmpViewportWidgets.Reserve(ViewportWidgets.Num())
56   Перебор — for (auto& Itt : ViewportWidgets)
58     Если (UWidget* Widget = Itt.Key.ResolveObjectPtr())
60       Вызывает TmpViewportWidgets.Emplace(Widget, Itt.Value.FullScreenWidget, Itt.Value.LocalPlayer)
63   Вызывает ViewportWidgets.Empty()
65   Перебор — for (FElement& Element : TmpViewportWidgets)
67     Если (Element.Get<0>()->bIsManagedByGameViewportSubsystem)
69       Вызывает RemoveWidgetInternal(Element.Get<0>(), Element.Get<1>(), Element.Get<2>())
74 Вызывает Super::Deinitialize()
```

<a id="sym-1584603"></a>

## UGameViewportSubsystem::Get

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 78 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UGameViewportSubsystem * UGameViewportSubsystem::Get(UWorld * World)
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Get()
```

<a id="sym-1584604"></a>

## UGameViewportSubsystem::Get

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 84 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UGameViewportSubsystem * UGameViewportSubsystem::Get()
```

AST · строки 84–87

```
86 Возвращает GEngine->GetEngineSubsystem<UGameViewportSubsystem>()
```

<a id="sym-1584605"></a>

## UGameViewportSubsystem::IsWidgetAdded

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 89 · function

```
bool UGameViewportSubsystem::IsWidgetAdded(const UWidget * Widget) const
```

AST · строки 89–107

```
91 Если (!Widget)
93   Вызывает FFrame::KismetExecutionMessage(TEXT("The Widget is invalid."), ELogVerbosity::Warning)
94   Возвращает false
97 Если (Widget->bIsManagedByGameViewportSubsystem)
99   Объявляет — TObjectKey<UWidget> WidgetKey = Widget;
100   Если (const FSlotInfo* FoundSlot = ViewportWidgets.Find(WidgetKey))
102     Возвращает FoundSlot->FullScreenWidget.IsValid()
106 Возвращает false
```

<a id="sym-1584606"></a>

## UGameViewportSubsystem::AddWidget

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 109 · function

```
bool UGameViewportSubsystem::AddWidget(UWidget * Widget,FGameViewportWidgetSlot Slot)
```

Возвращает результат AddToScreen с аргументами Widget, nullptr, Slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает AddToScreen(Widget, nullptr, Slot)
```

<a id="sym-1584607"></a>

## UGameViewportSubsystem::AddWidgetForPlayer

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 114 · function

```
bool UGameViewportSubsystem::AddWidgetForPlayer(UWidget * Widget,ULocalPlayer * Player,FGameViewportWidgetSlot Slot)
```

AST · строки 114–122

```
116 Если (!Player)
118   Вызывает FFrame::KismetExecutionMessage(TEXT("The Player is invalid."), ELogVerbosity::Warning)
119   Возвращает false
121 Возвращает AddToScreen(Widget, Player, Slot)
```

<a id="sym-1584608"></a>

## UGameViewportSubsystem::AddToScreen

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 124 · function

```
bool UGameViewportSubsystem::AddToScreen(UWidget * Widget,ULocalPlayer * Player,FGameViewportWidgetSlot & Slot)
```

AST · строки 124–197

```
126 Если (!Widget)
128   Вызывает FFrame::KismetExecutionMessage(TEXT("The Widget is invalid."), ELogVerbosity::Warning)
129   Возвращает false
132 Если (UPanelWidget* ParentPanel = Widget->GetParent())
134   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("The widget '%s' already has a parent widget. It can't also be added to the viewport!"), *Widget->GetName()), ELogVerbosity::Warning)
135   Возвращает false
139 Объявляет — UWorld* World = Widget->GetWorld();
140 Если (!World || !World->IsGameWorld())
142   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("The widget '%s' does not have a World."), *Widget->GetName()), ELogVerbosity::Warning)
143   Возвращает false
146 Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
147 Если (!ViewportClient)
149   Вызывает FFrame::KismetExecutionMessage(TEXT("No game viewport was found."), ELogVerbosity::Warning)
150   Возвращает false
153 Объявляет — SConstraintCanvas::FSlot* RawSlot = nullptr;
154 Объявляет — TSharedPtr<SConstraintCanvas> FullScreenCanvas;
156 Объявляет — TObjectKey<UWidget> WidgetKey = Widget;
157 Объявляет — FSlotInfo& SlotInfo = ViewportWidgets.FindOrAdd(WidgetKey);
158 Записывает в Widget->bIsManagedByGameViewportSubsystem значение true
160 Если (SlotInfo.FullScreenWidget.IsValid())
162   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("The widget '%s' was already added to the screen."), *Widget->GetName()), ELogVerbosity::Warning)
163   Возвращает false
166 Объявляет — TPair<FMargin, bool> OffsetArgument = UE::UMG::Private::CalculateOffsetArgument(Slot);
167 Записывает в FullScreenCanvas значение SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Offset(OffsetArgument.Get<0>()) .AutoSize(OffsetArgument.Get<1>()) .Anchors(Slot.Anchors) .Alignment(Slot.Alignment) .Expose(RawSlot)
175 Записывает в SlotInfo.Slot значение Slot
176 Записывает в SlotInfo.LocalPlayer значение Player
177 Записывает в SlotInfo.FullScreenWidget значение FullScreenCanvas
178 Записывает в SlotInfo.FullScreenWidgetSlot значение RawSlot
181 Вызывает check(RawSlot)
182 Вызывает RawSlot->AttachWidget(Widget->TakeWidget())
184 Если (Player)
186   Вызывает ViewportClient->AddViewportWidgetForPlayer(Player, FullScreenCanvas.ToSharedRef(), Slot.ZOrder)
188 Иначе
192   Вызывает ViewportClient->AddViewportWidgetContent(FullScreenCanvas.ToSharedRef(), Slot.ZOrder + 10)
194 Вызывает OnWidgetAdded.Broadcast(Widget, Player)
196 Возвращает true
```

<a id="sym-1584609"></a>

## UGameViewportSubsystem::RemoveWidget

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 199 · function

```
void UGameViewportSubsystem::RemoveWidget(UWidget * Widget)
```

AST · строки 199–210

```
201 Если (Widget && Widget->bIsManagedByGameViewportSubsystem)
203   Объявляет — FSlotInfo SlotInfo;
204   Объявляет — TObjectKey<UWidget> WidgetKey = Widget;
205   Вызывает ViewportWidgets.RemoveAndCopyValue(WidgetKey, SlotInfo)
206   Вызывает RemoveWidgetInternal(Widget, SlotInfo.FullScreenWidget, SlotInfo.LocalPlayer)
208   Вызывает OnWidgetRemoved.Broadcast(Widget)
```

<a id="sym-1584610"></a>

## UGameViewportSubsystem::RemoveWidgetInternal

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 212 · function

```
void UGameViewportSubsystem::RemoveWidgetInternal(UWidget * Widget,const TWeakPtr<SConstraintCanvas> & FullScreenWidget,const TWeakObjectPtr<ULocalPlayer> & LocalPlayer)
```

AST · строки 212–232

```
214 Записывает в Widget->bIsManagedByGameViewportSubsystem значение false
215 Если (TSharedPtr<SWidget> WidgetHost = FullScreenWidget.Pin())
218   Объявляет — UWorld* World = Widget->GetWorld();
219   Если (World && World->IsGameWorld())
221     Если (UGameViewportClient* ViewportClient = World->GetGameViewport())
223       Объявляет — TSharedRef<SWidget> WidgetHostRef = WidgetHost.ToSharedRef();
224       Вызывает ViewportClient->RemoveViewportWidgetContent(WidgetHostRef)
228       Вызывает ViewportClient->RemoveViewportWidgetForPlayer(LocalPlayer.Get(), WidgetHostRef)
```

<a id="sym-1584611"></a>

## UGameViewportSubsystem::GetWidgetSlot

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 234 · function

```
FGameViewportWidgetSlot UGameViewportSubsystem::GetWidgetSlot(const UWidget * Widget) const
```

AST · строки 234–247

```
236 Если (Widget && Widget->bIsManagedByGameViewportSubsystem)
238   Объявляет — TObjectKey<UWidget> WidgetKey = Widget;
239   Объявляет — const FSlotInfo* SlotInfo = ViewportWidgets.Find(WidgetKey);
240   Вызывает ensureMsgf(SlotInfo != nullptr, TEXT("The bIsManagedByGameViewportSubsystem should matches the ViewportWidgets state."))
241   Если (SlotInfo)
243     Возвращает SlotInfo->Slot
246 Возвращает FGameViewportWidgetSlot()
```

<a id="sym-1584612"></a>

## UGameViewportSubsystem::SetWidgetSlot

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 249 · function

```
void UGameViewportSubsystem::SetWidgetSlot(UWidget * Widget,FGameViewportWidgetSlot Slot)
```

AST · строки 249–269

```
251 Если (Widget && !Widget->HasAnyFlags(RF_BeginDestroyed))
253   Объявляет — TObjectKey<UWidget> WidgetKey = Widget;
254   Объявляет — FSlotInfo& SlotInfo = ViewportWidgets.FindOrAdd(WidgetKey);
255   Записывает в Widget->bIsManagedByGameViewportSubsystem значение true
256   Записывает в SlotInfo.Slot значение Slot
257   Если (TSharedPtr<SConstraintCanvas> WidgetHost = SlotInfo.FullScreenWidget.Pin())
259     Вызывает check(SlotInfo.FullScreenWidgetSlot)
260     Объявляет — TPair<FMargin, bool> OffsetArgument = UE::UMG::Private::CalculateOffsetArgument(Slot);
261     Вызывает SlotInfo.FullScreenWidgetSlot->SetOffset(OffsetArgument.Get<0>())
262     Вызывает SlotInfo.FullScreenWidgetSlot->SetAutoSize(OffsetArgument.Get<1>())
263     Вызывает SlotInfo.FullScreenWidgetSlot->SetAnchors(Slot.Anchors)
264     Вызывает SlotInfo.FullScreenWidgetSlot->SetAlignment(Slot.Alignment)
265     Вызывает SlotInfo.FullScreenWidgetSlot->SetZOrder(static_cast<float>(Slot.ZOrder))
266     Вызывает WidgetHost->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1584613"></a>

## UGameViewportSubsystem::SetWidgetSlotPosition

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 271 · function

```
FGameViewportWidgetSlot UGameViewportSubsystem::SetWidgetSlotPosition(FGameViewportWidgetSlot Slot,const UWidget * Widget,FVector2D Position,bool bRemoveDPIScale)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

AST · строки 271–285

```
273 Если (bRemoveDPIScale)
275   Объявляет — const float Scale = UWidgetLayoutLibrary::GetViewportScale(Widget);
276   Обновляет Position операцией /= с Scale
279 Объявляет — const FVector2f NewPosition = UE::Slate::CastToVector2f(Position);
280 Записывает в Slot.Offsets.Left значение NewPosition.X
281 Записывает в Slot.Offsets.Top значение NewPosition.Y
282 Записывает в Slot.Anchors значение FAnchors(0.f, 0.f)
284 Возвращает Slot
```

<a id="sym-1584614"></a>

## UGameViewportSubsystem::SetWidgetSlotDesiredSize

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 287 · function

```
FGameViewportWidgetSlot UGameViewportSubsystem::SetWidgetSlotDesiredSize(FGameViewportWidgetSlot Slot,FVector2D Size)
```

AST · строки 287–294

```
289 Объявляет — const FVector2f NewSize = UE::Slate::CastToVector2f(Size);
290 Записывает в Slot.Offsets.Right значение NewSize.X
291 Записывает в Slot.Offsets.Bottom значение NewSize.Y
292 Записывает в Slot.Anchors значение FAnchors(0.f, 0.f)
293 Возвращает Slot
```

<a id="sym-1584615"></a>

## UGameViewportSubsystem::HandleWorldCleanup

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 296 · function

```
void UGameViewportSubsystem::HandleWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResoures)
```

Передаёт управление HandleRemoveWorld с аргументами InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает HandleRemoveWorld(InWorld)
```

<a id="sym-1584616"></a>

## UGameViewportSubsystem::HandleRemoveWorld

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 301 · function

```
void UGameViewportSubsystem::HandleRemoveWorld(UWorld * InWorld)
```

AST · строки 301–323

```
303 Объявляет — TArray<UWidget*, TInlineAllocator<16>> WidgetsToRemove;
304 Цикл — for (FViewportWidgetList::TIterator Itt = ViewportWidgets.CreateIterator(); Itt; ++Itt)
306   Если (UWidget* Widget = Itt.Key().ResolveObjectPtr())
308     Если (Itt.Value().Slot.bAutoRemoveOnWorldRemoved && InWorld == Widget->GetWorld())
310       Вызывает WidgetsToRemove.Add(Widget)
313   Иначе
315     Вызывает Itt.RemoveCurrent()
319 Перебор — for (UWidget* Widget : WidgetsToRemove)
321   Вызывает Widget->RemoveFromParent()
```

<a id="sym-1584617"></a>

## UGameViewportSubsystem::HandleLevelRemovedFromWorld

Source/Runtime/UMG/Private/Blueprint/GameViewportSubsystem.cpp, строка 325 · function

```
void UGameViewportSubsystem::HandleLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 325–334

```
330 Если (InLevel == nullptr)
332   Вызывает HandleRemoveWorld(InWorld)
```

<a id="sym-1584618"></a>

## UUserListEntry::UUserListEntry

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 13 · function

```
UUserListEntry::UUserListEntry(const FObjectInitializer & Initializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(Initializer)
15 Пустое тело функции.
```

<a id="sym-1584619"></a>

## IUserListEntry::ReleaseEntry

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 18 · function

```
void IUserListEntry::ReleaseEntry(UUserWidget & ListEntryWidget)
```

AST · строки 18–28

```
20 Если (IUserListEntry* NativeImplementation = Cast<IUserListEntry>(&ListEntryWidget))
22   Вызывает NativeImplementation->NativeOnEntryReleased()
24 Иначе
24   Если (ListEntryWidget.Implements<UUserListEntry>())
26     Вызывает Execute_BP_OnEntryReleased(&ListEntryWidget)
```

<a id="sym-1584620"></a>

## IUserListEntry::UpdateItemSelection

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 30 · function

```
void IUserListEntry::UpdateItemSelection(UUserWidget & ListEntryWidget,bool bIsSelected)
```

AST · строки 30–40

```
32 Если (IUserListEntry* NativeImplementation = Cast<IUserListEntry>(&ListEntryWidget))
34   Вызывает NativeImplementation->NativeOnItemSelectionChanged(bIsSelected)
36 Иначе
36   Если (ListEntryWidget.Implements<UUserListEntry>())
38     Вызывает Execute_BP_OnItemSelectionChanged(&ListEntryWidget, bIsSelected)
```

<a id="sym-1584621"></a>

## IUserListEntry::UpdateItemExpansion

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 42 · function

```
void IUserListEntry::UpdateItemExpansion(UUserWidget & ListEntryWidget,bool bIsExpanded)
```

AST · строки 42–52

```
44 Если (IUserListEntry* NativeImplementation = Cast<IUserListEntry>(&ListEntryWidget))
46   Вызывает NativeImplementation->NativeOnItemExpansionChanged(bIsExpanded)
48 Иначе
48   Если (ListEntryWidget.Implements<UUserListEntry>())
50     Вызывает Execute_BP_OnItemExpansionChanged(&ListEntryWidget, bIsExpanded)
```

<a id="sym-1584622"></a>

## IUserListEntry::UpdateEntryDropIndicator

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 54 · function

```
void IUserListEntry::UpdateEntryDropIndicator(UUserWidget & ListEntryWidget,TOptional<EItemDropZone> DropZone)
```

AST · строки 54–60

```
56 Если (ListEntryWidget.Implements<UUserListEntry>() && DropZone.IsSet())
58   Вызывает Execute_BP_OnUpdateEntryDropIndicator(&ListEntryWidget, UDragDropOperation::ConvertSlateDropZoneToUMG(DropZone))
```

<a id="sym-1584623"></a>

## IUserListEntry::UpdateEntryDragOverState

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 62 · function

```
void IUserListEntry::UpdateEntryDragOverState(UUserWidget & ListEntryWidget,bool bIsDraggingOver)
```

AST · строки 62–68

```
64 Если (ListEntryWidget.Implements<UUserListEntry>())
66   Вызывает Execute_BP_OnEntryDragOverChanged(&ListEntryWidget, bIsDraggingOver)
```

<a id="sym-1584624"></a>

## IUserListEntry::EndEntryDropOperation

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 70 · function

```
void IUserListEntry::EndEntryDropOperation(UUserWidget & ListEntryWidget,bool bSuccess)
```

AST · строки 70–76

```
72 Если (ListEntryWidget.Implements<UUserListEntry>())
74   Вызывает Execute_BP_OnEndEntryDropOperation(&ListEntryWidget, bSuccess)
```

<a id="sym-1584625"></a>

## IUserListEntry::HandleEntryDragged

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 78 · function

```
void IUserListEntry::HandleEntryDragged(UUserWidget & ListEntryWidget,UDragDropOperation * Operation)
```

AST · строки 78–84

```
80 Если (ListEntryWidget.Implements<UUserListEntry>())
82   Вызывает Execute_BP_OnEntryDragged(&ListEntryWidget, Operation)
```

<a id="sym-1584626"></a>

## IUserListEntry::HandleEntryDropped

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 86 · function

```
void IUserListEntry::HandleEntryDropped(UUserWidget & ListEntryWidget,UDragDropOperation * Operation)
```

AST · строки 86–92

```
88 Если (ListEntryWidget.Implements<UUserListEntry>())
90   Вызывает Execute_BP_OnEntryDropped(&ListEntryWidget, Operation)
```

<a id="sym-1584627"></a>

## IUserListEntry::IsListItemSelected

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 94 · function

```
bool IUserListEntry::IsListItemSelected() const
```

AST · строки 94–97

```
96 Возвращает UUserListEntryLibrary::IsListItemSelected(Cast<UUserWidget>(const_cast<IUserListEntry*>(this)))
```

<a id="sym-1584628"></a>

## IUserListEntry::IsListItemExpanded

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 99 · function

```
bool IUserListEntry::IsListItemExpanded() const
```

AST · строки 99–102

```
101 Возвращает UUserListEntryLibrary::IsListItemExpanded(Cast<UUserWidget>(const_cast<IUserListEntry*>(this)))
```

<a id="sym-1584629"></a>

## IUserListEntry::GetOwningListView

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 104 · function

```
UListViewBase * IUserListEntry::GetOwningListView() const
```

AST · строки 104–107

```
106 Возвращает UUserListEntryLibrary::GetOwningListView(Cast<UUserWidget>(const_cast<IUserListEntry*>(this)))
```

<a id="sym-1584630"></a>

## IUserListEntry::NativeOnEntryReleased

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 109 · function

```
void IUserListEntry::NativeOnEntryReleased()
```

AST · строки 109–112

```
111 Вызывает Execute_BP_OnEntryReleased(Cast<UObject>(this))
```

<a id="sym-1584631"></a>

## IUserListEntry::NativeOnItemSelectionChanged

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 114 · function

```
void IUserListEntry::NativeOnItemSelectionChanged(bool bIsSelected)
```

AST · строки 114–117

```
116 Вызывает Execute_BP_OnItemSelectionChanged(Cast<UObject>(this), bIsSelected)
```

<a id="sym-1584632"></a>

## IUserListEntry::NativeOnItemExpansionChanged

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 119 · function

```
void IUserListEntry::NativeOnItemExpansionChanged(bool bIsExpanded)
```

AST · строки 119–122

```
121 Вызывает Execute_BP_OnItemExpansionChanged(Cast<UObject>(this), bIsExpanded)
```

<a id="sym-1584633"></a>

## UUserListEntryLibrary::IsListItemSelected

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 124 · function

```
bool UUserListEntryLibrary::IsListItemSelected(TScriptInterface<IUserListEntry> UserListEntry)
```

AST · строки 124–132

```
126 Объявляет — TSharedPtr<const IObjectTableRow> SlateRow = IObjectTableRow::ObjectRowFromUserWidget(Cast<UUserWidget>(UserListEntry.GetObject()));
127 Если (SlateRow.IsValid())
129   Возвращает SlateRow->IsItemSelected()
131 Возвращает false
```

<a id="sym-1584634"></a>

## UUserListEntryLibrary::IsListItemExpanded

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 134 · function

```
bool UUserListEntryLibrary::IsListItemExpanded(TScriptInterface<IUserListEntry> UserListEntry)
```

AST · строки 134–142

```
136 Объявляет — TSharedPtr<const IObjectTableRow> SlateRow = IObjectTableRow::ObjectRowFromUserWidget(Cast<UUserWidget>(UserListEntry.GetObject()));
137 Если (SlateRow.IsValid())
139   Возвращает SlateRow->IsItemExpanded()
141 Возвращает false
```

<a id="sym-1584635"></a>

## UUserListEntryLibrary::GetOwningListView

Source/Runtime/UMG/Private/Blueprint/IUserListEntry.cpp, строка 144 · function

```
UListViewBase * UUserListEntryLibrary::GetOwningListView(TScriptInterface<IUserListEntry> UserListEntry)
```

AST · строки 144–152

```
146 Объявляет — TSharedPtr<const IObjectTableRow> SlateRow = IObjectTableRow::ObjectRowFromUserWidget(Cast<UUserWidget>(UserListEntry.GetObject()));
147 Если (SlateRow.IsValid())
149   Возвращает SlateRow->GetOwningListView()
151 Возвращает nullptr
```

<a id="sym-1584636"></a>

## UUserObjectListEntry::UUserObjectListEntry

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 9 · function

```
UUserObjectListEntry::UUserObjectListEntry(const FObjectInitializer & Initializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(Initializer)
11 Пустое тело функции.
```

<a id="sym-1584637"></a>

## IUserObjectListEntry::NativeOnListItemObjectSet

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 14 · function

```
void IUserObjectListEntry::NativeOnListItemObjectSet(UObject * ListItemObject)
```

AST · строки 14–17

```
16 Вызывает Execute_OnListItemObjectSet(Cast<UObject>(this), ListItemObject)
```

<a id="sym-1584638"></a>

## IUserObjectListEntry::GetListItemObjectInternal

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 19 · function

```
UObject * IUserObjectListEntry::GetListItemObjectInternal() const
```

AST · строки 19–22

```
21 Возвращает UUserObjectListEntryLibrary::GetListItemObject(Cast<UUserWidget>(const_cast<IUserObjectListEntry*>(this)))
```

<a id="sym-1584639"></a>

## IUserObjectListEntry::SetListItemObject

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 24 · function

```
void IUserObjectListEntry::SetListItemObject(UUserWidget & ListEntryWidget,UObject * ListItemObject)
```

AST · строки 24–34

```
26 Если (IUserObjectListEntry* NativeImplementation = Cast<IUserObjectListEntry>(&ListEntryWidget))
28   Вызывает NativeImplementation->NativeOnListItemObjectSet(ListItemObject)
30 Иначе
30   Если (ListEntryWidget.Implements<UUserObjectListEntry>())
32     Вызывает Execute_OnListItemObjectSet(&ListEntryWidget, ListItemObject)
```

<a id="sym-1584640"></a>

## UUserObjectListEntryLibrary::GetListItemObject

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 36 · function

```
UObject * UUserObjectListEntryLibrary::GetListItemObject(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

AST · строки 36–47

```
38 Если (UUserWidget* EntryWidget = Cast<UUserWidget>(UserObjectListEntry.GetObject()))
40   Объявляет — const UListView* OwningListView = Cast<UListView>(UUserListEntryLibrary::GetOwningListView(EntryWidget));
41   Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = OwningListView ? OwningListView->ItemFromEntryWidget(*EntryWidget) : nullptr)
43     Возвращает *ListItem
46 Возвращает nullptr
```

<a id="sym-1584641"></a>

## UUserObjectListEntryLibrary::GetListItemIndex

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 49 · function

```
int32 UUserObjectListEntryLibrary::GetListItemIndex(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

AST · строки 49–62

```
51 Если (UUserWidget* EntryWidget = Cast<UUserWidget>(UserObjectListEntry.GetObject()))
53   Если (const UListView* OwningListView = Cast<UListView>(UUserListEntryLibrary::GetOwningListView(EntryWidget)))
55     Если (UObject* Item = UUserObjectListEntryLibrary::GetListItemObject(UserObjectListEntry))
57       Возвращает OwningListView->GetIndexForItem(Item)
61 Возвращает INDEX_NONE
```

<a id="sym-1584642"></a>

## UUserObjectListEntryLibrary::IsFirstWidget

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 64 · function

```
bool UUserObjectListEntryLibrary::IsFirstWidget(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

AST · строки 64–67

```
66 Возвращает UUserObjectListEntryLibrary::GetListItemIndex(UserObjectListEntry) == 0
```

<a id="sym-1584643"></a>

## UUserObjectListEntryLibrary::IsLastWidget

Source/Runtime/UMG/Private/Blueprint/IUserObjectListEntry.cpp, строка 69 · function

```
bool UUserObjectListEntryLibrary::IsLastWidget(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

AST · строки 69–83

```
71 Если (UUserWidget* EntryWidget = Cast<UUserWidget>(UserObjectListEntry.GetObject()))
73   Если (const UListView* OwningListView = Cast<UListView>(UUserListEntryLibrary::GetOwningListView(EntryWidget)))
75     Если (UObject* Item = UUserObjectListEntryLibrary::GetListItemObject(UserObjectListEntry))
77       Объявляет — const int32 Index = OwningListView->GetIndexForItem(Item);
78       Возвращает Index != INDEX_NONE && Index == OwningListView->GetNumItems() - 1
82 Возвращает false
```

<a id="sym-1584644"></a>

## FUserWidgetPool::FUserWidgetPool

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 7 · function

```
FUserWidgetPool::FUserWidgetPool(UWidget & InOwningWidget)
```

AST · строки 7–9

```
8 Инициализирует — : OwningWidget(&InOwningWidget)
9 Пустое тело функции.
```

<a id="sym-1584645"></a>

## FUserWidgetPool::~FUserWidgetPool

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 11 · function

```
FUserWidgetPool::~FUserWidgetPool()
```

Передаёт управление ResetPool без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает ResetPool()
```

<a id="sym-1584646"></a>

## FUserWidgetPool::SetWorld

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 16 · function

```
void FUserWidgetPool::SetWorld(UWorld * InOwningWorld)
```

Выполняет присваивание OwningWorld из InOwningWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в OwningWorld значение InOwningWorld
```

<a id="sym-1584647"></a>

## FUserWidgetPool::SetDefaultPlayerController

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 21 · function

```
void FUserWidgetPool::SetDefaultPlayerController(APlayerController * InDefaultPlayerController)
```

Выполняет присваивание DefaultPlayerController из InDefaultPlayerController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в DefaultPlayerController значение InDefaultPlayerController
```

<a id="sym-1584648"></a>

## FUserWidgetPool::RebuildWidgets

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 26 · function

```
void FUserWidgetPool::RebuildWidgets()
```

AST · строки 26–32

```
28 Перебор — for (UUserWidget* Widget : ActiveWidgets)
30   Вызывает CachedSlateByWidgetObject.Add(Widget, Widget->TakeWidget())
```

<a id="sym-1584649"></a>

## FUserWidgetPool::AddReferencedObjects

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 34 · function

```
void FUserWidgetPool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 34–38

```
36 Вызывает Collector.AddReferencedObjects<UUserWidget>(ActiveWidgets, OwningWidget.Get())
37 Вызывает Collector.AddReferencedObjects<UUserWidget>(InactiveWidgets, OwningWidget.Get())
```

<a id="sym-1584650"></a>

## FUserWidgetPool::Release

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 40 · function

```
void FUserWidgetPool::Release(UUserWidget * Widget,bool bReleaseSlate)
```

AST · строки 40–56

```
42 Если (Widget != nullptr)
44   Объявляет — const int32 ActiveWidgetIdx = ActiveWidgets.Find(Widget);
45   Если (ActiveWidgetIdx != INDEX_NONE)
47     Вызывает InactiveWidgets.Push(Widget)
48     Вызывает ActiveWidgets.RemoveAt(ActiveWidgetIdx)
50     Если (bReleaseSlate)
52       Вызывает CachedSlateByWidgetObject.Remove(Widget)
```

<a id="sym-1584651"></a>

## FUserWidgetPool::Release

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 58 · function

```
void FUserWidgetPool::Release(TArray<UUserWidget * > Widgets,bool bReleaseSlate)
```

AST · строки 58–64

```
60 Перебор — for (UUserWidget* Widget : Widgets)
62   Вызывает Release(Widget, bReleaseSlate)
```

<a id="sym-1584652"></a>

## FUserWidgetPool::ReleaseAll

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 66 · function

```
void FUserWidgetPool::ReleaseAll(bool bReleaseSlate)
```

AST · строки 66–75

```
68 Вызывает InactiveWidgets.Append(ActiveWidgets)
69 Вызывает ActiveWidgets.Empty()
71 Если (bReleaseSlate)
73   Вызывает CachedSlateByWidgetObject.Reset()
```

<a id="sym-1584653"></a>

## FUserWidgetPool::ResetPool

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 77 · function

```
void FUserWidgetPool::ResetPool()
```

AST · строки 77–82

```
79 Вызывает InactiveWidgets.Reset()
80 Вызывает ActiveWidgets.Reset()
81 Вызывает CachedSlateByWidgetObject.Reset()
```

<a id="sym-1584654"></a>

## FUserWidgetPool::ReleaseInactiveSlateResources

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 84 · function

```
void FUserWidgetPool::ReleaseInactiveSlateResources()
```

AST · строки 84–90

```
86 Перебор — for (UUserWidget* InactiveWidget : InactiveWidgets)
88   Вызывает CachedSlateByWidgetObject.Remove(InactiveWidget)
```

<a id="sym-1584655"></a>

## FUserWidgetPool::ReleaseAllSlateResources

Source/Runtime/UMG/Private/Blueprint/UserWidgetPool.cpp, строка 92 · function

```
void FUserWidgetPool::ReleaseAllSlateResources()
```

Передаёт управление CachedSlateByWidgetObject.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает CachedSlateByWidgetObject.Reset()
```

<a id="sym-1584656"></a>

## UBackgroundBlur::UBackgroundBlur

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 19 · function

```
UBackgroundBlur::UBackgroundBlur(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–31

```
20 Инициализирует — : Super(ObjectInitializer) , Padding(0.f, 0.f) , bApplyAlphaToBlur(true) , BlurStrength(0.f) , bOverrideAutoRadiusCalculation(false) , BlurRadius(0) , CornerRadius(0,0,0,0) , LowQualityFallbackBrush(FSlateNoResource())
29 Записывает в bIsVariable значение false
30 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1584657"></a>

## UBackgroundBlur::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 33 · function

```
void UBackgroundBlur::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 33–38

```
35 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
37 Вызывает MyBackgroundBlur.Reset()
```

<a id="sym-1584658"></a>

## UBackgroundBlur::GetSlotClass

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 40 · function

```
UClass * UBackgroundBlur::GetSlotClass() const
```

Возвращает результат UBackgroundBlurSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UBackgroundBlurSlot::StaticClass()
```

<a id="sym-1584659"></a>

## UBackgroundBlur::RebuildWidget

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 45 · function

```
TSharedRef<SWidget> UBackgroundBlur::RebuildWidget()
```

AST · строки 45–55

```
47 Записывает в MyBackgroundBlur значение SNew(SBackgroundBlur)
49 Если ( GetChildrenCount() > 0 )
51   Вызывает Cast<UBackgroundBlurSlot>(GetContentSlot())->BuildSlot(MyBackgroundBlur.ToSharedRef())
54 Возвращает MyBackgroundBlur.ToSharedRef()
```

<a id="sym-1584660"></a>

## UBackgroundBlur::SynchronizeProperties

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 59 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UBackgroundBlur::SynchronizeProperties()
```

AST · строки 59–75

```
61 Вызывает Super::SynchronizeProperties()
63 Если (MyBackgroundBlur.IsValid())
65   Вызывает MyBackgroundBlur->SetPadding(Padding)
66   Вызывает MyBackgroundBlur->SetHAlign(HorizontalAlignment)
67   Вызывает MyBackgroundBlur->SetVAlign(VerticalAlignment)
69   Вызывает MyBackgroundBlur->SetApplyAlphaToBlur(bApplyAlphaToBlur)
70   Вызывает MyBackgroundBlur->SetBlurRadius(bOverrideAutoRadiusCalculation ? BlurRadius : TOptional<int32>())
71   Вызывает MyBackgroundBlur->SetBlurStrength(BlurStrength)
72   Вызывает MyBackgroundBlur->SetLowQualityBackgroundBrush(&LowQualityFallbackBrush)
73   Вызывает MyBackgroundBlur->SetCornerRadius(CornerRadius)
```

<a id="sym-1584661"></a>

## UBackgroundBlur::OnSlotAdded

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 77 · function

```
void UBackgroundBlur::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 77–90

```
79 Объявляет — UBackgroundBlurSlot* BackgroundBlurSlot = CastChecked<UBackgroundBlurSlot>(InSlot);
80 Вызывает BackgroundBlurSlot->SetPadding(Padding)
81 Вызывает BackgroundBlurSlot->SetHorizontalAlignment(HorizontalAlignment)
82 Вызывает BackgroundBlurSlot->SetVerticalAlignment(VerticalAlignment)
85 Если (MyBackgroundBlur.IsValid())
88   Вызывает BackgroundBlurSlot->BuildSlot(MyBackgroundBlur.ToSharedRef())
```

<a id="sym-1584662"></a>

## UBackgroundBlur::OnSlotRemoved

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 92 · function

```
void UBackgroundBlur::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 92–99

```
95 Если (MyBackgroundBlur.IsValid())
97   Вызывает MyBackgroundBlur->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1584663"></a>

## UBackgroundBlur::SetPadding

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 101 · function

```
void UBackgroundBlur::SetPadding(FMargin InPadding)
```

AST · строки 101–108

```
103 Записывает в Padding значение InPadding
104 Если (MyBackgroundBlur.IsValid())
106   Вызывает MyBackgroundBlur->SetPadding(InPadding)
```

<a id="sym-1584664"></a>

## UBackgroundBlur::GetPadding

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 110 · function

```
FMargin UBackgroundBlur::GetPadding() const
```

AST · строки 110–113

```
112 Возвращает Padding
```

<a id="sym-1584665"></a>

## UBackgroundBlur::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 115 · function

```
void UBackgroundBlur::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 115–122

```
117 Записывает в HorizontalAlignment значение InHorizontalAlignment
118 Если (MyBackgroundBlur.IsValid())
120   Вызывает MyBackgroundBlur->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1584666"></a>

## UBackgroundBlur::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 124 · function

```
EHorizontalAlignment UBackgroundBlur::GetHorizontalAlignment() const
```

AST · строки 124–127

```
126 Возвращает HorizontalAlignment
```

<a id="sym-1584667"></a>

## UBackgroundBlur::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 129 · function

```
void UBackgroundBlur::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 129–136

```
131 Записывает в VerticalAlignment значение InVerticalAlignment
132 Если (MyBackgroundBlur.IsValid())
134   Вызывает MyBackgroundBlur->SetVAlign(InVerticalAlignment)
```

<a id="sym-1584668"></a>

## UBackgroundBlur::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 138 · function

```
EVerticalAlignment UBackgroundBlur::GetVerticalAlignment() const
```

AST · строки 138–141

```
140 Возвращает VerticalAlignment
```

<a id="sym-1584669"></a>

## UBackgroundBlur::SetApplyAlphaToBlur

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 143 · function

```
void UBackgroundBlur::SetApplyAlphaToBlur(bool bInApplyAlphaToBlur)
```

AST · строки 143–150

```
145 Записывает в bApplyAlphaToBlur значение bInApplyAlphaToBlur
146 Если (MyBackgroundBlur.IsValid())
148   Вызывает MyBackgroundBlur->SetApplyAlphaToBlur(bInApplyAlphaToBlur)
```

<a id="sym-1584670"></a>

## UBackgroundBlur::GetApplyAlphaToBlur

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 152 · function

```
bool UBackgroundBlur::GetApplyAlphaToBlur() const
```

AST · строки 152–155

```
154 Возвращает bApplyAlphaToBlur
```

<a id="sym-1584671"></a>

## UBackgroundBlur::SetOverrideAutoRadiusCalculation

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 157 · function

```
void UBackgroundBlur::SetOverrideAutoRadiusCalculation(bool InOverrideAutoRadiusCalculation)
```

AST · строки 157–165

```
159 Записывает в bOverrideAutoRadiusCalculation значение InOverrideAutoRadiusCalculation
160 Если (MyBackgroundBlur.IsValid())
163   Вызывает MyBackgroundBlur->SetBlurRadius(bOverrideAutoRadiusCalculation ? BlurRadius : TOptional<int32>())
```

<a id="sym-1584672"></a>

## UBackgroundBlur::GetOverrideAutoRadiusCalculation

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 167 · function

```
bool UBackgroundBlur::GetOverrideAutoRadiusCalculation() const
```

AST · строки 167–170

```
169 Возвращает bOverrideAutoRadiusCalculation
```

<a id="sym-1584673"></a>

## UBackgroundBlur::SetBlurRadius

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 172 · function

```
void UBackgroundBlur::SetBlurRadius(int32 InBlurRadius)
```

AST · строки 172–180

```
174 Записывает в BlurRadius значение InBlurRadius
175 Если (MyBackgroundBlur.IsValid())
177   Вызывает MyBackgroundBlur->SetBlurRadius(InBlurRadius)
178   Записывает в bOverrideAutoRadiusCalculation значение true
```

<a id="sym-1584674"></a>

## UBackgroundBlur::GetBlurRadius

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 182 · function

```
int32 UBackgroundBlur::GetBlurRadius() const
```

AST · строки 182–185

```
184 Возвращает BlurRadius
```

<a id="sym-1584675"></a>

## UBackgroundBlur::SetBlurStrength

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 187 · function

```
void UBackgroundBlur::SetBlurStrength(float InStrength)
```

AST · строки 187–194

```
189 Записывает в BlurStrength значение InStrength
190 Если (MyBackgroundBlur.IsValid())
192   Вызывает MyBackgroundBlur->SetBlurStrength(InStrength)
```

<a id="sym-1584676"></a>

## UBackgroundBlur::GetBlurStrength

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 196 · function

```
float UBackgroundBlur::GetBlurStrength() const
```

AST · строки 196–199

```
198 Возвращает BlurStrength
```

<a id="sym-1584677"></a>

## UBackgroundBlur::SetCornerRadius

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 201 · function

```
void UBackgroundBlur::SetCornerRadius(FVector4 InCornerRadius)
```

AST · строки 201–208

```
203 Записывает в CornerRadius значение InCornerRadius
204 Если (MyBackgroundBlur.IsValid())
206   Вызывает MyBackgroundBlur->SetCornerRadius(InCornerRadius)
```

<a id="sym-1584678"></a>

## UBackgroundBlur::GetCornerRadius

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 210 · function

```
FVector4 UBackgroundBlur::GetCornerRadius() const
```

AST · строки 210–213

```
212 Возвращает CornerRadius
```

<a id="sym-1584679"></a>

## UBackgroundBlur::SetLowQualityFallbackBrush

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 215 · function

```
void UBackgroundBlur::SetLowQualityFallbackBrush(const FSlateBrush & InBrush)
```

AST · строки 215–222

```
217 Записывает в LowQualityFallbackBrush значение InBrush
218 Если (MyBackgroundBlur.IsValid())
220   Вызывает MyBackgroundBlur->SetLowQualityBackgroundBrush(&LowQualityFallbackBrush)
```

<a id="sym-1584680"></a>

## UBackgroundBlur::GetLowQualityFallbackBrush

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 224 · function

```
FSlateBrush UBackgroundBlur::GetLowQualityFallbackBrush() const
```

AST · строки 224–227

```
226 Возвращает LowQualityFallbackBrush
```

<a id="sym-1584681"></a>

## UBackgroundBlur::Serialize

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 231 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UBackgroundBlur::Serialize(FArchive & Ar)
```

AST · строки 231–236

```
233 Вызывает Super::Serialize(Ar)
235 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
```

<a id="sym-1584682"></a>

## UBackgroundBlur::PostLoad

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 238 · function

```
void UBackgroundBlur::PostLoad()
```

AST · строки 238–261

```
240 Вызывает Super::PostLoad()
242 Если ( GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::AddedBackgroundBlurContentSlot )
245   Если ( UPanelSlot* PanelSlot = GetContentSlot() )
247     Если ( PanelSlot->IsA<UBackgroundBlurSlot>() == false )
249       Объявляет — UBackgroundBlurSlot* BlurSlot = NewObject<UBackgroundBlurSlot>(this);
250       Записывает в BlurSlot->Content значение PanelSlot->Content
251       Записывает в BlurSlot->Content->Slot значение BlurSlot
252       Записывает в BlurSlot->Parent значение this
253       Записывает в Slots[0] значение BlurSlot
257       Вызывает PanelSlot->MarkAsGarbage()
```

<a id="sym-1584683"></a>

## UBackgroundBlur::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 265 · function

```
void UBackgroundBlur::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 265–302

```
267 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
269 Объявляет — static bool IsReentrant = false;
271 Если (!IsReentrant)
273   Записывает в IsReentrant значение true
275   Если (PropertyChangedEvent.Property)
277     Объявляет — static const FName PaddingName("Padding");
278     Объявляет — static const FName HorizontalAlignmentName("HorizontalAlignment");
279     Объявляет — static const FName VerticalAlignmentName("VerticalAlignment");
281     Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
283     Если (UBackgroundBlurSlot* BlurSlot = Cast<UBackgroundBlurSlot>(GetContentSlot()))
285       Если (PropertyName == PaddingName)
287         Вызывает FObjectEditorUtils::MigratePropertyValue(this, PaddingName, BlurSlot, PaddingName)
289       Иначе
289         Если (PropertyName == HorizontalAlignmentName)
291           Вызывает FObjectEditorUtils::MigratePropertyValue(this, HorizontalAlignmentName, BlurSlot, HorizontalAlignmentName)
293         Иначе
293           Если (PropertyName == VerticalAlignmentName)
295             Вызывает FObjectEditorUtils::MigratePropertyValue(this, VerticalAlignmentName, BlurSlot, VerticalAlignmentName)
300   Записывает в IsReentrant значение false
```

<a id="sym-1584684"></a>

## UBackgroundBlur::GetPaletteCategory

Source/Runtime/UMG/Private/Components/BackgroundBlur.cpp, строка 304 · function

```
const FText UBackgroundBlur::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "SpecialFX", "Special Effects". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает LOCTEXT("SpecialFX", "Special Effects")
```

<a id="sym-1584685"></a>

## UBackgroundBlurSlot::UBackgroundBlurSlot

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 13 · function

```
UBackgroundBlurSlot::UBackgroundBlurSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 13–22

```
14 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Padding = FMargin(4.f, 2.f);
19 Записывает в HorizontalAlignment значение HAlign_Fill
20 Записывает в VerticalAlignment значение VAlign_Fill
21 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584686"></a>

## UBackgroundBlurSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 24 · function

```
void UBackgroundBlurSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Вызывает BackgroundBlur.Reset()
```

<a id="sym-1584687"></a>

## UBackgroundBlurSlot::BuildSlot

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 31 · function

```
void UBackgroundBlurSlot::BuildSlot(TSharedRef<SBackgroundBlur> InBackgroundBlur)
```

AST с фрагментами · строки 31–42

```
33 Записывает в BackgroundBlur значение InBackgroundBlur
35 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BackgroundBlur->SetPadding(Padding);
37 Вызывает BackgroundBlur->SetHAlign(HorizontalAlignment)
38 Вызывает BackgroundBlur->SetVAlign(VerticalAlignment)
39 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS BackgroundBlur->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget);
```

<a id="sym-1584688"></a>

## UBackgroundBlurSlot::GetPadding

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UBackgroundBlurSlot::GetPadding() const
```

AST · строки 45–48

```
47 Возвращает Padding
```

<a id="sym-1584689"></a>

## UBackgroundBlurSlot::SetPadding

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 50 · function

```
void UBackgroundBlurSlot::SetPadding(FMargin InPadding)
```

AST · строки 50–54

```
52 Записывает в Padding значение InPadding
53 Вызывает CastChecked<UBackgroundBlur>(Parent)->SetPadding(InPadding)
```

<a id="sym-1584690"></a>

## UBackgroundBlurSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 56 · function

```
EHorizontalAlignment UBackgroundBlurSlot::GetHorizontalAlignment() const
```

AST · строки 56–59

```
58 Возвращает HorizontalAlignment
```

<a id="sym-1584691"></a>

## UBackgroundBlurSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 61 · function

```
void UBackgroundBlurSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 61–65

```
63 Записывает в HorizontalAlignment значение InHorizontalAlignment
64 Вызывает CastChecked<UBackgroundBlur>(Parent)->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1584692"></a>

## UBackgroundBlurSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 67 · function

```
EVerticalAlignment UBackgroundBlurSlot::GetVerticalAlignment() const
```

AST · строки 67–70

```
69 Возвращает VerticalAlignment
```

<a id="sym-1584693"></a>

## UBackgroundBlurSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 72 · function

```
void UBackgroundBlurSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 72–76

```
74 Записывает в VerticalAlignment значение InVerticalAlignment
75 Вызывает CastChecked<UBackgroundBlur>(Parent)->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1584694"></a>

## UBackgroundBlurSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 79 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UBackgroundBlurSlot::SynchronizeProperties()
```

AST с фрагментами · строки 79–89

```
81 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ( BackgroundBlur.IsValid() )
84 Вызывает SetPadding(Padding)
85 Вызывает SetHorizontalAlignment(HorizontalAlignment)
86 Вызывает SetVerticalAlignment(VerticalAlignment)
88 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584695"></a>

## UBackgroundBlurSlot::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/BackgroundBlurSlot.cpp, строка 93 · function

```
void UBackgroundBlurSlot::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 93–130

```
95 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
97 Объявляет — static bool IsReentrant = false;
99 Если ( !IsReentrant )
101   Записывает в IsReentrant значение true
103   Если ( PropertyChangedEvent.Property )
105     Объявляет — static const FName PaddingName("Padding");
106     Объявляет — static const FName HorizontalAlignmentName("HorizontalAlignment");
107     Объявляет — static const FName VerticalAlignmentName("VerticalAlignment");
109     Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
111     Если ( UBackgroundBlur* ParentBackgroundBlur = CastChecked<UBackgroundBlur>(Parent) )
113       Если (PropertyName == PaddingName)
115         Вызывает FObjectEditorUtils::MigratePropertyValue(this, PaddingName, ParentBackgroundBlur, PaddingName)
117       Иначе
117         Если (PropertyName == HorizontalAlignmentName)
119           Вызывает FObjectEditorUtils::MigratePropertyValue(this, HorizontalAlignmentName, ParentBackgroundBlur, HorizontalAlignmentName)
121         Иначе
121           Если (PropertyName == VerticalAlignmentName)
123             Вызывает FObjectEditorUtils::MigratePropertyValue(this, VerticalAlignmentName, ParentBackgroundBlur, VerticalAlignmentName)
128   Записывает в IsReentrant значение false
```

<a id="sym-1584696"></a>

## UBorder::UBorder

Source/Runtime/UMG/Private/Components/Border.cpp, строка 22 · function

```
UBorder::UBorder(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 22–40

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в bIsVariable значение false
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ContentColorAndOpacity = FLinearColor::White;
29 Записывает в BrushColor значение FLinearColor::White
31 Записывает в Padding значение FMargin(4, 2)
33 Записывает в HorizontalAlignment значение HAlign_Fill
34 Записывает в VerticalAlignment значение VAlign_Fill
36 Записывает в DesiredSizeScale значение FVector2D(1, 1)
38 Записывает в bShowEffectWhenDisabled значение true
39 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584697"></a>

## UBorder::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Border.cpp, строка 42 · function

```
void UBorder::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 42–47

```
44 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
46 Вызывает MyBorder.Reset()
```

<a id="sym-1584698"></a>

## UBorder::RebuildWidget

Source/Runtime/UMG/Private/Components/Border.cpp, строка 49 · function

```
TSharedRef<SWidget> UBorder::RebuildWidget()
```

AST · строки 49–60

```
51 Записывает в MyBorder значение SNew(SBorder) .FlipForRightToLeftFlowDirection(bFlipForRightToLeftFlowDirection)
54 Если ( GetChildrenCount() > 0 )
56   Вызывает Cast<UBorderSlot>(GetContentSlot())->BuildSlot(MyBorder.ToSharedRef())
59 Возвращает MyBorder.ToSharedRef()
```

<a id="sym-1584699"></a>

## UBorder::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Border.cpp, строка 62 · function

```
void UBorder::SynchronizeProperties()
```

AST с фрагментами · строки 62–90

```
64 Вызывает Super::SynchronizeProperties()
66 Если (!MyBorder.IsValid())
68   Завершает вызов без значения
71 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TAttribute<FLinearColor> ContentColorAndOpacityBinding = PROPERTY_BINDING(FLinearColor, ContentColorAndOpacity);
73 Объявляет — TAttribute<FSlateColor> BrushColorBinding = OPTIONAL_BINDING_CONVERT(FLinearColor, BrushColor, FSlateColor, ConvertLinearColorToSlateColor);
74 Объявляет — TAttribute<const FSlateBrush*> ImageBinding = OPTIONAL_BINDING_CONVERT(FSlateBrush, Background, const FSlateBrush*, ConvertImage);
76 Вызывает MyBorder->SetPadding(Padding)
77 Вызывает MyBorder->SetBorderBackgroundColor(BrushColorBinding)
78 Вызывает MyBorder->SetColorAndOpacity(ContentColorAndOpacityBinding)
80 Вызывает MyBorder->SetBorderImage(ImageBinding)
82 Вызывает MyBorder->SetDesiredSizeScale(DesiredSizeScale)
83 Вызывает MyBorder->SetShowEffectWhenDisabled(bShowEffectWhenDisabled != 0)
84 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MyBorder->SetOnMouseButtonDown(BIND_UOBJECT_DELEGATE(FPointerEventHandler, HandleMouseButtonDown));
87 Вызывает MyBorder->SetOnMouseButtonUp(BIND_UOBJECT_DELEGATE(FPointerEventHandler, HandleMouseButtonUp))
88 Вызывает MyBorder->SetOnMouseMove(BIND_UOBJECT_DELEGATE(FPointerEventHandler, HandleMouseMove))
89 Вызывает MyBorder->SetOnMouseDoubleClick(BIND_UOBJECT_DELEGATE(FPointerEventHandler, HandleMouseDoubleClick))
```

<a id="sym-1584700"></a>

## UBorder::GetSlotClass

Source/Runtime/UMG/Private/Components/Border.cpp, строка 92 · function

```
UClass * UBorder::GetSlotClass() const
```

Возвращает результат UBorderSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает UBorderSlot::StaticClass()
```

<a id="sym-1584701"></a>

## UBorder::OnSlotAdded

Source/Runtime/UMG/Private/Components/Border.cpp, строка 97 · function

```
void UBorder::OnSlotAdded(UPanelSlot * InSlot)
```

AST с фрагментами · строки 97–114

```
99 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Copy the content properties into the new slot so that it matches what has been setup // so far by the user. UBorderSlot* BorderSlot = CastChecked<UBorderSlot>(InSlot);
103 Записывает в BorderSlot->Padding значение Padding
104 Записывает в BorderSlot->HorizontalAlignment значение HorizontalAlignment
105 Записывает в BorderSlot->VerticalAlignment значение VerticalAlignment
106 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Add the child to the live slot if it already exists if ( MyBorder.IsValid() )
112 Вызывает BorderSlot->BuildSlot(MyBorder.ToSharedRef())
```

<a id="sym-1584702"></a>

## UBorder::OnSlotRemoved

Source/Runtime/UMG/Private/Components/Border.cpp, строка 116 · function

```
void UBorder::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 116–123

```
119 Если ( MyBorder.IsValid() )
121   Вызывает MyBorder->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1584703"></a>

## UBorder::GetContentColorAndOpacity

Source/Runtime/UMG/Private/Components/Border.cpp, строка 126 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLinearColor UBorder::GetContentColorAndOpacity() const
```

AST · строки 126–133

```
128 Если (MyBorder.IsValid())
130   Возвращает MyBorder->GetColorAndOpacity()
132 Возвращает ContentColorAndOpacity
```

<a id="sym-1584704"></a>

## UBorder::SetContentColorAndOpacity

Source/Runtime/UMG/Private/Components/Border.cpp, строка 135 · function

```
void UBorder::SetContentColorAndOpacity(FLinearColor Color)
```

AST · строки 135–142

```
137 Записывает в ContentColorAndOpacity значение Color
138 Если ( MyBorder.IsValid() )
140   Вызывает MyBorder->SetColorAndOpacity(Color)
```

<a id="sym-1584705"></a>

## UBorder::GetPadding

Source/Runtime/UMG/Private/Components/Border.cpp, строка 144 · function

```
FMargin UBorder::GetPadding() const
```

AST · строки 144–147

```
146 Возвращает Padding
```

<a id="sym-1584706"></a>

## UBorder::SetPadding

Source/Runtime/UMG/Private/Components/Border.cpp, строка 149 · function

```
void UBorder::SetPadding(FMargin InPadding)
```

AST · строки 149–156

```
151 Записывает в Padding значение InPadding
152 Если ( MyBorder.IsValid() )
154   Вызывает MyBorder->SetPadding(InPadding)
```

<a id="sym-1584707"></a>

## UBorder::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/Border.cpp, строка 158 · function

```
EHorizontalAlignment UBorder::GetHorizontalAlignment() const
```

AST · строки 158–161

```
160 Возвращает HorizontalAlignment
```

<a id="sym-1584708"></a>

## UBorder::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/Border.cpp, строка 163 · function

```
void UBorder::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 163–170

```
165 Записывает в HorizontalAlignment значение InHorizontalAlignment
166 Если (MyBorder.IsValid())
168   Вызывает MyBorder->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1584709"></a>

## UBorder::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/Border.cpp, строка 172 · function

```
EVerticalAlignment UBorder::GetVerticalAlignment() const
```

AST · строки 172–175

```
174 Возвращает VerticalAlignment
```

<a id="sym-1584710"></a>

## UBorder::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/Border.cpp, строка 177 · function

```
void UBorder::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 177–184

```
179 Записывает в VerticalAlignment значение InVerticalAlignment
180 Если ( MyBorder.IsValid() )
182   Вызывает MyBorder->SetVAlign(InVerticalAlignment)
```

<a id="sym-1584711"></a>

## UBorder::GetBrushColor

Source/Runtime/UMG/Private/Components/Border.cpp, строка 186 · function

```
FLinearColor UBorder::GetBrushColor() const
```

AST · строки 186–189

```
188 Возвращает BrushColor
```

<a id="sym-1584712"></a>

## UBorder::SetBrushColor

Source/Runtime/UMG/Private/Components/Border.cpp, строка 191 · function

```
void UBorder::SetBrushColor(FLinearColor Color)
```

AST · строки 191–198

```
193 Записывает в BrushColor значение Color
194 Если ( MyBorder.IsValid() )
196   Вызывает MyBorder->SetBorderBackgroundColor(Color)
```

<a id="sym-1584713"></a>

## UBorder::HandleMouseButtonDown

Source/Runtime/UMG/Private/Components/Border.cpp, строка 201 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FReply UBorder::HandleMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 201–209

```
203 Если ( OnMouseButtonDownEvent.IsBound() )
205   Возвращает OnMouseButtonDownEvent.Execute(Geometry, MouseEvent).NativeReply
208 Возвращает FReply::Unhandled()
```

<a id="sym-1584714"></a>

## UBorder::HandleMouseButtonUp

Source/Runtime/UMG/Private/Components/Border.cpp, строка 211 · function

```
FReply UBorder::HandleMouseButtonUp(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 211–219

```
213 Если ( OnMouseButtonUpEvent.IsBound() )
215   Возвращает OnMouseButtonUpEvent.Execute(Geometry, MouseEvent).NativeReply
218 Возвращает FReply::Unhandled()
```

<a id="sym-1584715"></a>

## UBorder::HandleMouseMove

Source/Runtime/UMG/Private/Components/Border.cpp, строка 221 · function

```
FReply UBorder::HandleMouseMove(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 221–229

```
223 Если ( OnMouseMoveEvent.IsBound() )
225   Возвращает OnMouseMoveEvent.Execute(Geometry, MouseEvent).NativeReply
228 Возвращает FReply::Unhandled()
```

<a id="sym-1584716"></a>

## UBorder::HandleMouseDoubleClick

Source/Runtime/UMG/Private/Components/Border.cpp, строка 231 · function

```
FReply UBorder::HandleMouseDoubleClick(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 231–239

```
233 Если ( OnMouseDoubleClickEvent.IsBound() )
235   Возвращает OnMouseDoubleClickEvent.Execute(Geometry, MouseEvent).NativeReply
238 Возвращает FReply::Unhandled()
```

<a id="sym-1584717"></a>

## UBorder::SetBrush

Source/Runtime/UMG/Private/Components/Border.cpp, строка 241 · function

```
void UBorder::SetBrush(const FSlateBrush & Brush)
```

AST · строки 241–249

```
243 Записывает в Background значение Brush
245 Если ( MyBorder.IsValid() )
247   Вызывает MyBorder->SetBorderImage(&Background)
```

<a id="sym-1584718"></a>

## UBorder::SetBrushFromAsset

Source/Runtime/UMG/Private/Components/Border.cpp, строка 251 · function

```
void UBorder::SetBrushFromAsset(USlateBrushAsset * Asset)
```

AST · строки 251–259

```
253 Записывает в Background значение Asset ? Asset->Brush : FSlateBrush()
255 Если ( MyBorder.IsValid() )
257   Вызывает MyBorder->SetBorderImage(&Background)
```

<a id="sym-1584719"></a>

## UBorder::SetBrushFromTexture

Source/Runtime/UMG/Private/Components/Border.cpp, строка 261 · function

```
void UBorder::SetBrushFromTexture(UTexture2D * Texture)
```

AST · строки 261–269

```
263 Вызывает Background.SetResourceObject(Texture)
265 Если ( MyBorder.IsValid() )
267   Вызывает MyBorder->SetBorderImage(&Background)
```

<a id="sym-1584720"></a>

## UBorder::SetBrushFromMaterial

Source/Runtime/UMG/Private/Components/Border.cpp, строка 271 · function

```
void UBorder::SetBrushFromMaterial(UMaterialInterface * Material)
```

AST · строки 271–286

```
273 Если (!Material)
275   Вызывает UE_LOGF(LogSlate, Log, "UBorder::SetBrushFromMaterial. Incoming material is null. %ls", *GetPathName())
278 Вызывает Background.SetResourceObject(Material)
282 Если ( MyBorder.IsValid() )
284   Вызывает MyBorder->SetBorderImage(&Background)
```

<a id="sym-1584721"></a>

## UBorder::GetShowEffectWhenDisabled

Source/Runtime/UMG/Private/Components/Border.cpp, строка 290 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UBorder::GetShowEffectWhenDisabled() const
```

AST · строки 290–293

```
292 Возвращает bShowEffectWhenDisabled
```

<a id="sym-1584722"></a>

## UBorder::SetShowEffectWhenDisabled

Source/Runtime/UMG/Private/Components/Border.cpp, строка 295 · function

```
void UBorder::SetShowEffectWhenDisabled(bool bInShowEffectWhenDisabled)
```

AST · строки 295–302

```
297 Записывает в bShowEffectWhenDisabled значение bInShowEffectWhenDisabled
298 Если (MyBorder)
300   Вызывает MyBorder->SetShowEffectWhenDisabled(bShowEffectWhenDisabled != 0)
```

<a id="sym-1584723"></a>

## UBorder::GetDynamicMaterial

Source/Runtime/UMG/Private/Components/Border.cpp, строка 305 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UMaterialInstanceDynamic * UBorder::GetDynamicMaterial()
```

AST · строки 305–332

```
307 Объявляет — UMaterialInterface* Material = nullptr;
309 Объявляет — UObject* Resource = Background.GetResourceObject();
310 Записывает в Material значение Cast<UMaterialInterface>(Resource)
312 Если ( Material )
314   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Material);
316   Если ( !DynamicMaterial )
318     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, this)
319     Вызывает Background.SetResourceObject(DynamicMaterial)
321     Если ( MyBorder.IsValid() )
323       Вызывает MyBorder->SetBorderImage(&Background)
327   Возвращает DynamicMaterial
331 Возвращает nullptr
```

<a id="sym-1584724"></a>

## UBorder::GetDesiredSizeScale

Source/Runtime/UMG/Private/Components/Border.cpp, строка 335 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector2D UBorder::GetDesiredSizeScale() const
```

AST · строки 335–338

```
337 Возвращает DesiredSizeScale
```

<a id="sym-1584725"></a>

## UBorder::SetDesiredSizeScale

Source/Runtime/UMG/Private/Components/Border.cpp, строка 340 · function

```
void UBorder::SetDesiredSizeScale(FVector2D InScale)
```

AST · строки 340–347

```
342 Записывает в DesiredSizeScale значение InScale
343 Если (MyBorder.IsValid())
345   Вызывает MyBorder->SetDesiredSizeScale(InScale)
```

<a id="sym-1584726"></a>

## UBorder::ConvertImage

Source/Runtime/UMG/Private/Components/Border.cpp, строка 350 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FSlateBrush * UBorder::ConvertImage(TAttribute<FSlateBrush> InImageAsset) const
```

AST · строки 350–356

```
352 Объявляет — UBorder* MutableThis = const_cast<UBorder*>( this );
353 Записывает в MutableThis->Background значение InImageAsset.Get()
355 Возвращает &Background
```

<a id="sym-1584727"></a>

## UBorder::PostLoad

Source/Runtime/UMG/Private/Components/Border.cpp, строка 358 · function

```
void UBorder::PostLoad()
```

AST · строки 358–377

```
360 Вызывает Super::PostLoad()
362 Если ( GetChildrenCount() > 0 )
365   Если ( UPanelSlot* PanelSlot = GetContentSlot() )
367     Объявляет — UBorderSlot* BorderSlot = Cast<UBorderSlot>(PanelSlot);
368     Если ( BorderSlot == NULL )
370       Записывает в BorderSlot значение NewObject<UBorderSlot>(this)
371       Записывает в BorderSlot->Content значение GetContentSlot()->Content
372       Записывает в BorderSlot->Content->Slot значение BorderSlot
373       Записывает в Slots[0] значение BorderSlot
```

<a id="sym-1584728"></a>

## UBorder::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/Border.cpp, строка 381 · function

```
void UBorder::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 381–418

```
383 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
385 Объявляет — static bool IsReentrant = false;
387 Если ( !IsReentrant )
389   Записывает в IsReentrant значение true
391   Если ( PropertyChangedEvent.Property )
393     Объявляет — static const FName PaddingName("Padding");
394     Объявляет — static const FName HorizontalAlignmentName("HorizontalAlignment");
395     Объявляет — static const FName VerticalAlignmentName("VerticalAlignment");
397     Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
399     Если ( UBorderSlot* BorderSlot = Cast<UBorderSlot>(GetContentSlot()) )
401       Если (PropertyName == PaddingName)
403         Вызывает FObjectEditorUtils::MigratePropertyValue(this, PaddingName, BorderSlot, PaddingName)
405       Иначе
405         Если (PropertyName == HorizontalAlignmentName)
407           Вызывает FObjectEditorUtils::MigratePropertyValue(this, HorizontalAlignmentName, BorderSlot, HorizontalAlignmentName)
409         Иначе
409           Если (PropertyName == VerticalAlignmentName)
411             Вызывает FObjectEditorUtils::MigratePropertyValue(this, VerticalAlignmentName, BorderSlot, VerticalAlignmentName)
416   Записывает в IsReentrant значение false
```

<a id="sym-1584729"></a>

## UBorder::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Border.cpp, строка 420 · function

```
const FText UBorder::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1584730"></a>

## UBorderSlot::UBorderSlot

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 14 · function

```
UBorderSlot::UBorderSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 14–23

```
15 Инициализирует — : Super(ObjectInitializer)
17 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Padding = FMargin(4.f, 2.f);
20 Записывает в HorizontalAlignment значение HAlign_Fill
21 Записывает в VerticalAlignment значение VAlign_Fill
22 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584731"></a>

## UBorderSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 25 · function

```
void UBorderSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 25–30

```
27 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
29 Вызывает Border.Reset()
```

<a id="sym-1584732"></a>

## UBorderSlot::BuildSlot

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 32 · function

```
void UBorderSlot::BuildSlot(TSharedRef<SBorder> InBorder)
```

AST с фрагментами · строки 32–43

```
34 Записывает в Border значение InBorder
36 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InBorder->SetPadding(Padding);
38 Вызывает InBorder->SetHAlign(HorizontalAlignment)
39 Вызывает InBorder->SetVAlign(VerticalAlignment)
40 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InBorder->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget);
```

<a id="sym-1584733"></a>

## UBorderSlot::GetPadding

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 46 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UBorderSlot::GetPadding() const
```

AST · строки 46–49

```
48 Возвращает Padding
```

<a id="sym-1584734"></a>

## UBorderSlot::SetPadding

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 51 · function

```
void UBorderSlot::SetPadding(FMargin InPadding)
```

AST · строки 51–55

```
53 Записывает в Padding значение InPadding
54 Вызывает CastChecked<UBorder>(Parent)->SetPadding(InPadding)
```

<a id="sym-1584735"></a>

## UBorderSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 57 · function

```
EHorizontalAlignment UBorderSlot::GetHorizontalAlignment() const
```

AST · строки 57–60

```
59 Возвращает HorizontalAlignment
```

<a id="sym-1584736"></a>

## UBorderSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 62 · function

```
void UBorderSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 62–66

```
64 Записывает в HorizontalAlignment значение InHorizontalAlignment
65 Вызывает CastChecked<UBorder>(Parent)->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1584737"></a>

## UBorderSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 68 · function

```
EVerticalAlignment UBorderSlot::GetVerticalAlignment() const
```

AST · строки 68–71

```
70 Возвращает VerticalAlignment
```

<a id="sym-1584738"></a>

## UBorderSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 73 · function

```
void UBorderSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 73–77

```
75 Записывает в VerticalAlignment значение InVerticalAlignment
76 Вызывает CastChecked<UBorder>(Parent)->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1584739"></a>

## UBorderSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 80 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UBorderSlot::SynchronizeProperties()
```

AST с фрагментами · строки 80–90

```
82 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ( Border.IsValid() )
85 Вызывает SetPadding(Padding)
86 Вызывает SetHorizontalAlignment(HorizontalAlignment)
87 Вызывает SetVerticalAlignment(VerticalAlignment)
89 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584740"></a>

## UBorderSlot::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/BorderSlot.cpp, строка 94 · function

```
void UBorderSlot::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 94–131

```
96 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
98 Объявляет — static bool IsReentrant = false;
100 Если ( !IsReentrant )
102   Записывает в IsReentrant значение true
104   Если ( PropertyChangedEvent.Property )
106     Объявляет — static const FName PaddingName("Padding");
107     Объявляет — static const FName HorizontalAlignmentName("HorizontalAlignment");
108     Объявляет — static const FName VerticalAlignmentName("VerticalAlignment");
110     Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
112     Если ( UBorder* ParentBorder = CastChecked<UBorder>(Parent) )
114       Если ( PropertyName == PaddingName)
116         Вызывает FObjectEditorUtils::MigratePropertyValue(this, PaddingName, ParentBorder, PaddingName)
118       Иначе
118         Если ( PropertyName == HorizontalAlignmentName)
120           Вызывает FObjectEditorUtils::MigratePropertyValue(this, HorizontalAlignmentName, ParentBorder, HorizontalAlignmentName)
122         Иначе
122           Если ( PropertyName == VerticalAlignmentName)
124             Вызывает FObjectEditorUtils::MigratePropertyValue(this, VerticalAlignmentName, ParentBorder, VerticalAlignmentName)
129   Записывает в IsReentrant значение false
```

<a id="sym-1584741"></a>

## UButton::UButton

Source/Runtime/UMG/Private/Components/Button.cpp, строка 22 · function

```
UButton::UButton(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 22–55

```
23 Инициализирует — : Super(ObjectInitializer)
25 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetButtonStyle();
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
29 Ветка препроцессора — #if WITH_EDITOR
30   Если (IsEditorWidget())
32     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetEditor().GetButtonStyle();
34     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
38 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ColorAndOpacity = FLinearColor::White;
40 Записывает в BackgroundColor значение FLinearColor::White
42 Записывает в ClickMethod значение EButtonClickMethod::DownAndUp
43 Записывает в TouchMethod значение EButtonTouchMethod::DownAndUp
46 Записывает в bAllowDragDrop значение false
48 Записывает в IsFocusable значение true
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
52   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Summary
53   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1584742"></a>

## UButton::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Button.cpp, строка 57 · function

```
void UButton::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 57–62

```
59 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
61 Вызывает MyButton.Reset()
```

<a id="sym-1584743"></a>

## UButton::RebuildWidget

Source/Runtime/UMG/Private/Components/Button.cpp, строка 64 · function

```
TSharedRef<SWidget> UButton::RebuildWidget()
```

AST с фрагментами · строки 64–94

```
66 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyButton = SNew(SButton) .OnClicked(BIND_UOBJECT_DELEGATE(FOnClicked, SlateHandleClicked)) .OnPressed(BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandlePressed)) .OnReleased(BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleReleased)) .OnHovered_UObject(this, &ThisClass::SlateHandleHovered) .OnUnhovered_UObject(this, &ThisClass::SlateHandleUnhovered) .OnReceivedFocus_UObject(this, &ThisClass::SlateHandleOnReceivedFocus) .OnLostFocus_UObject(this, &ThisClass::SlateHandleOnLostFocus) .OnSlateButtonDragDetected(BIND_UOBJECT_DELEGATE(FOnDragDetected, SlateHandleDragDetected)) .OnSlateButtonDragEnter(BIND_UOBJECT_DELEGATE(FOnDragEnter, SlateHandleDragEnter)) .OnSlateButtonDragLeave(BIND_UOBJECT_DELEGATE(FOnDragLeave, SlateHandleDragLeave)) .OnSlateButtonDragOver(BIND_UOBJECT_DELEGATE(FOnDragOver, SlateHandleDragOver)) .OnSlateButtonDrop(BIND_UOBJECT_DELEGATE(FOnDrop, SlateHandleDrop)) .ButtonStyle(&WidgetStyle) .ClickMethod(ClickMethod) .TouchMethod(TouchMethod) .PressMethod(PressMethod) .IsFocusable(IsFocusable) .AllowDragDrop(bAllowDragDrop);
86 Операция — ;
87 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( GetChildrenCount() > 0 )
90 Вызывает Cast<UButtonSlot>(GetContentSlot())->BuildSlot(MyButton.ToSharedRef())
93 Возвращает MyButton.ToSharedRef()
```

<a id="sym-1584744"></a>

## UButton::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Button.cpp, строка 96 · function

```
void UButton::SynchronizeProperties()
```

AST с фрагментами · строки 96–114

```
98 Вызывает Super::SynchronizeProperties()
100 Если (!MyButton.IsValid())
102   Завершает вызов без значения
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyButton->SetButtonStyle(&WidgetStyle);
107 Вызывает MyButton->SetColorAndOpacity( ColorAndOpacity )
108 Вызывает MyButton->SetBorderBackgroundColor( BackgroundColor )
109 Вызывает MyButton->SetClickMethod(ClickMethod)
110 Вызывает MyButton->SetTouchMethod(TouchMethod)
111 Вызывает MyButton->SetPressMethod(PressMethod)
112 Вызывает MyButton->SetAllowDragDrop(bAllowDragDrop)
113 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584745"></a>

## UButton::GetSlotClass

Source/Runtime/UMG/Private/Components/Button.cpp, строка 116 · function

```
UClass * UButton::GetSlotClass() const
```

Возвращает результат UButtonSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает UButtonSlot::StaticClass()
```

<a id="sym-1584746"></a>

## UButton::OnSlotAdded

Source/Runtime/UMG/Private/Components/Button.cpp, строка 121 · function

```
void UButton::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 121–128

```
124 Если ( MyButton.IsValid() )
126   Вызывает CastChecked<UButtonSlot>(InSlot)->BuildSlot(MyButton.ToSharedRef())
```

<a id="sym-1584747"></a>

## UButton::OnSlotRemoved

Source/Runtime/UMG/Private/Components/Button.cpp, строка 130 · function

```
void UButton::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 130–137

```
133 Если ( MyButton.IsValid() )
135   Вызывает MyButton->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1584748"></a>

## UButton::SetStyle

Source/Runtime/UMG/Private/Components/Button.cpp, строка 140 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UButton::SetStyle(const FButtonStyle & InStyle)
```

AST · строки 140–147

```
142 Записывает в WidgetStyle значение InStyle
143 Если ( MyButton.IsValid() )
145   Вызывает MyButton->SetButtonStyle(&WidgetStyle)
```

<a id="sym-1584749"></a>

## UButton::GetStyle

Source/Runtime/UMG/Private/Components/Button.cpp, строка 149 · function

```
const FButtonStyle & UButton::GetStyle() const
```

Границы Ctags · строки 149–152

```
151 Возвращает WidgetStyle
```

<a id="sym-1584750"></a>

## UButton::SetColorAndOpacity

Source/Runtime/UMG/Private/Components/Button.cpp, строка 154 · function

```
void UButton::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

AST · строки 154–161

```
156 Записывает в ColorAndOpacity значение InColorAndOpacity
157 Если ( MyButton.IsValid() )
159   Вызывает MyButton->SetColorAndOpacity(InColorAndOpacity)
```

<a id="sym-1584751"></a>

## UButton::GetColorAndOpacity

Source/Runtime/UMG/Private/Components/Button.cpp, строка 163 · function

```
FLinearColor UButton::GetColorAndOpacity() const
```

AST · строки 163–166

```
165 Возвращает ColorAndOpacity
```

<a id="sym-1584752"></a>

## UButton::SetBackgroundColor

Source/Runtime/UMG/Private/Components/Button.cpp, строка 168 · function

```
void UButton::SetBackgroundColor(FLinearColor InBackgroundColor)
```

AST · строки 168–175

```
170 Записывает в BackgroundColor значение InBackgroundColor
171 Если ( MyButton.IsValid() )
173   Вызывает MyButton->SetBorderBackgroundColor(InBackgroundColor)
```

<a id="sym-1584753"></a>

## UButton::GetBackgroundColor

Source/Runtime/UMG/Private/Components/Button.cpp, строка 177 · function

```
FLinearColor UButton::GetBackgroundColor() const
```

AST · строки 177–180

```
179 Возвращает BackgroundColor
```

<a id="sym-1584754"></a>

## UButton::IsPressed

Source/Runtime/UMG/Private/Components/Button.cpp, строка 183 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UButton::IsPressed() const
```

AST · строки 183–191

```
185 Если ( MyButton.IsValid() )
187   Возвращает MyButton->IsPressed()
190 Возвращает false
```

<a id="sym-1584755"></a>

## UButton::SetClickMethod

Source/Runtime/UMG/Private/Components/Button.cpp, строка 194 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UButton::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

AST · строки 194–201

```
196 Записывает в ClickMethod значение InClickMethod
197 Если ( MyButton.IsValid() )
199   Вызывает MyButton->SetClickMethod(ClickMethod)
```

<a id="sym-1584756"></a>

## UButton::GetClickMethod

Source/Runtime/UMG/Private/Components/Button.cpp, строка 203 · function

```
EButtonClickMethod::Type UButton::GetClickMethod() const
```

AST · строки 203–206

```
205 Возвращает ClickMethod
```

<a id="sym-1584757"></a>

## UButton::SetTouchMethod

Source/Runtime/UMG/Private/Components/Button.cpp, строка 208 · function

```
void UButton::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

AST · строки 208–215

```
210 Записывает в TouchMethod значение InTouchMethod
211 Если ( MyButton.IsValid() )
213   Вызывает MyButton->SetTouchMethod(TouchMethod)
```

<a id="sym-1584758"></a>

## UButton::GetTouchMethod

Source/Runtime/UMG/Private/Components/Button.cpp, строка 217 · function

```
EButtonTouchMethod::Type UButton::GetTouchMethod() const
```

AST · строки 217–220

```
219 Возвращает TouchMethod
```

<a id="sym-1584759"></a>

## UButton::SetPressMethod

Source/Runtime/UMG/Private/Components/Button.cpp, строка 222 · function

```
void UButton::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

AST · строки 222–229

```
224 Записывает в PressMethod значение InPressMethod
225 Если ( MyButton.IsValid() )
227   Вызывает MyButton->SetPressMethod(PressMethod)
```

<a id="sym-1584760"></a>

## UButton::GetPressMethod

Source/Runtime/UMG/Private/Components/Button.cpp, строка 231 · function

```
EButtonPressMethod::Type UButton::GetPressMethod() const
```

AST · строки 231–234

```
233 Возвращает PressMethod
```

<a id="sym-1584761"></a>

## UButton::GetIsFocusable

Source/Runtime/UMG/Private/Components/Button.cpp, строка 236 · function

```
bool UButton::GetIsFocusable() const
```

AST · строки 236–239

```
238 Возвращает IsFocusable
```

<a id="sym-1584762"></a>

## UButton::SetAllowDragDrop

Source/Runtime/UMG/Private/Components/Button.cpp, строка 241 · function

```
void UButton::SetAllowDragDrop(bool bInAllowDragDrop)
```

AST · строки 241–248

```
243 Записывает в bAllowDragDrop значение bInAllowDragDrop
244 Если (MyButton.IsValid() && MyButton->IsParentValid())
246   Вызывает MyButton->SetAllowDragDrop(bAllowDragDrop)
```

<a id="sym-1584763"></a>

## UButton::InitIsFocusable

Source/Runtime/UMG/Private/Components/Button.cpp, строка 250 · function

```
void UButton::InitIsFocusable(bool InIsFocusable)
```

Выполняет присваивание IsFocusable из InIsFocusable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в IsFocusable значение InIsFocusable
```

<a id="sym-1584764"></a>

## UButton::PostLoad

Source/Runtime/UMG/Private/Components/Button.cpp, строка 257 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UButton::PostLoad()
```

AST · строки 257–276

```
259 Вызывает Super::PostLoad()
261 Если ( GetChildrenCount() > 0 )
264   Если ( UPanelSlot* PanelSlot = GetContentSlot() )
266     Объявляет — UButtonSlot* ButtonSlot = Cast<UButtonSlot>(PanelSlot);
267     Если ( ButtonSlot == NULL )
269       Записывает в ButtonSlot значение NewObject<UButtonSlot>(this)
270       Записывает в ButtonSlot->Content значение GetContentSlot()->Content
271       Записывает в ButtonSlot->Content->Slot значение ButtonSlot
272       Записывает в Slots[0] значение ButtonSlot
```

<a id="sym-1584765"></a>

## UButton::SlateHandleClicked

Source/Runtime/UMG/Private/Components/Button.cpp, строка 278 · function

```
FReply UButton::SlateHandleClicked()
```

AST · строки 278–283

```
280 Вызывает OnClicked.Broadcast()
282 Возвращает FReply::Handled()
```

<a id="sym-1584766"></a>

## UButton::SlateHandlePressed

Source/Runtime/UMG/Private/Components/Button.cpp, строка 285 · function

```
void UButton::SlateHandlePressed()
```

AST · строки 285–289

```
287 Вызывает OnPressed.Broadcast()
288 Вызывает BroadcastBinaryPostStateChange(UWidgetPressedStateRegistration::Bit, true)
```

<a id="sym-1584767"></a>

## UButton::SlateHandleReleased

Source/Runtime/UMG/Private/Components/Button.cpp, строка 291 · function

```
void UButton::SlateHandleReleased()
```

AST · строки 291–295

```
293 Вызывает OnReleased.Broadcast()
294 Вызывает BroadcastBinaryPostStateChange(UWidgetPressedStateRegistration::Bit, false)
```

<a id="sym-1584768"></a>

## UButton::SlateHandleHovered

Source/Runtime/UMG/Private/Components/Button.cpp, строка 297 · function

```
void UButton::SlateHandleHovered()
```

AST · строки 297–301

```
299 Вызывает OnHovered.Broadcast()
300 Вызывает BroadcastBinaryPostStateChange(UWidgetHoveredStateRegistration::Bit, true)
```

<a id="sym-1584769"></a>

## UButton::SlateHandleUnhovered

Source/Runtime/UMG/Private/Components/Button.cpp, строка 303 · function

```
void UButton::SlateHandleUnhovered()
```

AST · строки 303–307

```
305 Вызывает OnUnhovered.Broadcast()
306 Вызывает BroadcastBinaryPostStateChange(UWidgetHoveredStateRegistration::Bit, false)
```

<a id="sym-1584770"></a>

## UButton::SlateHandleOnReceivedFocus

Source/Runtime/UMG/Private/Components/Button.cpp, строка 309 · function

```
void UButton::SlateHandleOnReceivedFocus()
```

Передаёт управление OnReceivedFocus.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает OnReceivedFocus.ExecuteIfBound()
```

<a id="sym-1584771"></a>

## UButton::SlateHandleOnLostFocus

Source/Runtime/UMG/Private/Components/Button.cpp, строка 314 · function

```
void UButton::SlateHandleOnLostFocus()
```

Передаёт управление OnLostFocus.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает OnLostFocus.ExecuteIfBound()
```

<a id="sym-1584772"></a>

## UButton::SlateHandleDragDetected

Source/Runtime/UMG/Private/Components/Button.cpp, строка 319 · function

```
FReply UButton::SlateHandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 319–326

```
321 Если (OnButtonDragDetected.IsBound())
323   Возвращает OnButtonDragDetected.Execute(MyGeometry, MouseEvent)
325 Возвращает FReply::Unhandled()
```

<a id="sym-1584773"></a>

## UButton::SlateHandleDragEnter

Source/Runtime/UMG/Private/Components/Button.cpp, строка 328 · function

```
void UButton::SlateHandleDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 328–334

```
330 Если (OnButtonDragEnter.IsBound())
332   Вызывает OnButtonDragEnter.Execute(MyGeometry, DragDropEvent)
```

<a id="sym-1584774"></a>

## UButton::SlateHandleDragLeave

Source/Runtime/UMG/Private/Components/Button.cpp, строка 336 · function

```
void UButton::SlateHandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 336–342

```
338 Если (OnButtonDragLeave.IsBound())
340   Вызывает OnButtonDragLeave.Execute(DragDropEvent)
```

<a id="sym-1584775"></a>

## UButton::SlateHandleDragOver

Source/Runtime/UMG/Private/Components/Button.cpp, строка 344 · function

```
FReply UButton::SlateHandleDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 344–351

```
346 Если (OnButtonDragOver.IsBound())
348   Возвращает OnButtonDragOver.Execute(MyGeometry, DragDropEvent)
350 Возвращает FReply::Unhandled()
```

<a id="sym-1584776"></a>

## UButton::SlateHandleDrop

Source/Runtime/UMG/Private/Components/Button.cpp, строка 353 · function

```
FReply UButton::SlateHandleDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 353–360

```
355 Если (OnButtonDrop.IsBound())
357   Возвращает OnButtonDrop.Execute(MyGeometry, DragDropEvent)
359 Возвращает FReply::Unhandled()
```

<a id="sym-1584777"></a>

## UButton::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/Button.cpp, строка 363 · function

```
TSharedPtr<SWidget> UButton::GetAccessibleWidget() const
```

AST · строки 363–366

```
365 Возвращает MyButton
```

<a id="sym-1584778"></a>

## UButton::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Button.cpp, строка 371 · function

```
const FText UButton::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1584779"></a>

## UButtonSlot::UButtonSlot

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 13 · function

```
UButtonSlot::UButtonSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 13–22

```
14 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Padding = FMargin(4.f, 2.f);
19 Записывает в HorizontalAlignment значение HAlign_Center
20 Записывает в VerticalAlignment значение VAlign_Center
21 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584780"></a>

## UButtonSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 24 · function

```
void UButtonSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Вызывает Button.Reset()
```

<a id="sym-1584781"></a>

## UButtonSlot::BuildSlot

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 31 · function

```
void UButtonSlot::BuildSlot(TSharedRef<SButton> InButton)
```

AST с фрагментами · строки 31–42

```
33 Записывает в Button значение InButton
35 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InButton->SetContentPadding(Padding);
37 Вызывает InButton->SetHAlign(HorizontalAlignment)
38 Вызывает InButton->SetVAlign(VerticalAlignment)
39 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InButton->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget);
```

<a id="sym-1584782"></a>

## UButtonSlot::GetPadding

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UButtonSlot::GetPadding() const
```

AST · строки 45–48

```
47 Возвращает Padding
```

<a id="sym-1584783"></a>

## UButtonSlot::SetPadding

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 50 · function

```
void UButtonSlot::SetPadding(FMargin InPadding)
```

AST · строки 50–57

```
52 Записывает в Padding значение InPadding
53 Если ( Button.IsValid() )
55   Вызывает Button.Pin()->SetContentPadding(InPadding)
```

<a id="sym-1584784"></a>

## UButtonSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 59 · function

```
EHorizontalAlignment UButtonSlot::GetHorizontalAlignment() const
```

AST · строки 59–62

```
61 Возвращает HorizontalAlignment
```

<a id="sym-1584785"></a>

## UButtonSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 64 · function

```
void UButtonSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 64–71

```
66 Записывает в HorizontalAlignment значение InHorizontalAlignment
67 Если ( Button.IsValid() )
69   Вызывает Button.Pin()->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1584786"></a>

## UButtonSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 73 · function

```
EVerticalAlignment UButtonSlot::GetVerticalAlignment() const
```

AST · строки 73–76

```
75 Возвращает VerticalAlignment
```

<a id="sym-1584787"></a>

## UButtonSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 78 · function

```
void UButtonSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 78–85

```
80 Записывает в VerticalAlignment значение InVerticalAlignment
81 Если ( Button.IsValid() )
83   Вызывает Button.Pin()->SetVAlign(InVerticalAlignment)
```

<a id="sym-1584788"></a>

## UButtonSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ButtonSlot.cpp, строка 88 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UButtonSlot::SynchronizeProperties()
```

AST с фрагментами · строки 88–95

```
90 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
92 Вызывает SetHorizontalAlignment(HorizontalAlignment)
93 Вызывает SetVerticalAlignment(VerticalAlignment)
94 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584789"></a>

## UCanvasPanel::UCanvasPanel

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 14 · function

```
UCanvasPanel::UCanvasPanel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bIsVariable значение false
18 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1584790"></a>

## UCanvasPanel::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 21 · function

```
void UCanvasPanel::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 21–26

```
23 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
25 Вызывает MyCanvas.Reset()
```

<a id="sym-1584791"></a>

## UCanvasPanel::GetSlotClass

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 28 · function

```
UClass * UCanvasPanel::GetSlotClass() const
```

Возвращает результат UCanvasPanelSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UCanvasPanelSlot::StaticClass()
```

<a id="sym-1584792"></a>

## UCanvasPanel::OnSlotAdded

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 33 · function

```
void UCanvasPanel::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 33–40

```
36 Если ( MyCanvas.IsValid() )
38   Вызывает CastChecked<UCanvasPanelSlot>(InSlot)->BuildSlot(MyCanvas.ToSharedRef())
```

<a id="sym-1584793"></a>

## UCanvasPanel::OnSlotRemoved

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 42 · function

```
void UCanvasPanel::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 42–53

```
45 Если ( MyCanvas.IsValid() && InSlot->Content)
47   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWrappedWidget();
48   Если ( Widget.IsValid() )
50     Вызывает MyCanvas->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1584794"></a>

## UCanvasPanel::RebuildWidget

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 55 · function

```
TSharedRef<SWidget> UCanvasPanel::RebuildWidget()
```

AST · строки 55–69

```
57 Записывает в MyCanvas значение SNew(SConstraintCanvas)
59 Перебор — for ( UPanelSlot* PanelSlot : Slots )
61   Если ( UCanvasPanelSlot* TypedSlot = Cast<UCanvasPanelSlot>(PanelSlot) )
63     Записывает в TypedSlot->Parent значение this
64     Вызывает TypedSlot->BuildSlot(MyCanvas.ToSharedRef())
68 Возвращает MyCanvas.ToSharedRef()
```

<a id="sym-1584795"></a>

## UCanvasPanel::AddChildToCanvas

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 71 · function

```
UCanvasPanelSlot * UCanvasPanel::AddChildToCanvas(UWidget * Content)
```

AST · строки 71–74

```
73 Возвращает Cast<UCanvasPanelSlot>( Super::AddChild(Content) )
```

<a id="sym-1584796"></a>

## UCanvasPanel::GetCanvasWidget

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 76 · function

```
TSharedPtr<SConstraintCanvas> UCanvasPanel::GetCanvasWidget() const
```

AST · строки 76–79

```
78 Возвращает MyCanvas
```

<a id="sym-1584797"></a>

## UCanvasPanel::GetGeometryForSlot

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 81 · function

```
bool UCanvasPanel::GetGeometryForSlot(int32 SlotIndex,FGeometry & ArrangedGeometry) const
```

AST · строки 81–85

```
83 Объявляет — UCanvasPanelSlot* PanelSlot = CastChecked<UCanvasPanelSlot>(Slots[SlotIndex]);
84 Возвращает GetGeometryForSlot(PanelSlot, ArrangedGeometry)
```

<a id="sym-1584798"></a>

## UCanvasPanel::GetGeometryForSlot

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 87 · function

```
bool UCanvasPanel::GetGeometryForSlot(UCanvasPanelSlot * InSlot,FGeometry & ArrangedGeometry) const
```

AST · строки 87–111

```
89 Если ( InSlot->Content == nullptr )
91   Возвращает false
94 Объявляет — TSharedPtr<SConstraintCanvas> Canvas = GetCanvasWidget();
95 Если ( Canvas.IsValid() )
97   Объявляет — FArrangedChildren ArrangedChildren(EVisibility::All);
98   Вызывает Canvas->ArrangeChildren(Canvas->GetCachedGeometry(), ArrangedChildren)
100   Цикл — for ( int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ChildIndex++ )
102     Если ( ArrangedChildren[ChildIndex].Widget == InSlot->Content->GetCachedWrappedWidget() )
104       Записывает в ArrangedGeometry значение ArrangedChildren[ChildIndex].Geometry
105       Возвращает true
110 Возвращает false
```

<a id="sym-1584799"></a>

## UCanvasPanel::GetPaletteCategory

Source/Runtime/UMG/Private/Components/CanvasPanel.cpp, строка 115 · function

```
const FText UCanvasPanel::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1584800"></a>

## UCanvasPanelSlot::UCanvasPanelSlot

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 11 · function

```
UCanvasPanelSlot::UCanvasPanelSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 11–22

```
12 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LayoutData.Offsets = FMargin(0.f, 0.f, 100.f, 30.f);
17 Записывает в LayoutData.Anchors значение FAnchors(0.0f, 0.0f)
18 Записывает в LayoutData.Alignment значение FVector2D(0.0f, 0.0f)
19 Записывает в bAutoSize значение false
20 Записывает в ZOrder значение 0
21 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584801"></a>

## UCanvasPanelSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 24 · function

```
void UCanvasPanelSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Записывает в Slot значение nullptr
```

<a id="sym-1584802"></a>

## UCanvasPanelSlot::BuildSlot

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 31 · function

```
void UCanvasPanelSlot::BuildSlot(TSharedRef<SConstraintCanvas> Canvas)
```

AST · строки 31–40

```
33 Операция — Canvas->AddSlot() .Expose(Slot) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ]
39 Вызывает SynchronizeProperties()
```

<a id="sym-1584803"></a>

## UCanvasPanelSlot::NudgeByDesigner

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 44 · function

```
bool UCanvasPanelSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

AST · строки 44–86

```
46 Объявляет — const FVector2D OldPosition = GetPosition();
47 Объявляет — FVector2D NewPosition = OldPosition + NudgeDirection;
50 Если (GridSnapSize.IsSet())
52   Если (NudgeDirection.X != 0)
54     Записывает в NewPosition.X значение ((int32)NewPosition.X) - (((int32)NewPosition.X) % GridSnapSize.GetValue())
56   Если (NudgeDirection.Y != 0)
58     Записывает в NewPosition.Y значение ((int32)NewPosition.Y) - (((int32)NewPosition.Y) % GridSnapSize.GetValue())
63 Объявляет — const FVector2D OldSize = GetSize();
64 Объявляет — FVector2D NewSize = OldSize;
65 Если (GetAnchors().IsStretchedHorizontal())
67   Обновляет NewSize.X операцией -= с NewPosition.X - OldPosition.X
69 Если (GetAnchors().IsStretchedVertical())
71   Обновляет NewSize.Y операцией -= с NewPosition.Y - OldPosition.Y
75 Если (OldPosition == NewPosition && OldSize == NewSize)
77   Возвращает false
80 Вызывает Modify()
82 Вызывает SetPosition(NewPosition)
83 Вызывает SetSize(NewSize)
85 Возвращает true
```

<a id="sym-1584804"></a>

## UCanvasPanelSlot::DragDropPreviewByDesigner

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 88 · function

```
bool UCanvasPanelSlot::DragDropPreviewByDesigner(const FVector2D & LocalCursorPosition,const TOptional<int32> & XGridSnapSize,const TOptional<int32> & YGridSnapSize)
```

AST · строки 88–130

```
91 Объявляет — bool bReleaseSlateResources = !Content->IsConstructed();
94 Объявляет — TSharedPtr<SWidget> SlateWidget = Content->TakeWidget();
95 Вызывает SlateWidget->SlatePrepass()
96 Объявляет — const FVector2D& WidgetDesiredSize = SlateWidget->GetDesiredSize();
98 Объявляет — static const FVector2D MinimumDefaultSize(100, 40);
99 Объявляет — FVector2D LocalSize = FVector2D(FMath::Max(WidgetDesiredSize.X, MinimumDefaultSize.X), FMath::Max(WidgetDesiredSize.Y, MinimumDefaultSize.Y));
101 Объявляет — FVector2D NewPosition = LocalCursorPosition;
102 Если (XGridSnapSize.IsSet())
104   Записывает в NewPosition.X значение ((int32)NewPosition.X) - (((int32)NewPosition.X) % XGridSnapSize.GetValue())
106 Если (YGridSnapSize.IsSet())
108   Записывает в NewPosition.Y значение ((int32)NewPosition.Y) - (((int32)NewPosition.Y) % YGridSnapSize.GetValue())
111 Объявляет — bool LayoutChanged = true;
113 Если (GetSize() == LocalSize && GetPosition() == NewPosition)
115   Записывает в LayoutChanged значение false
117 Иначе
119   Вызывает SetPosition(NewPosition)
120   Вызывает SetSize(LocalSize)
123 Если (bReleaseSlateResources)
126   Вызывает Content->ReleaseSlateResources(true)
129 Возвращает LayoutChanged
```

<a id="sym-1584805"></a>

## UCanvasPanelSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 132 · function

```
void UCanvasPanelSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

AST · строки 132–137

```
134 Объявляет — const ThisClass* const TemplateCanvasPanelSlot = CastChecked<ThisClass>(TemplateSlot);
135 Вызывает SetPosition(TemplateCanvasPanelSlot->GetPosition())
136 Вызывает SetSize(TemplateCanvasPanelSlot->GetSize())
```

<a id="sym-1584806"></a>

## UCanvasPanelSlot::SetLayout

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 142 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UCanvasPanelSlot::SetLayout(const FAnchorData & InLayoutData)
```

AST · строки 142–152

```
144 Записывает в LayoutData значение InLayoutData
146 Если ( Slot )
148   Вызывает Slot->SetOffset(LayoutData.Offsets)
149   Вызывает Slot->SetAnchors(LayoutData.Anchors)
150   Вызывает Slot->SetAlignment(LayoutData.Alignment)
```

<a id="sym-1584807"></a>

## UCanvasPanelSlot::GetLayout

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 154 · function

```
FAnchorData UCanvasPanelSlot::GetLayout() const
```

AST · строки 154–157

```
156 Возвращает LayoutData
```

<a id="sym-1584808"></a>

## UCanvasPanelSlot::SetPosition

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 159 · function

```
void UCanvasPanelSlot::SetPosition(FVector2D InPosition)
```

AST · строки 159–169

```
161 Объявляет — FVector2f Position = UE::Slate::CastToVector2f(InPosition);
162 Записывает в LayoutData.Offsets.Left значение Position.X
163 Записывает в LayoutData.Offsets.Top значение Position.Y
165 Если ( Slot )
167   Вызывает Slot->SetOffset(LayoutData.Offsets)
```

<a id="sym-1584809"></a>

## UCanvasPanelSlot::GetPosition

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 171 · function

```
FVector2D UCanvasPanelSlot::GetPosition() const
```

AST · строки 171–180

```
173 Если ( Slot )
175   Объявляет — FMargin Offsets = Slot->GetOffset();
176   Возвращает FVector2D(Offsets.Left, Offsets.Top)
179 Возвращает FVector2D(LayoutData.Offsets.Left, LayoutData.Offsets.Top)
```

<a id="sym-1584810"></a>

## UCanvasPanelSlot::SetSize

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 182 · function

```
void UCanvasPanelSlot::SetSize(FVector2D InSize)
```

AST · строки 182–192

```
184 Объявляет — FVector2f Size = UE::Slate::CastToVector2f(InSize);
185 Записывает в LayoutData.Offsets.Right значение Size.X
186 Записывает в LayoutData.Offsets.Bottom значение Size.Y
188 Если ( Slot )
190   Вызывает Slot->SetOffset(LayoutData.Offsets)
```

<a id="sym-1584811"></a>

## UCanvasPanelSlot::GetSize

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 194 · function

```
FVector2D UCanvasPanelSlot::GetSize() const
```

AST · строки 194–203

```
196 Если ( Slot )
198   Объявляет — FMargin Offsets = Slot->GetOffset();
199   Возвращает FVector2D(Offsets.Right, Offsets.Bottom)
202 Возвращает FVector2D(LayoutData.Offsets.Right, LayoutData.Offsets.Bottom)
```

<a id="sym-1584812"></a>

## UCanvasPanelSlot::SetOffsets

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 205 · function

```
void UCanvasPanelSlot::SetOffsets(FMargin InOffset)
```

AST · строки 205–212

```
207 Записывает в LayoutData.Offsets значение InOffset
208 Если ( Slot )
210   Вызывает Slot->SetOffset(InOffset)
```

<a id="sym-1584813"></a>

## UCanvasPanelSlot::GetOffsets

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 214 · function

```
FMargin UCanvasPanelSlot::GetOffsets() const
```

AST · строки 214–222

```
216 Если ( Slot )
218   Возвращает Slot->GetOffset()
221 Возвращает LayoutData.Offsets
```

<a id="sym-1584814"></a>

## UCanvasPanelSlot::SetAnchors

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 224 · function

```
void UCanvasPanelSlot::SetAnchors(FAnchors InAnchors)
```

AST · строки 224–231

```
226 Записывает в LayoutData.Anchors значение InAnchors
227 Если ( Slot )
229   Вызывает Slot->SetAnchors(InAnchors)
```

<a id="sym-1584815"></a>

## UCanvasPanelSlot::GetAnchors

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 233 · function

```
FAnchors UCanvasPanelSlot::GetAnchors() const
```

AST · строки 233–241

```
235 Если ( Slot )
237   Возвращает Slot->GetAnchors()
240 Возвращает LayoutData.Anchors
```

<a id="sym-1584816"></a>

## UCanvasPanelSlot::SetAlignment

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 243 · function

```
void UCanvasPanelSlot::SetAlignment(FVector2D InAlignment)
```

AST · строки 243–250

```
245 Записывает в LayoutData.Alignment значение InAlignment
246 Если ( Slot )
248   Вызывает Slot->SetAlignment(InAlignment)
```

<a id="sym-1584817"></a>

## UCanvasPanelSlot::GetAlignment

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 252 · function

```
FVector2D UCanvasPanelSlot::GetAlignment() const
```

AST · строки 252–260

```
254 Если ( Slot )
256   Возвращает Slot->GetAlignment()
259 Возвращает LayoutData.Alignment
```

<a id="sym-1584818"></a>

## UCanvasPanelSlot::SetAutoSize

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 262 · function

```
void UCanvasPanelSlot::SetAutoSize(bool InbAutoSize)
```

AST · строки 262–269

```
264 Записывает в bAutoSize значение InbAutoSize
265 Если ( Slot )
267   Вызывает Slot->SetAutoSize(InbAutoSize)
```

<a id="sym-1584819"></a>

## UCanvasPanelSlot::GetAutoSize

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 271 · function

```
bool UCanvasPanelSlot::GetAutoSize() const
```

AST · строки 271–279

```
273 Если ( Slot )
275   Возвращает Slot->GetAutoSize()
278 Возвращает bAutoSize
```

<a id="sym-1584820"></a>

## UCanvasPanelSlot::SetZOrder

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 281 · function

```
void UCanvasPanelSlot::SetZOrder(int32 InZOrder)
```

AST · строки 281–288

```
283 Записывает в ZOrder значение InZOrder
284 Если ( Slot )
286   Вызывает Slot->SetZOrder(static_cast<float>(InZOrder))
```

<a id="sym-1584821"></a>

## UCanvasPanelSlot::GetZOrder

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 290 · function

```
int32 UCanvasPanelSlot::GetZOrder() const
```

AST · строки 290–298

```
292 Если ( Slot )
294   Возвращает FMath::TruncToInt32(Slot->GetZOrder())
297 Возвращает ZOrder
```

<a id="sym-1584822"></a>

## UCanvasPanelSlot::SetMinimum

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 300 · function

```
void UCanvasPanelSlot::SetMinimum(FVector2D InMinimumAnchors)
```

AST · строки 300–307

```
302 Записывает в LayoutData.Anchors.Minimum значение InMinimumAnchors
303 Если ( Slot )
305   Вызывает Slot->SetAnchors(LayoutData.Anchors)
```

<a id="sym-1584823"></a>

## UCanvasPanelSlot::SetMaximum

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 309 · function

```
void UCanvasPanelSlot::SetMaximum(FVector2D InMaximumAnchors)
```

AST · строки 309–316

```
311 Записывает в LayoutData.Anchors.Maximum значение InMaximumAnchors
312 Если ( Slot )
314   Вызывает Slot->SetAnchors(LayoutData.Anchors)
```

<a id="sym-1584824"></a>

## UCanvasPanelSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 319 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UCanvasPanelSlot::SynchronizeProperties()
```

AST с фрагментами · строки 319–328

```
321 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetOffsets(LayoutData.Offsets);
323 Вызывает SetAnchors(LayoutData.Anchors)
324 Вызывает SetAlignment(LayoutData.Alignment)
325 Вызывает SetAutoSize(bAutoSize)
326 Вызывает SetZOrder(ZOrder)
327 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584825"></a>

## UCanvasPanelSlot::PreEditChange

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 332 · function

```
void UCanvasPanelSlot::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 332–337

```
334 Вызывает Super::PreEditChange(PropertyThatWillChange)
336 Вызывает SaveBaseLayout()
```

<a id="sym-1584826"></a>

## UCanvasPanelSlot::PostEditChangeChainProperty

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 339 · function

```
void UCanvasPanelSlot::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 339–358

```
341 Вызывает SynchronizeProperties()
343 Объявляет — static FName AnchorsProperty("Anchors");
345 Если (FEditPropertyChain::TDoubleLinkedListNode* AnchorNode = PropertyChangedEvent.PropertyChain.GetHead()->GetNextNode())
347   Если (FEditPropertyChain::TDoubleLinkedListNode* LayoutDataNode = AnchorNode->GetNextNode())
349     Объявляет — FProperty* AnchorProperty = LayoutDataNode->GetValue();
350     Если (AnchorProperty && AnchorProperty->GetFName() == AnchorsProperty)
352       Вызывает RebaseLayout()
357 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1584827"></a>

## UCanvasPanelSlot::SaveBaseLayout

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 360 · function

```
void UCanvasPanelSlot::SaveBaseLayout()
```

AST · строки 360–372

```
363 Если ( UCanvasPanel* Canvas = Cast<UCanvasPanel>(Parent) )
365   Объявляет — FGeometry Geometry;
366   Если ( Canvas->GetGeometryForSlot(this, Geometry) )
368     Записывает в PreEditGeometry значение Geometry
369     Записывает в PreEditLayoutData значение GetLayout()
```

<a id="sym-1584828"></a>

## UCanvasPanelSlot::SetDesiredPosition

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 374 · function

```
void UCanvasPanelSlot::SetDesiredPosition(FVector2D InPosition)
```

Выполняет присваивание DesiredPosition из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 374–377

```
376 Записывает в DesiredPosition значение InPosition
```

<a id="sym-1584829"></a>

## UCanvasPanelSlot::RebaseLayout

Source/Runtime/UMG/Private/Components/CanvasPanelSlot.cpp, строка 379 · function

```
void UCanvasPanelSlot::RebaseLayout(bool PreserveSize)
```

AST · строки 379–519

```
382 Если ( UCanvasPanel* Canvas = Cast<UCanvasPanel>(Parent) )
384   Объявляет — FGeometry Geometry;
385   Если ( Canvas->GetGeometryForSlot(this, Geometry) )
388     Объявляет — FVector2D CanvasSize = Canvas->GetCanvasWidget()->GetCachedGeometry().Size;
389     Объявляет — FAnchorData LocalLayoutData = GetLayout();
390     Объявляет — FMargin AnchorPositions = FMargin( LocalLayoutData.Anchors.Minimum.X * CanvasSize.X, LocalLayoutData.Anchors.Minimum.Y * CanvasSize.Y, LocalLayoutData.Anchors.Maximum.X * CanvasSize.X, LocalLayoutData.Anchors.Maximum.Y * CanvasSize.Y);
395     Объявляет — FVector2f DefaultAnchorPosition = FVector2f(AnchorPositions.Left, AnchorPositions.Top);
398     Объявляет — FVector2f AlignmentOffset = UE::Slate::CastToVector2f(LocalLayoutData.Alignment) * PreEditGeometry.Size;
400     Объявляет — FVector2f MoveDelta = Geometry.Position - PreEditGeometry.Position;
403     Объявляет — FVector2f LeftTopDelta = PreEditGeometry.Position - DefaultAnchorPosition;
405     Объявляет — const bool bAnchorsMoved = PreEditLayoutData.Anchors.Minimum != LocalLayoutData.Anchors.Minimum || PreEditLayoutData.Anchors.Maximum != LocalLayoutData.Anchors.Maximum;
406     Объявляет — const bool bMoved = PreEditLayoutData.Offsets.Left != LocalLayoutData.Offsets.Left || PreEditLayoutData.Offsets.Top != LocalLayoutData.Offsets.Top;
408     Если ( bAnchorsMoved )
411       Если ( !LocalLayoutData.Anchors.IsStretchedHorizontal() && PreEditLayoutData.Anchors.IsStretchedHorizontal() )
414         Записывает в LocalLayoutData.Offsets.Left значение LeftTopDelta.X + AlignmentOffset.X
415         Записывает в LocalLayoutData.Offsets.Right значение PreEditGeometry.Size.X
417       Иначе
417         Если ( !PreserveSize && LocalLayoutData.Anchors.IsStretchedHorizontal() && !PreEditLayoutData.Anchors.IsStretchedHorizontal() )
420           Записывает в LocalLayoutData.Offsets.Left значение 0
421           Записывает в LocalLayoutData.Offsets.Right значение 0
423         Иначе
423           Если ( LocalLayoutData.Anchors.IsStretchedHorizontal() )
426             Записывает в LocalLayoutData.Offsets.Left значение LeftTopDelta.X
427             Записывает в LocalLayoutData.Offsets.Right значение AnchorPositions.Right - ( AnchorPositions.Left + LocalLayoutData.Offsets.Left + PreEditGeometry.Size.X )
429           Иначе
432             Записывает в LocalLayoutData.Offsets.Left значение LeftTopDelta.X + AlignmentOffset.X
435       Если ( !LocalLayoutData.Anchors.IsStretchedVertical() && PreEditLayoutData.Anchors.IsStretchedVertical() )
438         Записывает в LocalLayoutData.Offsets.Top значение LeftTopDelta.Y + AlignmentOffset.Y
439         Записывает в LocalLayoutData.Offsets.Bottom значение PreEditGeometry.Size.Y
441       Иначе
441         Если ( !PreserveSize && LocalLayoutData.Anchors.IsStretchedVertical() && !PreEditLayoutData.Anchors.IsStretchedVertical() )
444           Записывает в LocalLayoutData.Offsets.Top значение 0
445           Записывает в LocalLayoutData.Offsets.Bottom значение 0
447         Иначе
447           Если ( LocalLayoutData.Anchors.IsStretchedVertical() )
450             Записывает в LocalLayoutData.Offsets.Top значение LeftTopDelta.Y
451             Записывает в LocalLayoutData.Offsets.Bottom значение AnchorPositions.Bottom - ( AnchorPositions.Top + LocalLayoutData.Offsets.Top + PreEditGeometry.Size.Y )
453           Иначе
456             Записывает в LocalLayoutData.Offsets.Top значение LeftTopDelta.Y + AlignmentOffset.Y
459     Иначе
459       Если ( DesiredPosition.IsSet() )
461         Объявляет — FVector2f NewLocalPosition = UE::Slate::CastToVector2f(DesiredPosition.GetValue());
463         Записывает в LocalLayoutData.Offsets.Left значение NewLocalPosition.X - AnchorPositions.Left
464         Записывает в LocalLayoutData.Offsets.Top значение NewLocalPosition.Y - AnchorPositions.Top
466         Если ( LocalLayoutData.Anchors.IsStretchedHorizontal() )
468           Обновляет LocalLayoutData.Offsets.Right операцией -= с LocalLayoutData.Offsets.Left - PreEditLayoutData.Offsets.Left
470         Иначе
472           Обновляет LocalLayoutData.Offsets.Left операцией += с AlignmentOffset.X
475         Если ( LocalLayoutData.Anchors.IsStretchedVertical() )
477           Обновляет LocalLayoutData.Offsets.Bottom операцией -= с LocalLayoutData.Offsets.Top - PreEditLayoutData.Offsets.Top
479         Иначе
481           Обновляет LocalLayoutData.Offsets.Top операцией += с AlignmentOffset.Y
484         Вызывает DesiredPosition.Reset()
486       Иначе
486         Если ( bMoved )
488           Обновляет LocalLayoutData.Offsets.Left операцией -= с DefaultAnchorPosition.X
489           Обновляет LocalLayoutData.Offsets.Top операцией -= с DefaultAnchorPosition.Y
493           Если ( LocalLayoutData.Anchors.IsStretchedHorizontal() )
497           Иначе
499             Обновляет LocalLayoutData.Offsets.Left операцией += с AlignmentOffset.X
504           Если ( LocalLayoutData.Anchors.IsStretchedVertical() )
508           Иначе
510             Обновляет LocalLayoutData.Offsets.Top операцией += с AlignmentOffset.Y
513     Вызывает SetLayout(LocalLayoutData)
517   Вызывает SynchronizeProperties()
```

<a id="sym-1584830"></a>

## UCheckBox::UCheckBox

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 20 · function

```
UCheckBox::UCheckBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 20–47

```
21 Инициализирует — : Super(ObjectInitializer)
23 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetCheckboxStyle();
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (IsEditorWidget())
29     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetCheckboxStyle()
33 Записывает в CheckedState значение ECheckBoxState::Unchecked
35 Записывает в HorizontalAlignment значение HAlign_Fill
37 Записывает в ClickMethod значение EButtonClickMethod::DownAndUp
38 Записывает в TouchMethod значение EButtonTouchMethod::DownAndUp
39 Записывает в PressMethod значение EButtonPressMethod::DownAndUp
41 Записывает в IsFocusable значение true
42 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Summary
45   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1584831"></a>

## UCheckBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 49 · function

```
void UCheckBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 49–54

```
51 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
53 Вызывает MyCheckbox.Reset()
```

<a id="sym-1584832"></a>

## UCheckBox::RebuildWidget

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 56 · function

```
TSharedRef<SWidget> UCheckBox::RebuildWidget()
```

AST с фрагментами · строки 56–76

```
58 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyCheckbox = SNew(SCheckBox) .OnCheckStateChanged( BIND_UOBJECT_DELEGATE(FOnCheckStateChanged, SlateOnCheckStateChangedCallback) ) .Style(&WidgetStyle) .HAlign( HorizontalAlignment ) .ClickMethod(ClickMethod) .TouchMethod(TouchMethod) .PressMethod(PressMethod) .IsFocusable(IsFocusable) ;
68 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( GetChildrenCount() > 0 )
72 Вызывает MyCheckbox->SetContent(GetContentSlot()->Content ? GetContentSlot()->Content->TakeWidget() : SNullWidget::NullWidget)
75 Возвращает MyCheckbox.ToSharedRef()
```

<a id="sym-1584833"></a>

## UCheckBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 78 · function

```
void UCheckBox::SynchronizeProperties()
```

AST с фрагментами · строки 78–94

```
80 Вызывает Super::SynchronizeProperties()
82 Если (!MyCheckbox.IsValid())
84   Завершает вызов без значения
87 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyCheckbox->SetStyle(&WidgetStyle);
89 Вызывает MyCheckbox->SetIsChecked( PROPERTY_BINDING(ECheckBoxState, CheckedState) )
90 Вызывает MyCheckbox->SetClickMethod(ClickMethod)
91 Вызывает MyCheckbox->SetTouchMethod(TouchMethod)
92 Вызывает MyCheckbox->SetPressMethod(PressMethod)
93 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584834"></a>

## UCheckBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 96 · function

```
void UCheckBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 96–103

```
99 Если ( MyCheckbox.IsValid() )
101   Вызывает MyCheckbox->SetContent(InSlot->Content ? InSlot->Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1584835"></a>

## UCheckBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 105 · function

```
void UCheckBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 105–112

```
108 Если ( MyCheckbox.IsValid() )
110   Вызывает MyCheckbox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1584836"></a>

## UCheckBox::IsPressed

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 114 · function

```
bool UCheckBox::IsPressed() const
```

AST · строки 114–122

```
116 Если ( MyCheckbox.IsValid() )
118   Возвращает MyCheckbox->IsPressed()
121 Возвращает false
```

<a id="sym-1584837"></a>

## UCheckBox::GetClickMethod

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 126 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EButtonClickMethod::Type UCheckBox::GetClickMethod() const
```

AST · строки 126–129

```
128 Возвращает ClickMethod
```

<a id="sym-1584838"></a>

## UCheckBox::SetClickMethod

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 131 · function

```
void UCheckBox::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

AST · строки 131–138

```
133 Записывает в ClickMethod значение InClickMethod
134 Если (MyCheckbox.IsValid())
136   Вызывает MyCheckbox->SetClickMethod(ClickMethod)
```

<a id="sym-1584839"></a>

## UCheckBox::GetTouchMethod

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 140 · function

```
EButtonTouchMethod::Type UCheckBox::GetTouchMethod() const
```

AST · строки 140–143

```
142 Возвращает TouchMethod
```

<a id="sym-1584840"></a>

## UCheckBox::SetTouchMethod

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 145 · function

```
void UCheckBox::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

AST · строки 145–152

```
147 Записывает в TouchMethod значение InTouchMethod
148 Если (MyCheckbox.IsValid())
150   Вызывает MyCheckbox->SetTouchMethod(TouchMethod)
```

<a id="sym-1584841"></a>

## UCheckBox::SetPressMethod

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 154 · function

```
void UCheckBox::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

AST · строки 154–161

```
156 Записывает в PressMethod значение InPressMethod
157 Если (MyCheckbox.IsValid())
159   Вызывает MyCheckbox->SetPressMethod(PressMethod)
```

<a id="sym-1584842"></a>

## UCheckBox::GetPressMethod

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 163 · function

```
EButtonPressMethod::Type UCheckBox::GetPressMethod() const
```

AST · строки 163–166

```
165 Возвращает PressMethod
```

<a id="sym-1584843"></a>

## UCheckBox::IsChecked

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 168 · function

```
bool UCheckBox::IsChecked() const
```

AST · строки 168–176

```
170 Если ( MyCheckbox.IsValid() )
172   Возвращает MyCheckbox->IsChecked()
175 Возвращает ( CheckedState == ECheckBoxState::Checked )
```

<a id="sym-1584844"></a>

## UCheckBox::GetCheckedState

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 178 · function

```
ECheckBoxState UCheckBox::GetCheckedState() const
```

AST · строки 178–186

```
180 Если ( MyCheckbox.IsValid() )
182   Возвращает MyCheckbox->GetCheckedState()
185 Возвращает CheckedState
```

<a id="sym-1584845"></a>

## UCheckBox::SetIsChecked

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 188 · function

```
void UCheckBox::SetIsChecked(bool InIsChecked)
```

AST · строки 188–209

```
190 Объявляет — bool bValueChanged = false;
192 Объявляет — ECheckBoxState NewState = InIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
193 Если (NewState != CheckedState)
195   Записывает в bValueChanged значение true
196   Записывает в CheckedState значение NewState
197   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::CheckedState)
200 Если ( MyCheckbox.IsValid() )
202   Вызывает MyCheckbox->SetIsChecked(PROPERTY_BINDING(ECheckBoxState, CheckedState))
205 Если (bValueChanged)
207   Вызывает BroadcastEnumPostStateChange(InIsChecked ? UWidgetCheckedStateRegistration::Checked : UWidgetCheckedStateRegistration::Unchecked)
```

<a id="sym-1584846"></a>

## UCheckBox::SetCheckedState

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 211 · function

```
void UCheckBox::SetCheckedState(ECheckBoxState InCheckedState)
```

AST · строки 211–231

```
213 Объявляет — bool bValueChanged = false;
215 Если (CheckedState != InCheckedState)
217   Записывает в bValueChanged значение true
218   Записывает в CheckedState значение InCheckedState
219   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::CheckedState)
222 Если ( MyCheckbox.IsValid() )
224   Вызывает MyCheckbox->SetIsChecked(PROPERTY_BINDING(ECheckBoxState, CheckedState))
227 Если (bValueChanged)
229   Вызывает BroadcastEnumPostStateChange(UWidgetCheckedStateRegistration::GetBitfieldFromValue((uint8)CheckedState))
```

<a id="sym-1584847"></a>

## UCheckBox::GetWidgetStyle

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 233 · function

```
const FCheckBoxStyle & UCheckBox::GetWidgetStyle() const
```

Границы Ctags · строки 233–236

```
235 Возвращает WidgetStyle
```

<a id="sym-1584848"></a>

## UCheckBox::SetWidgetStyle

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 238 · function

```
void UCheckBox::SetWidgetStyle(const FCheckBoxStyle & InStyle)
```

AST · строки 238–246

```
240 Записывает в WidgetStyle значение InStyle
242 Если (MyCheckbox)
244   Вызывает MyCheckbox->SetStyle(&WidgetStyle)
```

<a id="sym-1584849"></a>

## UCheckBox::GetIsFocusable

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 248 · function

```
bool UCheckBox::GetIsFocusable() const
```

AST · строки 248–251

```
250 Возвращает IsFocusable
```

<a id="sym-1584850"></a>

## UCheckBox::InitIsFocusable

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 253 · function

```
void UCheckBox::InitIsFocusable(bool InIsFocusable)
```

AST · строки 253–257

```
255 Вызывает ensureMsgf(!MyCheckbox.IsValid(), TEXT("The widget is already created."))
256 Записывает в IsFocusable значение InIsFocusable
```

<a id="sym-1584851"></a>

## UCheckBox::InitCheckedStateDelegate

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 259 · function

```
void UCheckBox::InitCheckedStateDelegate(FGetCheckBoxState InCheckedStateDelegate)
```

AST · строки 259–263

```
261 Вызывает ensureMsgf(!MyCheckbox.IsValid(), TEXT("The widget is already created."))
262 Записывает в CheckedStateDelegate значение InCheckedStateDelegate
```

<a id="sym-1584852"></a>

## UCheckBox::SlateOnCheckStateChangedCallback

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 267 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UCheckBox::SlateOnCheckStateChangedCallback(ECheckBoxState NewState)
```

AST с фрагментами · строки 267–279

```
269 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CheckedState != NewState)
272 Записывает в CheckedState значение NewState
273 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::CheckedState)
275 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const bool bWantsToBeChecked = NewState != ECheckBoxState::Unchecked;
278 Вызывает OnCheckStateChanged.Broadcast(bWantsToBeChecked)
```

<a id="sym-1584853"></a>

## UCheckBox::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 282 · function

```
TSharedPtr<SWidget> UCheckBox::GetAccessibleWidget() const
```

AST · строки 282–285

```
284 Возвращает MyCheckbox
```

<a id="sym-1584854"></a>

## UCheckBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 290 · function

```
const FText UCheckBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1584855"></a>

## UWidgetCheckedStateRegistration::GetStateName

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 301 · function

```
FName UWidgetCheckedStateRegistration::GetStateName() const
```

AST · строки 301–304

```
303 Возвращает StateName
```

<a id="sym-1584856"></a>

## UWidgetCheckedStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 306 · function

```
uint8 UWidgetCheckedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

AST · строки 306–314

```
308 Если (const UCheckBox* CheckBox = Cast<UCheckBox>(InWidget))
310   Возвращает (uint8)CheckBox->GetCheckedState()
313 Возвращает 0
```

<a id="sym-1584857"></a>

## UWidgetCheckedStateRegistration::GetBitfieldFromValue

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 316 · function

```
const FWidgetStateBitfield & UWidgetCheckedStateRegistration::GetBitfieldFromValue(uint8 InValue)
```

Границы Ctags · строки 316–329

```
318 Выбор ветви — switch ((ECheckBoxState)InValue)
320   Ветка ECheckBoxState::Unchecked
321     Возвращает UWidgetCheckedStateRegistration::Unchecked
322   Ветка ECheckBoxState::Checked
323     Возвращает UWidgetCheckedStateRegistration::Checked
324   Ветка ECheckBoxState::Undetermined
325     Возвращает UWidgetCheckedStateRegistration::Undetermined
326   Ветка default
327     Возвращает UWidgetCheckedStateRegistration::Undetermined
```

<a id="sym-1584858"></a>

## UWidgetCheckedStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Private/Components/CheckBox.cpp, строка 331 · function

```
void UWidgetCheckedStateRegistration::InitializeStaticBitfields() const
```

AST с фрагментами · строки 331–338

```
333 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Unchecked = FWidgetStateBitfield(GetStateName(), (uint8)ECheckBoxState::Unchecked);
335 Записывает в Checked значение FWidgetStateBitfield(GetStateName(), (uint8)ECheckBoxState::Checked)
336 Записывает в Undetermined значение FWidgetStateBitfield(GetStateName(), (uint8)ECheckBoxState::Undetermined)
337 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584859"></a>

## UCircularThrobber::UCircularThrobber

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 18 · function

```
UCircularThrobber::UCircularThrobber(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 18–36

```
19 Инициализирует — : Super(ObjectInitializer) , bEnableRadius(true)
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Image = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetCircularThrobberBrushStyle();
25 Ветка препроцессора — #if WITH_EDITOR
26   Если (IsEditorWidget())
28     Записывает в Image значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetCircularThrobberBrushStyle()
32 Записывает в NumberOfPieces значение 6
33 Записывает в Period значение 0.75f
34 Записывает в Radius значение 16.f
35 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584860"></a>

## UCircularThrobber::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 38 · function

```
void UCircularThrobber::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 38–43

```
40 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
42 Вызывает MyCircularThrobber.Reset()
```

<a id="sym-1584861"></a>

## UCircularThrobber::RebuildWidget

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 45 · function

```
TSharedRef<SWidget> UCircularThrobber::RebuildWidget()
```

AST с фрагментами · строки 45–56

```
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyCircularThrobber = SNew(SCircularThrobber) .PieceImage(&Image) .NumPieces(FMath::Clamp(NumberOfPieces, 1, 25)) .Period(FMath::Max(Period, SCircularThrobber::MinimumPeriodValue)) .Radius(Radius);
53 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MyCircularThrobber.ToSharedRef();
```

<a id="sym-1584862"></a>

## UCircularThrobber::SynchronizeProperties

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 58 · function

```
void UCircularThrobber::SynchronizeProperties()
```

AST с фрагментами · строки 58–84

```
60 Вызывает Super::SynchronizeProperties()
62 Если (!MyCircularThrobber.IsValid())
64   Завершает вызов без значения
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyCircularThrobber->SetNumPieces(FMath::Clamp(NumberOfPieces, 1, 25));
69 Вызывает MyCircularThrobber->SetPeriod(FMath::Max(Period, SCircularThrobber::MinimumPeriodValue))
70 Вызывает MyCircularThrobber->SetRadius(Radius)
71 Вызывает MyCircularThrobber->SetPieceImage(&Image)
72 Вызывает MyCircularThrobber->InvalidatePieceImage()
73 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If widget is child of Canvas Panel and 'Size to Content' is enabled, we allow user to modify radius. bEnableRadius = true;
77 Если (UCanvasPanelSlot* Panel = Cast<UCanvasPanelSlot>(Slot))
79   Если (!Panel->GetAutoSize())
81     Записывает в bEnableRadius значение false
```

<a id="sym-1584863"></a>

## UCircularThrobber::SetNumberOfPieces

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 87 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UCircularThrobber::SetNumberOfPieces(int32 InNumberOfPieces)
```

AST · строки 87–94

```
89 Записывает в NumberOfPieces значение InNumberOfPieces
90 Если (MyCircularThrobber.IsValid())
92   Вызывает MyCircularThrobber->SetNumPieces(FMath::Clamp(NumberOfPieces, 1, 25))
```

<a id="sym-1584864"></a>

## UCircularThrobber::GetNumberOfPieces

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 96 · function

```
int32 UCircularThrobber::GetNumberOfPieces() const
```

AST · строки 96–99

```
98 Возвращает NumberOfPieces
```

<a id="sym-1584865"></a>

## UCircularThrobber::SetPeriod

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 101 · function

```
void UCircularThrobber::SetPeriod(float InPeriod)
```

AST · строки 101–108

```
103 Записывает в Period значение InPeriod
104 Если (MyCircularThrobber.IsValid())
106   Вызывает MyCircularThrobber->SetPeriod(FMath::Max(InPeriod, SCircularThrobber::MinimumPeriodValue))
```

<a id="sym-1584866"></a>

## UCircularThrobber::GetPeriod

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 110 · function

```
float UCircularThrobber::GetPeriod() const
```

AST · строки 110–113

```
112 Возвращает Period
```

<a id="sym-1584867"></a>

## UCircularThrobber::SetRadius

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 115 · function

```
void UCircularThrobber::SetRadius(float InRadius)
```

AST · строки 115–122

```
117 Записывает в Radius значение InRadius
118 Если (MyCircularThrobber.IsValid())
120   Вызывает MyCircularThrobber->SetRadius(InRadius)
```

<a id="sym-1584868"></a>

## UCircularThrobber::GetRadius

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 124 · function

```
float UCircularThrobber::GetRadius() const
```

AST · строки 124–127

```
126 Возвращает Radius
```

<a id="sym-1584869"></a>

## UCircularThrobber::SetImage

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 129 · function

```
void UCircularThrobber::SetImage(const FSlateBrush & InImage)
```

AST · строки 129–136

```
131 Записывает в Image значение InImage
132 Если (MyCircularThrobber.IsValid())
134   Вызывает MyCircularThrobber->InvalidatePieceImage()
```

<a id="sym-1584870"></a>

## UCircularThrobber::GetImage

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 138 · function

```
const FSlateBrush & UCircularThrobber::GetImage() const
```

Границы Ctags · строки 138–141

```
140 Возвращает Image
```

<a id="sym-1584871"></a>

## UCircularThrobber::GetPaletteCategory

Source/Runtime/UMG/Private/Components/CircularThrobber.cpp, строка 146 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UCircularThrobber::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1584872"></a>

## UComboBox::UComboBox

Source/Runtime/UMG/Private/Components/ComboBox.cpp, строка 13 · function

```
UComboBox::UComboBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bIsFocusable значение true
17 Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
```

<a id="sym-1584873"></a>

## UComboBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ComboBox.cpp, строка 20 · function

```
void UComboBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 20–25

```
22 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
24 Вызывает MyComboBox.Reset()
```

<a id="sym-1584874"></a>

## UComboBox::RebuildWidget

Source/Runtime/UMG/Private/Components/ComboBox.cpp, строка 27 · function

```
TSharedRef<SWidget> UComboBox::RebuildWidget()
```

AST · строки 27–41

```
29 Объявляет — TSet<UObject*> UniqueItems(Items);
30 Записывает в Items значение UniqueItems.Array()
32 Записывает в MyComboBox значение SNew(SComboBox<UObject*>) .OptionsSource(&ToRawPtrTArrayUnsafe(Items)) .OnGenerateWidget(BIND_UOBJECT_DELEGATE(SComboBox<UObject*>::FOnGenerateWidget, HandleGenerateWidget)) .IsFocusable(bIsFocusable) .ScrollBarStyle(&ScrollBarStyle)
40 Возвращает MyComboBox.ToSharedRef()
```

<a id="sym-1584875"></a>

## UComboBox::HandleGenerateWidget

Source/Runtime/UMG/Private/Components/ComboBox.cpp, строка 43 · function

```
TSharedRef<SWidget> UComboBox::HandleGenerateWidget(UObject * Item) const
```

AST · строки 43–57

```
46 Если ( OnGenerateWidgetEvent.IsBound() )
48   Объявляет — UWidget* Widget = OnGenerateWidgetEvent.Execute(Item);
49   Если ( Widget != nullptr )
51     Возвращает Widget->TakeWidget()
56 Возвращает SNew(STextBlock).Text(Item ? FText::FromString(Item->GetName()) : LOCTEXT("null", "null"))
```

<a id="sym-1584876"></a>

## UComboBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ComboBox.cpp, строка 61 · function

```
const FText UComboBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Misc", "Misc". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("Misc", "Misc")
```

<a id="sym-1584877"></a>

## UComboBoxKey::UComboBoxKey

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 19 · function

```
UComboBoxKey::UComboBoxKey()
```

AST с фрагментами · строки 19–48

```
22 Если (!IsRunningDedicatedServer())
24   Ветка препроцессора — #if WITH_EDITOR
25     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = IsEditorWidget() ? UE::Slate::Private::FDefaultStyleCache::GetEditor().GetComboBoxStyle() : UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetComboBoxStyle();
27     Записывает в ItemStyle значение IsEditorWidget() ? UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTableRowStyle() : UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetTableRowStyle()
28     Записывает в ScrollBarStyle значение IsEditorWidget() ? UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle() : UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
29     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
30     Ветка препроцессора — #else
31       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetComboBoxStyle();
33       Записывает в ItemStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetTableRowStyle()
34       Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
35       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
39 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ContentPadding = FMargin(4.0, 2.0);
41 Записывает в ForegroundColor значение ItemStyle.TextColor
43 Записывает в MaxListHeight значение 450.0f
44 Записывает в bHasDownArrow значение true
45 Записывает в bEnableGamepadNavigationMode значение true
46 Записывает в bIsFocusable значение true
47 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584878"></a>

## UComboBoxKey::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 51 · function

```
void UComboBoxKey::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 51–57

```
53 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
55 Вызывает MyComboBox.Reset()
56 Вызывает ComboBoxContent.Reset()
```

<a id="sym-1584879"></a>

## UComboBoxKey::RebuildWidget

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 60 · function

```
TSharedRef<SWidget> UComboBoxKey::RebuildWidget()
```

AST · строки 60–87

```
62 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyComboBox = SNew(SComboBox<FName>) .ComboBoxStyle(&WidgetStyle) .ItemStyle(&ItemStyle) .ForegroundColor(ForegroundColor) .OptionsSource(&Options) .InitiallySelectedItem(SelectedOption) .ContentPadding(ContentPadding) .MaxListHeight(MaxListHeight) .HasDownArrow(bHasDownArrow) .EnableGamepadNavigationMode(bEnableGamepadNavigationMode) .OnGenerateWidget_UObject(this, &UComboBoxKey::HandleGenerateItemWidget) .OnSelectionChanged_UObject(this, &UComboBoxKey::HandleSelectionChanged) .OnComboBoxOpening_UObject(this, &UComboBoxKey::HandleOpening) .IsFocusable(bIsFocusable) .ScrollBarStyle(&ScrollBarStyle) [ SAssignNew(ComboBoxContent, SBox) ];
82 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS GenerateContent();
86 Возвращает MyComboBox.ToSharedRef()
```

<a id="sym-1584880"></a>

## UComboBoxKey::AddOption

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 90 · function

```
void UComboBoxKey::AddOption(FName Key)
```

AST · строки 90–99

```
92 Если (Options.AddUnique(Key) >= 0)
94   Если (MyComboBox)
96     Вызывает MyComboBox->RefreshOptions()
```

<a id="sym-1584881"></a>

## UComboBoxKey::RemoveOption

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 102 · function

```
bool UComboBoxKey::RemoveOption(FName Key)
```

AST · строки 102–118

```
104 Объявляет — bool bResult = Options.RemoveSingle(Key) > 0;
105 Если (bResult)
107   Если (Key == SelectedOption)
109     Вызывает ClearSelection()
112   Если (MyComboBox)
114     Вызывает MyComboBox->RefreshOptions()
117 Возвращает bResult
```

<a id="sym-1584882"></a>

## UComboBoxKey::ClearOptions

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 121 · function

```
void UComboBoxKey::ClearOptions()
```

AST · строки 121–129

```
123 Вызывает Options.Reset()
124 Вызывает ClearSelection()
125 Если (MyComboBox)
127   Вызывает MyComboBox->RefreshOptions()
```

<a id="sym-1584883"></a>

## UComboBoxKey::ClearSelection

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 132 · function

```
void UComboBoxKey::ClearSelection()
```

AST · строки 132–138

```
134 Если (MyComboBox)
136   Вызывает MyComboBox->ClearSelection()
```

<a id="sym-1584884"></a>

## UComboBoxKey::SetSelectedOption

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 141 · function

```
void UComboBoxKey::SetSelectedOption(FName Option)
```

AST · строки 141–155

```
143 Если (SelectedOption != Option)
145   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::SelectedOption)
146   Если (MyComboBox)
148     Вызывает MyComboBox->SetSelectedItem(Option)
150   Иначе
152     Записывает в SelectedOption значение Option
```

<a id="sym-1584885"></a>

## UComboBoxKey::GetSelectedOption

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 157 · function

```
FName UComboBoxKey::GetSelectedOption() const
```

AST · строки 157–160

```
159 Возвращает SelectedOption
```

<a id="sym-1584886"></a>

## UComboBoxKey::IsOpen

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 163 · function

```
bool UComboBoxKey::IsOpen() const
```

AST · строки 163–166

```
165 Возвращает MyComboBox && MyComboBox->IsOpen()
```

<a id="sym-1584887"></a>

## UComboBoxKey::SetContentPadding

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 169 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UComboBoxKey::SetContentPadding(FMargin InPadding)
```

AST · строки 169–176

```
171 Записывает в ContentPadding значение InPadding
172 Если (MyComboBox.IsValid())
174   Вызывает MyComboBox->SetButtonContentPadding(InPadding)
```

<a id="sym-1584888"></a>

## UComboBoxKey::GetContentPadding

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 178 · function

```
FMargin UComboBoxKey::GetContentPadding() const
```

AST · строки 178–181

```
180 Возвращает ContentPadding
```

<a id="sym-1584889"></a>

## UComboBoxKey::SetEnableGamepadNavigationMode

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 183 · function

```
void UComboBoxKey::SetEnableGamepadNavigationMode(bool InEnableGamepadNavigationMode)
```

AST · строки 183–190

```
185 Записывает в bEnableGamepadNavigationMode значение InEnableGamepadNavigationMode
186 Если (MyComboBox.IsValid())
188   Вызывает MyComboBox->SetEnableGamepadNavigationMode(bEnableGamepadNavigationMode)
```

<a id="sym-1584890"></a>

## UComboBoxKey::IsEnableGamepadNavigationMode

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 192 · function

```
bool UComboBoxKey::IsEnableGamepadNavigationMode() const
```

AST · строки 192–195

```
194 Возвращает bEnableGamepadNavigationMode
```

<a id="sym-1584891"></a>

## UComboBoxKey::IsHasDownArrow

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 197 · function

```
bool UComboBoxKey::IsHasDownArrow() const
```

AST · строки 197–200

```
199 Возвращает bHasDownArrow
```

<a id="sym-1584892"></a>

## UComboBoxKey::SetHasDownArrow

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 202 · function

```
void UComboBoxKey::SetHasDownArrow(bool InHasDownArrow)
```

AST · строки 202–209

```
204 Записывает в bHasDownArrow значение InHasDownArrow
205 Если (MyComboBox.IsValid())
207   Вызывает MyComboBox->SetHasDownArrow(InHasDownArrow)
```

<a id="sym-1584893"></a>

## UComboBoxKey::GetMaxListHeight

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 211 · function

```
float UComboBoxKey::GetMaxListHeight() const
```

AST · строки 211–214

```
213 Возвращает MaxListHeight
```

<a id="sym-1584894"></a>

## UComboBoxKey::SetMaxListHeight

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 216 · function

```
void UComboBoxKey::SetMaxListHeight(float InMaxHeight)
```

AST · строки 216–223

```
218 Записывает в MaxListHeight значение InMaxHeight
219 Если (MyComboBox.IsValid())
221   Вызывает MyComboBox->SetMaxHeight(MaxListHeight)
```

<a id="sym-1584895"></a>

## UComboBoxKey::GetWidgetStyle

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 225 · function

```
const FComboBoxStyle & UComboBoxKey::GetWidgetStyle() const
```

Границы Ctags · строки 225–228

```
227 Возвращает WidgetStyle
```

<a id="sym-1584896"></a>

## UComboBoxKey::GetItemStyle

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 230 · function

```
const FTableRowStyle & UComboBoxKey::GetItemStyle() const
```

Границы Ctags · строки 230–233

```
232 Возвращает ItemStyle
```

<a id="sym-1584897"></a>

## UComboBoxKey::GetScrollBarStyle

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 235 · function

```
const FScrollBarStyle & UComboBoxKey::GetScrollBarStyle() const
```

Границы Ctags · строки 235–238

```
237 Возвращает ScrollBarStyle
```

<a id="sym-1584898"></a>

## UComboBoxKey::IsFocusable

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 240 · function

```
bool UComboBoxKey::IsFocusable() const
```

AST · строки 240–243

```
242 Возвращает bIsFocusable
```

<a id="sym-1584899"></a>

## UComboBoxKey::GetForegroundColor

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 245 · function

```
FSlateColor UComboBoxKey::GetForegroundColor() const
```

AST · строки 245–248

```
247 Возвращает ForegroundColor
```

<a id="sym-1584900"></a>

## UComboBoxKey::SetWidgetStyle

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 250 · function

```
void UComboBoxKey::SetWidgetStyle(const FComboBoxStyle & InWidgetStyle)
```

AST · строки 250–257

```
252 Записывает в WidgetStyle значение InWidgetStyle
253 Если (MyComboBox.IsValid())
255   Вызывает MyComboBox->InvalidateStyle()
```

<a id="sym-1584901"></a>

## UComboBoxKey::SetItemStyle

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 259 · function

```
void UComboBoxKey::SetItemStyle(const FTableRowStyle & InItemStyle)
```

AST · строки 259–266

```
261 Записывает в ItemStyle значение InItemStyle
262 Если (MyComboBox.IsValid())
264   Вызывает MyComboBox->InvalidateItemStyle()
```

<a id="sym-1584902"></a>

## UComboBoxKey::InitScrollBarStyle

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 268 · function

```
void UComboBoxKey::InitScrollBarStyle(const FScrollBarStyle & InScrollBarStyle)
```

AST · строки 268–272

```
270 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
271 Записывает в ScrollBarStyle значение InScrollBarStyle
```

<a id="sym-1584903"></a>

## UComboBoxKey::InitIsFocusable

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 274 · function

```
void UComboBoxKey::InitIsFocusable(bool InIsFocusable)
```

AST · строки 274–278

```
276 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
277 Записывает в bIsFocusable значение InIsFocusable
```

<a id="sym-1584904"></a>

## UComboBoxKey::InitForegroundColor

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 280 · function

```
void UComboBoxKey::InitForegroundColor(FSlateColor InForegroundColor)
```

AST · строки 280–284

```
282 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
283 Записывает в ForegroundColor значение InForegroundColor
```

<a id="sym-1584905"></a>

## UComboBoxKey::GenerateContent

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 287 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UComboBoxKey::GenerateContent()
```

AST · строки 287–328

```
289 Если (ComboBoxContent.IsValid())
291   Объявляет — bool bSetToNull = true;
292   Если (IsDesignTime())
294     Если (!SelectedOption.IsNone())
296       Вызывает ComboBoxContent->SetContent(SNew(STextBlock) .Text(FText::FromName(SelectedOption)))
298       Записывает в bSetToNull значение false
301   Иначе
304     Если (OnGenerateContentWidget.IsBound())
306       Если (UWidget* Widget = OnGenerateContentWidget.Execute(SelectedOption))
308         Вызывает ComboBoxContent->SetContent(Widget->TakeWidget())
309         Записывает в bSetToNull значение false
312     Иначе
315       Вызывает ComboBoxContent->SetContent( SNew(STextBlock) .Text(FText::Format(LOCTEXT("WarningMissingOnGenerateContentWidget", "{0} Missing OnGenerateContentWidget"), FText::FromName(SelectedOption))) )
319       Записывает в bSetToNull значение false
323   Если (bSetToNull)
325     Вызывает ComboBoxContent->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1584906"></a>

## UComboBoxKey::HandleGenerateItemWidget

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 331 · function

```
TSharedRef<SWidget> UComboBoxKey::HandleGenerateItemWidget(FName Item)
```

AST · строки 331–356

```
333 Если (IsDesignTime())
335   Возвращает SNew(STextBlock) .Text(FText::FromName(Item))
338 Иначе
341   Если (OnGenerateItemWidget.IsBound())
343     Если (UWidget* Widget = OnGenerateItemWidget.Execute(Item))
345       Возвращает Widget->TakeWidget()
347     Иначе
349       Возвращает SNullWidget::NullWidget
354 Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("WarningMissingOnGenerateItemWidget", "{0} Missing OnGenerateItemWidget"), FText::FromName(Item)))
```

<a id="sym-1584907"></a>

## UComboBoxKey::HandleSelectionChanged

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 359 · function

```
void UComboBoxKey::HandleSelectionChanged(FName Item,ESelectInfo::Type SelectionType)
```

AST · строки 359–372

```
361 Если (SelectedOption != Item)
363   Записывает в SelectedOption значение Item
364   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::SelectedOption)
366   Если (!IsDesignTime())
368     Вызывает OnSelectionChanged.Broadcast(Item, SelectionType)
370   Вызывает GenerateContent()
```

<a id="sym-1584908"></a>

## UComboBoxKey::HandleOpening

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 374 · function

```
void UComboBoxKey::HandleOpening()
```

AST · строки 374–380

```
376 Если (!IsDesignTime())
378   Вызывает OnOpening.Broadcast()
```

<a id="sym-1584909"></a>

## UComboBoxKey::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ComboBoxKey.cpp, строка 384 · function

```
const FText UComboBoxKey::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1584910"></a>

## UComboBoxString::UComboBoxString

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 19 · function

```
UComboBoxString::UComboBoxString(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 19–50

```
20 Инициализирует — : Super(ObjectInitializer)
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetComboBoxStyle();
24 Записывает в ItemStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetTableRowStyle()
25 Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
27 Ветка препроцессора — #if WITH_EDITOR
28   Если (IsEditorWidget())
30     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetComboBoxStyle()
31     Записывает в ItemStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTableRowStyle()
32     Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle()
36 Записывает в ForegroundColor значение ItemStyle.TextColor
37 Записывает в bIsFocusable значение true
39 Записывает в ContentPadding значение FMargin(4.0, 2.0)
40 Записывает в MaxListHeight значение 450.0f
41 Записывает в HasDownArrow значение true
42 Записывает в EnableGamepadNavigationMode значение true
44 Если ( !IsRunningDedicatedServer() )
46   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> RobotoFontObj(*UWidget::GetDefaultFontName());
47   Записывает в Font значение FSlateFontInfo(RobotoFontObj.Object, 16, FName("Bold"))
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584911"></a>

## UComboBoxString::PostInitProperties

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 52 · function

```
void UComboBoxString::PostInitProperties()
```

AST · строки 52–61

```
54 Вызывает Super::PostInitProperties()
57 Перебор — for (const FString& DefaultOption : DefaultOptions)
59   Вызывает AddOption(DefaultOption)
```

<a id="sym-1584912"></a>

## UComboBoxString::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 63 · function

```
void UComboBoxString::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 63–69

```
65 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
67 Вызывает MyComboBox.Reset()
68 Вызывает ComboBoxContent.Reset()
```

<a id="sym-1584913"></a>

## UComboBoxString::Serialize

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 71 · function

```
void UComboBoxString::Serialize(FArchive & Ar)
```

AST · строки 71–76

```
73 Вызывает Super::Serialize(Ar)
75 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
```

<a id="sym-1584914"></a>

## UComboBoxString::PostLoad

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 78 · function

```
void UComboBoxString::PostLoad()
```

AST с фрагментами · строки 78–94

```
80 Вызывает Super::PostLoad()
83 Перебор — for (const FString& DefaultOption : DefaultOptions)
85   Вызывает AddOption(DefaultOption)
88 Если (GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::ComboBoxControllerSupportUpdate)
90   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EnableGamepadNavigationMode = false;
92   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584915"></a>

## UComboBoxString::RebuildWidget

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 96 · function

```
TSharedRef<SWidget> UComboBoxString::RebuildWidget()
```

AST с фрагментами · строки 96–131

```
98 Объявляет — const int32 InitialIndex = FindOptionIndex(SelectedOption);
99 Если ( InitialIndex != -1 )
101   Записывает в CurrentOptionPtr значение Options[InitialIndex]
103 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyComboBox = SNew(SComboBox< TSharedPtr<FString> >) .ComboBoxStyle(&WidgetStyle) .ItemStyle(&ItemStyle) .ForegroundColor(ForegroundColor) .OptionsSource(&Options) .InitiallySelectedItem(CurrentOptionPtr) .ContentPadding(ContentPadding) .MaxListHeight(MaxListHeight) .HasDownArrow(HasDownArrow) .EnableGamepadNavigationMode(EnableGamepadNavigationMode) .OnGenerateWidget(BIND_UOBJECT_DELEGATE(SComboBox< TSharedPtr<FString> >::FOnGenerateWidget, HandleGenerateWidget)) .OnSelectionChanged(BIND_UOBJECT_DELEGATE(SComboBox< TSharedPtr<FString> >::FOnSelectionChanged, HandleSelectionChanged)) .OnComboBoxOpening(BIND_UOBJECT_DELEGATE(FOnComboBoxOpening, HandleOpening)) .ScrollBarStyle(&ScrollBarStyle) .IsFocusable(bIsFocusable) [ SAssignNew(ComboBoxContent, SBox) ];
123 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( InitialIndex != -1 )
127 Вызывает UpdateOrGenerateWidget(CurrentOptionPtr)
130 Возвращает MyComboBox.ToSharedRef()
```

<a id="sym-1584916"></a>

## UComboBoxString::AddOption

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 133 · function

```
void UComboBoxString::AddOption(const FString & Option)
```

AST · строки 133–138

```
135 Вызывает Options.Add(MakeShareable(new FString(Option)))
137 Вызывает RefreshOptions()
```

<a id="sym-1584917"></a>

## UComboBoxString::RemoveOption

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 140 · function

```
bool UComboBoxString::RemoveOption(const FString & Option)
```

AST · строки 140–159

```
142 Объявляет — const int32 OptionIndex = FindOptionIndex(Option);
144 Если ( OptionIndex != -1 )
146   Если ( Options[OptionIndex] == CurrentOptionPtr )
148     Вызывает ClearSelection()
151   Вызывает Options.RemoveAt(OptionIndex)
153   Вызывает RefreshOptions()
155   Возвращает true
158 Возвращает false
```

<a id="sym-1584918"></a>

## UComboBoxString::FindOptionIndex

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 161 · function

```
int32 UComboBoxString::FindOptionIndex(const FString & Option) const
```

AST · строки 161–174

```
163 Цикл — for ( int32 OptionIndex = 0; OptionIndex < Options.Num(); OptionIndex++ )
165   Объявляет — const TSharedPtr<FString>& OptionAtIndex = Options[OptionIndex];
167   Если ( ( *OptionAtIndex ) == Option )
169     Возвращает OptionIndex
173 Возвращает -1
```

<a id="sym-1584919"></a>

## UComboBoxString::GetOptionAtIndex

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 176 · function

```
FString UComboBoxString::GetOptionAtIndex(int32 Index) const
```

AST · строки 176–183

```
178 Если (Index >= 0 && Index < Options.Num())
180   Возвращает *(Options[Index])
182 Возвращает FString()
```

<a id="sym-1584920"></a>

## UComboBoxString::ClearOptions

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 185 · function

```
void UComboBoxString::ClearOptions()
```

AST · строки 185–195

```
187 Вызывает ClearSelection()
189 Вызывает Options.Empty()
191 Если ( MyComboBox.IsValid() )
193   Вызывает MyComboBox->RefreshOptions()
```

<a id="sym-1584921"></a>

## UComboBoxString::ClearSelection

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 197 · function

```
void UComboBoxString::ClearSelection()
```

AST · строки 197–210

```
199 Вызывает CurrentOptionPtr.Reset()
201 Если ( MyComboBox.IsValid() )
203   Вызывает MyComboBox->ClearSelection()
206 Если ( ComboBoxContent.IsValid() )
208   Вызывает ComboBoxContent->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1584922"></a>

## UComboBoxString::RefreshOptions

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 212 · function

```
void UComboBoxString::RefreshOptions()
```

AST · строки 212–218

```
214 Если ( MyComboBox.IsValid() )
216   Вызывает MyComboBox->RefreshOptions()
```

<a id="sym-1584923"></a>

## UComboBoxString::SetSelectedOption

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 220 · function

```
void UComboBoxString::SetSelectedOption(FString Option)
```

AST · строки 220–224

```
222 Объявляет — const int32 InitialIndex = FindOptionIndex(Option);
223 Вызывает SetSelectedIndex(InitialIndex)
```

<a id="sym-1584924"></a>

## UComboBoxString::SetSelectedIndex

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 226 · function

```
void UComboBoxString::SetSelectedIndex(const int32 Index)
```

AST · строки 226–248

```
228 Если (Options.IsValidIndex(Index))
230   Записывает в CurrentOptionPtr значение Options[Index]
232   Если (SelectedOption != *CurrentOptionPtr)
234     Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::SelectedOption)
235     Записывает в SelectedOption значение *CurrentOptionPtr
237     Если (ComboBoxContent.IsValid())
239       Вызывает MyComboBox->SetSelectedItem(CurrentOptionPtr)
240       Вызывает UpdateOrGenerateWidget(CurrentOptionPtr)
242     Иначе
244       Вызывает HandleSelectionChanged(CurrentOptionPtr, ESelectInfo::Direct)
```

<a id="sym-1584925"></a>

## UComboBoxString::GetSelectedOption

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 249 · function

```
FString UComboBoxString::GetSelectedOption() const
```

AST · строки 249–256

```
251 Если (CurrentOptionPtr.IsValid())
253   Возвращает *CurrentOptionPtr
255 Возвращает FString()
```

<a id="sym-1584926"></a>

## UComboBoxString::GetSelectedIndex

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 258 · function

```
int32 UComboBoxString::GetSelectedIndex() const
```

AST · строки 258–272

```
260 Если (CurrentOptionPtr.IsValid())
262   Цикл — for (int32 OptionIndex = 0; OptionIndex < Options.Num(); ++OptionIndex)
264     Если (Options[OptionIndex] == CurrentOptionPtr)
266       Возвращает OptionIndex
271 Возвращает -1
```

<a id="sym-1584927"></a>

## UComboBoxString::GetOptionCount

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 274 · function

```
int32 UComboBoxString::GetOptionCount() const
```

Возвращает результат Options.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает Options.Num()
```

<a id="sym-1584928"></a>

## UComboBoxString::IsOpen

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 279 · function

```
bool UComboBoxString::IsOpen() const
```

AST · строки 279–282

```
281 Возвращает MyComboBox.IsValid() && MyComboBox->IsOpen()
```

<a id="sym-1584929"></a>

## UComboBoxString::SetContentPadding

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 285 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UComboBoxString::SetContentPadding(FMargin InPadding)
```

AST · строки 285–292

```
287 Записывает в ContentPadding значение InPadding
288 Если (MyComboBox.IsValid())
290   Вызывает MyComboBox->SetButtonContentPadding(InPadding)
```

<a id="sym-1584930"></a>

## UComboBoxString::GetContentPadding

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 294 · function

```
FMargin UComboBoxString::GetContentPadding() const
```

AST · строки 294–297

```
296 Возвращает ContentPadding
```

<a id="sym-1584931"></a>

## UComboBoxString::SetEnableGamepadNavigationMode

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 299 · function

```
void UComboBoxString::SetEnableGamepadNavigationMode(bool InEnableGamepadNavigationMode)
```

AST · строки 299–306

```
301 Записывает в EnableGamepadNavigationMode значение InEnableGamepadNavigationMode
302 Если (MyComboBox.IsValid())
304   Вызывает MyComboBox->SetEnableGamepadNavigationMode(EnableGamepadNavigationMode)
```

<a id="sym-1584932"></a>

## UComboBoxString::IsEnableGamepadNavigationMode

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 308 · function

```
bool UComboBoxString::IsEnableGamepadNavigationMode() const
```

AST · строки 308–311

```
310 Возвращает EnableGamepadNavigationMode
```

<a id="sym-1584933"></a>

## UComboBoxString::IsHasDownArrow

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 313 · function

```
bool UComboBoxString::IsHasDownArrow() const
```

AST · строки 313–316

```
315 Возвращает HasDownArrow
```

<a id="sym-1584934"></a>

## UComboBoxString::SetHasDownArrow

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 318 · function

```
void UComboBoxString::SetHasDownArrow(bool InHasDownArrow)
```

AST · строки 318–325

```
320 Записывает в HasDownArrow значение InHasDownArrow
321 Если (MyComboBox.IsValid())
323   Вызывает MyComboBox->SetHasDownArrow(HasDownArrow)
```

<a id="sym-1584935"></a>

## UComboBoxString::GetMaxListHeight

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 327 · function

```
float UComboBoxString::GetMaxListHeight() const
```

AST · строки 327–330

```
329 Возвращает MaxListHeight
```

<a id="sym-1584936"></a>

## UComboBoxString::SetMaxListHeight

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 332 · function

```
void UComboBoxString::SetMaxListHeight(float InMaxHeight)
```

AST · строки 332–339

```
334 Записывает в MaxListHeight значение InMaxHeight
335 Если (MyComboBox.IsValid())
337   Вызывает MyComboBox->SetMaxHeight(MaxListHeight)
```

<a id="sym-1584937"></a>

## UComboBoxString::GetFont

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 341 · function

```
const FSlateFontInfo & UComboBoxString::GetFont() const
```

Границы Ctags · строки 341–344

```
343 Возвращает Font
```

<a id="sym-1584938"></a>

## UComboBoxString::GetWidgetStyle

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 346 · function

```
const FComboBoxStyle & UComboBoxString::GetWidgetStyle() const
```

Границы Ctags · строки 346–349

```
348 Возвращает WidgetStyle
```

<a id="sym-1584939"></a>

## UComboBoxString::GetItemStyle

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 351 · function

```
const FTableRowStyle & UComboBoxString::GetItemStyle() const
```

Границы Ctags · строки 351–354

```
353 Возвращает ItemStyle
```

<a id="sym-1584940"></a>

## UComboBoxString::GetScrollBarStyle

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 356 · function

```
const FScrollBarStyle & UComboBoxString::GetScrollBarStyle() const
```

Границы Ctags · строки 356–359

```
358 Возвращает ScrollBarStyle
```

<a id="sym-1584941"></a>

## UComboBoxString::IsFocusable

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 361 · function

```
bool UComboBoxString::IsFocusable() const
```

AST · строки 361–364

```
363 Возвращает bIsFocusable
```

<a id="sym-1584942"></a>

## UComboBoxString::GetForegroundColor

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 366 · function

```
FSlateColor UComboBoxString::GetForegroundColor() const
```

AST · строки 366–369

```
368 Возвращает ForegroundColor
```

<a id="sym-1584943"></a>

## UComboBoxString::SetWidgetStyle

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 371 · function

```
void UComboBoxString::SetWidgetStyle(const FComboBoxStyle & InWidgetStyle)
```

AST · строки 371–378

```
373 Записывает в WidgetStyle значение InWidgetStyle
374 Если (MyComboBox.IsValid())
376   Вызывает MyComboBox->InvalidateStyle()
```

<a id="sym-1584944"></a>

## UComboBoxString::SetItemStyle

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 380 · function

```
void UComboBoxString::SetItemStyle(const FTableRowStyle & InItemStyle)
```

AST · строки 380–387

```
382 Записывает в ItemStyle значение InItemStyle
383 Если (MyComboBox.IsValid())
385   Вызывает MyComboBox->InvalidateItemStyle()
```

<a id="sym-1584945"></a>

## UComboBoxString::InitScrollBarStyle

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 389 · function

```
void UComboBoxString::InitScrollBarStyle(const FScrollBarStyle & InScrollBarStyle)
```

AST · строки 389–393

```
391 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
392 Записывает в ScrollBarStyle значение InScrollBarStyle
```

<a id="sym-1584946"></a>

## UComboBoxString::InitFont

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 395 · function

```
void UComboBoxString::InitFont(FSlateFontInfo InFont)
```

AST · строки 395–399

```
397 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
398 Записывает в Font значение InFont
```

<a id="sym-1584947"></a>

## UComboBoxString::InitIsFocusable

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 401 · function

```
void UComboBoxString::InitIsFocusable(bool InIsFocusable)
```

AST · строки 401–405

```
403 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
404 Записывает в bIsFocusable значение InIsFocusable
```

<a id="sym-1584948"></a>

## UComboBoxString::InitForegroundColor

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 407 · function

```
void UComboBoxString::InitForegroundColor(FSlateColor InForegroundColor)
```

AST · строки 407–411

```
409 Вызывает ensureMsgf(!MyComboBox.IsValid(), TEXT("The widget is already created."))
410 Записывает в ForegroundColor значение InForegroundColor
```

<a id="sym-1584949"></a>

## UComboBoxString::UpdateOrGenerateWidget

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 415 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UComboBoxString::UpdateOrGenerateWidget(TSharedPtr<FString> Item)
```

AST · строки 415–429

```
419 Если (DefaultComboBoxContent.IsValid() && (IsDesignTime() || OnGenerateWidgetEvent.IsBound()))
421   Объявляет — const FString StringItem = Item.IsValid() ? *Item : FString();
422   Вызывает DefaultComboBoxContent.Pin()->SetText(FText::FromString(StringItem))
424 Иначе
424   Если (ComboBoxContent.IsValid())
426     Вызывает DefaultComboBoxContent.Reset()
427     Вызывает ComboBoxContent->SetContent(HandleGenerateWidget(Item))
```

<a id="sym-1584950"></a>

## UComboBoxString::HandleGenerateWidget

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 431 · function

```
TSharedRef<SWidget> UComboBoxString::HandleGenerateWidget(TSharedPtr<FString> Item) const
```

AST с фрагментами · строки 431–451

```
433 Объявляет — const FString StringItem = Item.IsValid() ? *Item : FString();
436 Если ( !IsDesignTime() && OnGenerateWidgetEvent.IsBound() )
438   Объявляет — UWidget* Widget = OnGenerateWidgetEvent.Execute(StringItem);
439   Если ( Widget != NULL )
441     Возвращает Widget->TakeWidget()
446 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SNew(STextBlock) .Text(FText::FromString(StringItem)) .Font(Font);
450 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584951"></a>

## UComboBoxString::HandleSelectionChanged

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 453 · function

```
void UComboBoxString::HandleSelectionChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectionType)
```

AST · строки 453–469

```
455 Записывает в CurrentOptionPtr значение Item
456 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::SelectedOption)
457 Записывает в SelectedOption значение CurrentOptionPtr.IsValid() ? CurrentOptionPtr.ToSharedRef().Get() : FString()
460 Если ( ComboBoxContent.IsValid() )
462   Вызывает UpdateOrGenerateWidget(CurrentOptionPtr)
465 Если ( !IsDesignTime() )
467   Вызывает OnSelectionChanged.Broadcast(Item.IsValid() ? *Item : FString(), SelectionType)
```

<a id="sym-1584952"></a>

## UComboBoxString::HandleOpening

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 471 · function

```
void UComboBoxString::HandleOpening()
```

Передаёт управление OnOpening.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает OnOpening.Broadcast()
```

<a id="sym-1584953"></a>

## UComboBoxString::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ComboBoxString.cpp, строка 478 · function

```
const FText UComboBoxString::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1584954"></a>

## UContentWidget::UContentWidget

Source/Runtime/UMG/Private/Components/ContentWidget.cpp, строка 12 · function

```
UContentWidget::UContentWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bCanHaveMultipleChildren значение false
```

<a id="sym-1584955"></a>

## UContentWidget::GetContentSlot

Source/Runtime/UMG/Private/Components/ContentWidget.cpp, строка 18 · function

```
UPanelSlot * UContentWidget::GetContentSlot() const
```

AST · строки 18–21

```
20 Возвращает Slots.Num() > 0 ? Slots[0] : nullptr
```

<a id="sym-1584956"></a>

## UContentWidget::GetContent

Source/Runtime/UMG/Private/Components/ContentWidget.cpp, строка 23 · function

```
UWidget * UContentWidget::GetContent() const
```

AST · строки 23–31

```
25 Если ( UPanelSlot* ContentSlot = GetContentSlot() )
27   Возвращает ContentSlot->Content
30 Возвращает nullptr
```

<a id="sym-1584957"></a>

## UContentWidget::SetContent

Source/Runtime/UMG/Private/Components/ContentWidget.cpp, строка 33 · function

```
UPanelSlot * UContentWidget::SetContent(UWidget * Content)
```

AST · строки 33–37

```
35 Вызывает ClearChildren()
36 Возвращает AddChild(Content)
```

<a id="sym-1584958"></a>

## UContentWidget::GetSlotClass

Source/Runtime/UMG/Private/Components/ContentWidget.cpp, строка 39 · function

```
UClass * UContentWidget::GetSlotClass() const
```

Возвращает результат UPanelSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UPanelSlot::StaticClass()
```

<a id="sym-1584959"></a>

## UDynamicEntryBox::Reset

Source/Runtime/UMG/Private/Components/DynamicEntryBox.cpp, строка 17 · function

```
void UDynamicEntryBox::Reset(bool bDeleteWidgets)
```

Передаёт управление ResetInternal с аргументами bDeleteWidgets. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает ResetInternal(bDeleteWidgets)
```

<a id="sym-1584960"></a>

## UDynamicEntryBox::RemoveEntry

Source/Runtime/UMG/Private/Components/DynamicEntryBox.cpp, строка 22 · function

```
void UDynamicEntryBox::RemoveEntry(UUserWidget * EntryWidget)
```

Передаёт управление RemoveEntryInternal с аргументами EntryWidget. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает RemoveEntryInternal(EntryWidget)
```

<a id="sym-1584961"></a>

## UDynamicEntryBox::ValidateCompiledDefaults

Source/Runtime/UMG/Private/Components/DynamicEntryBox.cpp, строка 28 · function

```
void UDynamicEntryBox::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

AST · строки 28–40

```
30 Вызывает Super::ValidateCompiledDefaults(CompileLog)
32 Если (!EntryWidgetClass)
34   Вызывает CompileLog.Error(FText::Format(LOCTEXT("Error_DynamicEntryBox_MissingEntryClass", "{0} has no EntryWidgetClass specified - required for any Dynamic Entry Box to function."), FText::FromString(GetName())))
36 Иначе
36   Если (CompileLog.GetContextClass() && EntryWidgetClass->IsChildOf(CompileLog.GetContextClass()))
38     Вызывает CompileLog.Error(FText::Format(LOCTEXT("Error_DynamicEntryBox_RecursiveEntryClass", "{0} has a recursive EntryWidgetClass specified (reference itself)."), FText::FromString(GetName())))
```

<a id="sym-1584962"></a>

## UDynamicEntryBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/DynamicEntryBox.cpp, строка 43 · function

```
void UDynamicEntryBox::SynchronizeProperties()
```

AST · строки 43–73

```
45 Вызывает Super::SynchronizeProperties()
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Если (IsDesignTime() && MyPanelWidget.IsValid())
51     Если (!EntryWidgetClass || !IsEntryClassValid(EntryWidgetClass))
54       Вызывает Reset(true)
56     Иначе
56       Если (MyPanelWidget->GetChildren()->Num() != NumDesignerPreviewEntries)
59         Вызывает Reset()
60         Объявляет — int32 StartingNumber = MyPanelWidget->GetChildren()->Num();
61         Цикл с условием — while (StartingNumber < NumDesignerPreviewEntries)
63           Объявляет — UUserWidget* PreviewEntry = CreateEntryInternal(EntryWidgetClass);
64           Если (PreviewEntry && IsDesignTime() && OnPreviewEntryCreatedFunc)
66             Вызывает OnPreviewEntryCreatedFunc(PreviewEntry)
68           Операция — StartingNumber++
```

<a id="sym-1584963"></a>

## UDynamicEntryBox::BP_CreateEntry

Source/Runtime/UMG/Private/Components/DynamicEntryBox.cpp, строка 75 · function

```
UUserWidget * UDynamicEntryBox::BP_CreateEntry()
```

Возвращает результат CreateEntry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает CreateEntry()
```

<a id="sym-1584964"></a>

## UDynamicEntryBox::BP_CreateEntryOfClass

Source/Runtime/UMG/Private/Components/DynamicEntryBox.cpp, строка 80 · function

```
UUserWidget * UDynamicEntryBox::BP_CreateEntryOfClass(TSubclassOf<UUserWidget> EntryClass)
```

AST · строки 80–87

```
82 Если (EntryClass && IsEntryClassValid(EntryClass))
84   Возвращает CreateEntryInternal(EntryClass)
86 Возвращает nullptr
```

<a id="sym-1584965"></a>

## UDynamicEntryBoxBase::UDynamicEntryBoxBase

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 18 · function

```
UDynamicEntryBoxBase::UDynamicEntryBoxBase(const FObjectInitializer & Initializer)
```

AST с фрагментами · строки 18–26

```
19 Инициализирует — : Super(Initializer) , EntryWidgetPool(*this)
22 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
23 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EntrySizeRule.SizeRule = ESlateSizeRule::Automatic;
25 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584966"></a>

## UDynamicEntryBoxBase::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 28 · function

```
void UDynamicEntryBoxBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 28–34

```
30 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
32 Вызывает EntryWidgetPool.ReleaseAllSlateResources()
33 Вызывает MyPanelWidget.Reset()
```

<a id="sym-1584967"></a>

## UDynamicEntryBoxBase::ResetInternal

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 36 · function

```
void UDynamicEntryBoxBase::ResetInternal(bool bDeleteWidgets)
```

AST с фрагментами · строки 36–62

```
38 Вызывает EntryWidgetPool.ReleaseAll(bDeleteWidgets)
40 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (MyPanelWidget.IsValid())
43 Выбор ветви — switch (EntryBoxType)
45   Ветка EDynamicBoxType::Horizontal
46   Ветка EDynamicBoxType::Vertical
47     Вызывает StaticCastSharedPtr<SBoxPanel>(MyPanelWidget)->ClearChildren()
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EDynamicBoxType::Wrap
50   Ветка EDynamicBoxType::VerticalWrap
51     Вызывает StaticCastSharedPtr<SWrapBox>(MyPanelWidget)->ClearChildren()
52     Выходит из ближайшего цикла или switch — break;
53   Ветка EDynamicBoxType::Radial
54     Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->ClearChildren()
55     Выходит из ближайшего цикла или switch — break;
56   Ветка EDynamicBoxType::Overlay
57     Вызывает StaticCastSharedPtr<SOverlay>(MyPanelWidget)->ClearChildren()
58     Выходит из ближайшего цикла или switch — break;
61 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1584968"></a>

## UDynamicEntryBoxBase::GetAllEntries

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 64 · function

```
const TArray<UUserWidget * > & UDynamicEntryBoxBase::GetAllEntries() const
```

Возвращает результат EntryWidgetPool.GetActiveWidgets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает EntryWidgetPool.GetActiveWidgets()
```

<a id="sym-1584969"></a>

## UDynamicEntryBoxBase::GetNumEntries

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 69 · function

```
int32 UDynamicEntryBoxBase::GetNumEntries() const
```

AST · строки 69–72

```
71 Возвращает EntryWidgetPool.GetActiveWidgets().Num()
```

<a id="sym-1584970"></a>

## UDynamicEntryBoxBase::GetBoxType

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 75 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDynamicBoxType UDynamicEntryBoxBase::GetBoxType() const
```

AST · строки 75–78

```
77 Возвращает EntryBoxType
```

<a id="sym-1584971"></a>

## UDynamicEntryBoxBase::GetEntrySpacing

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 80 · function

```
const FVector2D & UDynamicEntryBoxBase::GetEntrySpacing() const
```

Границы Ctags · строки 80–83

```
82 Возвращает EntrySpacing
```

<a id="sym-1584972"></a>

## UDynamicEntryBoxBase::GetEntrySizeRule

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 85 · function

```
const FSlateChildSize & UDynamicEntryBoxBase::GetEntrySizeRule() const
```

Границы Ctags · строки 85–88

```
87 Возвращает EntrySizeRule
```

<a id="sym-1584973"></a>

## UDynamicEntryBoxBase::GetRadialBoxSettings

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 90 · function

```
const FRadialBoxSettings & UDynamicEntryBoxBase::GetRadialBoxSettings() const
```

Границы Ctags · строки 90–93

```
92 Возвращает RadialBoxSettings
```

<a id="sym-1584974"></a>

## UDynamicEntryBoxBase::RemoveEntryInternal

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 95 · function

```
void UDynamicEntryBoxBase::RemoveEntryInternal(UUserWidget * EntryWidget,bool bReleaseSlate)
```

AST · строки 95–125

```
97 Если (EntryWidget)
99   Если (MyPanelWidget.IsValid())
101     Объявляет — TSharedPtr<SWidget> CachedEntryWidget = EntryWidget->GetCachedWidget();
102     Если (CachedEntryWidget.IsValid())
104       Выбор ветви — switch (EntryBoxType)
106         Ветка EDynamicBoxType::Horizontal
107         Ветка EDynamicBoxType::Vertical
108           Вызывает StaticCastSharedPtr<SBoxPanel>(MyPanelWidget)->RemoveSlot(CachedEntryWidget.ToSharedRef())
109           Выходит из ближайшего цикла или switch — break;
110         Ветка EDynamicBoxType::Wrap
111         Ветка EDynamicBoxType::VerticalWrap
112           Вызывает StaticCastSharedPtr<SWrapBox>(MyPanelWidget)->RemoveSlot(CachedEntryWidget.ToSharedRef())
113           Выходит из ближайшего цикла или switch — break;
114         Ветка EDynamicBoxType::Radial
115           Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->RemoveSlot(CachedEntryWidget.ToSharedRef())
116           Выходит из ближайшего цикла или switch — break;
117         Ветка EDynamicBoxType::Overlay
118           Вызывает StaticCastSharedPtr<SOverlay>(MyPanelWidget)->RemoveSlot(CachedEntryWidget.ToSharedRef())
119           Выходит из ближайшего цикла или switch — break;
123   Вызывает EntryWidgetPool.Release(EntryWidget, bReleaseSlate)
```

<a id="sym-1584975"></a>

## UDynamicEntryBoxBase::SetEntrySpacing

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 127 · function

```
void UDynamicEntryBoxBase::SetEntrySpacing(const FVector2D & InEntrySpacing)
```

AST · строки 127–219

```
129 Записывает в EntrySpacing значение InEntrySpacing
130 Объявляет — FVector2f Spacing = UE::Slate::CastToVector2f(EntrySpacing);
132 Если (MyPanelWidget.IsValid())
134   Если (EntryBoxType == EDynamicBoxType::Wrap || EntryBoxType == EDynamicBoxType::VerticalWrap)
137     Вызывает StaticCastSharedPtr<SWrapBox>(MyPanelWidget)->SetInnerSlotPadding(EntrySpacing)
139   Иначе
139     Если (EntryBoxType == EDynamicBoxType::Overlay)
141       Объявляет — TPanelChildren<SOverlay::FOverlaySlot>* OverlayChildren = static_cast<TPanelChildren<SOverlay::FOverlaySlot>*>(MyPanelWidget->GetChildren());
142       Цикл — for (int32 ChildIdx = 0; ChildIdx < OverlayChildren->Num(); ++ChildIdx)
144         Объявляет — FMargin Padding;
145         Если (SpacingPattern.Num() > 0)
148           Записывает в Spacing значение FVector2f(0.f, 0.f)
151           Цикл — for (int32 CountIdx = 0; CountIdx < ChildIdx; ++CountIdx)
153             Объявляет — int32 PatternIdx = CountIdx % SpacingPattern.Num();
154             Обновляет Spacing операцией += с UE::Slate::CastToVector2f(SpacingPattern[PatternIdx])
157           Если (Spacing.X >= 0.f)
159             Записывает в Padding.Left значение Spacing.X
161           Иначе
163             Записывает в Padding.Right значение -Spacing.X
167           Если (Spacing.Y >= 0.f)
169             Записывает в Padding.Top значение Spacing.Y
171           Иначе
173             Записывает в Padding.Bottom значение -Spacing.Y
176         Иначе
179           Если (Spacing.X >= 0.f)
181             Записывает в Padding.Left значение ChildIdx * Spacing.X
183           Иначе
185             Записывает в Padding.Right значение ChildIdx * -Spacing.X
189           Если (Spacing.Y >= 0.f)
191             Записывает в Padding.Top значение ChildIdx * Spacing.Y
193           Иначе
195             Записывает в Padding.Bottom значение ChildIdx * -Spacing.Y
198         Объявляет — SOverlay::FOverlaySlot& OverlaySlot = (*OverlayChildren)[ChildIdx];
199         Вызывает OverlaySlot.SetPadding(Padding)
202     Иначе
202       Если (EntryBoxType == EDynamicBoxType::Horizontal || EntryBoxType == EDynamicBoxType::Vertical)
205         Объявляет — const bool bIsHBox = EntryBoxType == EDynamicBoxType::Horizontal;
206         Объявляет — TPanelChildren<SBoxPanel::FSlot>* BoxChildren = static_cast<TPanelChildren<SBoxPanel::FSlot>*>(MyPanelWidget->GetChildren());
207         Цикл — for (int32 ChildIdx = 0; ChildIdx < BoxChildren->Num(); ++ChildIdx)
209           Объявляет — const bool bIsFirstChild = ChildIdx == 0;
211           Объявляет — FMargin Padding;
212           Записывает в Padding.Top значение bIsHBox || bIsFirstChild ? 0.f : Spacing.Y
213           Записывает в Padding.Left значение bIsHBox && !bIsFirstChild ? Spacing.X : 0.f
214           Объявляет — SBoxPanel::FSlot& BoxSlot = (*BoxChildren)[ChildIdx];
215           Вызывает BoxSlot.SetPadding(Padding)
```

<a id="sym-1584976"></a>

## UDynamicEntryBoxBase::SetRadialSettings

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 221 · function

```
void UDynamicEntryBoxBase::SetRadialSettings(const FRadialBoxSettings & InSettings)
```

AST · строки 221–234

```
223 Записывает в RadialBoxSettings значение InSettings
225 Если (MyPanelWidget.IsValid() && EntryBoxType == EDynamicBoxType::Radial)
227   Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->SetStartingAngle(InSettings.StartingAngle)
228   Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->SetDistributeItemsEvenly(InSettings.bDistributeItemsEvenly)
229   Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->SetClockwiseOrder(InSettings.bClockwiseOrder)
230   Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->SetAngleBetweenItems(InSettings.AngleBetweenItems)
231   Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->SetSectorCentralAngle(InSettings.SectorCentralAngle)
232   Вызывает StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->SetMarginSize(InSettings.MarginSize)
```

<a id="sym-1584977"></a>

## UDynamicEntryBoxBase::GetEntryVerticalAlignment

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 236 · function

```
EVerticalAlignment UDynamicEntryBoxBase::GetEntryVerticalAlignment() const
```

Возвращает результат EntryVerticalAlignment.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает EntryVerticalAlignment.GetValue()
```

<a id="sym-1584978"></a>

## UDynamicEntryBoxBase::GetEntryHorizontalAlignment

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 241 · function

```
EHorizontalAlignment UDynamicEntryBoxBase::GetEntryHorizontalAlignment() const
```

Возвращает результат EntryHorizontalAlignment.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает EntryHorizontalAlignment.GetValue()
```

<a id="sym-1584979"></a>

## UDynamicEntryBoxBase::GetMaxElementSize

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 246 · function

```
int32 UDynamicEntryBoxBase::GetMaxElementSize() const
```

AST · строки 246–249

```
248 Возвращает MaxElementSize
```

<a id="sym-1584980"></a>

## UDynamicEntryBoxBase::GetPaletteCategory

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 255 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UDynamicEntryBoxBase::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Advanced", "Advanced". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает LOCTEXT("Advanced", "Advanced")
```

<a id="sym-1584981"></a>

## UDynamicEntryBoxBase::RebuildWidget

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 262 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<SWidget> UDynamicEntryBoxBase::RebuildWidget()
```

AST · строки 262–313

```
264 Объявляет — TSharedPtr<SWidget> EntryBoxWidget;
265 Выбор ветви — switch (EntryBoxType)
267   Ветка EDynamicBoxType::Horizontal
268     Записывает в EntryBoxWidget значение SAssignNew(MyPanelWidget, SHorizontalBox)
269     Выходит из ближайшего цикла или switch — break;
270   Ветка EDynamicBoxType::Vertical
271     Записывает в EntryBoxWidget значение SAssignNew(MyPanelWidget, SVerticalBox)
272     Выходит из ближайшего цикла или switch — break;
273   Ветка EDynamicBoxType::Wrap
274     Записывает в EntryBoxWidget значение SAssignNew(MyPanelWidget, SWrapBox) .UseAllottedSize(true) .Orientation(EOrientation::Orient_Horizontal) .InnerSlotPadding(EntrySpacing)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка EDynamicBoxType::VerticalWrap
280     Записывает в EntryBoxWidget значение SAssignNew(MyPanelWidget, SWrapBox) .UseAllottedSize(true) .Orientation(EOrientation::Orient_Vertical) .InnerSlotPadding(EntrySpacing)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EDynamicBoxType::Radial
286     Записывает в EntryBoxWidget значение SAssignNew(MyPanelWidget, SRadialBox) .UseAllottedWidth(true) .StartingAngle(RadialBoxSettings.StartingAngle) .bDistributeItemsEvenly(RadialBoxSettings.bDistributeItemsEvenly) .bClockwiseOrder(RadialBoxSettings.bClockwiseOrder) .MarginSize(RadialBoxSettings.MarginSize) .AngleBetweenItems(RadialBoxSettings.AngleBetweenItems) .SectorCentralAngle(RadialBoxSettings.SectorCentralAngle)
294     Выходит из ближайшего цикла или switch — break;
295   Ветка EDynamicBoxType::Overlay
296     Записывает в EntryBoxWidget значение SAssignNew(MyPanelWidget, SOverlay) .Clipping(EWidgetClipping::ClipToBounds)
298     Выходит из ближайшего цикла или switch — break;
301 Если (!IsDesignTime())
305   Вызывает EntryWidgetPool.RebuildWidgets()
306   Перебор — for (UUserWidget* ActiveWidget : EntryWidgetPool.GetActiveWidgets())
308     Вызывает AddEntryChild(*ActiveWidget)
312 Возвращает EntryBoxWidget.ToSharedRef()
```

<a id="sym-1584982"></a>

## UDynamicEntryBoxBase::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 317 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDynamicEntryBoxBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 317–325

```
319 Если (MyPanelWidget.IsValid() && PropertyChangedEvent.GetPropertyName() == TEXT("EntryBoxType"))
321   Вызывает MyPanelWidget.Reset()
324 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1584983"></a>

## UDynamicEntryBoxBase::SynchronizeProperties

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 329 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDynamicEntryBoxBase::SynchronizeProperties()
```

AST · строки 329–340

```
331 Вызывает Super::SynchronizeProperties()
333 Ветка препроцессора — #if WITH_EDITORONLY_DATA
334   Если (IsDesignTime())
336     Вызывает SetEntrySpacing(EntrySpacing)
337     Вызывает SetRadialSettings(RadialBoxSettings)
```

<a id="sym-1584984"></a>

## UDynamicEntryBoxBase::IsEntryClassValid

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 343 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UDynamicEntryBoxBase::IsEntryClassValid(TSubclassOf<UUserWidget> InEntryClass) const
```

AST · строки 343–361

```
345 Если (InEntryClass)
348   Если (UWidgetTree* WidgetTree = Cast<UWidgetTree>(GetOuter()))
350     Если (UUserWidget* UserWidget = Cast<UUserWidget>(WidgetTree->GetOuter()))
352       Если (InEntryClass->IsChildOf(UserWidget->GetClass()))
354         Возвращает false
360 Возвращает true
```

<a id="sym-1584985"></a>

## UDynamicEntryBoxBase::CreateEntryInternal

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 368 · function

```
UUserWidget * UDynamicEntryBoxBase::CreateEntryInternal(TSubclassOf<UUserWidget> InEntryClass)
```

AST · строки 368–398

```
370 Объявляет — const bool bHasResursiveUserWidget = DynamicEntryBoxBaseCreateEntryInternal::RecursiveDetection.ContainsByPredicate([InEntryClass](TSubclassOf<UUserWidget> RecursiveItem) { return InEntryClass->IsChildOf(RecursiveItem); });
374 Если (bHasResursiveUserWidget)
376   Вызывает UE_LOGF(LogSlate, Error, "'%ls' cannot be added to DynamicEntry '%ls' because it is already a child and it would create a recurssion." , *InEntryClass->GetName() , *DynamicEntryBoxBaseCreateEntryInternal::RecursiveDetection.Last()->GetName())
379   Ветка препроцессора — #if 0
380     Перебор — for (TSubclassOf<UUserWidget> RecursiveItem : DynamicEntryBoxBaseCreateEntryInternal::RecursiveDetection)
382       Вызывает UE_LOGF(LogSlate, Log, "%ls", *RecursiveItem->GetName())
385   Возвращает nullptr
387 Вызывает DynamicEntryBoxBaseCreateEntryInternal::RecursiveDetection.Push(InEntryClass)
389 Объявляет — UUserWidget* NewEntryWidget = EntryWidgetPool.GetOrCreateInstance(InEntryClass);
390 Если (MyPanelWidget.IsValid() && NewEntryWidget != nullptr)
393   Вызывает AddEntryChild(*NewEntryWidget)
396 Вызывает DynamicEntryBoxBaseCreateEntryInternal::RecursiveDetection.Pop()
397 Возвращает NewEntryWidget
```

<a id="sym-1584986"></a>

## UDynamicEntryBoxBase::CreateEntryInternal::__anon4e77e95b0102

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 371 · function

```
UDynamicEntryBoxBase::CreateEntryInternal::__anon4e77e95b0102(TSubclassOf<UUserWidget> RecursiveItem)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [InEntryClass]
372 Возвращает InEntryClass->IsChildOf(RecursiveItem)
```

<a id="sym-1584987"></a>

## UDynamicEntryBoxBase::BuildEntryPadding

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 400 · function

```
FMargin UDynamicEntryBoxBase::BuildEntryPadding(const FVector2D & InDesiredSpacing)
```

AST · строки 400–423

```
402 Объявляет — FMargin EntryPadding;
403 Объявляет — const FVector2f DesiredSpacing = UE::Slate::CastToVector2f(InDesiredSpacing);
404 Если (DesiredSpacing.X >= 0.f)
406   Записывает в EntryPadding.Left значение DesiredSpacing.X
408 Иначе
410   Записывает в EntryPadding.Right значение -DesiredSpacing.X
413 Если (DesiredSpacing.Y >= 0.f)
415   Записывает в EntryPadding.Top значение DesiredSpacing.Y
417 Иначе
419   Записывает в EntryPadding.Bottom значение -DesiredSpacing.Y
422 Возвращает EntryPadding
```

<a id="sym-1584988"></a>

## UDynamicEntryBoxBase::AddEntryChild

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 426 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDynamicEntryBoxBase::AddEntryChild(UUserWidget & ChildWidget)
```

AST · строки 426–517

```
428 Если (EntryBoxType == EDynamicBoxType::Wrap || EntryBoxType == EDynamicBoxType::VerticalWrap)
430   Операция — StaticCastSharedPtr<SWrapBox>(MyPanelWidget)->AddSlot() .FillEmptySpace(false) .HAlign(EntryHorizontalAlignment) .VAlign(EntryVerticalAlignment) [ ChildWidget.TakeWidget() ]
438 Иначе
438   Если (EntryBoxType == EDynamicBoxType::Radial)
440     Операция — StaticCastSharedPtr<SRadialBox>(MyPanelWidget)->AddSlot() [ ChildWidget.TakeWidget() ]
445   Иначе
445     Если (EntryBoxType == EDynamicBoxType::Overlay)
447       Если (MyPanelWidget.IsValid())
449         Объявляет — const int32 ChildIdx = MyPanelWidget->GetChildren()->Num();
451         Объявляет — EHorizontalAlignment HAlign = EntryHorizontalAlignment;
452         Объявляет — EVerticalAlignment VAlign = EntryVerticalAlignment;
454         Объявляет — FVector2D TargetSpacing = FVector2D::ZeroVector;
455         Если (SpacingPattern.Num() > 0)
457           Цикл — for (int32 CountIdx = 0; CountIdx < ChildIdx; ++CountIdx)
459             Объявляет — const int32 PatternIdx = CountIdx % SpacingPattern.Num();
460             Обновляет TargetSpacing операцией += с SpacingPattern[PatternIdx]
463         Иначе
465           Записывает в TargetSpacing значение EntrySpacing * ChildIdx
466           Записывает в HAlign значение EntrySpacing.X >= 0.f ? EHorizontalAlignment::HAlign_Left : EHorizontalAlignment::HAlign_Right
467           Записывает в VAlign значение EntrySpacing.Y >= 0.f ? EVerticalAlignment::VAlign_Top : EVerticalAlignment::VAlign_Bottom
470         Операция — StaticCastSharedPtr<SOverlay>(MyPanelWidget)->AddSlot() .HAlign(HAlign) .VAlign(VAlign) .Padding(BuildEntryPadding(TargetSpacing)) [ ChildWidget.TakeWidget() ]
479     Иначе
481       Если (MyPanelWidget.IsValid())
483         Объявляет — const bool bIsHBox = EntryBoxType == EDynamicBoxType::Horizontal;
484         Объявляет — const bool bIsFirstChild = MyPanelWidget->GetChildren()->Num() == 0;
486         Объявляет — const FVector2f Spacing = UE::Slate::CastToVector2f(EntrySpacing);
487         Объявляет — FMargin Padding;
488         Записывает в Padding.Top значение bIsHBox || bIsFirstChild ? 0.f : Spacing.Y
489         Записывает в Padding.Left значение bIsHBox && !bIsFirstChild ? Spacing.X : 0.f
491         Если (bIsHBox)
493           Операция — StaticCastSharedPtr<SHorizontalBox>(MyPanelWidget)->AddSlot() .MaxWidth(MaxElementSize) .HAlign(EntryHorizontalAlignment) .VAlign(EntryVerticalAlignment) .SizeParam(UWidget::ConvertSerializedSizeParamToRuntime(EntrySizeRule)) .Padding(Padding) [ ChildWidget.TakeWidget() ]
503         Иначе
505           Операция — StaticCastSharedPtr<SVerticalBox>(MyPanelWidget)->AddSlot() .MaxHeight(MaxElementSize) .HAlign(EntryHorizontalAlignment) .VAlign(EntryVerticalAlignment) .SizeParam(UWidget::ConvertSerializedSizeParamToRuntime(EntrySizeRule)) .Padding(Padding) [ ChildWidget.TakeWidget() ]
```

<a id="sym-1584989"></a>

## UDynamicEntryBoxBase::InitEntryBoxType

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 519 · function

```
void UDynamicEntryBoxBase::InitEntryBoxType(EDynamicBoxType InEntryBoxType)
```

AST · строки 519–523

```
521 Вызывает ensureMsgf(!MyPanelWidget.IsValid(), TEXT("The widget is already created."))
522 Записывает в EntryBoxType значение InEntryBoxType
```

<a id="sym-1584990"></a>

## UDynamicEntryBoxBase::InitEntrySizeRule

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 525 · function

```
void UDynamicEntryBoxBase::InitEntrySizeRule(FSlateChildSize InEntrySizeRule)
```

AST · строки 525–529

```
527 Вызывает ensureMsgf(!MyPanelWidget.IsValid(), TEXT("The widget is already created."))
528 Записывает в EntrySizeRule значение InEntrySizeRule
```

<a id="sym-1584991"></a>

## UDynamicEntryBoxBase::InitEntryHorizontalAlignment

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 531 · function

```
void UDynamicEntryBoxBase::InitEntryHorizontalAlignment(EHorizontalAlignment InEntryHorizontalAlignment)
```

AST · строки 531–535

```
533 Вызывает ensureMsgf(!MyPanelWidget.IsValid(), TEXT("The widget is already created."))
534 Записывает в EntryHorizontalAlignment значение InEntryHorizontalAlignment
```

<a id="sym-1584992"></a>

## UDynamicEntryBoxBase::InitEntryVerticalAlignment

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 537 · function

```
void UDynamicEntryBoxBase::InitEntryVerticalAlignment(EVerticalAlignment InEntryVerticalAlignment)
```

AST · строки 537–541

```
539 Вызывает ensureMsgf(!MyPanelWidget.IsValid(), TEXT("The widget is already created."))
540 Записывает в EntryVerticalAlignment значение InEntryVerticalAlignment
```

<a id="sym-1584993"></a>

## UDynamicEntryBoxBase::InitMaxElementSize

Source/Runtime/UMG/Private/Components/DynamicEntryBoxBase.cpp, строка 543 · function

```
void UDynamicEntryBoxBase::InitMaxElementSize(int32 InMaxElementSize)
```

AST · строки 543–547

```
545 Вызывает ensureMsgf(!MyPanelWidget.IsValid(), TEXT("The widget is already created."))
546 Записывает в MaxElementSize значение InMaxElementSize
```

<a id="sym-1584994"></a>

## UEditableText::UEditableText

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 23 · function

```
UEditableText::UEditableText(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 23–68

```
24 Инициализирует — : Super(ObjectInitializer)
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetEditableTextStyle();
30 Если (!IsRunningDedicatedServer())
32   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> DefaultFontObj(*UWidget::GetDefaultFontName());
33   Объявляет — FSlateFontInfo Font(DefaultFontObj.Object, 24, FName("Regular"));
36   Записывает в Font.CompositeFont значение WidgetStyle.Font.CompositeFont
37   Вызывает WidgetStyle.SetFont(Font)
40 Ветка препроцессора — #if WITH_EDITOR
41   Если (IsEditorWidget())
43     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetEditableTextStyle()
47 Записывает в IsReadOnly значение false
48 Записывает в IsPassword значение false
49 Записывает в MinimumDesiredWidth значение 0.0f
50 Записывает в IsCaretMovedWhenGainFocus значение true
51 Записывает в SelectAllTextWhenFocused значение false
52 Записывает в RevertTextOnEscape значение false
53 Записывает в ClearKeyboardFocusOnCommit значение true
54 Записывает в SelectAllTextOnCommit значение false
55 Записывает в AllowContextMenu значение true
56 Записывает в EnableIntegratedKeyboard значение false
57 Записывает в VirtualKeyboardTrigger значение EVirtualKeyboardTrigger::OnFocusByPointer
58 Записывает в VirtualKeyboardDismissAction значение EVirtualKeyboardDismissAction::TextChangeOnDismiss
59 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
60 Записывает в OverflowPolicy значение ETextOverflowPolicy::Clip
61 Записывает в FontFacesLoadingPaintPolicy значение EFontFacesLoadingPaintPolicy::DoNotPaint
62 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
65   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Auto
66   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1584995"></a>

## UEditableText::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 70 · function

```
void UEditableText::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 70–75

```
72 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
74 Вызывает MyEditableText.Reset()
```

<a id="sym-1584996"></a>

## UEditableText::RebuildWidget

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 77 · function

```
TSharedRef<SWidget> UEditableText::RebuildWidget()
```

AST с фрагментами · строки 77–103

```
79 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyEditableText = SNew(SEditableText) .Style(&WidgetStyle) .IsReadOnly(IsReadOnly) .IsPassword(IsPassword) .MinDesiredWidth(MinimumDesiredWidth) .IsCaretMovedWhenGainFocus(IsCaretMovedWhenGainFocus) .SelectAllTextWhenFocused(SelectAllTextWhenFocused) .RevertTextOnEscape(RevertTextOnEscape) .ClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit) .SelectAllTextOnCommit(SelectAllTextOnCommit) .OnTextChanged(BIND_UOBJECT_DELEGATE(FOnTextChanged, HandleOnTextChanged)) .OnTextCommitted(BIND_UOBJECT_DELEGATE(FOnTextCommitted, HandleOnTextCommitted)) .VirtualKeyboardType(EVirtualKeyboardType::AsKeyboardType(KeyboardType.GetValue())) .VirtualKeyboardOptions(VirtualKeyboardOptions) .VirtualKeyboardTrigger(VirtualKeyboardTrigger) .VirtualKeyboardDismissAction(VirtualKeyboardDismissAction) .Justification(Justification) .OverflowPolicy(OverflowPolicy) .EnableIntegratedKeyboard(EnableIntegratedKeyboard) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate());
100 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MyEditableText.ToSharedRef();
```

<a id="sym-1584997"></a>

## UEditableText::SynchronizeProperties

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 105 · function

```
void UEditableText::SynchronizeProperties()
```

AST с фрагментами · строки 105–136

```
107 Вызывает Super::SynchronizeProperties()
109 Если (!MyEditableText.IsValid())
111   Завершает вызов без значения
114 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TAttribute<FText> TextBinding = PROPERTY_BINDING(FText, Text);
117 Объявляет — TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
119 Вызывает MyEditableText->SetText(TextBinding)
120 Вызывает MyEditableText->SetTextStyle(WidgetStyle)
121 Вызывает MyEditableText->SetHintText(HintTextBinding)
122 Вызывает MyEditableText->SetIsReadOnly(IsReadOnly)
123 Вызывает MyEditableText->SetIsPassword(IsPassword)
124 Вызывает MyEditableText->SetAllowContextMenu(AllowContextMenu)
125 Вызывает MyEditableText->SetVirtualKeyboardDismissAction(VirtualKeyboardDismissAction)
126 Вызывает MyEditableText->SetJustification(Justification)
127 Вызывает MyEditableText->SetOverflowPolicy(OverflowPolicy)
128 Вызывает MyEditableText->SetEnableIntegratedKeyboard(EnableIntegratedKeyboard)
129 Вызывает MyEditableText->SetFontFacesLoadingPaintPolicy(FontFacesLoadingPaintPolicy)
131 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // TODO UMG Complete making all properties settable on SEditableText ShapedTextOptions.SynchronizeShapedTextProperties(*MyEditableText);
```

<a id="sym-1584998"></a>

## UEditableText::GetText

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 141 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText UEditableText::GetText() const
```

AST · строки 141–149

```
143 Если ( MyEditableText.IsValid() )
145   Возвращает MyEditableText->GetText()
148 Возвращает Text
```

<a id="sym-1584999"></a>

## UEditableText::SetText

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 151 · function

```
void UEditableText::SetText(FText InText)
```

AST · строки 151–161

```
153 Если (SetTextInternal(InText))
155   Если (MyEditableText.IsValid())
157     Вызывает MyEditableText->SetText(Text)
159   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
```

<a id="sym-1585000"></a>

## UEditableText::SetTextInternal

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 163 · function

```
bool UEditableText::SetTextInternal(const FText & InText)
```

AST · строки 163–172

```
165 Если (!Text.IdenticalTo(InText, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants))
167   Записывает в Text значение InText
168   Возвращает true
171 Возвращает false
```

