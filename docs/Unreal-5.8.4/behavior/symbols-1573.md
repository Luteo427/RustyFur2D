# Записи 1572001–1573000

[По модулям](README.md) · [Предыдущий том](symbols-1572.md) · [Следующий том](symbols-1574.md)

<a id="sym-1572001"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 207 · function

```
bool SlateAttributePrivate::TSlateMemberAttributeRef::IdenticalTo(const TSlateMemberAttributeRef & Other) const
```

AST · строки 207–216

```
209 Объявляет — TSharedPtr<const SWidget> SelfPin = Owner.Pin();
210 Объявляет — TSharedPtr<const SWidget> OtherPin = Other.Owner.Pin();
211 Если (SelfPin == OtherPin && SelfPin)
213   Возвращает Attribute.IdenticalTo(*SelfPin.Get(), Other.Attribute)
215 Возвращает SelfPin == OtherPin
```

<a id="sym-1572002"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 219 · function

```
bool SlateAttributePrivate::TSlateMemberAttributeRef::IdenticalTo(const TAttribute<ObjectType> & Other) const
```

AST · строки 219–226

```
221 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
223   Возвращает Attribute.IdenticalTo(*Pin.Get(), Other)
225 Возвращает !Other.IsSet()
```

<a id="sym-1572003"></a>

## SlateAttributePrivate::TSlateNestedMemberAttribute::IsNestedAttributeValid

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeNestedMember.inl, строка 31 · function

```
bool SlateAttributePrivate::TSlateNestedMemberAttribute::IsNestedAttributeValid()
```

AST · строки 31–45

```
33 Операция — static_assert(std::is_member_pointer_v<PointerToAttributeOwnerType>, "The PointerToAttributeOwnerType needs to be a Pointer to Member.");
34 Операция — static_assert(std::is_member_pointer_v<PointerToAttributeType>, "The PointerToAttributeType needs to be a Pointer to Member.");
36 Операция — using WidgetType = TMemberPtrOuter_T<PointerToAttributeOwnerType>;
37 Операция — using AttributeOwnerType = TRemoveMemberPtr_T<PointerToAttributeOwnerType>;
38 Операция — using AttributeContainerType = TMemberPtrOuter_T<PointerToAttributeType>;
39 Операция — using AttributeType = TRemoveMemberPtr_T<PointerToAttributeType>;
41 Операция — static_assert(std::is_base_of<SWidget, WidgetType>::value, "The class owning the PointerToAttributeOwner needs to derive from SWidget.");
42 Операция — static_assert(std::is_same<AttributeOwnerType, AttributeContainerType>::value, "The Attribute Owner needs to live inside the widget and needs to own the Attribute.");
43 Операция — static_assert(std::is_base_of<TSlateNestedMemberAttribute, AttributeType>::value, "The Attribute needs to be a TSlateNestedMemberAttribute.");
44 Возвращает true
```

<a id="sym-1572004"></a>

## ISlateMetaData::IsOfType

Source/Runtime/SlateCore/Public/Types/ISlateMetaData.h, строка 15 · function

```
bool ISlateMetaData::IsOfType() const
```

AST · строки 15–18

```
17 Возвращает IsOfTypeImpl(TType::GetTypeId())
```

<a id="sym-1572005"></a>

## ISlateMetaData::~ISlateMetaData

Source/Runtime/SlateCore/Public/Types/ISlateMetaData.h, строка 21 · prototype

```
ISlateMetaData::~ISlateMetaData()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572006"></a>

## ISlateMetaData::IsOfTypeImpl

Source/Runtime/SlateCore/Public/Types/ISlateMetaData.h, строка 27 · function

```
bool ISlateMetaData::IsOfTypeImpl(const FName & Type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1572007"></a>

## FTagMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/ISlateMetaData.h, строка 53 · function

```
FTagMetaData::SLATE_METADATA_TYPE(FTagMetaData,ISlateMetaData)
```

Границы Ctags · строки 53–57

```
57 Пустое тело функции.
```

<a id="sym-1572008"></a>

## FInvisibleToWidgetReflectorMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/InvisibleToWidgetReflectorMetaData.h, строка 16 · function

```
FInvisibleToWidgetReflectorMetaData::SLATE_METADATA_TYPE(FInvisibleToWidgetReflectorMetaData,ISlateMetaData)
```

Границы Ctags · строки 16–20

```
19 Пустое тело функции.
```

<a id="sym-1572009"></a>

## FNavigationMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 21 · function

```
FNavigationMetaData::SLATE_METADATA_TYPE(FNavigationMetaData,ISlateMetaData)
```

Границы Ctags · строки 21–31

```
25 Перебор — for (SNavData& Rule : Rules)
27   Записывает в Rule.BoundaryRule значение EUINavigationRule::Escape
28   Записывает в Rule.FocusDelegate значение nullptr
29   Записывает в Rule.FocusRecipient значение nullptr
```

<a id="sym-1572010"></a>

## FNavigationMetaData::GetBoundaryRule

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 39 · function

```
EUINavigationRule FNavigationMetaData::GetBoundaryRule(EUINavigation InNavigation) const
```

AST · строки 39–42

```
41 Возвращает Rules[(uint8)InNavigation].BoundaryRule
```

<a id="sym-1572011"></a>

## FNavigationMetaData::GetFocusRecipient

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 50 · function

```
const TWeakPtr<SWidget> & FNavigationMetaData::GetFocusRecipient(EUINavigation InNavigation) const
```

Границы Ctags · строки 50–53

```
52 Возвращает Rules[(uint8)InNavigation].FocusRecipient
```

<a id="sym-1572012"></a>

## FNavigationMetaData::GetFocusDelegate

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 61 · function

```
const FNavigationDelegate & FNavigationMetaData::GetFocusDelegate(EUINavigation InNavigation) const
```

Границы Ctags · строки 61–64

```
63 Возвращает Rules[(uint8)InNavigation].FocusDelegate
```

<a id="sym-1572013"></a>

## FNavigationMetaData::SetNavigationExplicit

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 72 · function

```
void FNavigationMetaData::SetNavigationExplicit(EUINavigation InNavigation,TSharedPtr<SWidget> InFocusRecipient)
```

AST · строки 72–77

```
74 Записывает в Rules[(uint8)InNavigation].BoundaryRule значение EUINavigationRule::Explicit
75 Записывает в Rules[(uint8)InNavigation].FocusDelegate значение nullptr
76 Записывает в Rules[(uint8)InNavigation].FocusRecipient значение InFocusRecipient
```

<a id="sym-1572014"></a>

## FNavigationMetaData::SetNavigationCustom

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 86 · function

```
void FNavigationMetaData::SetNavigationCustom(EUINavigation InNavigation,EUINavigationRule InCustomBoundaryRule,FNavigationDelegate InFocusDelegate)
```

AST · строки 86–92

```
88 Вызывает ensure(InCustomBoundaryRule == EUINavigationRule::Custom || InCustomBoundaryRule == EUINavigationRule::CustomBoundary)
89 Записывает в Rules[(uint8)InNavigation].BoundaryRule значение InCustomBoundaryRule
90 Записывает в Rules[(uint8)InNavigation].FocusDelegate значение InFocusDelegate
91 Записывает в Rules[(uint8)InNavigation].FocusRecipient значение nullptr
```

<a id="sym-1572015"></a>

## FNavigationMetaData::SetNavigationWrap

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 99 · function

```
void FNavigationMetaData::SetNavigationWrap(EUINavigation InNavigation)
```

AST · строки 99–104

```
101 Записывает в Rules[(uint8)InNavigation].BoundaryRule значение EUINavigationRule::Wrap
102 Записывает в Rules[(uint8)InNavigation].FocusDelegate значение nullptr
103 Записывает в Rules[(uint8)InNavigation].FocusRecipient значение nullptr
```

<a id="sym-1572016"></a>

## FNavigationMetaData::SetNavigationStop

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 109 · function

```
void FNavigationMetaData::SetNavigationStop(EUINavigation InNavigation)
```

AST · строки 109–114

```
111 Записывает в Rules[(uint8)InNavigation].BoundaryRule значение EUINavigationRule::Stop
112 Записывает в Rules[(uint8)InNavigation].FocusDelegate значение nullptr
113 Записывает в Rules[(uint8)InNavigation].FocusRecipient значение nullptr
```

<a id="sym-1572017"></a>

## FNavigationMetaData::SetNavigationEscape

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 119 · function

```
void FNavigationMetaData::SetNavigationEscape(EUINavigation InNavigation)
```

AST · строки 119–124

```
121 Записывает в Rules[(uint8)InNavigation].BoundaryRule значение EUINavigationRule::Escape
122 Записывает в Rules[(uint8)InNavigation].FocusDelegate значение nullptr
123 Записывает в Rules[(uint8)InNavigation].FocusRecipient значение nullptr
```

<a id="sym-1572018"></a>

## FNavigationMetaData::SetNavigationMethodStruct

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 126 · function

```
void FNavigationMetaData::SetNavigationMethodStruct(const TInstancedStruct<FNavigationMethod> & InNavigationMethodStruct)
```

Выполняет присваивание NavigationMethodStruct из InNavigationMethodStruct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в NavigationMethodStruct значение InNavigationMethodStruct
```

<a id="sym-1572019"></a>

## FNavigationMetaData::GetMutableNavigationMethodStruct

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 131 · function

```
TInstancedStruct<FNavigationMethod> & FNavigationMetaData::GetMutableNavigationMethodStruct()
```

Границы Ctags · строки 131–134

```
133 Возвращает NavigationMethodStruct
```

<a id="sym-1572020"></a>

## FNavigationMetaData::GetNavigationMethodStruct

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 136 · function

```
const TInstancedStruct<FNavigationMethod> & FNavigationMetaData::GetNavigationMethodStruct() const
```

Границы Ctags · строки 136–139

```
138 Возвращает NavigationMethodStruct
```

<a id="sym-1572021"></a>

## FNavigationMetaData::SetNavigationRoutingPolicy

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 141 · function

```
void FNavigationMetaData::SetNavigationRoutingPolicy(EWidgetNavigationRoutingPolicy InNavigationRoutingPolicy)
```

Выполняет присваивание NavigationRoutingPolicy из InNavigationRoutingPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в NavigationRoutingPolicy значение InNavigationRoutingPolicy
```

<a id="sym-1572022"></a>

## FNavigationMetaData::GetNavigationRoutingPolicy

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 146 · function

```
EWidgetNavigationRoutingPolicy FNavigationMetaData::GetNavigationRoutingPolicy() const
```

AST · строки 146–149

```
148 Возвращает NavigationRoutingPolicy
```

<a id="sym-1572023"></a>

## FSimulatedNavigationMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 177 · prototype

```
FSimulatedNavigationMetaData::SLATE_METADATA_TYPE(FSimulatedNavigationMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1572024"></a>

## FSimulatedNavigationMetaData::FSimulatedNavigationMetaData

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 181 · function

```
FSimulatedNavigationMetaData::FSimulatedNavigationMetaData(const FNavigationMetaData & InSimulatedNavigation)
```

AST · строки 181–188

```
183 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Rules); ++Index)
185   Записывает в Rules[Index].BoundaryRule значение InSimulatedNavigation.GetBoundaryRule((EUINavigation)Index)
186   Записывает в Rules[Index].FocusRecipient значение InSimulatedNavigation.GetFocusRecipient((EUINavigation)Index)
```

<a id="sym-1572025"></a>

## FSimulatedNavigationMetaData::FSimulatedNavigationMetaData

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 190 · function

```
FSimulatedNavigationMetaData::FSimulatedNavigationMetaData(EUINavigationRule InNavigationRule)
```

AST · строки 190–196

```
192 Перебор — for(SNavData& Rule : Rules)
194   Записывает в Rule.BoundaryRule значение InNavigationRule
```

<a id="sym-1572026"></a>

## FSimulatedNavigationMetaData::FSimulatedNavigationMetaData

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 199 · function

```
FSimulatedNavigationMetaData::FSimulatedNavigationMetaData(EOnNavigationIsConst)
```

AST · строки 199–206

```
201 Перебор — for (SNavData& Rule : Rules)
203   Записывает в Rule.BoundaryRule значение EUINavigationRule::Escape
205 Записывает в bIsOnNavigationConst значение true
```

<a id="sym-1572027"></a>

## FSimulatedNavigationMetaData::GetBoundaryRule

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 210 · function

```
EUINavigationRule FSimulatedNavigationMetaData::GetBoundaryRule(EUINavigation InNavigation) const
```

AST · строки 210–213

```
212 Возвращает Rules[(uint8)InNavigation].BoundaryRule
```

<a id="sym-1572028"></a>

## FSimulatedNavigationMetaData::GetFocusRecipient

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 216 · function

```
const TWeakPtr<SWidget> & FSimulatedNavigationMetaData::GetFocusRecipient(EUINavigation InNavigation) const
```

Границы Ctags · строки 216–219

```
218 Возвращает Rules[(uint8)InNavigation].FocusRecipient
```

<a id="sym-1572029"></a>

## FSimulatedNavigationMetaData::IsOnNavigationConst

Source/Runtime/SlateCore/Public/Types/NavigationMetaData.h, строка 222 · function

```
bool FSimulatedNavigationMetaData::IsOnNavigationConst() const
```

AST · строки 222–222

```
222 Возвращает bIsOnNavigationConst
```

<a id="sym-1572030"></a>

## FPaintArgs::FPaintArgs

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 27 · prototype

```
FPaintArgs::FPaintArgs(const SWidget * PaintParent,FHittestGrid & InRootHittestGrid,FHittestGrid & InCurrentHitTestGrid,UE::Slate::FDeprecateVector2DParameter InWindowOffset,double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567940)

<a id="sym-1572031"></a>

## FPaintArgs::FPaintArgs

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 28 · prototype

```
FPaintArgs::FPaintArgs(const SWidget * PaintParent,FHittestGrid & InRootHittestGrid,UE::Slate::FDeprecateVector2DParameter InWindowOffset,double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567941)

<a id="sym-1572032"></a>

## FPaintArgs::WithNewParent

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 30 · function

```
FPaintArgs FPaintArgs::WithNewParent(const SWidget * PaintParent) const
```

AST · строки 30–36

```
32 Объявляет — FPaintArgs Args(*this);
33 Записывает в Args.PaintParentPtr значение PaintParent
35 Возвращает Args
```

<a id="sym-1572033"></a>

## FPaintArgs::WithNewHitTestGrid

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 38 · function

```
FPaintArgs FPaintArgs::WithNewHitTestGrid(FHittestGrid & NewHitTestGrid) const
```

AST · строки 38–42

```
40 Объявляет — FPaintArgs NewArgs(PaintParentPtr, RootGrid, NewHitTestGrid, WindowOffset, CurrentTime, DeltaTime);
41 Возвращает NewArgs
```

<a id="sym-1572034"></a>

## FPaintArgs::InsertCustomHitTestPath

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 44 · prototype

```
FPaintArgs FPaintArgs::InsertCustomHitTestPath(const SWidget * Widget,TSharedRef<ICustomHitTestPath> CustomHitTestPath) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567942)

<a id="sym-1572035"></a>

## FPaintArgs::SetInheritedHittestability

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 46 · function

```
void FPaintArgs::SetInheritedHittestability(bool InInheritedHittestability)
```

Выполняет присваивание bInheritedHittestability из InInheritedHittestability. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в bInheritedHittestability значение InInheritedHittestability
```

<a id="sym-1572036"></a>

## FPaintArgs::GetInheritedHittestability

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 51 · function

```
bool FPaintArgs::GetInheritedHittestability() const
```

AST · строки 51–54

```
53 Возвращает bInheritedHittestability
```

<a id="sym-1572037"></a>

## FPaintArgs::GetHittestGrid

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 56 · function

```
FHittestGrid & FPaintArgs::GetHittestGrid() const
```

Границы Ctags · строки 56–59

```
58 Возвращает CurrentGrid
```

<a id="sym-1572038"></a>

## FPaintArgs::GetPaintParent

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 61 · function

```
const SWidget * FPaintArgs::GetPaintParent() const
```

AST · строки 61–64

```
63 Возвращает PaintParentPtr
```

<a id="sym-1572039"></a>

## FPaintArgs::GetWindowToDesktopTransform

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 66 · function

```
UE::Slate::FDeprecateVector2DResult FPaintArgs::GetWindowToDesktopTransform() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами WindowOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает UE::Slate::FDeprecateVector2DResult(WindowOffset)
```

<a id="sym-1572040"></a>

## FPaintArgs::GetCurrentTime

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 71 · function

```
double FPaintArgs::GetCurrentTime() const
```

AST · строки 71–74

```
73 Возвращает CurrentTime
```

<a id="sym-1572041"></a>

## FPaintArgs::GetDeltaTime

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 76 · function

```
float FPaintArgs::GetDeltaTime() const
```

AST · строки 76–79

```
78 Возвращает DeltaTime
```

<a id="sym-1572042"></a>

## FPaintArgs::SetDeferredPaint

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 81 · function

```
void FPaintArgs::SetDeferredPaint(bool InDeferredPaint)
```

Выполняет присваивание bDeferredPainting из InDeferredPaint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bDeferredPainting значение InDeferredPaint
```

<a id="sym-1572043"></a>

## FPaintArgs::GetDeferredPaint

Source/Runtime/SlateCore/Public/Types/PaintArgs.h, строка 86 · function

```
bool FPaintArgs::GetDeferredPaint() const
```

AST · строки 86–89

```
88 Возвращает bDeferredPainting
```

<a id="sym-1572044"></a>

## FReflectionMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 21 · function

```
FReflectionMetaData::SLATE_METADATA_TYPE(FReflectionMetaData,ISlateMetaData)
```

Границы Ctags · строки 21–29

```
28 Пустое тело функции.
```

<a id="sym-1572045"></a>

## FReflectionMetaData::GetWidgetPath

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 45 · prototype

```
FString FReflectionMetaData::GetWidgetPath(const SWidget * InWidget,bool bShort=true,bool bNativePathOnly=false)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567943)

<a id="sym-1572046"></a>

## FReflectionMetaData::GetWidgetPath

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 46 · prototype

```
FString FReflectionMetaData::GetWidgetPath(const SWidget & InWidget,bool bShort=true,bool bNativePathOnly=false)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567944)

<a id="sym-1572047"></a>

## FReflectionMetaData::GetWidgetDebugInfo

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 48 · prototype

```
FString FReflectionMetaData::GetWidgetDebugInfo(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567945)

<a id="sym-1572048"></a>

## FReflectionMetaData::GetWidgetDebugInfo

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 49 · prototype

```
FString FReflectionMetaData::GetWidgetDebugInfo(const SWidget & InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567946)

<a id="sym-1572049"></a>

## FReflectionMetaData::GetWidgetSourceObject

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 51 · prototype

```
UObject * FReflectionMetaData::GetWidgetSourceObject(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567947)

<a id="sym-1572050"></a>

## FReflectionMetaData::GetWidgetSourceObject

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 52 · prototype

```
UObject * FReflectionMetaData::GetWidgetSourceObject(const SWidget & InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567948)

<a id="sym-1572051"></a>

## FReflectionMetaData::GetWidgetOrParentMetaData

Source/Runtime/SlateCore/Public/Types/ReflectionMetadata.h, строка 54 · prototype

```
TSharedPtr<FReflectionMetaData> FReflectionMetaData::GetWidgetOrParentMetaData(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567949)

<a id="sym-1572052"></a>

## FSlateAttributeBase::IsInvalidateWidgetReasonSupported

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 194 · function

```
bool FSlateAttributeBase::IsInvalidateWidgetReasonSupported(T Reason)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–197

```
196 Возвращает false
```

<a id="sym-1572053"></a>

## FSlateAttributeBase::IsInvalidateWidgetReasonSupported

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 198 · function

```
bool FSlateAttributeBase::IsInvalidateWidgetReasonSupported(EInvalidateWidgetReason Reason)
```

AST · строки 198–201

```
200 Возвращает (Reason & (EInvalidateWidgetReason::ChildOrder | EInvalidateWidgetReason::AttributeRegistration)) == EInvalidateWidgetReason::None
```

<a id="sym-1572054"></a>

## TSlateAttributeComparePredicate::IdenticalTo

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 210 · function

```
bool TSlateAttributeComparePredicate::IdenticalTo(const SWidget &,ObjectType && Lhs,ObjectType && Rhs)
```

AST · строки 210–214

```
213 Возвращает ComparePredicate{}(Forward<ObjectType>(Lhs), Forward<ObjectType>(Rhs))
```

<a id="sym-1572055"></a>

## TSlateAttributeFTextComparePredicate::IdenticalTo

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 221 · function

```
bool TSlateAttributeFTextComparePredicate::IdenticalTo(const SWidget &,const FText & Lhs,const FText & Rhs)
```

Возвращает результат Lhs.IdenticalTo с аргументами Rhs, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает Lhs.IdenticalTo(Rhs, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants)
```

<a id="sym-1572056"></a>

## TSlateAttributeInvalidationReason::FSlateAttributeBase::IsInvalidateWidgetReasonSupported

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 232 · prototype

```
static_assert (,"The invalidation is not supported by the SlateAttribute.") TSlateAttributeInvalidationReason::FSlateAttributeBase::IsInvalidateWidgetReasonSupported(InvalidationReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1572057"></a>

## TSlateAttributeInvalidationReason::GetInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 233 · function

```
EInvalidateWidgetReason TSlateAttributeInvalidationReason::GetInvalidationReason(const SWidget &)
```

AST · строки 233–233

```
233 Возвращает InvalidationReason
```

<a id="sym-1572058"></a>

## TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 241 · prototype

```
TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572059"></a>

## TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 246 · function

```
TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute(const OtherType & InInitialValue)
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1572060"></a>

## TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 248 · function

```
TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute(ObjectType && InInitialValue)
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-1572061"></a>

## TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 251 · function

```
TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute(TSharedRef<SourceType> InUserObject,typename FGetter::template TConstMethodPtr<SourceType> InMethodPtr)
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-1572062"></a>

## TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 254 · function

```
TSlateDeprecatedTAttribute::TSlateDeprecatedTAttribute(SourceType * InUserObject,typename FGetter::template TConstMethodPtr<SourceType> InMethodPtr)
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1572063"></a>

## TSlateDeprecatedTAttribute::IsSet

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 256 · function

```
bool TSlateDeprecatedTAttribute::IsSet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–256

```
256 Возвращает false
```

<a id="sym-1572064"></a>

## TSlateDeprecatedTAttribute::Set

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 259 · function

```
void TSlateDeprecatedTAttribute::Set(const OtherType & InNewValue)
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1572065"></a>

## TSlateDeprecatedTAttribute::Get

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 261 · function

```
const ObjectType & TSlateDeprecatedTAttribute::Get(const ObjectType & DefaultValue) const
```

Границы Ctags · строки 261–261

```
261 Возвращает DefaultValue
```

<a id="sym-1572066"></a>

## TSlateDeprecatedTAttribute::Get

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 262 · function

```
const ObjectType & TSlateDeprecatedTAttribute::Get() const
```

Границы Ctags · строки 262–262

```
262 Объявляет — static ObjectType Temp;
262 Возвращает Temp
```

<a id="sym-1572067"></a>

## TSlateDeprecatedTAttribute::GetBinding

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 263 · function

```
FGetter TSlateDeprecatedTAttribute::GetBinding() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–263

```
263 Возвращает false
```

<a id="sym-1572068"></a>

## TSlateDeprecatedTAttribute::Bind

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 265 · function

```
void TSlateDeprecatedTAttribute::Bind(const FGetter & InGetter)
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1572069"></a>

## TSlateDeprecatedTAttribute::Bind

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 267 · function

```
void TSlateDeprecatedTAttribute::Bind(SourceType * InUserObject,typename FGetter::template TConstMethodPtr<SourceType> InMethodPtr)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1572070"></a>

## TSlateDeprecatedTAttribute::IsBound

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 268 · function

```
bool TSlateDeprecatedTAttribute::IsBound() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-1572071"></a>

## TSlateDeprecatedTAttribute::IdenticalTo

Source/Runtime/SlateCore/Public/Types/SlateAttribute.h, строка 270 · function

```
bool TSlateDeprecatedTAttribute::IdenticalTo(const TAttribute<ObjectType> & InOther) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–270

```
270 Возвращает false
```

<a id="sym-1572072"></a>

## SlateAttributePrivate::OffsetOfPointerToMember

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 33 · function

```
std::size_t SlateAttributePrivate::OffsetOfPointerToMember(InMemberType InClassType::* Member)
```

AST с фрагментами · строки 33–38

```
35 Объявляет — const InClassType* Object = reinterpret_cast<const InClassType*>(alignof(InClassType));
36 Возвращает reinterpret_cast<std::size_t>(&(Object->*Member)) - reinterpret_cast<std::size_t>(Object)
37 Операция — ;
```

<a id="sym-1572073"></a>

## SlateAttributePrivate::GetBaseClassOffset

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 44 · function

```
std::ptrdiff_t SlateAttributePrivate::GetBaseClassOffset()
```

AST · строки 44–51

```
46 Операция — static_assert(std::is_base_of_v<InBaseType, InDerivedType>, "InDerivedType needs to derive from InBaseType");
48 Объявляет — const InDerivedType* Object = reinterpret_cast<const InDerivedType*>(alignof(InDerivedType));
49 Возвращает reinterpret_cast<std::ptrdiff_t>(static_cast<const InBaseType*>(Object)) - reinterpret_cast<std::ptrdiff_t>(Object)
```

<a id="sym-1572074"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 75 · prototype

```
FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute(const FInvalidateWidgetReasonAttribute &)
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572075"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 76 · prototype

```
FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute(FInvalidateWidgetReasonAttribute &&)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572076"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 77 · prototype

```
FInvalidateWidgetReasonAttribute & FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::operator =(const FInvalidateWidgetReasonAttribute &)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1572077"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 78 · prototype

```
FInvalidateWidgetReasonAttribute & FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::operator =(FInvalidateWidgetReasonAttribute &&)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1572078"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 81 · function

```
FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute(EInvalidateWidgetReason InReason)
```

AST · строки 81–85

```
82 Инициализирует — : Reason(InReason) , Getter()
84 Пустое тело функции.
```

<a id="sym-1572079"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 88 · function

```
FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute(TIdentity_T<typename FGetter::template TFuncPtr<PayloadTypes...>> InFuncPtr,PayloadTypes &&...InputPayload)
```

AST · строки 88–92

```
89 Инициализирует — : Reason(EInvalidateWidgetReason::None) , Getter(FGetter::CreateStatic(InFuncPtr, Forward<PayloadTypes>(InputPayload)...))
91 Пустое тело функции.
```

<a id="sym-1572080"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 95 · function

```
FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute(LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 95–99

```
96 Инициализирует — : Reason(EInvalidateWidgetReason::None) , Getter(FGetter::CreateLambda(InCallable, Forward<PayloadTypes>(InputPayload)...))
98 Пустое тело функции.
```

<a id="sym-1572081"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 101 · function

```
FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::FInvalidateWidgetReasonAttribute(FGetter InGetter)
```

AST · строки 101–105

```
102 Инициализирует — : Reason(EInvalidateWidgetReason::None) , Getter(MoveTemp(InGetter))
104 Пустое тело функции.
```

<a id="sym-1572082"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::IsBound

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 107 · function

```
bool FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::IsBound() const
```

Возвращает результат Getter.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Getter.IsBound()
```

<a id="sym-1572083"></a>

## FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::Get

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 112 · function

```
EInvalidateWidgetReason FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute::Get(const SWidget & Widget) const
```

AST · строки 112–115

```
114 Возвращает IsBound() ? Getter.Execute(Widget) : Reason
```

<a id="sym-1572084"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 138 · prototype

```
FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute(const TInvalidateWidgetReasonNestedAttribute &)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572085"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 139 · prototype

```
FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute(TInvalidateWidgetReasonNestedAttribute &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572086"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 140 · prototype

```
TInvalidateWidgetReasonNestedAttribute & FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::operator =(const TInvalidateWidgetReasonNestedAttribute &)
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1572087"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 141 · prototype

```
TInvalidateWidgetReasonNestedAttribute & FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::operator =(TInvalidateWidgetReasonNestedAttribute &&)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1572088"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 146 · function

```
FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute(PointerToAttributeOwnerType InPointerToAttributeOwner,EInvalidateWidgetReason InReason)
```

AST · строки 146–149

```
147 Инициализирует — : FInvalidateWidgetReasonAttribute(InReason)
148 Пустое тело функции.
```

<a id="sym-1572089"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 152 · function

```
FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute(PointerToAttributeOwnerType InPointerToAttributeOwner,TIdentity_T<typename FNestedGetter::template TFuncPtr<PayloadTypes...>> InFuncPtr,PayloadTypes &&...InputPayload)
```

AST · строки 152–160

```
153 Инициализирует — : FInvalidateWidgetReasonAttribute( FGetter::CreateStatic( InvalidateWidgetReasonConverter, FNestedGetter::CreateStatic(InFuncPtr, Forward<PayloadTypes>(InputPayload)...), InPointerToAttributeOwner ))
159 Пустое тело функции.
```

<a id="sym-1572090"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 163 · function

```
FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute(PointerToAttributeOwnerType InPointerToAttributeOwner,TIdentity_T<typename FNestedGetterTyped::template TFuncPtr<PayloadTypes...>> InFuncPtr,PayloadTypes &&...InputPayload)
```

AST · строки 163–171

```
164 Инициализирует — : FInvalidateWidgetReasonAttribute( FGetter::CreateStatic( InvalidateWidgetReasonConverter, FNestedGetterTyped::CreateStatic(InFuncPtr, Forward<PayloadTypes>(InputPayload)...), InPointerToAttributeOwner ))
170 Пустое тело функции.
```

<a id="sym-1572091"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 174 · function

```
FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::TInvalidateWidgetReasonNestedAttribute(PointerToAttributeOwnerType InPointerToAttributeOwner,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 174–179

```
175 Инициализирует — : FInvalidateWidgetReasonAttribute( CreateNestedGetterLambda(InPointerToAttributeOwner, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...) )
178 Пустое тело функции.
```

<a id="sym-1572092"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::CreateNestedGetterLambda

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 183 · function

```
FGetter FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::CreateNestedGetterLambda(PointerToAttributeOwnerType InPointerToAttributeOwner,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 183–205

```
185 Операция — using LambdaOperatorType = decltype(&LambdaType::operator());
186 Операция — static_assert(std::is_same_v<TFunctionParameterType_T<TRemoveMemberPtr_T<LambdaOperatorType>, 1>, const AttributeOwnerType&>, "The second argument of the lambda needs to be 'const AttributeOwnerType&'");
188 Если (std::is_same_v<TFunctionParameterType_T<TRemoveMemberPtr_T<LambdaOperatorType>, 0>, const SWidget&>)
190   Возвращает FGetter::CreateStatic( InvalidateWidgetReasonConverter, FNestedGetter::CreateLambda(Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...), InPointerToAttributeOwner )
196 Иначе
198   Операция — static_assert(std::is_same_v<TFunctionParameterType_T<TRemoveMemberPtr_T<LambdaOperatorType>, 0>, const WidgetType&>, "The first argument of the lambda needs to be either 'const SWidget&' or 'const WidgetType&'");
199   Возвращает FGetter::CreateStatic( InvalidateWidgetReasonTypedConverter, FNestedGetterTyped::CreateLambda(Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...), InPointerToAttributeOwner )
```

<a id="sym-1572093"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::InvalidateWidgetReasonConverter

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 207 · function

```
EInvalidateWidgetReason FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::InvalidateWidgetReasonConverter(const SWidget & Widget,FNestedGetter Getter,PointerToAttributeOwnerType InPointerToAttributeOwner)
```

AST · строки 207–210

```
209 Возвращает Getter.Execute(Widget, static_cast<const WidgetType&>(Widget).*InPointerToAttributeOwner)
```

<a id="sym-1572094"></a>

## FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::InvalidateWidgetReasonTypedConverter

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 211 · function

```
EInvalidateWidgetReason FSlateAttributeDescriptor::TInvalidateWidgetReasonNestedAttribute::InvalidateWidgetReasonTypedConverter(const SWidget & Widget,FNestedGetterTyped Getter,PointerToAttributeOwnerType InPointerToAttributeOwner)
```

AST · строки 211–214

```
213 Возвращает Getter.Execute(static_cast<const WidgetType&>(Widget), static_cast<const WidgetType&>(Widget).*InPointerToAttributeOwner)
```

<a id="sym-1572095"></a>

## FSlateAttributeDescriptor::DefaultSortOrder

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 255 · function

```
uint32 FSlateAttributeDescriptor::DefaultSortOrder(OffsetType Offset)
```

AST · строки 255–255

```
255 Возвращает Offset * 100
```

<a id="sym-1572096"></a>

## FSlateAttributeDescriptor::FContainer::FContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 264 · prototype

```
FSlateAttributeDescriptor::FContainer::FContainer()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572097"></a>

## FSlateAttributeDescriptor::FContainer::FContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 265 · function

```
FSlateAttributeDescriptor::FContainer::FContainer(FName InName,OffsetType InOffset)
```

AST · строки 265–268

```
266 Инициализирует — : Name(InName) , Offset(InOffset)
268 Пустое тело функции.
```

<a id="sym-1572098"></a>

## FSlateAttributeDescriptor::FContainer::IsValid

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 270 · function

```
bool FSlateAttributeDescriptor::FContainer::IsValid() const
```

AST · строки 270–273

```
272 Возвращает !Name.IsNone()
```

<a id="sym-1572099"></a>

## FSlateAttributeDescriptor::FContainer::GetName

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 275 · function

```
FName FSlateAttributeDescriptor::FContainer::GetName() const
```

AST · строки 275–278

```
277 Возвращает Name
```

<a id="sym-1572100"></a>

## FSlateAttributeDescriptor::FContainer::GetSortOrder

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 280 · function

```
uint32 FSlateAttributeDescriptor::FContainer::GetSortOrder() const
```

AST · строки 280–283

```
282 Возвращает SortOrder
```

<a id="sym-1572101"></a>

## FSlateAttributeDescriptor::FAttribute::FAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 300 · prototype

```
FSlateAttributeDescriptor::FAttribute::FAttribute(FName Name,OffsetType Offset,FInvalidateWidgetReasonAttribute Reason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567971)

<a id="sym-1572102"></a>

## FSlateAttributeDescriptor::FAttribute::FAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 301 · prototype

```
FSlateAttributeDescriptor::FAttribute::FAttribute(FName ContainerName,FName Name,OffsetType Offset,FInvalidateWidgetReasonAttribute Reason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567972)

<a id="sym-1572103"></a>

## FSlateAttributeDescriptor::FAttribute::GetName

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 303 · function

```
FName FSlateAttributeDescriptor::FAttribute::GetName() const
```

AST · строки 303–306

```
305 Возвращает Name
```

<a id="sym-1572104"></a>

## FSlateAttributeDescriptor::FAttribute::GetSortOrder

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 308 · function

```
uint32 FSlateAttributeDescriptor::FAttribute::GetSortOrder() const
```

AST · строки 308–311

```
310 Возвращает SortOrder
```

<a id="sym-1572105"></a>

## FSlateAttributeDescriptor::FAttribute::GetInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 313 · function

```
EInvalidateWidgetReason FSlateAttributeDescriptor::FAttribute::GetInvalidationReason(const SWidget & Widget) const
```

Возвращает результат InvalidationReason.Get с аргументами Widget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает InvalidationReason.Get(Widget)
```

<a id="sym-1572106"></a>

## FSlateAttributeDescriptor::FAttribute::GetAttributeType

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 318 · function

```
SlateAttributePrivate::ESlateAttributeType FSlateAttributeDescriptor::FAttribute::GetAttributeType() const
```

AST · строки 318–321

```
320 Возвращает AttributeType
```

<a id="sym-1572107"></a>

## FSlateAttributeDescriptor::FAttribute::DoesAffectVisibility

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 323 · function

```
bool FSlateAttributeDescriptor::FAttribute::DoesAffectVisibility() const
```

AST · строки 323–326

```
325 Возвращает bAffectVisibility
```

<a id="sym-1572108"></a>

## FSlateAttributeDescriptor::FAttribute::ExecuteOnValueChangedIfBound

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 328 · function

```
void FSlateAttributeDescriptor::FAttribute::ExecuteOnValueChangedIfBound(SWidget & Widget) const
```

Передаёт управление OnValueChanged.ExecuteIfBound с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает OnValueChanged.ExecuteIfBound(Widget)
```

<a id="sym-1572109"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 351 · prototype

```
FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer(FSlateAttributeDescriptor & InDescriptor,FName ContainerName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567980)

<a id="sym-1572110"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 352 · prototype

```
FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer(FSlateAttributeDescriptor & InDescriptor,const FSlateAttributeDescriptor & ParentDescriptor,FName ContainerName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567981)

<a id="sym-1572111"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 355 · prototype

```
FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer()
```

Явное объявление · строки 355–355

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572112"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 356 · prototype

```
FSlateAttributeDescriptor::FContainerInitializer::FContainerInitializer(const FContainerInitializer &)
```

Явное объявление · строки 356–356

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572113"></a>

## FSlateAttributeDescriptor::FContainerInitializer::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 357 · prototype

```
FContainerInitializer & FSlateAttributeDescriptor::FContainerInitializer::operator =(const FContainerInitializer &)
```

Явное объявление · строки 357–357

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1572114"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry::FAttributeEntry

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 361 · prototype

```
FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry::FAttributeEntry(FSlateAttributeDescriptor & Descriptor,FName ContainerName,int32 AttributeIndex)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567973)

<a id="sym-1572115"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry::UpdatePrerequisite

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 368 · prototype

```
FAttributeEntry & FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry::UpdatePrerequisite(FName Prerequisite)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567974)

Комментарий исходника

```
Update the attribute after the prerequisite.
The order is guaranteed but other attributes may be updated in between.
No order is guaranteed if the prerequisite or this property is updated manually.
```

<a id="sym-1572116"></a>

## FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry::OnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 377 · prototype

```
FAttributeEntry & FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry::OnValueChanged(FAttributeValueChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567975)

Комментарий исходника

```
Notified when the attribute value changed.
It's preferable that you delay any action to the Tick or Paint function.
You are not allowed to make changes that would affect the SWidget ChildOrder or its Visibility.
It will not be called when the SWidget is in its construction phase.
@see SWidget::IsConstructed
```

<a id="sym-1572117"></a>

## FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 385 · prototype

```
FAttributeEntry FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute(FName AttributeName,OffsetType Offset,const FInvalidateWidgetReasonAttribute & ReasonGetter)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567983)

<a id="sym-1572118"></a>

## FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 386 · prototype

```
FAttributeEntry FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute(FName AttributeName,SIZE_T Offset,const FInvalidateWidgetReasonAttribute & ReasonGetter)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567984)

<a id="sym-1572119"></a>

## FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 387 · prototype

```
FAttributeEntry FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute(FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute && ReasonGetter)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567985)

<a id="sym-1572120"></a>

## FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 388 · prototype

```
FAttributeEntry FSlateAttributeDescriptor::FContainerInitializer::AddContainedAttribute(FName AttributeName,SIZE_T Offset,FInvalidateWidgetReasonAttribute && ReasonGetter)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567986)

<a id="sym-1572121"></a>

## FSlateAttributeDescriptor::FContainerInitializer::OverrideInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 392 · prototype

```
void FSlateAttributeDescriptor::FContainerInitializer::OverrideInvalidationReason(FName AttributeName,const FInvalidateWidgetReasonAttribute & Reason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567987)

Комментарий исходника

```
Change the InvalidationReason of an attribute defined in a base class.
```

<a id="sym-1572122"></a>

## FSlateAttributeDescriptor::FContainerInitializer::OverrideInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 394 · prototype

```
void FSlateAttributeDescriptor::FContainerInitializer::OverrideInvalidationReason(FName AttributeName,FInvalidateWidgetReasonAttribute && Reason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567988)

Комментарий исходника

```
Change the InvalidationReason of an attribute defined in a base class.
```

<a id="sym-1572123"></a>

## FSlateAttributeDescriptor::FContainerInitializer::OverrideOnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 397 · prototype

```
void FSlateAttributeDescriptor::FContainerInitializer::OverrideOnValueChanged(FName AttributeName,ECallbackOverrideType OverrideType,FAttributeValueChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567989)

Комментарий исходника

```
Change the FAttributeValueChangedDelegate of an attribute defined in a base class.
```

<a id="sym-1572124"></a>

## FSlateAttributeDescriptor::FInitializer::FInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 409 · prototype

```
FSlateAttributeDescriptor::FInitializer::FInitializer(FSlateAttributeDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567990)

<a id="sym-1572125"></a>

## FSlateAttributeDescriptor::FInitializer::FInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 410 · prototype

```
FSlateAttributeDescriptor::FInitializer::FInitializer(FSlateAttributeDescriptor & InDescriptor,const FSlateAttributeDescriptor & ParentDescriptor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567991)

<a id="sym-1572126"></a>

## FSlateAttributeDescriptor::FInitializer::FInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 411 · prototype

```
FSlateAttributeDescriptor::FInitializer::FInitializer(const FInitializer &)
```

Явное объявление · строки 411–411

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572127"></a>

## FSlateAttributeDescriptor::FInitializer::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 412 · prototype

```
FInitializer & FSlateAttributeDescriptor::FInitializer::operator =(const FInitializer &)
```

Явное объявление · строки 412–412

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1572128"></a>

## FSlateAttributeDescriptor::FInitializer::~FInitializer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 415 · prototype

```
FSlateAttributeDescriptor::FInitializer::~FInitializer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567992)

<a id="sym-1572129"></a>

## FSlateAttributeDescriptor::FInitializer::FAttributeEntry::FAttributeEntry

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 419 · prototype

```
FSlateAttributeDescriptor::FInitializer::FAttributeEntry::FAttributeEntry(FSlateAttributeDescriptor & Descriptor,int32 InAttributeIndex)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567976)

<a id="sym-1572130"></a>

## FSlateAttributeDescriptor::FInitializer::FAttributeEntry::UpdatePrerequisite

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 426 · prototype

```
FAttributeEntry & FSlateAttributeDescriptor::FInitializer::FAttributeEntry::UpdatePrerequisite(FName Prerequisite)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567977)

Комментарий исходника

```
Update the attribute after the prerequisite.
The order is guaranteed but other attributes may be updated in between.
No order is guaranteed if the prerequisite or this property is updated manually.
```

<a id="sym-1572131"></a>

## FSlateAttributeDescriptor::FInitializer::FAttributeEntry::AffectVisibility

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 433 · prototype

```
FAttributeEntry & FSlateAttributeDescriptor::FInitializer::FAttributeEntry::AffectVisibility()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567978)

Комментарий исходника

```
The attribute affect the visibility of the widget.
We only update the attributes that can change the visibility of the widget when the widget is collapsed.
Attributes that affect visibility must have the Visibility attribute as a Prerequisite or the Visibility attribute must have it as a Prerequisite.
```

<a id="sym-1572132"></a>

## FSlateAttributeDescriptor::FInitializer::FAttributeEntry::OnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 442 · prototype

```
FAttributeEntry & FSlateAttributeDescriptor::FInitializer::FAttributeEntry::OnValueChanged(FAttributeValueChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567979)

Комментарий исходника

```
Notified when the attribute value changed.
It's preferable that you delay any action to the Tick or Paint function.
You are not allowed to make changes that would affect the SWidget ChildOrder or its Visibility.
It will not be called when the SWidget is in its construction phase.
@see SWidget::IsConstructed
```

<a id="sym-1572133"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::TNestedAttributeEntry

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 460 · function

```
FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::TNestedAttributeEntry(FAttributeEntry && InEntry,PointerToAttributeOwnerType InPointerToAttributeOwner)
```

AST · строки 460–464

```
461 Инициализирует — : Entry(MoveTemp(InEntry)) , PointerToAttributeOwner(InPointerToAttributeOwner)
463 Пустое тело функции.
```

<a id="sym-1572134"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::UpdatePrerequisite

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 471 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::UpdatePrerequisite(FName Prerequisite)
```

Границы Ctags · строки 471–475

```
473 Вызывает Entry.UpdatePrerequisite(Prerequisite)
474 Возвращает *this
```

<a id="sym-1572135"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::AffectVisibility

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 482 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::AffectVisibility()
```

Границы Ctags · строки 482–486

```
484 Вызывает Entry.AffectVisibility()
485 Возвращает *this
```

<a id="sym-1572136"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 495 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged(TNestedAttributeValueChangedDelegate<PointerToAttributeOwnerType> Callback)
```

Границы Ctags · строки 495–502

```
497 Если (Callback.IsBound())
499   Вызывает Entry.OnValueChanged(FAttributeValueChangedDelegate::CreateStatic(OnValueChangedConverter, MoveTemp(Callback), PointerToAttributeOwner))
501 Возвращает *this
```

<a id="sym-1572137"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 503 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged(TNestedAttributeValueChangedDelegateTyped<PointerToAttributeOwnerType> Callback)
```

Границы Ctags · строки 503–510

```
505 Если (Callback.IsBound())
507   Вызывает Entry.OnValueChanged(FAttributeValueChangedDelegate::CreateStatic(OnValueChangedConverter, MoveTemp(Callback), PointerToAttributeOwner))
509 Возвращает *this
```

<a id="sym-1572138"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged_Static

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 513 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged_Static(TIdentity_T<typename TNestedAttributeValueChangedDelegate<PointerToAttributeOwnerType>::template TFuncPtr<VarTypes...>> InFunc,VarTypes...Vars)
```

Границы Ctags · строки 513–516

```
515 Возвращает OnValueChanged(TNestedAttributeValueChangedDelegate<PointerToAttributeOwnerType>::CreateStatic(InFunc, Vars...))
```

<a id="sym-1572139"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged_Static

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 518 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged_Static(TIdentity_T<typename TNestedAttributeValueChangedDelegateTyped<PointerToAttributeOwnerType>::template TFuncPtr<VarTypes...>> InFunc,VarTypes...Vars)
```

Границы Ctags · строки 518–521

```
520 Возвращает OnValueChanged(TNestedAttributeValueChangedDelegateTyped<PointerToAttributeOwnerType>::CreateStatic(InFunc, Vars...))
```

<a id="sym-1572140"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged_Lambda

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 523 · function

```
TNestedAttributeEntry & FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChanged_Lambda(LambdaType && InFunctor)
```

Границы Ctags · строки 523–537

```
525 Операция — using LambdaOperatorType = decltype(&LambdaType::operator());
526 Операция — static_assert(std::is_same_v<TFunctionParameterType_T<TRemoveMemberPtr_T<LambdaOperatorType>, 1>, AttributeOwnerType&>, "The second argument of the lambda needs to be 'AttributeOwnerType&'");
528 Если (std::is_same_v<TFunctionParameterType_T<TRemoveMemberPtr_T<LambdaOperatorType>, 0>, SWidget&>)
530   Возвращает OnValueChanged(TNestedAttributeValueChangedDelegate<PointerToAttributeOwnerType>::CreateLambda(MoveTemp(InFunctor)))
532 Иначе
534   Операция — static_assert(std::is_same_v<TFunctionParameterType_T<TRemoveMemberPtr_T<LambdaOperatorType>, 0>, WidgetType&>, "The first argument of the lambda needs to be either 'SWidget&' or 'WidgetType&'");
535   Возвращает OnValueChanged(TNestedAttributeValueChangedDelegateTyped<PointerToAttributeOwnerType>::CreateLambda(MoveTemp(InFunctor)))
```

<a id="sym-1572141"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChangedConverter

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 540 · function

```
void FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChangedConverter(SWidget & Widget,TNestedAttributeValueChangedDelegate<PointerToAttributeOwnerType> InCallback,PointerToAttributeOwnerType InPointerToAttributeOwner)
```

AST · строки 540–543

```
542 Вызывает InCallback.ExecuteIfBound(Widget, static_cast<WidgetType&>(Widget).*InPointerToAttributeOwner)
```

<a id="sym-1572142"></a>

## FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChangedConverter

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 544 · function

```
void FSlateAttributeDescriptor::FInitializer::TNestedAttributeEntry::OnValueChangedConverter(SWidget & Widget,TNestedAttributeValueChangedDelegateTyped<PointerToAttributeOwnerType> InCallback,PointerToAttributeOwnerType InPointerToAttributeOwner)
```

AST · строки 544–547

```
546 Вызывает InCallback.ExecuteIfBound(static_cast<WidgetType&>(Widget), static_cast<WidgetType&>(Widget).*InPointerToAttributeOwner)
```

<a id="sym-1572143"></a>

## FSlateAttributeDescriptor::FInitializer::AddMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 554 · prototype

```
FAttributeEntry FSlateAttributeDescriptor::FInitializer::AddMemberAttribute(FName AttributeName,OffsetType Offset,const FInvalidateWidgetReasonAttribute & ReasonGetter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568001)

<a id="sym-1572144"></a>

## FSlateAttributeDescriptor::FInitializer::AddMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 555 · prototype

```
FAttributeEntry FSlateAttributeDescriptor::FInitializer::AddMemberAttribute(FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute && ReasonGetter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568002)

<a id="sym-1572145"></a>

## FSlateAttributeDescriptor::FInitializer::AddNestedMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 558 · function

```
TNestedAttributeEntry<PointerToAttributeOwnerType> FSlateAttributeDescriptor::FInitializer::AddNestedMemberAttribute(PointerToAttributeOwnerType InPointerToAttributeOwner,FName AttributeName,OffsetType Offset,const FInvalidateWidgetReasonAttribute & ReasonGetter)
```

AST · строки 558–561

```
560 Возвращает TNestedAttributeEntry<PointerToAttributeOwnerType>(AddMemberAttribute(AttributeName, Offset, ReasonGetter), InPointerToAttributeOwner)
```

<a id="sym-1572146"></a>

## FSlateAttributeDescriptor::FInitializer::AddNestedMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 563 · function

```
TNestedAttributeEntry<PointerToAttributeOwnerType> FSlateAttributeDescriptor::FInitializer::AddNestedMemberAttribute(PointerToAttributeOwnerType InPointerToAttributeOwner,FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute && ReasonGetter)
```

AST · строки 563–566

```
565 Возвращает TNestedAttributeEntry<PointerToAttributeOwnerType>(AddMemberAttribute(AttributeName, Offset, MoveTemp(ReasonGetter)), InPointerToAttributeOwner)
```

<a id="sym-1572147"></a>

## FSlateAttributeDescriptor::FInitializer::AddContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 568 · prototype

```
FContainerInitializer FSlateAttributeDescriptor::FInitializer::AddContainer(FName ContainerName,OffsetType Offset)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568003)

<a id="sym-1572148"></a>

## FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 572 · prototype

```
void FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason(FName AttributeName,const FInvalidateWidgetReasonAttribute & Reason)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568004)

Комментарий исходника

```
Change the InvalidationReason of an attribute defined in a base class.
```

<a id="sym-1572149"></a>

## FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 574 · prototype

```
void FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason(FName AttributeName,FInvalidateWidgetReasonAttribute && Reason)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568005)

Комментарий исходника

```
Change the InvalidationReason of an attribute defined in a base class.
```

<a id="sym-1572150"></a>

## FSlateAttributeDescriptor::FInitializer::OverrideOnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 577 · prototype

```
void FSlateAttributeDescriptor::FInitializer::OverrideOnValueChanged(FName AttributeName,ECallbackOverrideType OverrideType,FAttributeValueChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568006)

Комментарий исходника

```
Change the FAttributeValueChangedDelegate of an attribute defined in a base class.
```

<a id="sym-1572151"></a>

## FSlateAttributeDescriptor::FInitializer::SetAffectVisibility

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 580 · prototype

```
void FSlateAttributeDescriptor::FInitializer::SetAffectVisibility(FName AttributeName,bool bAffectVisibility)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568007)

Комментарий исходника

```
Change the update type of an attribute defined in a base class.
```

<a id="sym-1572152"></a>

## FSlateAttributeDescriptor::GetAttributeNum

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 587 · function

```
int32 FSlateAttributeDescriptor::GetAttributeNum() const
```

Возвращает результат Attributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает Attributes.Num()
```

<a id="sym-1572153"></a>

## FSlateAttributeDescriptor::GetAttributeAtIndex

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 593 · prototype

```
const FAttribute & FSlateAttributeDescriptor::GetAttributeAtIndex(int32 Index) const
```

Комментарий исходника

```
@returns the Attribute at the index previously found with IndexOfMemberAttribute
```

<a id="sym-1572154"></a>

## FSlateAttributeDescriptor::FindContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 596 · prototype

```
const FContainer * FSlateAttributeDescriptor::FindContainer(FName ContainerName) const
```

Комментарий исходника

```
@returns the Container with the corresponding name.
```

<a id="sym-1572155"></a>

## FSlateAttributeDescriptor::FindAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 599 · prototype

```
const FAttribute * FSlateAttributeDescriptor::FindAttribute(FName AttributeName) const
```

Комментарий исходника

```
@returns the Attribute with the corresponding name.
```

<a id="sym-1572156"></a>

## FSlateAttributeDescriptor::FindMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 602 · prototype

```
const FAttribute * FSlateAttributeDescriptor::FindMemberAttribute(OffsetType AttributeOffset) const
```

Комментарий исходника

```
@returns the Attribute of a SlateAttribute that have the corresponding memory offset.
```

<a id="sym-1572157"></a>

## FSlateAttributeDescriptor::FindContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 605 · prototype

```
const FAttribute * FSlateAttributeDescriptor::FindContainedAttribute(FName ContainerName,OffsetType AttributeOffset) const
```

Комментарий исходника

```
@returns the Attribute of a SlateAttribute that have the corresponding memory offset.
```

<a id="sym-1572158"></a>

## FSlateAttributeDescriptor::IndexOfContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 608 · prototype

```
int32 FSlateAttributeDescriptor::IndexOfContainer(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568019)

Комментарий исходника

```
@returns the index of the Container with the corresponding name.
```

<a id="sym-1572159"></a>

## FSlateAttributeDescriptor::IndexOfAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 611 · prototype

```
int32 FSlateAttributeDescriptor::IndexOfAttribute(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568021)

Комментарий исходника

```
@returns the index of a SlateAttribute that have the corresponding memory offset.
```

<a id="sym-1572160"></a>

## FSlateAttributeDescriptor::IndexOfMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 614 · prototype

```
int32 FSlateAttributeDescriptor::IndexOfMemberAttribute(OffsetType AttributeOffset) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568023)

Комментарий исходника

```
@returns the index of a SlateAttribute that have the corresponding memory offset.
```

<a id="sym-1572161"></a>

## FSlateAttributeDescriptor::IndexOfContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 617 · prototype

```
int32 FSlateAttributeDescriptor::IndexOfContainedAttribute(FName ContainerName,OffsetType AttributeOffset) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568025)

Комментарий исходника

```
@returns the index of a SlateAttribute that have the corresponding memory offset.
```

<a id="sym-1572162"></a>

## FSlateAttributeDescriptor::FindAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 620 · prototype

```
FAttribute * FSlateAttributeDescriptor::FindAttribute(FName AttributeName)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568013)

<a id="sym-1572163"></a>

## FSlateAttributeDescriptor::AddContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 622 · prototype

```
FContainerInitializer FSlateAttributeDescriptor::AddContainer(FName AttributeName,OffsetType Offset)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568027)

<a id="sym-1572164"></a>

## FSlateAttributeDescriptor::AddMemberAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 623 · prototype

```
FInitializer::FAttributeEntry FSlateAttributeDescriptor::AddMemberAttribute(FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute ReasonGetter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568028)

<a id="sym-1572165"></a>

## FSlateAttributeDescriptor::AddContainedAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 624 · prototype

```
FContainerInitializer::FAttributeEntry FSlateAttributeDescriptor::AddContainedAttribute(FName ContainerName,FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute ReasonGetter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568029)

<a id="sym-1572166"></a>

## FSlateAttributeDescriptor::OverrideInvalidationReason

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 625 · prototype

```
void FSlateAttributeDescriptor::OverrideInvalidationReason(FName ContainerName,FName AttributeName,FInvalidateWidgetReasonAttribute ReasonGetter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568030)

<a id="sym-1572167"></a>

## FSlateAttributeDescriptor::OverrideOnValueChanged

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 626 · prototype

```
void FSlateAttributeDescriptor::OverrideOnValueChanged(FName ContainerName,FName AttributeName,ECallbackOverrideType OverrideType,FAttributeValueChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568031)

<a id="sym-1572168"></a>

## FSlateAttributeDescriptor::SetPrerequisite

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 627 · prototype

```
void FSlateAttributeDescriptor::SetPrerequisite(FName ContainerName,FAttribute & Attribute,FName Prerequisite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1572169"></a>

## FSlateAttributeDescriptor::SetAffectVisibility

Source/Runtime/SlateCore/Public/Types/SlateAttributeDescriptor.h, строка 628 · prototype

```
void FSlateAttributeDescriptor::SetAffectVisibility(FAttribute & Attribute,bool bUpdate)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568034)

<a id="sym-1572170"></a>

## FSlateAttributeMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 23 · prototype

```
FSlateAttributeMetaData::SLATE_METADATA_TYPE(FSlateAttributeMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1572171"></a>

## FSlateAttributeMetaData::FSlateAttributeMetaData

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 25 · prototype

```
FSlateAttributeMetaData::FSlateAttributeMetaData()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572172"></a>

## FSlateAttributeMetaData::FSlateAttributeMetaData

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 26 · prototype

```
FSlateAttributeMetaData::FSlateAttributeMetaData(const FSlateAttributeMetaData &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572173"></a>

## FSlateAttributeMetaData::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 27 · prototype

```
FSlateAttributeMetaData & FSlateAttributeMetaData::operator =(const FSlateAttributeMetaData &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1572174"></a>

## FSlateAttributeMetaData::FindMetaData

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 31 · prototype

```
FSlateAttributeMetaData * FSlateAttributeMetaData::FindMetaData(const SWidget & OwningWidget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568041)

Комментарий исходника

```
@return the instance associated to the SWidget (if it exists).
```

<a id="sym-1572175"></a>

## FSlateAttributeMetaData::UpdateAllAttributes

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 51 · prototype

```
void FSlateAttributeMetaData::UpdateAllAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568059)

Комментарий исходника

```
Update all the attributes.
@param InvalidationStyle if we should invalidate the widget.
```

<a id="sym-1572176"></a>

## FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 56 · prototype

```
void FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568060)

Комментарий исходника

```
Update attributes that are responsible to change visibility of the widget.
@param InvalidationStyle if we should invalidate the widget.
```

<a id="sym-1572177"></a>

## FSlateAttributeMetaData::UpdateExceptVisibilityAttributes

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 61 · prototype

```
void FSlateAttributeMetaData::UpdateExceptVisibilityAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568061)

Комментарий исходника

```
Update attributes that are NOT responsible to change visibility of the widget.
@param InvalidationStyle if we should invalidate the widget.
```

<a id="sym-1572178"></a>

## FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 66 · prototype

```
void FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle,bool bRecursive)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568062)

Комментарий исходника

```
Execute UpdateOnlyVisibilityAttributes on every children of the widget.
@param InvalidationStyle if we should invalidate the widget.
```

<a id="sym-1572179"></a>

## FSlateAttributeMetaData::ApplyDelayedInvalidation

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 70 · prototype

```
void FSlateAttributeMetaData::ApplyDelayedInvalidation(SWidget & OwningWidget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568064)

Комментарий исходника

```
Apply any delayed invalidation previously delayed with EInvalidationPermission::DelayInvalidation.
```

<a id="sym-1572180"></a>

## FSlateAttributeMetaData::IsBound

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 73 · function

```
bool FSlateAttributeMetaData::IsBound(const FSlateAttributeBase & Attribute) const
```

AST · строки 73–76

```
75 Возвращает IndexOfAttribute(Attribute) != INDEX_NONE
```

<a id="sym-1572181"></a>

## FSlateAttributeMetaData::GetRegisteredAttributeCount

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 78 · function

```
int32 FSlateAttributeMetaData::GetRegisteredAttributeCount() const
```

Возвращает результат Attributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Attributes.Num()
```

<a id="sym-1572182"></a>

## FSlateAttributeMetaData::GetRegisteredAffectVisibilityAttributeCount

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 83 · function

```
int32 FSlateAttributeMetaData::GetRegisteredAffectVisibilityAttributeCount() const
```

AST · строки 83–86

```
85 Возвращает AffectVisibilityCounter
```

<a id="sym-1572183"></a>

## FSlateAttributeMetaData::GetAttributeNames

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 89 · prototype

```
TArray<FName> FSlateAttributeMetaData::GetAttributeNames(const SWidget & OwningWidget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568054)

Комментарий исходника

```
Get the name of all the attributes, if available.
```

<a id="sym-1572184"></a>

## FSlateAttributeMetaData::RegisterAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 102 · prototype

```
void FSlateAttributeMetaData::RegisterAttribute(SWidget & OwningWidget,FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,TUniquePtr<ISlateAttributeGetter> && Wrapper)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568042)

<a id="sym-1572185"></a>

## FSlateAttributeMetaData::RegisterAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 103 · prototype

```
void FSlateAttributeMetaData::RegisterAttribute(ISlateAttributeContainer & OwningContainer,FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,TUniquePtr<ISlateAttributeGetter> && Wrapper)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568044)

<a id="sym-1572186"></a>

## FSlateAttributeMetaData::UnregisterAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 104 · prototype

```
bool FSlateAttributeMetaData::UnregisterAttribute(SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568050)

<a id="sym-1572187"></a>

## FSlateAttributeMetaData::UnregisterAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 105 · prototype

```
bool FSlateAttributeMetaData::UnregisterAttribute(ISlateAttributeContainer & OwningContainer,const FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568052)

<a id="sym-1572188"></a>

## FSlateAttributeMetaData::InvalidateWidget

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 106 · prototype

```
void FSlateAttributeMetaData::InvalidateWidget(SWidget & OwningWidget,const FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,EInvalidateWidgetReason Reason)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568057)

<a id="sym-1572189"></a>

## FSlateAttributeMetaData::InvalidateWidget

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 107 · prototype

```
void FSlateAttributeMetaData::InvalidateWidget(ISlateAttributeContainer & OwningContainer,const FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,EInvalidateWidgetReason Reason)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568058)

<a id="sym-1572190"></a>

## FSlateAttributeMetaData::UpdateAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 108 · prototype

```
void FSlateAttributeMetaData::UpdateAttribute(SWidget & OwningWidget,FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568066)

<a id="sym-1572191"></a>

## FSlateAttributeMetaData::IsAttributeBound

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 109 · prototype

```
bool FSlateAttributeMetaData::IsAttributeBound(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568067)

<a id="sym-1572192"></a>

## FSlateAttributeMetaData::GetAttributeGetter

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 110 · prototype

```
SlateAttributePrivate::ISlateAttributeGetter * FSlateAttributeMetaData::GetAttributeGetter(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568068)

<a id="sym-1572193"></a>

## FSlateAttributeMetaData::GetAttributeGetterHandle

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 111 · prototype

```
FDelegateHandle FSlateAttributeMetaData::GetAttributeGetterHandle(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568069)

<a id="sym-1572194"></a>

## FSlateAttributeMetaData::MoveAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 112 · prototype

```
void FSlateAttributeMetaData::MoveAttribute(const SWidget & OwningWidget,FSlateAttributeBase & NewAttribute,ESlateAttributeType AttributeType,const FSlateAttributeBase * PreviousAttribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568070)

<a id="sym-1572195"></a>

## FSlateAttributeMetaData::RemoveContainerWidget

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 115 · prototype

```
void FSlateAttributeMetaData::RemoveContainerWidget(SWidget & Widget,ISlateAttributeContainer & Container)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568072)

Комментарий исходника

```
~ For Container
```

<a id="sym-1572196"></a>

## FSlateAttributeMetaData::UpdateContainerSortOrder

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 116 · prototype

```
void FSlateAttributeMetaData::UpdateContainerSortOrder(SWidget & Widget,ISlateAttributeContainer & Container)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568074)

<a id="sym-1572197"></a>

## FSlateAttributeMetaData::RegisterMemberAttributeImpl

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 120 · prototype

```
void FSlateAttributeMetaData::RegisterMemberAttributeImpl(SWidget & OwningWidget,FSlateAttributeBase & Attribute,TUniquePtr<ISlateAttributeGetter> && Getter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568045)

<a id="sym-1572198"></a>

## FSlateAttributeMetaData::RegisterManagedAttributeImpl

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 121 · prototype

```
void FSlateAttributeMetaData::RegisterManagedAttributeImpl(SWidget & OwningWidget,FSlateAttributeBase & Attribute,TUniquePtr<ISlateAttributeGetter> && Getter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568048)

<a id="sym-1572199"></a>

## FSlateAttributeMetaData::RegisterContainAttributeImpl

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 122 · prototype

```
void FSlateAttributeMetaData::RegisterContainAttributeImpl(ISlateAttributeContainer & OwningContainer,SWidget & OwningWidget,FSlateAttributeBase & Attribute,TUniquePtr<ISlateAttributeGetter> && Getter)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568049)

<a id="sym-1572200"></a>

## FSlateAttributeMetaData::UnregisterAttributeImpl

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 123 · prototype

```
bool FSlateAttributeMetaData::UnregisterAttributeImpl(const FSlateAttributeBase & Attribute)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568053)

<a id="sym-1572201"></a>

## FSlateAttributeMetaData::RemoveMetaDataIfNeeded

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 124 · prototype

```
void FSlateAttributeMetaData::RemoveMetaDataIfNeeded(SWidget & OwningWidget,bool bRemoved) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568051)

<a id="sym-1572202"></a>

## FSlateAttributeMetaData::InvalidateWidgetAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 125 · prototype

```
bool FSlateAttributeMetaData::InvalidateWidgetAttribute(SWidget & OwningWidget,const FSlateAttributeBase & Attribute,EInvalidateWidgetReason Reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1572203"></a>

## FSlateAttributeMetaData::UpdateAttributesImpl

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 126 · prototype

```
void FSlateAttributeMetaData::UpdateAttributesImpl(SWidget & OwningWidget,EInvalidationPermission InvaldiationStyle,int32 StartIndex,int32 IndexNum)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568065)

<a id="sym-1572204"></a>

## FSlateAttributeMetaData::IndexOfAttribute

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 129 · function

```
int32 FSlateAttributeMetaData::IndexOfAttribute(const FSlateAttributeBase & Attribute) const
```

AST · строки 129–133

```
131 Объявляет — const FSlateAttributeBase* AttributePtr = &Attribute;
132 Возвращает Attributes.IndexOfByPredicate([AttributePtr](const FGetterItem& Item) { return Item.Attribute == AttributePtr; })
```

<a id="sym-1572205"></a>

## FSlateAttributeMetaData::IndexOfAttribute::__anon05d6337f0102

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 132 · function

```
FSlateAttributeMetaData::IndexOfAttribute::__anon05d6337f0102(const FGetterItem& Item)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [AttributePtr]
132 Возвращает Item.Attribute == AttributePtr
```

<a id="sym-1572206"></a>

## FSlateAttributeMetaData::FGetterItem::FGetterItem

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 137 · prototype

```
FSlateAttributeMetaData::FGetterItem::FGetterItem(const FGetterItem &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572207"></a>

## FSlateAttributeMetaData::FGetterItem::FGetterItem

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 138 · prototype

```
FSlateAttributeMetaData::FGetterItem::FGetterItem(FGetterItem &&)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572208"></a>

## FSlateAttributeMetaData::FGetterItem::operator =

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 139 · prototype

```
FGetterItem & FSlateAttributeMetaData::FGetterItem::operator =(const FGetterItem &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1572209"></a>

## FSlateAttributeMetaData::FGetterItem::FGetterItem

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 140 · function

```
FSlateAttributeMetaData::FGetterItem::FGetterItem(FSlateAttributeBase * InAttribute,uint32 InSortOrder,TUniquePtr<SlateAttributePrivate::ISlateAttributeGetter> && InGetter)
```

AST · строки 140–146

```
141 Инициализирует — : Attribute(InAttribute) , Getter(MoveTemp(InGetter)) , CachedAttributeDescriptor(nullptr) , SortOrder(InSortOrder) , AttributeContainerOffset(0)
146 Пустое тело функции.
```

<a id="sym-1572210"></a>

## FSlateAttributeMetaData::FGetterItem::FGetterItem

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 147 · function

```
FSlateAttributeMetaData::FGetterItem::FGetterItem(FSlateAttributeBase * InAttribute,uint32 InSortOrder,TUniquePtr<SlateAttributePrivate::ISlateAttributeGetter> && InGetter,const FSlateAttributeDescriptor::FAttribute * InAttributeDescriptor)
```

AST · строки 147–153

```
148 Инициализирует — : Attribute(InAttribute) , Getter(MoveTemp(InGetter)) , CachedAttributeDescriptor(InAttributeDescriptor) , SortOrder(InSortOrder) , AttributeContainerOffset(0)
153 Пустое тело функции.
```

<a id="sym-1572211"></a>

## FSlateAttributeMetaData::FGetterItem::operator <

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 161 · function

```
bool FSlateAttributeMetaData::FGetterItem::operator <(const FGetterItem & Other) const
```

AST · строки 161–178

```
164 Если (AttributeContainerOffset && Other.AttributeContainerOffset)
166   Объявляет — const SlateAttributePrivate::ISlateAttributeContainer* Container = GetAttributeContainer();
167   Объявляет — const SlateAttributePrivate::ISlateAttributeContainer* OtherContainer = Other.GetAttributeContainer();
168   Если (Container == OtherContainer)
170     Возвращает SortOrder < Other.SortOrder
172   Иначе
174     Возвращает Container->GetContainerSortOrder() < OtherContainer->GetContainerSortOrder()
177 Возвращает SortOrder < Other.SortOrder
```

<a id="sym-1572212"></a>

## FSlateAttributeMetaData::FGetterItem::GetAttributeName

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 181 · prototype

```
FName FSlateAttributeMetaData::FGetterItem::GetAttributeName(const SWidget & OwningWidget) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568056)

Комментарий исходника

```
If available, return the name of the attribute.
```

<a id="sym-1572213"></a>

## FSlateAttributeMetaData::FGetterItem::GetAttributeContainer

Source/Runtime/SlateCore/Public/Types/SlateAttributeMetaData.h, строка 184 · prototype

```
const SlateAttributePrivate::ISlateAttributeContainer * FSlateAttributeMetaData::FGetterItem::GetAttributeContainer() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568040)

Комментарий исходника

```
@return a pointer to the attribute container if the SlateAttribute type is Contained.
```

<a id="sym-1572214"></a>

## UE::Slate::CastToBox2f

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 11 · function

```
FBox2f UE::Slate::CastToBox2f(const FBox2d & InValue)
```

Возвращает результат FBox2f с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FBox2f(InValue)
```

<a id="sym-1572215"></a>

## UE::Slate::FDeprecateBox2D::FDeprecateBox2D

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 21 · prototype

```
UE::Slate::FDeprecateBox2D::FDeprecateBox2D()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572216"></a>

## UE::Slate::FDeprecateBox2D::FDeprecateBox2D

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 22 · function

```
UE::Slate::FDeprecateBox2D::FDeprecateBox2D(const FBox2f & InValue)
```

AST · строки 22–25

```
23 Инициализирует — : Data(InValue)
24 Пустое тело функции.
```

<a id="sym-1572217"></a>

## UE::Slate::FDeprecateBox2D::operator FBox2d

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 28 · function

```
UE::Slate::FDeprecateBox2D::operator FBox2d() const
```

Возвращает результат FBox2d с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–31

```
30 Возвращает FBox2d(Data)
```

<a id="sym-1572218"></a>

## UE::Slate::FDeprecateBox2D::operator FBox2f

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 33 · function

```
UE::Slate::FDeprecateBox2D::operator FBox2f() const
```

Границы Ctags · строки 33–36

```
35 Возвращает Data
```

<a id="sym-1572219"></a>

## UE::Slate::FDeprecateBox2D::operator ==

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 39 · function

```
bool UE::Slate::FDeprecateBox2D::operator ==(const FBox2d & Other) const
```

AST · строки 39–42

```
41 Возвращает CastToBox2f(Other) == Data
```

<a id="sym-1572220"></a>

## UE::Slate::FDeprecateBox2D::operator ==

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 44 · function

```
bool UE::Slate::FDeprecateBox2D::operator ==(const FBox2f & Other) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Other.

AST · строки 44–47

```
46 Возвращает Data == Other
```

<a id="sym-1572221"></a>

## UE::Slate::FDeprecateBox2D::operator !=

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 49 · function

```
bool UE::Slate::FDeprecateBox2D::operator !=(const FBox2d & Other) const
```

AST · строки 49–52

```
51 Возвращает CastToBox2f(Other) != Data
```

<a id="sym-1572222"></a>

## UE::Slate::FDeprecateBox2D::operator !=

Source/Runtime/SlateCore/Public/Types/SlateBox2.h, строка 54 · function

```
bool UE::Slate::FDeprecateBox2D::operator !=(const FBox2f & Other) const
```

Результат определяет оператор != для левого операнда Data и правого операнда Other.

AST · строки 54–57

```
56 Возвращает Data != Other
```

<a id="sym-1572223"></a>

## GetGlobalScrollAmount

Source/Runtime/SlateCore/Public/Types/SlateConstants.h, строка 10 · function

```
float GetGlobalScrollAmount()
```

Возвращает результат GlobalScrollAmount.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–10

```
10 Возвращает GlobalScrollAmount.GetValueOnAnyThread()
```

<a id="sym-1572224"></a>

## GetGlobalGamepadScrollMultiplier

Source/Runtime/SlateCore/Public/Types/SlateConstants.h, строка 14 · function

```
float GetGlobalGamepadScrollMultiplier()
```

Возвращает результат GlobalGamepadScrollMultiplier.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает GlobalGamepadScrollMultiplier.GetValueOnAnyThread()
```

<a id="sym-1572225"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/SlateCore/Public/Types/SlateEnums.h, строка 117 · prototype

```
ENUM_RANGE_BY_COUNT(EUINavigation,EUINavigation::Num)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1572226"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/SlateCore/Public/Types/SlateEnums.h, строка 138 · prototype

```
ENUM_RANGE_BY_COUNT(EUINavigationAction,EUINavigationAction::Num)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1572227"></a>

## FOptionalSize::FOptionalSize

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 17 · function

```
FOptionalSize::FOptionalSize()
```

AST · строки 17–19

```
18 Инициализирует — : Size(Unspecified)
19 Пустое тело функции.
```

<a id="sym-1572228"></a>

## FOptionalSize::FOptionalSize

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 26 · function

```
FOptionalSize::FOptionalSize(const float SpecifiedSize)
```

AST · строки 26–28

```
27 Инициализирует — : Size(SpecifiedSize)
28 Пустое тело функции.
```

<a id="sym-1572229"></a>

## FOptionalSize::FOptionalSize

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 35 · function

```
FOptionalSize::FOptionalSize(const TOptional<float> & OptionalSize)
```

AST · строки 35–37

```
36 Инициализирует — : Size(OptionalSize.Get(Unspecified))
37 Пустое тело функции.
```

<a id="sym-1572230"></a>

## FOptionalSize::IsSet

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 47 · function

```
bool FOptionalSize::IsSet() const
```

Результат определяет оператор != для левого операнда Size и правого операнда Unspecified.

AST · строки 47–50

```
49 Возвращает Size != Unspecified
```

<a id="sym-1572231"></a>

## FOptionalSize::Get

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 60 · function

```
float FOptionalSize::Get() const
```

AST · строки 60–63

```
62 Возвращает Size
```

<a id="sym-1572232"></a>

## FOptionalSize::operator ==

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 66 · function

```
bool FOptionalSize::operator ==(const FOptionalSize & Other) const
```

AST · строки 66–69

```
68 Возвращает (Size == Other.Size)
```

<a id="sym-1572233"></a>

## FSizeParam::FSizeParam

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 131 · function

```
FSizeParam::FSizeParam(ESizeRule InTypeOfSize,const TAttribute<float> & InValue,const TAttribute<float> & InShrinkValue)
```

AST · строки 131–135

```
132 Инициализирует — : SizeRule(InTypeOfSize) , Value(InValue) , ShrinkValue(InShrinkValue)
135 Пустое тело функции.
```

<a id="sym-1572234"></a>

## FStretch::FStretch

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 147 · function

```
FStretch::FStretch(const TAttribute<float> & StretchAmount)
```

AST · строки 147–149

```
148 Инициализирует — : FSizeParam(SizeRule_Stretch, StretchAmount, StretchAmount)
149 Пустое тело функции.
```

<a id="sym-1572235"></a>

## FStretch::FStretch

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 151 · function

```
FStretch::FStretch()
```

AST · строки 151–153

```
152 Инициализирует — : FSizeParam(SizeRule_Stretch, 1.0f, 1.0f)
153 Пустое тело функции.
```

<a id="sym-1572236"></a>

## FStretchContent::FStretchContent

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 164 · function

```
FStretchContent::FStretchContent(const TAttribute<float> & StretchAmount)
```

AST · строки 164–166

```
165 Инициализирует — : FSizeParam(SizeRule_StretchContent, StretchAmount, StretchAmount)
166 Пустое тело функции.
```

<a id="sym-1572237"></a>

## FStretchContent::FStretchContent

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 168 · function

```
FStretchContent::FStretchContent(const TAttribute<float> & GrowStretchAmount,const TAttribute<float> & ShrinkStretchAmount)
```

AST · строки 168–170

```
169 Инициализирует — : FSizeParam(SizeRule_StretchContent, GrowStretchAmount, ShrinkStretchAmount)
170 Пустое тело функции.
```

<a id="sym-1572238"></a>

## FStretchContent::FStretchContent

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 172 · function

```
FStretchContent::FStretchContent()
```

AST · строки 172–174

```
173 Инициализирует — : FSizeParam(SizeRule_StretchContent, 1.0f, 1.0f)
174 Пустое тело функции.
```

<a id="sym-1572239"></a>

## FAuto::FAuto

Source/Runtime/SlateCore/Public/Types/SlateStructs.h, строка 185 · function

```
FAuto::FAuto()
```

AST · строки 185–187

```
186 Инициализирует — : FSizeParam(SizeRule_Auto, 0.0f, 0.0f)
187 Пустое тело функции.
```

<a id="sym-1572240"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 71 · prototype

```
const FVector2f & UE::Slate::CastToVector2f(const FVector2f & InValue)
```

[Разбор связанной реализации](symbols-1573.md#sym-1572298)

Комментарий исходника

```
CastToVector2f allows supported types to be explicitly coerced to an FVector2f or const FVector2f&
This allows generic programming patterns that must operate on FVector2f given many input types
```

<a id="sym-1572241"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 72 · prototype

```
FVector2f UE::Slate::CastToVector2f(const FVector2d & InValue)
```

[Разбор связанной реализации](symbols-1573.md#sym-1572299)

<a id="sym-1572242"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 80 · prototype

```
FVector2f UE::Slate::CastToVector2f(const FIntPoint & InValue)
```

[Разбор связанной реализации](symbols-1573.md#sym-1572291)

<a id="sym-1572243"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 81 · prototype

```
const FVector2f & UE::Slate::CastToVector2f(const FDeprecateSlateVector2D & InValue)
```

[Разбор связанной реализации](symbols-1573.md#sym-1572292)

<a id="sym-1572244"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 82 · prototype

```
const FVector2f & UE::Slate::CastToVector2f(const FDeprecateVector2DParameter & InValue)
```

[Разбор связанной реализации](symbols-1573.md#sym-1572293)

<a id="sym-1572245"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::FDeprecateSlateVectorPtrVariant

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 86 · prototype

```
UE::Slate::FDeprecateSlateVectorPtrVariant::FDeprecateSlateVectorPtrVariant(FDeprecateSlateVector2D * InInstance)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568079)

<a id="sym-1572246"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 88 · prototype

```
UE::Slate::FDeprecateSlateVectorPtrVariant::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

[Одноимённые определения макроса](macros.md#macro-1982)

<a id="sym-1572247"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::operator const FVector2f*

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 91 · prototype

```
UE::Slate::FDeprecateSlateVectorPtrVariant::operator const FVector2f*() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568081)

<a id="sym-1572248"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::operator FVector2f*

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 93 · prototype

```
UE::Slate::FDeprecateSlateVectorPtrVariant::operator FVector2f*()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568082)

<a id="sym-1572249"></a>

## FDeprecateSlateVector2D::FDeprecateSlateVector2D

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 128 · prototype

```
FDeprecateSlateVector2D::FDeprecateSlateVector2D()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572250"></a>

## FDeprecateSlateVector2D::FDeprecateSlateVector2D

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 131 · function

```
FDeprecateSlateVector2D::FDeprecateSlateVector2D(FVector2f InValue)
```

AST · строки 131–134

```
132 Инициализирует — : FVector2f(InValue)
133 Пустое тело функции.
```

<a id="sym-1572251"></a>

## FDeprecateSlateVector2D::FDeprecateSlateVector2D

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 137 · function

```
FDeprecateSlateVector2D::FDeprecateSlateVector2D(float InX,float InY)
```

AST · строки 137–140

```
138 Инициализирует — : FVector2f(InX, InY)
139 Пустое тело функции.
```

<a id="sym-1572252"></a>

## FDeprecateSlateVector2D::operator =

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 143 · function

```
FDeprecateSlateVector2D & FDeprecateSlateVector2D::operator =(const FVector2f & InValue)
```

Границы Ctags · строки 143–148

```
145 Записывает в X значение InValue.X
146 Записывает в Y значение InValue.Y
147 Возвращает *this
```

<a id="sym-1572253"></a>

## FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 150 · function

```
FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Границы Ctags · строки 150–156

```
153 Записывает в X значение UE_REAL_TO_FLOAT(InValue.X)
154 Записывает в Y значение UE_REAL_TO_FLOAT(InValue.Y)
155 Возвращает *this
```

<a id="sym-1572254"></a>

## FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 159 · function

```
FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Границы Ctags · строки 159–165

```
162 Записывает в X значение UE_REAL_TO_FLOAT(InValue.X)
163 Записывает в Y значение UE_REAL_TO_FLOAT(InValue.Y)
164 Возвращает *this
```

<a id="sym-1572255"></a>

## FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 170 · function

```
FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Возвращает результат FVector2d с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–174

```
173 Возвращает FVector2d(X, Y)
```

<a id="sym-1572256"></a>

## FDeprecateSlateVector2D::operator &

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 178 · function

```
const UE::Slate::FDeprecateSlateVectorPtrVariant FDeprecateSlateVector2D::operator &() const
```

AST · строки 178–181

```
180 Возвращает UE::Slate::FDeprecateSlateVectorPtrVariant(const_cast<FDeprecateSlateVector2D*>(this))
```

<a id="sym-1572257"></a>

## FDeprecateSlateVector2D::operator &

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 183 · function

```
UE::Slate::FDeprecateSlateVectorPtrVariant FDeprecateSlateVector2D::operator &()
```

Возвращает результат UE::Slate::FDeprecateSlateVectorPtrVariant с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает UE::Slate::FDeprecateSlateVectorPtrVariant(this)
```

<a id="sym-1572258"></a>

## FDeprecateSlateVector2D::Serialize

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 190 · prototype

```
bool FDeprecateSlateVector2D::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568083)

<a id="sym-1572259"></a>

## FDeprecateSlateVector2D::SerializeFromMismatchedTag

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 191 · prototype

```
bool FDeprecateSlateVector2D::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568084)

<a id="sym-1572260"></a>

## FDeprecateSlateVector2D::RoundToVector

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 199 · function

```
FDeprecateSlateVector2D FDeprecateSlateVector2D::RoundToVector() const
```

AST · строки 199–202

```
201 Возвращает FDeprecateSlateVector2D(FVector2f::RoundToVector())
```

<a id="sym-1572261"></a>

## FDeprecateSlateVector2D::Equals

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 204 · function

```
bool FDeprecateSlateVector2D::Equals(const UE::Slate::FDeprecateVector2DParameter & V,float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 204–207

```
206 Возвращает FVector2f::Equals(UE::Slate::CastToVector2f(V), Tolerance)
```

<a id="sym-1572262"></a>

## FDeprecateSlateVector2D::GetSignVector

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 209 · function

```
FDeprecateSlateVector2D FDeprecateSlateVector2D::GetSignVector() const
```

AST · строки 209–212

```
211 Возвращает FDeprecateSlateVector2D(FVector2f::GetSignVector())
```

<a id="sym-1572263"></a>

## FDeprecateSlateVector2D::GetAbs

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 214 · function

```
FDeprecateSlateVector2D FDeprecateSlateVector2D::GetAbs() const
```

AST · строки 214–217

```
216 Возвращает FDeprecateSlateVector2D(FVector2f::GetAbs())
```

<a id="sym-1572264"></a>

## FDeprecateSlateVector2D::ClampAxes

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 219 · function

```
FDeprecateSlateVector2D FDeprecateSlateVector2D::ClampAxes(float MinAxisVal,float MaxAxisVal) const
```

Возвращает результат FVector2f::ClampAxes с аргументами MinAxisVal, MaxAxisVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FVector2f::ClampAxes(MinAxisVal, MaxAxisVal)
```

<a id="sym-1572265"></a>

## FDeprecateSlateVector2D::GetRotated

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 224 · function

```
FDeprecateSlateVector2D FDeprecateSlateVector2D::GetRotated(float AngleDeg) const
```

Возвращает результат FVector2f::GetRotated с аргументами AngleDeg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает FVector2f::GetRotated(AngleDeg)
```

<a id="sym-1572266"></a>

## FDeprecateSlateVector2D::GetSafeNormal

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 229 · function

```
FDeprecateSlateVector2D FDeprecateSlateVector2D::GetSafeNormal(float Tolerance=UE_SMALL_NUMBER) const
```

Возвращает результат FVector2f::GetSafeNormal с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FVector2f::GetSafeNormal(Tolerance)
```

<a id="sym-1572267"></a>

## FDeprecateSlateVector2D::ComponentwiseAllLessThan

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 234 · prototype

```
bool FDeprecateSlateVector2D::ComponentwiseAllLessThan(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568085)

<a id="sym-1572268"></a>

## FDeprecateSlateVector2D::ComponentwiseAllGreaterThan

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 236 · prototype

```
bool FDeprecateSlateVector2D::ComponentwiseAllGreaterThan(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568086)

<a id="sym-1572269"></a>

## FDeprecateSlateVector2D::ComponentwiseAllLessOrEqual

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 238 · prototype

```
bool FDeprecateSlateVector2D::ComponentwiseAllLessOrEqual(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568087)

<a id="sym-1572270"></a>

## FDeprecateSlateVector2D::ComponentwiseAllGreaterOrEqual

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 240 · prototype

```
bool FDeprecateSlateVector2D::ComponentwiseAllGreaterOrEqual(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568088)

<a id="sym-1572271"></a>

## FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 242 · function

```
FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Границы Ctags · строки 242–246

```
245 Возвращает ClampAxes(UE_REAL_TO_FLOAT(MinAxisVal), UE_REAL_TO_FLOAT(MaxAxisVal))
```

<a id="sym-1572272"></a>

## FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 248 · function

```
FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Границы Ctags · строки 248–252

```
251 Возвращает GetRotated(UE_REAL_TO_FLOAT(AngleDeg))
```

<a id="sym-1572273"></a>

## FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 253 · function

```
FDeprecateSlateVector2D::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Границы Ctags · строки 253–257

```
256 Возвращает GetSafeNormal(UE_REAL_TO_FLOAT(Tolerance))
```

<a id="sym-1572274"></a>

## UE_SLATE_BINARY_VECTOR_OPERATORS_A

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 386 · function

```
UE_SLATE_BINARY_VECTOR_OPERATORS_A(FIntPoint,UE_SLATE_VECTOR_DEPRECATED_DEFAULT ())
```

Границы Ctags · строки 386–405

```
404 Возвращает FDeprecateSlateVector2D(A * UE::Slate::CastToVector2f(B))
```

<a id="sym-1572275"></a>

## operator +

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 406 · function

```
FDeprecateSlateVector2D operator +(const FDeprecateSlateVector2D & A,float B)
```

AST · строки 406–409

```
408 Возвращает FDeprecateSlateVector2D(UE::Slate::CastToVector2f(A) + B)
```

<a id="sym-1572276"></a>

## operator -

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 410 · function

```
FDeprecateSlateVector2D operator -(const FDeprecateSlateVector2D & A,float B)
```

AST · строки 410–413

```
412 Возвращает FDeprecateSlateVector2D(UE::Slate::CastToVector2f(A) - B)
```

<a id="sym-1572277"></a>

## operator *

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 414 · function

```
FDeprecateSlateVector2D operator *(const FDeprecateSlateVector2D & A,float B)
```

AST · строки 414–417

```
416 Возвращает FDeprecateSlateVector2D(UE::Slate::CastToVector2f(A) * B)
```

<a id="sym-1572278"></a>

## operator /

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 418 · function

```
FDeprecateSlateVector2D operator /(const FDeprecateSlateVector2D & A,float B)
```

AST · строки 418–421

```
420 Возвращает FDeprecateSlateVector2D(UE::Slate::CastToVector2f(A) / B)
```

<a id="sym-1572279"></a>

## operator -

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 426 · function

```
FDeprecateSlateVector2D operator -(const FDeprecateSlateVector2D & In)
```

AST · строки 426–429

```
428 Возвращает FDeprecateSlateVector2D(-UE::Slate::CastToVector2f(In))
```

<a id="sym-1572280"></a>

## UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 486 · function

```
UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter(float InX,float InY)
```

AST · строки 486–488

```
487 Инициализирует — : FVector2f(InX, InY)
488 Пустое тело функции.
```

<a id="sym-1572281"></a>

## UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 490 · function

```
UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter(const FVector2f & InValue)
```

AST · строки 490–492

```
491 Инициализирует — : FVector2f(InValue)
492 Пустое тело функции.
```

<a id="sym-1572282"></a>

## UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 494 · function

```
UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter(const FDeprecateVector2DResult & InValue)
```

AST · строки 494–496

```
495 Инициализирует — : FVector2f(InValue)
496 Пустое тело функции.
```

<a id="sym-1572283"></a>

## UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 499 · function

```
UE_SLATE_VECTOR_DEPRECATED_DEFAULT () UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter(double InX,double InY)
```

AST · строки 499–501

```
500 Инициализирует — : FVector2f(UE_REAL_TO_FLOAT(InX), UE_REAL_TO_FLOAT(InY))
501 Пустое тело функции.
```

<a id="sym-1572284"></a>

## UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 504 · function

```
UE_SLATE_VECTOR_DEPRECATED_DEFAULT () UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter(const FVector2d & InValue)
```

AST · строки 504–506

```
505 Инициализирует — : FVector2f(UE_REAL_TO_FLOAT(InValue.X), UE_REAL_TO_FLOAT(InValue.Y))
506 Пустое тело функции.
```

<a id="sym-1572285"></a>

## UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 509 · function

```
UE_SLATE_VECTOR_DEPRECATED_DEFAULT () UE::Slate::FDeprecateVector2DParameter::FDeprecateVector2DParameter(const FIntPoint & InValue)
```

AST · строки 509–511

```
510 Инициализирует — : FVector2f(FloatCastChecked<float, double>(InValue.X, 1.0), FloatCastChecked<float, double>(InValue.Y, 1.0))
511 Пустое тело функции.
```

<a id="sym-1572286"></a>

## UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 520 · function

```
UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter()
```

AST · строки 520–521

```
521 Пустое тело функции.
```

<a id="sym-1572287"></a>

## UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 523 · function

```
UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter(const FVector2f & In)
```

AST · строки 523–525

```
524 Инициализирует — : TOptional<FVector2f>(In)
525 Пустое тело функции.
```

<a id="sym-1572288"></a>

## UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 527 · function

```
UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter(const TOptional<FVector2f> & In)
```

AST · строки 527–529

```
528 Инициализирует — : TOptional<FVector2f>(In)
529 Пустое тело функции.
```

<a id="sym-1572289"></a>

## UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 532 · function

```
UE_SLATE_VECTOR_DEPRECATED_DEFAULT () UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter(const FVector2d & In)
```

AST · строки 532–535

```
533 Инициализирует — : TOptional<FVector2f>(CastToVector2f(In))
534 Пустое тело функции.
```

<a id="sym-1572290"></a>

## UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 538 · function

```
UE_SLATE_VECTOR_DEPRECATED_DEFAULT () UE::Slate::FDeprecateOptionalVector2DParameter::FDeprecateOptionalVector2DParameter(const TOptional<FVector2d> & In)
```

AST · строки 538–544

```
540 Если (In.IsSet())
542   Вызывает this->Emplace(CastToVector2f(In.GetValue()))
```

<a id="sym-1572291"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 547 · function

```
FVector2f UE::Slate::CastToVector2f(const FIntPoint & InValue)
```

AST · строки 547–550

```
549 Возвращает InValue
```

<a id="sym-1572292"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 552 · function

```
const FVector2f & UE::Slate::CastToVector2f(const FDeprecateSlateVector2D & InValue)
```

Границы Ctags · строки 552–555

```
554 Возвращает InValue
```

<a id="sym-1572293"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 557 · function

```
const FVector2f & UE::Slate::CastToVector2f(const FDeprecateVector2DParameter & InValue)
```

Границы Ctags · строки 557–560

```
559 Возвращает InValue
```

<a id="sym-1572294"></a>

## TransformPoint

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 564 · function

```
UE::Slate::FDeprecateVector2DResult TransformPoint(float Transform,const UE::Slate::FDeprecateVector2DResult & Point)
```

AST · строки 564–567

```
566 Возвращает UE::Slate::FDeprecateVector2DResult(Transform * FVector2f(Point))
```

<a id="sym-1572295"></a>

## TransformVector

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 569 · function

```
UE::Slate::FDeprecateVector2DResult TransformVector(float Transform,const UE::Slate::FDeprecateVector2DResult & Vector)
```

AST · строки 569–572

```
571 Возвращает UE::Slate::FDeprecateVector2DResult(Transform * FVector2f(Vector))
```

<a id="sym-1572296"></a>

## TransformPoint

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 575 · function

```
UE::Slate::FDeprecateVector2DResult TransformPoint(const TransformType & Transform,const UE::Slate::FDeprecateVector2DResult & Point)
```

AST · строки 575–578

```
577 Возвращает UE::Slate::FDeprecateVector2DResult(Transform.TransformPoint(Point))
```

<a id="sym-1572297"></a>

## TransformVector

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 581 · function

```
UE::Slate::FDeprecateVector2DResult TransformVector(const TransformType & Transform,const UE::Slate::FDeprecateVector2DResult & Point)
```

AST · строки 581–584

```
583 Возвращает UE::Slate::FDeprecateVector2DResult(Transform.TransformVector(Point))
```

<a id="sym-1572298"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 591 · function

```
const FVector2f & UE::Slate::CastToVector2f(const FVector2f & InValue)
```

Границы Ctags · строки 591–594

```
593 Возвращает InValue
```

<a id="sym-1572299"></a>

## UE::Slate::CastToVector2f

Source/Runtime/SlateCore/Public/Types/SlateVector2.h, строка 595 · function

```
FVector2f UE::Slate::CastToVector2f(const FVector2d & InValue)
```

AST · строки 595–604

```
597 Объявляет — const float X = UE_REAL_TO_FLOAT(InValue.X);
598 Объявляет — const float Y = UE_REAL_TO_FLOAT(InValue.Y);
599 Ветка препроцессора — #if 0
600   Вызывает ensureAlways(FMath::IsNearlyEqual((double)X, InValue.X))
601   Вызывает ensureAlways(FMath::IsNearlyEqual((double)Y, InValue.Y))
603 Возвращает FVector2f(X, Y)
```

<a id="sym-1572300"></a>

## FTrackedMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Types/TrackedMetaData.h, строка 18 · prototype

```
FTrackedMetaData::SLATE_METADATA_TYPE(FTrackedMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1572301"></a>

## FTrackedMetaData::FTrackedMetaData

Source/Runtime/SlateCore/Public/Types/TrackedMetaData.h, строка 21 · prototype

```
FTrackedMetaData::FTrackedMetaData(const SWidget * InTrackedWidget,FName InTags)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568090)

<a id="sym-1572302"></a>

## FTrackedMetaData::~FTrackedMetaData

Source/Runtime/SlateCore/Public/Types/TrackedMetaData.h, строка 22 · prototype

```
FTrackedMetaData::~FTrackedMetaData()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568091)

<a id="sym-1572303"></a>

## FTrackedMetaData::FTrackedMetaData

Source/Runtime/SlateCore/Public/Types/TrackedMetaData.h, строка 24 · prototype

```
FTrackedMetaData::FTrackedMetaData(const FTrackedMetaData &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572304"></a>

## FTrackedMetaData::operator =

Source/Runtime/SlateCore/Public/Types/TrackedMetaData.h, строка 25 · prototype

```
FTrackedMetaData & FTrackedMetaData::operator =(const FTrackedMetaData &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1572305"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/SlateCore/Public/Types/WidgetActiveTimerDelegate.h, строка 10 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(EActiveTimerReturnType,FWidgetActiveTimerDelegate,double,float)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (EActiveTimerReturnType,FWidgetActiveTimerDelegate,double,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1572306"></a>

## FSlateAccessibleMessageHandler::FSlateAccessibleMessageHandler

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 24 · prototype

```
FSlateAccessibleMessageHandler::FSlateAccessibleMessageHandler()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568093)

<a id="sym-1572307"></a>

## FSlateAccessibleMessageHandler::OnActivate

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 27 · prototype

```
void FSlateAccessibleMessageHandler::OnActivate()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568094)

Комментарий исходника

```
FGenericAccessibleMessageHandler
```

<a id="sym-1572308"></a>

## FSlateAccessibleMessageHandler::OnDeactivate

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 28 · prototype

```
void FSlateAccessibleMessageHandler::OnDeactivate()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568095)

<a id="sym-1572309"></a>

## FSlateAccessibleMessageHandler::GetAccessibleWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 29 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleMessageHandler::GetAccessibleWindow(const TSharedRef<FGenericWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568096)

<a id="sym-1572310"></a>

## FSlateAccessibleMessageHandler::GetAccessibleWindowId

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 30 · prototype

```
AccessibleWidgetId FSlateAccessibleMessageHandler::GetAccessibleWindowId(const TSharedRef<FGenericWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568097)

<a id="sym-1572311"></a>

## FSlateAccessibleMessageHandler::GetAccessibleWidgetFromId

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 31 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleMessageHandler::GetAccessibleWidgetFromId(AccessibleWidgetId Id) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568098)

<a id="sym-1572312"></a>

## FSlateAccessibleMessageHandler::RunInThread

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 32 · prototype

```
void FSlateAccessibleMessageHandler::RunInThread(const TFunction<void ()> & InFunction,bool bWaitForCompletion=true,ENamedThreads::Type InThread=ENamedThreads::GameThread)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568099)

<a id="sym-1572313"></a>

## FSlateAccessibleMessageHandler::MakeAccessibleAnnouncement

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 33 · prototype

```
void FSlateAccessibleMessageHandler::MakeAccessibleAnnouncement(const FString & AnnouncementString)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568106)

<a id="sym-1572314"></a>

## FSlateAccessibleMessageHandler::OnWidgetRemoved

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 41 · prototype

```
void FSlateAccessibleMessageHandler::OnWidgetRemoved(SWidget * Widget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568102)

Комментарий исходника

```
Callback for SWidget destructor. Removes the corresponding accessible widget for the Slate widget.

@param Widget The widget that is being deleted.
```

<a id="sym-1572315"></a>

## FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs::FSlateWidgetAccessibleEventArgs

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 51 · function

```
FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs::FSlateWidgetAccessibleEventArgs(TSharedRef<SWidget> InWidget,EAccessibleEvent InEvent,FVariant InOldValue=FVariant (),FVariant InNewValue=FVariant (),FAccessibleUserIndex InSlateUserIndex=0)
```

AST · строки 51–57

```
52 Инициализирует — : Widget(InWidget) , Event(InEvent) , OldValue(InOldValue) , NewValue(InNewValue) , SlateUserIndex(InSlateUserIndex)
57 Пустое тело функции.
```

<a id="sym-1572316"></a>

## FSlateAccessibleMessageHandler::OnWidgetEventRaised

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 77 · prototype

```
void FSlateAccessibleMessageHandler::OnWidgetEventRaised(const FSlateWidgetAccessibleEventArgs & Args)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568104)

Комментарий исходника

```
Callback for a Slate widget indicating that a property change occurred. This may also be used by certain events
such as Notification which don't have an 'OldValue'. Only NewValue should be set for those types of events.

@param Args The arguments for the accessible event being raised.
@see FSlateWidgetAccessibleEventArgs
```

<a id="sym-1572317"></a>

## FSlateAccessibleMessageHandler::MarkDirty

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 82 · function

```
void FSlateAccessibleMessageHandler::MarkDirty()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bDirty значение true
```

<a id="sym-1572318"></a>

## FSlateAccessibleMessageHandler::ProcessAccessibleTasks

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 88 · prototype

```
void FSlateAccessibleMessageHandler::ProcessAccessibleTasks()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568101)

Комментарий исходника

```
Processes all the queued tasks in the AccessibleTaskQueue
Should only be called from FSlateApplication::TickPlatform()
```

<a id="sym-1572319"></a>

## FSlateAccessibleMessageHandler::Tick

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 93 · prototype

```
void FSlateAccessibleMessageHandler::Tick()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568105)

Комментарий исходника

```
Process any pending Slate widgets and update the accessible widget tree.
```

<a id="sym-1572320"></a>

## FSlateAccessibleMessageHandler::HandleAccessibleWidgetFocusChangeEvent

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 97 · prototype

```
void FSlateAccessibleMessageHandler::HandleAccessibleWidgetFocusChangeEvent(const TSharedRef<IAccessibleWidget> & FocusWidget,bool bIsWidgetGainingFocus,FAccessibleUserIndex UserIndex)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568103)

<a id="sym-1572321"></a>

## FSlateAccessibleMessageHandler::FSlateAccessibleTask::FSlateAccessibleTask

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 105 · function

```
FSlateAccessibleMessageHandler::FSlateAccessibleTask::FSlateAccessibleTask(const TFunction<void ()> & InTask,FEvent * InCompletionEvent=nullptr)
```

AST · строки 105–110

```
106 Инициализирует — : Task(InTask) , CompletionEvent(InCompletionEvent)
109 Вызывает check(Task)
```

<a id="sym-1572322"></a>

## FSlateAccessibleMessageHandler::FSlateAccessibleTask::DoTask

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 113 · function

```
void FSlateAccessibleMessageHandler::FSlateAccessibleTask::DoTask()
```

AST · строки 113–122

```
116 Вызывает check(Task)
117 Вызывает Task()
118 Если (CompletionEvent)
120   Вызывает CompletionEvent->Trigger()
```

<a id="sym-1572323"></a>

## FSlateAccessibleMessageHandler::EnqueueAccessibleTask

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 132 · prototype

```
void FSlateAccessibleMessageHandler::EnqueueAccessibleTask(const FSlateAccessibleTask & InAccessibleTask)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568100)

Комментарий исходника

```
Queues an FSlateAccessibleTask to be processed in the Game Thread
```

<a id="sym-1572324"></a>

## FSlateAccessibleMessageHandler::FWidgetAndParent::FWidgetAndParent

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleMessageHandler.h, строка 135 · function

```
FSlateAccessibleMessageHandler::FWidgetAndParent::FWidgetAndParent(TWeakPtr<SWidget> InWidget,TSharedRef<FSlateAccessibleWidget> InParent)
```

AST · строки 135–138

```
136 Инициализирует — : Widget(InWidget), Parent(InParent)
137 Пустое тело функции.
```

<a id="sym-1572325"></a>

## FSlateAccessibleWidgetCache::ClearAll

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 20 · prototype

```
void FSlateAccessibleWidgetCache::ClearAll()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568107)

Комментарий исходника

```
Empty the cache and release all cached accessible widgets. This should generally only be done with accessibility is turned off.
```

<a id="sym-1572326"></a>

## FSlateAccessibleWidgetCache::RemoveWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 28 · prototype

```
TSharedPtr<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::RemoveWidget(SWidget * Widget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568108)

Комментарий исходника

```
Callback for when an SWidget is deleted. FSlateAccessibleMessageHandler should be the only thing to call this.
The widget will be removed from the cache, and it should have already detached from its parent.

@param Widget the Slate widget that is being deleted
```

<a id="sym-1572327"></a>

## FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 38 · prototype

```
TSharedPtr<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked(const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568109)

Комментарий исходника

```
Get a cached accessible widget for a given Slate widget. This may return nullptr in the case where the
Slate widget is not a valid accessible widget, which is either because the widget's behavior is not
accessible or it has a parent that cannot have accessible children.

@param Widget The Slate widget to get the accessible widget for
@return The accessible widget for the given Slate widget, or nullptr if the widget is not accessible.
```

<a id="sym-1572328"></a>

## FSlateAccessibleWidgetCache::GetAccessibleWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 46 · prototype

```
TSharedRef<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::GetAccessibleWidget(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568110)

Комментарий исходника

```
Get a cached accessible widget for a given Slate widget. The caller is responsible for making sure
that the widget is fully accessible in the current Slate widget tree.

@param Widget The Slate widget to get the accessible widget for
@return The accessible widget for the given Slate widget
```

<a id="sym-1572329"></a>

## FSlateAccessibleWidgetCache::GetAccessibleWidgetFromId

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 56 · prototype

```
TSharedPtr<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::GetAccessibleWidgetFromId(AccessibleWidgetId Id)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568111)

Комментарий исходника

```
Get a cached accessible widget for an identifier that matches the accessible widget's GetId() return value.
This will NOT create the widget if it does not exist yet, since Ids can only be generated by the widget itself.
InvalidAccessibleWidgetId will always return null.

@param Id The Id of a widget that corresponds to that widget's GetId() function
@return The accessible widget for the given Id, or nullptr if there is no widget with that Id.
```

<a id="sym-1572330"></a>

## FSlateAccessibleWidgetCache::GetAllWidgets

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 58 · prototype

```
TMap<SWidget *,TSharedRef<FSlateAccessibleWidget>>::TConstIterator FSlateAccessibleWidgetCache::GetAllWidgets()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568112)

<a id="sym-1572331"></a>

## FSlateAccessibleWidgetCache::DumpAccessibilityStats

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateAccessibleWidgetCache.h, строка 61 · prototype

```
void FSlateAccessibleWidgetCache::DumpAccessibilityStats()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568113)

<a id="sym-1572332"></a>

## FSlateAccessibleWidget::FSlateAccessibleWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 22 · prototype

```
FSlateAccessibleWidget::FSlateAccessibleWidget(TWeakPtr<SWidget> InWidget,EAccessibleWidgetType InWidgetType=EAccessibleWidgetType::Unknown)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568114)

<a id="sym-1572333"></a>

## FSlateAccessibleWidget::~FSlateAccessibleWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 23 · prototype

```
FSlateAccessibleWidget::~FSlateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568115)

<a id="sym-1572334"></a>

## FSlateAccessibleWidget::GetId

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 26 · prototype

```
AccessibleWidgetId FSlateAccessibleWidget::GetId() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568116)

Комментарий исходника

```
IAccessibleWidget
```

<a id="sym-1572335"></a>

## FSlateAccessibleWidget::IsValid

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 27 · prototype

```
bool FSlateAccessibleWidget::IsValid() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568117)

<a id="sym-1572336"></a>

## FSlateAccessibleWidget::GetWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 28 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568119)

<a id="sym-1572337"></a>

## FSlateAccessibleWidget::GetBounds

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 29 · prototype

```
FBox2D FSlateAccessibleWidget::GetBounds() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568120)

<a id="sym-1572338"></a>

## FSlateAccessibleWidget::GetParent

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 30 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetParent()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568132)

<a id="sym-1572339"></a>

## FSlateAccessibleWidget::GetNextSibling

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 31 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetNextSibling()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568133)

<a id="sym-1572340"></a>

## FSlateAccessibleWidget::GetPreviousSibling

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 32 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetPreviousSibling()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568134)

<a id="sym-1572341"></a>

## FSlateAccessibleWidget::GetNextWidgetInHierarchy

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 33 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetNextWidgetInHierarchy()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568135)

<a id="sym-1572342"></a>

## FSlateAccessibleWidget::GetPreviousWidgetInHierarchy

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 34 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetPreviousWidgetInHierarchy()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568136)

<a id="sym-1572343"></a>

## FSlateAccessibleWidget::GetChildAt

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 35 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetChildAt(int32 Index)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568137)

<a id="sym-1572344"></a>

## FSlateAccessibleWidget::GetNumberOfChildren

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 36 · prototype

```
int32 FSlateAccessibleWidget::GetNumberOfChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568138)

<a id="sym-1572345"></a>

## FSlateAccessibleWidget::GetClassName

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 37 · prototype

```
FString FSlateAccessibleWidget::GetClassName() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568121)

<a id="sym-1572346"></a>

## FSlateAccessibleWidget::IsEnabled

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 38 · prototype

```
bool FSlateAccessibleWidget::IsEnabled() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568124)

<a id="sym-1572347"></a>

## FSlateAccessibleWidget::IsHidden

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 39 · prototype

```
bool FSlateAccessibleWidget::IsHidden() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568125)

<a id="sym-1572348"></a>

## FSlateAccessibleWidget::SupportsFocus

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 40 · prototype

```
bool FSlateAccessibleWidget::SupportsFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568126)

<a id="sym-1572349"></a>

## FSlateAccessibleWidget::SupportsAccessibleFocus

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 41 · prototype

```
bool FSlateAccessibleWidget::SupportsAccessibleFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568127)

<a id="sym-1572350"></a>

## FSlateAccessibleWidget::CanCurrentlyAcceptAccessibleFocus

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 42 · prototype

```
bool FSlateAccessibleWidget::CanCurrentlyAcceptAccessibleFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568128)

<a id="sym-1572351"></a>

## FSlateAccessibleWidget::HasUserFocus

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 43 · prototype

```
bool FSlateAccessibleWidget::HasUserFocus(const FAccessibleUserIndex UserIndex) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568129)

<a id="sym-1572352"></a>

## FSlateAccessibleWidget::SetUserFocus

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 44 · prototype

```
bool FSlateAccessibleWidget::SetUserFocus(const FAccessibleUserIndex UserIndex)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568130)

<a id="sym-1572353"></a>

## FSlateAccessibleWidget::GetWidgetType

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 46 · function

```
EAccessibleWidgetType FSlateAccessibleWidget::GetWidgetType() const
```

AST · строки 46–46

```
46 Возвращает WidgetType
```

<a id="sym-1572354"></a>

## FSlateAccessibleWidget::GetWidgetName

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 47 · prototype

```
FString FSlateAccessibleWidget::GetWidgetName() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568122)

<a id="sym-1572355"></a>

## FSlateAccessibleWidget::GetHelpText

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 48 · prototype

```
FString FSlateAccessibleWidget::GetHelpText() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568123)

<a id="sym-1572356"></a>

## FSlateAccessibleWidget::UpdateParent

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 56 · prototype

```
void FSlateAccessibleWidget::UpdateParent(TSharedPtr<IAccessibleWidget> NewParent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568131)

Комментарий исходника

```
Detach this widget from its current parent and attach it to a new parent. This will emit notifications back to the accessible message handler.

@param NewParent The widget to assign as the new parent widget.
```

<a id="sym-1572357"></a>

## FSlateAccessibleWidget::GetSlateWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 80 · prototype

```
TSharedPtr<SWindow> FSlateAccessibleWidget::GetSlateWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568118)

Комментарий исходника

```
Find the Slate window containing this widget's underlying Slate widget.

@return The parent SWindow for the Slate widget referenced by this accessible widget.
```

<a id="sym-1572358"></a>

## FSlateAccessibleWindow::FSlateAccessibleWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 89 · function

```
FSlateAccessibleWindow::FSlateAccessibleWindow(TWeakPtr<SWidget> InWidget)
```

AST · строки 89–89

```
89 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::Window)
89 Пустое тело функции.
```

<a id="sym-1572359"></a>

## FSlateAccessibleWindow::~FSlateAccessibleWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 90 · prototype

```
FSlateAccessibleWindow::~FSlateAccessibleWindow()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572360"></a>

## FSlateAccessibleWindow::AsWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 93 · function

```
IAccessibleWindow * FSlateAccessibleWindow::AsWindow()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 93–93

```
93 Возвращает this
```

<a id="sym-1572361"></a>

## FSlateAccessibleWindow::GetWidgetName

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 94 · prototype

```
FString FSlateAccessibleWindow::GetWidgetName() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568142)

<a id="sym-1572362"></a>

## FSlateAccessibleWindow::GetNativeWindow

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 98 · prototype

```
TSharedPtr<FGenericWindow> FSlateAccessibleWindow::GetNativeWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568139)

Комментарий исходника

```
IAccessibleWindow
```

<a id="sym-1572363"></a>

## FSlateAccessibleWindow::GetChildAtPosition

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 99 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWindow::GetChildAtPosition(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568140)

<a id="sym-1572364"></a>

## FSlateAccessibleWindow::GetUserFocusedWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 100 · prototype

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWindow::GetUserFocusedWidget(const FAccessibleUserIndex UserIndex) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568141)

<a id="sym-1572365"></a>

## FSlateAccessibleWindow::Close

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 101 · prototype

```
void FSlateAccessibleWindow::Close()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568143)

<a id="sym-1572366"></a>

## FSlateAccessibleWindow::SupportsDisplayState

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 102 · prototype

```
bool FSlateAccessibleWindow::SupportsDisplayState(EWindowDisplayState State) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568144)

<a id="sym-1572367"></a>

## FSlateAccessibleWindow::GetDisplayState

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 103 · prototype

```
EWindowDisplayState FSlateAccessibleWindow::GetDisplayState() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568145)

<a id="sym-1572368"></a>

## FSlateAccessibleWindow::SetDisplayState

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 104 · prototype

```
void FSlateAccessibleWindow::SetDisplayState(EWindowDisplayState State)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568146)

<a id="sym-1572369"></a>

## FSlateAccessibleWindow::IsModal

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 105 · prototype

```
bool FSlateAccessibleWindow::IsModal() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568147)

<a id="sym-1572370"></a>

## FSlateAccessibleImage::FSlateAccessibleImage

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 115 · function

```
FSlateAccessibleImage::FSlateAccessibleImage(TWeakPtr<SWidget> InWidget)
```

AST · строки 115–115

```
115 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::Image)
115 Пустое тело функции.
```

<a id="sym-1572371"></a>

## FSlateAccessibleImage::~FSlateAccessibleImage

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 116 · prototype

```
FSlateAccessibleImage::~FSlateAccessibleImage()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572372"></a>

## FSlateAccessibleImage::GetHelpText

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateCoreAccessibleWidgets.h, строка 119 · prototype

```
FString FSlateAccessibleImage::GetHelpText() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568148)

Комментарий исходника

```
IAccessibleWidget
```

<a id="sym-1572373"></a>

## FAccessibleWidgetData::FAccessibleWidgetData

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetAccessibleTypes.h, строка 10 · function

```
FAccessibleWidgetData::FAccessibleWidgetData(EAccessibleBehavior InBehavior=EAccessibleBehavior::NotAccessible,EAccessibleBehavior InSummaryBehavior=EAccessibleBehavior::Auto,bool bInCanChildrenBeAccessible=true)
```

AST · строки 10–15

```
11 Инициализирует — : bCanChildrenBeAccessible(bInCanChildrenBeAccessible) , AccessibleBehavior(InBehavior) , AccessibleSummaryBehavior(InSummaryBehavior)
14 Пустое тело функции.
```

<a id="sym-1572374"></a>

## FAccessibleWidgetData::FAccessibleWidgetData

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetAccessibleTypes.h, строка 16 · function

```
FAccessibleWidgetData::FAccessibleWidgetData(const TAttribute<FText> & InAccessibleText,const TAttribute<FText> & InAccessibleSummaryText=TAttribute<FText> (),bool bInCanChildrenBeAccessible=true)
```

AST · строки 16–23

```
17 Инициализирует — : bCanChildrenBeAccessible(bInCanChildrenBeAccessible) , AccessibleBehavior(InAccessibleSummaryText.IsSet() ? EAccessibleBehavior::Custom : EAccessibleBehavior::NotAccessible) , AccessibleSummaryBehavior(InAccessibleSummaryText.IsSet() ? EAccessibleBehavior::Custom : EAccessibleBehavior::Auto) , AccessibleText(InAccessibleText) , AccessibleSummaryText(InAccessibleSummaryText)
22 Пустое тело функции.
```

<a id="sym-1572375"></a>

## FSlateWidgetTracker::Get

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 28 · prototype

```
FSlateWidgetTracker & FSlateWidgetTracker::Get()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568149)

Комментарий исходника

```
Get the Singleton instance of the Slate Widget Tracker.
```

<a id="sym-1572376"></a>

## FSlateWidgetTracker::IsEnabled

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 31 · prototype

```
bool FSlateWidgetTracker::IsEnabled() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568150)

Комментарий исходника

```
Return true if Slate.EnableSlateWidgetTracker was set to true via config files or C++.
```

<a id="sym-1572377"></a>

## FSlateWidgetTracker::AddTrackedWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 34 · prototype

```
void FSlateWidgetTracker::AddTrackedWidget(const SWidget * WidgetToTrack,const TArray<FName> & Tags)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568151)

Комментарий исходника

```
Adds a tracked Widget for the specified tags.
```

<a id="sym-1572378"></a>

## FSlateWidgetTracker::AddTrackedWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 36 · prototype

```
void FSlateWidgetTracker::AddTrackedWidget(const SWidget * WidgetToTrack,FName Tag)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568152)

Комментарий исходника

```
Adds a tracked Widget for the specified tag.
```

<a id="sym-1572379"></a>

## FSlateWidgetTracker::RemoveTrackedWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 39 · prototype

```
void FSlateWidgetTracker::RemoveTrackedWidget(const SWidget * WidgetToStopTracking)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568153)

Комментарий исходника

```
Removes a tracked Widget for all tags.
```

<a id="sym-1572380"></a>

## FSlateWidgetTracker::OnTrackedWidgetsChanged

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 42 · prototype

```
FTrackedWidgetsChangedEvent & FSlateWidgetTracker::OnTrackedWidgetsChanged(const FName & Tag)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568154)

Комментарий исходника

```
Returns an event that gets called when widgets tagged with the passed tag are added or removed from the tracker.
```

<a id="sym-1572381"></a>

## FSlateWidgetTracker::ForEachTrackedWidget

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 46 · function

```
void FSlateWidgetTracker::ForEachTrackedWidget(FName Tag,Predicate Pred)
```

AST · строки 46–55

```
48 Если (TArray<const SWidget*>* Widgets = TrackedWidgets.Find(Tag))
50   Перебор — for (const SWidget* Widget : *Widgets)
52     Вызывает Pred(Widget)
```

<a id="sym-1572382"></a>

## FSlateWidgetTracker::FSlateWidgetTracker

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 59 · prototype

```
FSlateWidgetTracker::FSlateWidgetTracker()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572383"></a>

## FSlateWidgetTracker::~FSlateWidgetTracker

Source/Runtime/SlateCore/Public/Widgets/Accessibility/SlateWidgetTracker.h, строка 60 · prototype

```
FSlateWidgetTracker::~FSlateWidgetTracker()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572384"></a>

## TAlwaysValidWidget::TAlwaysValidWidget

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 395 · function

```
TAlwaysValidWidget::TAlwaysValidWidget()
```

AST · строки 395–398

```
396 Инициализирует — : Widget(SNullWidget::NullWidget)
397 Пустое тело функции.
```

<a id="sym-1572385"></a>

## NamedSlotProperty::NamedSlotProperty

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 417 · function

```
NamedSlotProperty::NamedSlotProperty(DeclarationType & InOwnerDeclaration,TAlwaysValidWidget & ContentToSet)
```

AST · строки 417–420

```
418 Инициализирует — : OwnerDeclaration( InOwnerDeclaration ) , SlotContent(ContentToSet)
420 Пустое тело функции.
```

<a id="sym-1572386"></a>

## NamedSlotProperty::operator []

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 422 · function

```
DeclarationType & NamedSlotProperty::operator [](const TSharedRef<SWidget> & InChild)
```

Границы Ctags · строки 422–426

```
424 Записывает в SlotContent.Widget значение InChild
425 Возвращает OwnerDeclaration
```

<a id="sym-1572387"></a>

## FSlateBaseNamedArgs::FSlateBaseNamedArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 658 · prototype

```
FSlateBaseNamedArgs::FSlateBaseNamedArgs()
```

Явное объявление · строки 658–658

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572388"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 660 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(FText,ToolTipText)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572389"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 661 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(TSharedPtr<IToolTip>,ToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572390"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 662 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(TOptional<EMouseCursor::Type>,Cursor)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572391"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 663 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(EVisibility,Visibility)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572392"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 664 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(bool,IsEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572393"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 665 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(bool,ForceVolatile)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572394"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 667 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(bool,EnabledAttributesUpdate)
```

[Одноимённые определения макроса](macros.md#macro-1813)

Комментарий исходника

```
If true, bound Slate Attributes will be updated once per frame.
```

<a id="sym-1572395"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 668 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(ESlateAttributeInitialization,UpdateAttributes)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572396"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 669 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(EWidgetClipping,Clipping)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572397"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 670 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(EWidgetPixelSnapping,PixelSnappingMethod)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572398"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 671 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(EFlowDirectionPreference,FlowDirectionPreference)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572399"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 672 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(float,RenderOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572400"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 673 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(TOptional<FSlateRenderTransform>,RenderTransform)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572401"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 674 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(FVector2D,RenderTransformPivot)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572402"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 675 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(FName,Tag)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572403"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 676 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ARGUMENT_VARIABLE(TOptional<FAccessibleWidgetData>,AccessibleParams)
```

[Одноимённые определения макроса](macros.md#macro-1813)

<a id="sym-1572404"></a>

## FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 677 · prototype

```
FSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_VARIABLE(FText,AccessibleText)
```

[Одноимённые определения макроса](macros.md#macro-1814)

<a id="sym-1572405"></a>

## TSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_FUNCTION

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 689 · function

```
TSlateBaseNamedArgs::SLATE_PRIVATE_ATTRIBUTE_FUNCTION(FText,ToolTipText)
```

Границы Ctags · строки 689–710

```
709 Возвращает *(static_cast<WidgetArgsType*>(this))
```

<a id="sym-1572406"></a>

## TSlateBaseNamedArgs::AddMetaData

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 713 · function

```
WidgetArgsType & TSlateBaseNamedArgs::AddMetaData(TSharedRef<ISlateMetaData> InMetaData)
```

Границы Ctags · строки 713–717

```
715 Вызывает MetaData.Add(InMetaData)
716 Возвращает Me()
```

<a id="sym-1572407"></a>

## TSlateBaseNamedArgs::AddMetaData

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 721 · function

```
WidgetArgsType & TSlateBaseNamedArgs::AddMetaData(Arg0Type InArg0)
```

Границы Ctags · строки 721–725

```
723 Вызывает MetaData.Add(MakeShared<MetaDataType>(InArg0))
724 Возвращает Me()
```

<a id="sym-1572408"></a>

## TSlateBaseNamedArgs::AddMetaData

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 729 · function

```
WidgetArgsType & TSlateBaseNamedArgs::AddMetaData(Arg0Type InArg0,Arg1Type InArg1)
```

Границы Ctags · строки 729–733

```
731 Вызывает MetaData.Add(MakeShared<MetaDataType>(InArg0, InArg1))
732 Возвращает Me()
```

<a id="sym-1572409"></a>

## RequiredArgs::T0RequiredArgs::T0RequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 740 · function

```
RequiredArgs::T0RequiredArgs::T0RequiredArgs()
```

AST · строки 740–742

```
741 Пустое тело функции.
```

<a id="sym-1572410"></a>

## RequiredArgs::T0RequiredArgs::CallConstruct

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 745 · function

```
void RequiredArgs::T0RequiredArgs::CallConstruct(WidgetType * OnWidget,const typename WidgetType::FArguments & WithNamedArgs) const
```

Передаёт управление OnWidget->Construct с аргументами WithNamedArgs. Сам вызов записан как отдельная инструкция.

AST · строки 745–749

```
748 Вызывает OnWidget->Construct(WithNamedArgs)
```

<a id="sym-1572411"></a>

## RequiredArgs::T1RequiredArgs::T1RequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 755 · function

```
RequiredArgs::T1RequiredArgs::T1RequiredArgs(Arg0Type && InArg0)
```

AST · строки 755–758

```
756 Инициализирует — : Arg0(InArg0)
757 Пустое тело функции.
```

<a id="sym-1572412"></a>

## RequiredArgs::T1RequiredArgs::CallConstruct

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 761 · function

```
void RequiredArgs::T1RequiredArgs::CallConstruct(WidgetType * OnWidget,const typename WidgetType::FArguments & WithNamedArgs) const
```

AST · строки 761–765

```
764 Вызывает OnWidget->Construct(WithNamedArgs, Forward<Arg0Type>(Arg0))
```

<a id="sym-1572413"></a>

## RequiredArgs::T2RequiredArgs::T2RequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 773 · function

```
RequiredArgs::T2RequiredArgs::T2RequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1)
```

AST · строки 773–777

```
774 Инициализирует — : Arg0(InArg0) , Arg1(InArg1)
776 Пустое тело функции.
```

<a id="sym-1572414"></a>

## RequiredArgs::T2RequiredArgs::CallConstruct

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 780 · function

```
void RequiredArgs::T2RequiredArgs::CallConstruct(WidgetType * OnWidget,const typename WidgetType::FArguments & WithNamedArgs) const
```

AST · строки 780–784

```
783 Вызывает OnWidget->Construct(WithNamedArgs, Forward<Arg0Type>(Arg0), Forward<Arg1Type>(Arg1))
```

<a id="sym-1572415"></a>

## RequiredArgs::T3RequiredArgs::T3RequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 793 · function

```
RequiredArgs::T3RequiredArgs::T3RequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1,Arg2Type && InArg2)
```

AST · строки 793–798

```
794 Инициализирует — : Arg0(InArg0) , Arg1(InArg1) , Arg2(InArg2)
797 Пустое тело функции.
```

<a id="sym-1572416"></a>

## RequiredArgs::T3RequiredArgs::CallConstruct

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 801 · function

```
void RequiredArgs::T3RequiredArgs::CallConstruct(WidgetType * OnWidget,const typename WidgetType::FArguments & WithNamedArgs) const
```

AST · строки 801–805

```
804 Вызывает OnWidget->Construct(WithNamedArgs, Forward<Arg0Type>(Arg0), Forward<Arg1Type>(Arg1), Forward<Arg2Type>(Arg2))
```

<a id="sym-1572417"></a>

## RequiredArgs::T4RequiredArgs::T4RequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 815 · function

```
RequiredArgs::T4RequiredArgs::T4RequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1,Arg2Type && InArg2,Arg3Type && InArg3)
```

AST · строки 815–821

```
816 Инициализирует — : Arg0(InArg0) , Arg1(InArg1) , Arg2(InArg2) , Arg3(InArg3)
820 Пустое тело функции.
```

<a id="sym-1572418"></a>

## RequiredArgs::T4RequiredArgs::CallConstruct

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 824 · function

```
void RequiredArgs::T4RequiredArgs::CallConstruct(WidgetType * OnWidget,const typename WidgetType::FArguments & WithNamedArgs) const
```

AST · строки 824–828

```
827 Вызывает OnWidget->Construct(WithNamedArgs, Forward<Arg0Type>(Arg0), Forward<Arg1Type>(Arg1), Forward<Arg2Type>(Arg2), Forward<Arg3Type>(Arg3))
```

<a id="sym-1572419"></a>

## RequiredArgs::T5RequiredArgs::T5RequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 839 · function

```
RequiredArgs::T5RequiredArgs::T5RequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1,Arg2Type && InArg2,Arg3Type && InArg3,Arg4Type && InArg4)
```

AST · строки 839–846

```
840 Инициализирует — : Arg0(InArg0) , Arg1(InArg1) , Arg2(InArg2) , Arg3(InArg3) , Arg4(InArg4)
845 Пустое тело функции.
```

<a id="sym-1572420"></a>

## RequiredArgs::T5RequiredArgs::CallConstruct

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 849 · function

```
void RequiredArgs::T5RequiredArgs::CallConstruct(WidgetType * OnWidget,const typename WidgetType::FArguments & WithNamedArgs) const
```

AST · строки 849–853

```
852 Вызывает OnWidget->Construct(WithNamedArgs, Forward<Arg0Type>(Arg0), Forward<Arg1Type>(Arg1), Forward<Arg2Type>(Arg2), Forward<Arg3Type>(Arg3), Forward<Arg4Type>(Arg4))
```

<a id="sym-1572421"></a>

## RequiredArgs::MakeRequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 862 · function

```
T0RequiredArgs RequiredArgs::MakeRequiredArgs()
```

Возвращает результат T0RequiredArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает T0RequiredArgs()
```

<a id="sym-1572422"></a>

## RequiredArgs::MakeRequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 868 · function

```
T1RequiredArgs<Arg0Type &&> RequiredArgs::MakeRequiredArgs(Arg0Type && InArg0)
```

AST · строки 868–871

```
870 Возвращает T1RequiredArgs<Arg0Type&&>(Forward<Arg0Type>(InArg0))
```

<a id="sym-1572423"></a>

## RequiredArgs::MakeRequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 874 · function

```
T2RequiredArgs<Arg0Type &&,Arg1Type &&> RequiredArgs::MakeRequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1)
```

AST · строки 874–877

```
876 Возвращает T2RequiredArgs<Arg0Type&&, Arg1Type&&>(Forward<Arg0Type>(InArg0), Forward<Arg1Type>(InArg1))
```

<a id="sym-1572424"></a>

## RequiredArgs::MakeRequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 880 · function

```
T3RequiredArgs<Arg0Type &&,Arg1Type &&,Arg2Type &&> RequiredArgs::MakeRequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1,Arg2Type && InArg2)
```

AST · строки 880–883

```
882 Возвращает T3RequiredArgs<Arg0Type&&, Arg1Type&&, Arg2Type&&>(Forward<Arg0Type>(InArg0), Forward<Arg1Type>(InArg1), Forward<Arg2Type>(InArg2))
```

<a id="sym-1572425"></a>

## RequiredArgs::MakeRequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 886 · function

```
T4RequiredArgs<Arg0Type &&,Arg1Type &&,Arg2Type &&,Arg3Type &&> RequiredArgs::MakeRequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1,Arg2Type && InArg2,Arg3Type && InArg3)
```

AST · строки 886–889

```
888 Возвращает T4RequiredArgs<Arg0Type&&, Arg1Type&&, Arg2Type&&, Arg3Type&&>(Forward<Arg0Type>(InArg0), Forward<Arg1Type>(InArg1), Forward<Arg2Type>(InArg2), Forward<Arg3Type>(InArg3))
```

<a id="sym-1572426"></a>

## RequiredArgs::MakeRequiredArgs

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 892 · function

```
T5RequiredArgs<Arg0Type &&,Arg1Type &&,Arg2Type &&,Arg3Type &&,Arg4Type &&> RequiredArgs::MakeRequiredArgs(Arg0Type && InArg0,Arg1Type && InArg1,Arg2Type && InArg2,Arg3Type && InArg3,Arg4Type && InArg4)
```

AST · строки 892–895

```
894 Возвращает T5RequiredArgs<Arg0Type&&, Arg1Type&&, Arg2Type&&, Arg3Type&&, Arg4Type&&>(Forward<Arg0Type>(InArg0), Forward<Arg1Type>(InArg1), Forward<Arg2Type>(InArg2), Forward<Arg3Type>(InArg3), Forward<Arg4Type>(InArg4))
```

<a id="sym-1572427"></a>

## TSlateDecl::TSlateDecl

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 911 · function

```
TSlateDecl::TSlateDecl(const ANSICHAR * InType,const ANSICHAR * InFile,int32 OnLine,RequiredArgsPayloadType && InRequiredArgs)
```

AST · строки 911–934

```
912 Инициализирует — : _RequiredArgs(InRequiredArgs)
914 Если (std::is_base_of_v<SUserWidget, WidgetType>)
921   Записывает в _Widget значение WidgetType::New()
923 Иначе
926   Записывает в _Widget значение MakeShared<WidgetType>()
929 Вызывает _Widget->SetDebugInfo(InType, InFile, OnLine, sizeof(WidgetType))
931 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
932   Вызывает _Widget->SetClassSupportsInvalidation(TWidgetTypeTraits<WidgetType>::SupportsInvalidation())
```

<a id="sym-1572428"></a>

## TSlateDecl::Expose

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 941 · function

```
TSlateDecl && TSlateDecl::Expose(TSharedPtr<ExposeAsWidgetType> & OutVarToInit)
```

Границы Ctags · строки 941–946

```
944 Записывает в OutVarToInit значение _Widget
945 Возвращает MoveTemp(*this)
```

<a id="sym-1572429"></a>

## TSlateDecl::Expose

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 953 · function

```
TSlateDecl && TSlateDecl::Expose(TSharedRef<ExposeAsWidgetType> & OutVarToInit)
```

Границы Ctags · строки 953–958

```
956 Записывает в OutVarToInit значение _Widget.ToSharedRef()
957 Возвращает MoveTemp(*this)
```

<a id="sym-1572430"></a>

## TSlateDecl::Expose

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 965 · function

```
TSlateDecl && TSlateDecl::Expose(TWeakPtr<ExposeAsWidgetType> & OutVarToInit)
```

Границы Ctags · строки 965–970

```
968 Записывает в OutVarToInit значение _Widget.ToWeakPtr()
969 Возвращает MoveTemp(*this)
```

<a id="sym-1572431"></a>

## TSlateDecl::operator <<=

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 979 · function

```
TSharedRef<WidgetType> TSlateDecl::operator <<=(const typename WidgetType::FArguments & InArgs)
```

AST · строки 979–991

```
981 Вызывает _Widget->SWidgetConstruct(InArgs)
982 Вызывает _RequiredArgs.CallConstruct(_Widget.Get(), InArgs)
983 Если (InArgs._UpdateAttributes == ESlateAttributeInitialization::AfterConstruct)
985   Вызывает _Widget->UpdateAllAttributes()
987 Вызывает _Widget->CacheVolatility()
988 Записывает в _Widget->bIsDeclarativeSyntaxConstructionCompleted значение true
990 Возвращает MoveTemp(_Widget).ToSharedRef()
```

<a id="sym-1572432"></a>

## MakeTDecl

Source/Runtime/SlateCore/Public/Widgets/DeclarativeSyntaxSupport.h, строка 999 · function

```
TSlateDecl<WidgetType,RequiredArgsPayloadType> MakeTDecl(const ANSICHAR * InType,const ANSICHAR * InFile,int32 OnLine,RequiredArgsPayloadType && InRequiredArgs)
```

AST · строки 999–1003

```
1001 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
1002 Возвращает TSlateDecl<WidgetType, RequiredArgsPayloadType>(InType, InFile, OnLine, Forward<RequiredArgsPayloadType>(InRequiredArgs))
```

<a id="sym-1572433"></a>

## IToolTip::AsWidget

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 20 · prototype

```
TSharedRef<class SWidget> IToolTip::AsWidget()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572434"></a>

## IToolTip::GetContentWidget

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 27 · prototype

```
TSharedRef<SWidget> IToolTip::GetContentWidget()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572435"></a>

## IToolTip::SetContentWidget

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 34 · prototype

```
void IToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572436"></a>

## IToolTip::ResetContentWidget

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 39 · function

```
void IToolTip::ResetContentWidget()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1572437"></a>

## IToolTip::IsEmpty

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 46 · prototype

```
bool IToolTip::IsEmpty() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572438"></a>

## IToolTip::IsInteractive

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 53 · prototype

```
bool IToolTip::IsInteractive() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572439"></a>

## IToolTip::OnOpening

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 58 · prototype

```
void IToolTip::OnOpening()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572440"></a>

## IToolTip::OnClosed

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 63 · prototype

```
void IToolTip::OnClosed()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572441"></a>

## IToolTip::OnSetInteractiveWindowLocation

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 73 · function

```
void IToolTip::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1572442"></a>

## IToolTip::~IToolTip

Source/Runtime/SlateCore/Public/Widgets/IToolTip.h, строка 78 · prototype

```
IToolTip::~IToolTip()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572443"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 20 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1572444"></a>

## SImage::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 33 · function

```
SImage::SLATE_BEGIN_ARGS(SImage)
```

AST · строки 33–37

```
34 Инициализирует — : _Image( FCoreStyle::Get().GetDefaultBrush() ) , _ColorAndOpacity( FLinearColor::White ) , _FlipForRightToLeftFlowDirection( false )
37 Пустое тело функции.
```

<a id="sym-1572445"></a>

## SImage::SLATE_ATTRIBUTE

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 40 · prototype

```
SImage::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Image resource
```

<a id="sym-1572446"></a>

## SImage::~SImage

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 57 · prototype

```
SImage::~SImage()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568157)

<a id="sym-1572447"></a>

## SImage::Construct

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 64 · prototype

```
void SImage::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568158)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1572448"></a>

## SImage::SetColorAndOpacity

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 69 · prototype

```
void SImage::SetColorAndOpacity(TAttribute<FSlateColor> InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568161)

Комментарий исходника

```
Set the ColorAndOpacity attribute
```

<a id="sym-1572449"></a>

## SImage::SetColorAndOpacity

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 72 · prototype

```
void SImage::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568162)

Комментарий исходника

```
See the ColorAndOpacity attribute
```

<a id="sym-1572450"></a>

## SImage::SetImage

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 75 · prototype

```
void SImage::SetImage(TAttribute<const FSlateBrush * > InImage)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568163)

Комментарий исходника

```
Set the Image attribute
```

<a id="sym-1572451"></a>

## SImage::InvalidateImage

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 78 · prototype

```
void SImage::InvalidateImage()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568164)

Комментарий исходника

```
Invalidate the Image
```

<a id="sym-1572452"></a>

## SImage::SetDesiredSizeOverride

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 81 · prototype

```
void SImage::SetDesiredSizeOverride(TAttribute<TOptional<FVector2D>> InDesiredSizeOverride)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568165)

Комментарий исходника

```
Set SizeOverride attribute
```

<a id="sym-1572453"></a>

## SImage::FlipForRightToLeftFlowDirection

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 84 · prototype

```
void SImage::FlipForRightToLeftFlowDirection(bool InbFlipForRightToLeftFlowDirection)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568166)

Комментарий исходника

```
Set FlipForRightToLeftFlowDirection
```

<a id="sym-1572454"></a>

## SImage::OnPaint

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 89 · prototype

```
int32 SImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568159)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1572455"></a>

## SImage::CreateAccessibleWidget

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 91 · prototype

```
TSharedRef<FSlateAccessibleWidget> SImage::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568167)

<a id="sym-1572456"></a>

## SImage::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 96 · prototype

```
FVector2D SImage::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568160)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1572457"></a>

## SImage::GetImageAttribute

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 100 · function

```
TSlateAttributeRef<const FSlateBrush * > SImage::GetImageAttribute() const
```

AST · строки 100–100

```
100 Возвращает TSlateAttributeRef<FSlateBrush const*>(SharedThis(this), ImageAttribute)
```

<a id="sym-1572458"></a>

## SImage::GetColorAndOpacityAttribute

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 103 · function

```
TSlateAttributeRef<FSlateColor> SImage::GetColorAndOpacityAttribute() const
```

AST · строки 103–103

```
103 Возвращает TSlateAttributeRef<FSlateColor>(SharedThis(this), ColorAndOpacityAttribute)
```

<a id="sym-1572459"></a>

## SImage::GetDesiredSizeOverrideAttribute

Source/Runtime/SlateCore/Public/Widgets/Images/SImage.h, строка 106 · function

```
TSlateAttributeRef<TOptional<FVector2D>> SImage::GetDesiredSizeOverrideAttribute() const
```

AST · строки 106–106

```
106 Возвращает TSlateAttributeRef<TOptional<FVector2D>>(SharedThis(this), DesiredSizeOverrideAttribute)
```

<a id="sym-1572460"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 13 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1572461"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 23 · prototype

```
void SLayeredImage::Construct(const FArguments & InArgs,const TArray<ImageLayer> & InLayers)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568168)

Комментарий исходника

```
Constructor that adds InLayers on top of the base image
```

<a id="sym-1572462"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 26 · prototype

```
void SLayeredImage::Construct(const FArguments & InArgs,TArray<ImageLayer> && InLayers)
```

Комментарий исходника

```
Constructor that adds InLayers on top of the base image
```

<a id="sym-1572463"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 29 · prototype

```
void SLayeredImage::Construct(const FArguments & InArgs,TAttribute<const FSlateBrush * > Brush,TAttribute<FSlateColor> Color)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568170)

Комментарий исходника

```
Constructor that adds a single layer on top of the base image
```

<a id="sym-1572464"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 32 · prototype

```
void SLayeredImage::Construct(const FArguments & InArgs,int32 NumLayers=0)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568171)

Комментарий исходника

```
Constructor that adds NumLayers blank layers on top of the image for later use
```

<a id="sym-1572465"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 35 · prototype

```
void SLayeredImage::Construct(const FArguments & InArgs,const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568172)

Комментарий исходника

```
Constructor that sets the base image and any overlay layers defined in the Slate icon
```

<a id="sym-1572466"></a>

## SLayeredImage::OnPaint

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 38 · prototype

```
int32 SLayeredImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568173)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1572467"></a>

## SLayeredImage::AddLayer

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 42 · prototype

```
void SLayeredImage::AddLayer(TAttribute<const FSlateBrush * > Brush)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568174)

Комментарий исходника

```
Adds a new layer to the top of the Image given a brush and color. Use White as the default color.
```

<a id="sym-1572468"></a>

## SLayeredImage::AddLayer

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 45 · prototype

```
void SLayeredImage::AddLayer(TAttribute<const FSlateBrush * > Brush,TAttribute<FSlateColor> Color)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568175)

Комментарий исходника

```
Adds a new layer to the top of the Image given a brush and color
```

<a id="sym-1572469"></a>

## SLayeredImage::SetFromSlateIcon

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 48 · prototype

```
void SLayeredImage::SetFromSlateIcon(const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568176)

Комментарий исходника

```
Sets the base image and any overlay layers defined in the Slate icon. Note: removes all layers
```

<a id="sym-1572470"></a>

## SLayeredImage::RemoveAllLayers

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 51 · prototype

```
void SLayeredImage::RemoveAllLayers()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568177)

Комментарий исходника

```
Removes all layers
```

<a id="sym-1572471"></a>

## SLayeredImage::GetNumLayers

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 54 · prototype

```
int32 SLayeredImage::GetNumLayers() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568178)

Комментарий исходника

```
Returns the total number of layers, including the base image.
```

<a id="sym-1572472"></a>

## SLayeredImage::IsValidIndex

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 57 · prototype

```
bool SLayeredImage::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568179)

Комментарий исходника

```
Determines whether a Layer exists at the given index
```

<a id="sym-1572473"></a>

## SLayeredImage::SetLayerBrush

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 60 · prototype

```
void SLayeredImage::SetLayerBrush(int32 Index,TAttribute<const FSlateBrush * > Brush)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568180)

Комментарий исходника

```
Sets the brush for a given layer, if it exists
```

<a id="sym-1572474"></a>

## SLayeredImage::SetLayerColor

Source/Runtime/SlateCore/Public/Widgets/Images/SLayeredImage.h, строка 63 · prototype

```
void SLayeredImage::SetLayerColor(int32 Index,TAttribute<FSlateColor> Color)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568181)

Комментарий исходника

```
Sets the color for a given layer, if it exists.
```

<a id="sym-1572475"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SlateCore/Public/Widgets/InvalidateWidgetReason.h, строка 71 · prototype

```
ENUM_CLASS_FLAGS(EInvalidateWidgetReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1572476"></a>

## LexTryParseString

Source/Runtime/SlateCore/Public/Widgets/InvalidateWidgetReason.h, строка 74 · prototype

```
bool LexTryParseString(EInvalidateWidgetReason & OutMode,const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568182)

<a id="sym-1572477"></a>

## LexFromString

Source/Runtime/SlateCore/Public/Widgets/InvalidateWidgetReason.h, строка 75 · prototype

```
void LexFromString(EInvalidateWidgetReason & OutMode,const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568184)

<a id="sym-1572478"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 26 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1572479"></a>

## SBoxPanel::TSlot::TSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 51 · function

```
SBoxPanel::TSlot::TSlot()
```

AST · строки 51–55

```
52 Инициализирует — : TBasicLayoutWidgetSlot<SlotType>(HAlign_Fill, VAlign_Fill) , TResizingWidgetSlotMixin<SlotType>()
54 Пустое тело функции.
```

<a id="sym-1572480"></a>

## SBoxPanel::TSlot::Construct

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 58 · function

```
void SBoxPanel::TSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

AST · строки 58–62

```
60 Вызывает TBasicLayoutWidgetSlot<SlotType>::Construct(SlotOwner, MoveTemp(InArgs))
61 Вызывает TResizingWidgetSlotMixin<SlotType>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1572481"></a>

## SBoxPanel::TSlot::RegisterAttributes

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 64 · function

```
void SBoxPanel::TSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

AST · строки 64–68

```
66 Вызывает TBasicLayoutWidgetSlot<SlotType>::RegisterAttributes(AttributeInitializer)
67 Вызывает TResizingWidgetSlotMixin<SlotType>::RegisterAttributesMixin(AttributeInitializer)
```

<a id="sym-1572482"></a>

## SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 81 · function

```
SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(TUniquePtr<SlotType> InSlot,TPanelChildren<FSlot> & InChildren,int32 InIndex)
```

AST · строки 81–86

```
82 Инициализирует — : SlotType::FSlotArguments(MoveTemp(InSlot)) , Children(InChildren) , Index(InIndex)
85 Пустое тело функции.
```

<a id="sym-1572483"></a>

## SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 88 · prototype

```
SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments()
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572484"></a>

## SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 89 · prototype

```
SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(const FScopedWidgetSlotArguments &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1572485"></a>

## SBoxPanel::FScopedWidgetSlotArguments::operator =

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 90 · prototype

```
FScopedWidgetSlotArguments & SBoxPanel::FScopedWidgetSlotArguments::operator =(const FScopedWidgetSlotArguments &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1572486"></a>

## SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 91 · prototype

```
SBoxPanel::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(FScopedWidgetSlotArguments &&)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572487"></a>

## SBoxPanel::FScopedWidgetSlotArguments::operator =

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 92 · prototype

```
FScopedWidgetSlotArguments & SBoxPanel::FScopedWidgetSlotArguments::operator =(FScopedWidgetSlotArguments &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1572488"></a>

## SBoxPanel::FScopedWidgetSlotArguments::~FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 94 · function

```
SBoxPanel::FScopedWidgetSlotArguments::~FScopedWidgetSlotArguments()
```

AST · строки 94–108

```
96 Если (this->GetSlot())
98   Объявляет — SBoxPanel::FSlot::FSlotArguments* SelfAsBaseSlot = static_cast<SBoxPanel::FSlot::FSlotArguments*>(static_cast<FSlotBase::FSlotArguments*>(this));
99   Если (Index == INDEX_NONE)
101     Вызывает Children.AddSlot(MoveTemp(*SelfAsBaseSlot))
103   Иначе
105     Вызывает Children.InsertSlot(MoveTemp(*SelfAsBaseSlot), Index)
```

<a id="sym-1572489"></a>

## SBoxPanel::RemoveSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 121 · prototype

```
int32 SBoxPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568204)

Комментарий исходника

```
Removes a slot from this box panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The index in the children array where the slot was removed and -1 if no slot was found matching the widget
```

<a id="sym-1572490"></a>

## SBoxPanel::ClearChildren

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 124 · prototype

```
void SBoxPanel::ClearChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568205)

Комментарий исходника

```
Removes all children from the box.
```

<a id="sym-1572491"></a>

## SBoxPanel::NumSlots

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 127 · function

```
int32 SBoxPanel::NumSlots() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает Children.Num()
```

<a id="sym-1572492"></a>

## SBoxPanel::IsValidSlotIndex

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 130 · function

```
bool SBoxPanel::IsValidSlotIndex(int32 Index) const
```

Возвращает результат Children.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает Children.IsValidIndex(Index)
```

<a id="sym-1572493"></a>

## SBoxPanel::OnArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 134 · prototype

```
void SBoxPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568199)

<a id="sym-1572494"></a>

## SBoxPanel::GetChildren

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 135 · prototype

```
FChildren * SBoxPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568203)

<a id="sym-1572495"></a>

## SBoxPanel::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 138 · prototype

```
FVector2D SBoxPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568202)

<a id="sym-1572496"></a>

## SBoxPanel::SBoxPanel

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 142 · prototype

```
SBoxPanel::SBoxPanel()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568207)

<a id="sym-1572497"></a>

## SBoxPanel::SBoxPanel

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 144 · prototype

```
SBoxPanel::SBoxPanel(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568208)

Комментарий исходника

```
A Box Panel's orientation.
```

<a id="sym-1572498"></a>

## SBoxPanel::~SBoxPanel

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 145 · prototype

```
SBoxPanel::~SBoxPanel()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568209)

<a id="sym-1572499"></a>

## SBoxPanel::SetOrientation

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 148 · prototype

```
void SBoxPanel::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568206)

Комментарий исходника

```
Set the orientation of the Box. It will do a full invalidation of the widget.
```

<a id="sym-1572500"></a>

## SBoxPanel::GetOrientation

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 149 · function

```
EOrientation SBoxPanel::GetOrientation() const
```

AST · строки 149–152

```
151 Возвращает Orientation
```

<a id="sym-1572501"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 166 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–166

```
166 Возвращает true
```

<a id="sym-1572502"></a>

## SHorizontalBox::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 177 · function

```
SHorizontalBox::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,SBoxPanel::TSlot<FSlot>)
```

Границы Ctags · строки 177–185

```
183 Записывает в _SizeParam значение FAuto()
184 Возвращает Me()
```

<a id="sym-1572503"></a>

## SHorizontalBox::FSlot::FillWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 192 · function

```
FSlotArguments & SHorizontalBox::FSlot::FillWidth(TAttribute<float> InStretchCoefficient)
```

Границы Ctags · строки 192–196

```
194 Записывает в _SizeParam значение FStretch(MoveTemp(InStretchCoefficient))
195 Возвращает Me()
```

<a id="sym-1572504"></a>

## SHorizontalBox::FSlot::FillContentWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 204 · function

```
FSlotArguments & SHorizontalBox::FSlot::FillContentWidth(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

Границы Ctags · строки 204–208

```
206 Записывает в _SizeParam значение FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
207 Возвращает Me()
```

<a id="sym-1572505"></a>

## SHorizontalBox::FSlot::MinWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 211 · function

```
FSlotArguments & SHorizontalBox::FSlot::MinWidth(TAttribute<float> InMinWidth)
```

Границы Ctags · строки 211–215

```
213 Записывает в _MinSize значение MoveTemp(InMinWidth)
214 Возвращает Me()
```

<a id="sym-1572506"></a>

## SHorizontalBox::FSlot::MaxWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 218 · function

```
FSlotArguments & SHorizontalBox::FSlot::MaxWidth(TAttribute<float> InMaxWidth)
```

Границы Ctags · строки 218–222

```
220 Записывает в _MaxSize значение MoveTemp(InMaxWidth)
221 Возвращает Me()
```

<a id="sym-1572507"></a>

## SHorizontalBox::FSlot::SLATE_SLOT_END_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 223 · function

```
SHorizontalBox::FSlot::SLATE_SLOT_END_ARGS()
```

Передаёт управление SetSizeToAuto без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 223–231

```
230 Вызывает SetSizeToAuto()
```

<a id="sym-1572508"></a>

## SHorizontalBox::FSlot::SetFillWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 238 · function

```
void SHorizontalBox::FSlot::SetFillWidth(TAttribute<float> InStretchCoefficient)
```

AST · строки 238–241

```
240 Вызывает SetSizeToStretch(MoveTemp(InStretchCoefficient))
```

<a id="sym-1572509"></a>

## SHorizontalBox::FSlot::SetFillContentWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 249 · function

```
void SHorizontalBox::FSlot::SetFillContentWidth(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

AST · строки 249–252

```
251 Вызывает SetSizeToStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
```

<a id="sym-1572510"></a>

## SHorizontalBox::FSlot::SetMinWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 255 · function

```
void SHorizontalBox::FSlot::SetMinWidth(TAttribute<float> InMinWidth)
```

AST · строки 255–258

```
257 Вызывает SetMinSize(MoveTemp(InMinWidth))
```

<a id="sym-1572511"></a>

## SHorizontalBox::FSlot::SetMaxWidth

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 261 · function

```
void SHorizontalBox::FSlot::SetMaxWidth(TAttribute<float> InMaxWidth)
```

AST · строки 261–264

```
263 Вызывает SetMaxSize(MoveTemp(InMaxWidth))
```

<a id="sym-1572512"></a>

## SHorizontalBox::FSlot::Construct

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 266 · function

```
void SHorizontalBox::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

AST · строки 266–269

```
268 Вызывает SBoxPanel::TSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1572513"></a>

## SHorizontalBox::Slot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 272 · function

```
FSlot::FSlotArguments SHorizontalBox::Slot()
```

AST · строки 272–275

```
274 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1572514"></a>

## SHorizontalBox::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 277 · function

```
SHorizontalBox::SLATE_BEGIN_ARGS(SHorizontalBox)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1572515"></a>

## SHorizontalBox::AddSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 285 · function

```
FScopedWidgetSlotArguments SHorizontalBox::AddSlot()
```

Возвращает результат InsertSlot с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает InsertSlot(INDEX_NONE)
```

<a id="sym-1572516"></a>

## SHorizontalBox::InsertSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 290 · function

```
FScopedWidgetSlotArguments SHorizontalBox::InsertSlot(int32 Index=INDEX_NONE)
```

AST · строки 290–293

```
292 Возвращает FScopedWidgetSlotArguments(MakeUnique<FSlot>(), this->Children, Index)
```

<a id="sym-1572517"></a>

## SHorizontalBox::GetSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 295 · prototype

```
FSlot & SHorizontalBox::GetSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568193)

<a id="sym-1572518"></a>

## SHorizontalBox::GetSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 296 · prototype

```
const FSlot & SHorizontalBox::GetSlot(int32 SlotIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1572519"></a>

## SHorizontalBox::SHorizontalBox

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 298 · function

```
FORCENOINLINE SHorizontalBox::SHorizontalBox()
```

Границы Ctags · строки 298–303

```
301 Вызывает SetCanTick(false)
302 Записывает в bCanSupportFocus значение false
```

<a id="sym-1572520"></a>

## SHorizontalBox::Construct

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 310 · prototype

```
void SHorizontalBox::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1572521"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 317 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–317

```
317 Возвращает true
```

<a id="sym-1572522"></a>

## SVerticalBox::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 328 · function

```
SVerticalBox::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,SBoxPanel::TSlot<FSlot>)
```

Границы Ctags · строки 328–337

```
335 Записывает в _SizeParam значение FAuto()
336 Возвращает Me()
```

<a id="sym-1572523"></a>

## SVerticalBox::FSlot::FillHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 344 · function

```
FSlotArguments & SVerticalBox::FSlot::FillHeight(TAttribute<float> InStretchCoefficient)
```

Границы Ctags · строки 344–348

```
346 Записывает в _SizeParam значение FStretch(MoveTemp(InStretchCoefficient))
347 Возвращает Me()
```

<a id="sym-1572524"></a>

## SVerticalBox::FSlot::FillContentHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 356 · function

```
FSlotArguments & SVerticalBox::FSlot::FillContentHeight(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

Границы Ctags · строки 356–360

```
358 Записывает в _SizeParam значение FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
359 Возвращает Me()
```

<a id="sym-1572525"></a>

## SVerticalBox::FSlot::MinHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 363 · function

```
FSlotArguments & SVerticalBox::FSlot::MinHeight(TAttribute<float> InMinHeight)
```

Границы Ctags · строки 363–367

```
365 Записывает в _MinSize значение MoveTemp(InMinHeight)
366 Возвращает Me()
```

<a id="sym-1572526"></a>

## SVerticalBox::FSlot::MaxHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 370 · function

```
FSlotArguments & SVerticalBox::FSlot::MaxHeight(TAttribute<float> InMaxHeight)
```

Границы Ctags · строки 370–374

```
372 Записывает в _MaxSize значение MoveTemp(InMaxHeight)
373 Возвращает Me()
```

<a id="sym-1572527"></a>

## SVerticalBox::FSlot::SLATE_SLOT_END_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 375 · function

```
SVerticalBox::FSlot::SLATE_SLOT_END_ARGS()
```

Передаёт управление SetSizeToAuto без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 375–383

```
382 Вызывает SetSizeToAuto()
```

<a id="sym-1572528"></a>

## SVerticalBox::FSlot::SetFillHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 390 · function

```
void SVerticalBox::FSlot::SetFillHeight(TAttribute<float> InStretchCoefficient)
```

AST · строки 390–393

```
392 Вызывает SetSizeToStretch(MoveTemp(InStretchCoefficient))
```

<a id="sym-1572529"></a>

## SVerticalBox::FSlot::SetFillContentHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 401 · function

```
void SVerticalBox::FSlot::SetFillContentHeight(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

AST · строки 401–404

```
403 Вызывает SetSizeToStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
```

<a id="sym-1572530"></a>

## SVerticalBox::FSlot::SetMinHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 407 · function

```
void SVerticalBox::FSlot::SetMinHeight(TAttribute<float> InMinHeight)
```

AST · строки 407–410

```
409 Вызывает SetMinSize(MoveTemp(InMinHeight))
```

<a id="sym-1572531"></a>

## SVerticalBox::FSlot::SetMaxHeight

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 413 · function

```
void SVerticalBox::FSlot::SetMaxHeight(TAttribute<float> InMaxHeight)
```

AST · строки 413–416

```
415 Вызывает SetMaxSize(MoveTemp(InMaxHeight))
```

<a id="sym-1572532"></a>

## SVerticalBox::FSlot::Construct

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 418 · function

```
void SVerticalBox::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

AST · строки 418–421

```
420 Вызывает SBoxPanel::TSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1572533"></a>

## SVerticalBox::Slot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 424 · function

```
FSlot::FSlotArguments SVerticalBox::Slot()
```

AST · строки 424–427

```
426 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1572534"></a>

## SVerticalBox::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 430 · function

```
SVerticalBox::SLATE_BEGIN_ARGS(SVerticalBox)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1572535"></a>

## SVerticalBox::AddSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 438 · function

```
FScopedWidgetSlotArguments SVerticalBox::AddSlot()
```

Возвращает результат InsertSlot с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает InsertSlot(INDEX_NONE)
```

<a id="sym-1572536"></a>

## SVerticalBox::InsertSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 443 · function

```
FScopedWidgetSlotArguments SVerticalBox::InsertSlot(int32 Index=INDEX_NONE)
```

AST · строки 443–446

```
445 Возвращает FScopedWidgetSlotArguments(MakeUnique<FSlot>(), this->Children, Index)
```

<a id="sym-1572537"></a>

## SVerticalBox::GetSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 448 · prototype

```
FSlot & SVerticalBox::GetSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568195)

<a id="sym-1572538"></a>

## SVerticalBox::GetSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 449 · prototype

```
const FSlot & SVerticalBox::GetSlot(int32 SlotIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1572539"></a>

## SVerticalBox::SVerticalBox

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 451 · function

```
FORCENOINLINE SVerticalBox::SVerticalBox()
```

Границы Ctags · строки 451–456

```
454 Вызывает SetCanTick(false)
455 Записывает в bCanSupportFocus значение false
```

<a id="sym-1572540"></a>

## SVerticalBox::Construct

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 463 · prototype

```
void SVerticalBox::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1572541"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 470 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 470–470

```
470 Возвращает true
```

<a id="sym-1572542"></a>

## SStackBox::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 481 · function

```
SStackBox::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,SBoxPanel::TSlot<FSlot>)
```

Границы Ctags · строки 481–489

```
487 Записывает в _SizeParam значение FAuto()
488 Возвращает Me()
```

<a id="sym-1572543"></a>

## SStackBox::FSlot::FillSize

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 496 · function

```
FSlotArguments & SStackBox::FSlot::FillSize(TAttribute<float> InStretchCoefficient)
```

Границы Ctags · строки 496–500

```
498 Записывает в _SizeParam значение FStretch(MoveTemp(InStretchCoefficient))
499 Возвращает Me()
```

<a id="sym-1572544"></a>

## SStackBox::FSlot::FillContentSize

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 508 · function

```
FSlotArguments & SStackBox::FSlot::FillContentSize(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

Границы Ctags · строки 508–512

```
510 Записывает в _SizeParam значение FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
511 Возвращает Me()
```

<a id="sym-1572545"></a>

## SStackBox::FSlot::MinSize

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 515 · function

```
FSlotArguments & SStackBox::FSlot::MinSize(TAttribute<float> InMinHeight)
```

Границы Ctags · строки 515–519

```
517 Записывает в _MinSize значение MoveTemp(InMinHeight)
518 Возвращает Me()
```

<a id="sym-1572546"></a>

## SStackBox::FSlot::MaxSize

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 522 · function

```
FSlotArguments & SStackBox::FSlot::MaxSize(TAttribute<float> InMaxHeight)
```

Границы Ctags · строки 522–526

```
524 Записывает в _MaxSize значение MoveTemp(InMaxHeight)
525 Возвращает Me()
```

<a id="sym-1572547"></a>

## SStackBox::FSlot::SLATE_SLOT_END_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 527 · function

```
SStackBox::FSlot::SLATE_SLOT_END_ARGS()
```

Границы Ctags · строки 527–532

```
531 Вызывает SBoxPanel::TSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1572548"></a>

## SStackBox::Slot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 535 · function

```
FSlot::FSlotArguments SStackBox::Slot()
```

AST · строки 535–538

```
537 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1572549"></a>

## SStackBox::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 541 · function

```
SStackBox::SLATE_BEGIN_ARGS(SStackBox)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 541–544

```
543 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1572550"></a>

## SStackBox::AddSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 550 · function

```
FScopedWidgetSlotArguments SStackBox::AddSlot()
```

Возвращает результат InsertSlot с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает InsertSlot(INDEX_NONE)
```

<a id="sym-1572551"></a>

## SStackBox::InsertSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 555 · function

```
FScopedWidgetSlotArguments SStackBox::InsertSlot(int32 Index=INDEX_NONE)
```

AST · строки 555–558

```
557 Возвращает FScopedWidgetSlotArguments(MakeUnique<FSlot>(), this->Children, Index)
```

<a id="sym-1572552"></a>

## SStackBox::GetSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 560 · prototype

```
FSlot & SStackBox::GetSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568197)

<a id="sym-1572553"></a>

## SStackBox::GetSlot

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 561 · prototype

```
const FSlot & SStackBox::GetSlot(int32 SlotIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1572554"></a>

## SStackBox::SStackBox

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 563 · function

```
FORCENOINLINE SStackBox::SStackBox()
```

AST · строки 563–567

```
565 Вызывает SetCanTick(false)
566 Записывает в bCanSupportFocus значение false
```

<a id="sym-1572555"></a>

## SStackBox::Construct

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 574 · prototype

```
void SStackBox::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1572556"></a>

## FDragAndDropVerticalBoxOp::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 583 · prototype

```
FDragAndDropVerticalBoxOp::DRAG_DROP_OPERATOR_TYPE(FDragAndDropVerticalBoxOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1572557"></a>

## FDragAndDropVerticalBoxOp::~FDragAndDropVerticalBoxOp

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 589 · prototype

```
FDragAndDropVerticalBoxOp::~FDragAndDropVerticalBoxOp()
```

Явное объявление · строки 589–589

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572558"></a>

## SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 605 · prototype

```
SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_FourParams(FReply,FOnDragAndDropVerticalBoxDragDetected,const FGeometry &,const FPointerEvent &,int32,SVerticalBox::FSlot *)
```

Явное объявление · строки 605–605

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDragAndDropVerticalBoxDragDetected,const FGeometry &,const FPointerEvent &,int32,SVerticalBox::FSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1572559"></a>

## SDragAndDropVerticalBox::DECLARE_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 607 · prototype

```
SDragAndDropVerticalBox::DECLARE_DELEGATE_OneParam(FOnDragAndDropVerticalBoxDragLeave,FDragDropEvent const &)
```

Явное объявление · строки 607–607

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDragAndDropVerticalBoxDragLeave,FDragDropEvent const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1572560"></a>

## SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 608 · prototype

```
SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnDragAndDropVerticalBoxDrop,FDragDropEvent const &)
```

Явное объявление · строки 608–608

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDragAndDropVerticalBoxDrop,FDragDropEvent const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1572561"></a>

## SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 611 · prototype

```
SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_ThreeParams(TOptional<EItemDropZone>,FOnCanAcceptDrop,const FDragDropEvent &,SDragAndDropVerticalBox::EItemDropZone,SVerticalBox::FSlot *)
```

Явное объявление · строки 611–611

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FOnCanAcceptDrop,const FDragDropEvent &,SDragAndDropVerticalBox::EItemDropZone,SVerticalBox::FSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1572562"></a>

## SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 613 · prototype

```
SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_FourParams(TOptional<EItemDropZone>,FOnCanAcceptDropAdvanced,const FDragDropEvent &,SDragAndDropVerticalBox::EItemDropZone,int32,SVerticalBox::FSlot *)
```

Явное объявление · строки 613–613

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FOnCanAcceptDropAdvanced,const FDragDropEvent &,SDragAndDropVerticalBox::EItemDropZone,int32,SVerticalBox::FSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1572563"></a>

## SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 615 · prototype

```
SDragAndDropVerticalBox::DECLARE_DELEGATE_RetVal_FourParams(FReply,FOnAcceptDrop,const FDragDropEvent &,SDragAndDropVerticalBox::EItemDropZone,int32,SVerticalBox::FSlot *)
```

Явное объявление · строки 615–615

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnAcceptDrop,const FDragDropEvent &,SDragAndDropVerticalBox::EItemDropZone,int32,SVerticalBox::FSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1572564"></a>

## SDragAndDropVerticalBox::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 617 · function

```
SDragAndDropVerticalBox::SLATE_BEGIN_ARGS(SDragAndDropVerticalBox)
```

AST · строки 617–618

```
618 Пустое тело функции.
```

<a id="sym-1572565"></a>

## SDragAndDropVerticalBox::ConvertCanAcceptDropFn

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 622 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnCanAcceptDropAdvanced SDragAndDropVerticalBox::ConvertCanAcceptDropFn(const FOnCanAcceptDrop & LegacyDelegate)
```

AST · строки 622–633

```
624 Возвращает FOnCanAcceptDropAdvanced::CreateLambda([LegacyDelegate](const FDragDropEvent& Event, SDragAndDropVerticalBox::EItemDropZone DropZone, int32 SlotIndex, SVerticalBox::FSlot* Slot) { if (LegacyDelegate.IsBound()) { return LegacyDelegate.Execute(Event, DropZone, Slot); } return TOptional<EItemDropZone>(); })
```

<a id="sym-1572566"></a>

## SDragAndDropVerticalBox::ConvertCanAcceptDropFn::__anon1851661f0102

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 625 · function

```
SDragAndDropVerticalBox::ConvertCanAcceptDropFn::__anon1851661f0102(const FDragDropEvent& Event, SDragAndDropVerticalBox::EItemDropZone DropZone, int32 SlotIndex, SVerticalBox::FSlot* Slot)
```

Лямбда AST · строки 625–632

```
624 Захват лямбды — [LegacyDelegate]
626 Если (LegacyDelegate.IsBound())
628   Возвращает LegacyDelegate.Execute(Event, DropZone, Slot)
631 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1572567"></a>

## SDragAndDropVerticalBox::SLATE_EVENT

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 645 · prototype

```
SDragAndDropVerticalBox::SLATE_EVENT(FOnCanAcceptDropAdvanced,OnCanAcceptDropAdvanced)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Handle this event to determine whether a drag and drop operation can be executed on top of the target row widget.
Most commonly, this is used for previewing re-ordering and re-organization operations in lists or trees.
e.g. A user is dragging one item into a different spot in the list or tree.
     This delegate will be called to figure out if we should give visual feedback on whether an item will
     successfully drop into the list.
```

<a id="sym-1572568"></a>

## SDragAndDropVerticalBox::SetDropIndicator_Above

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 665 · function

```
SDragAndDropVerticalBox & SDragAndDropVerticalBox::SetDropIndicator_Above(const FSlateBrush & InValue)
```

Границы Ctags · строки 665–665

```
665 Записывает в DropIndicator_Above значение InValue
665 Возвращает *this
```

<a id="sym-1572569"></a>

## SDragAndDropVerticalBox::SetDropIndicator_Below

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 666 · function

```
SDragAndDropVerticalBox & SDragAndDropVerticalBox::SetDropIndicator_Below(const FSlateBrush & InValue)
```

Границы Ctags · строки 666–666

```
666 Записывает в DropIndicator_Below значение InValue
666 Возвращает *this
```

<a id="sym-1572570"></a>

## SDragAndDropVerticalBox::OnMouseButtonDown

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 669 · prototype

```
FReply SDragAndDropVerticalBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568211)

Комментарий исходника

```
Drag detection and handling
```

<a id="sym-1572571"></a>

## SDragAndDropVerticalBox::OnDragDetected

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 671 · prototype

```
FReply SDragAndDropVerticalBox::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568212)

<a id="sym-1572572"></a>

## SDragAndDropVerticalBox::OnDragEnter

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 672 · prototype

```
void SDragAndDropVerticalBox::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568213)

<a id="sym-1572573"></a>

## SDragAndDropVerticalBox::OnDragLeave

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 673 · prototype

```
void SDragAndDropVerticalBox::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568214)

<a id="sym-1572574"></a>

## SDragAndDropVerticalBox::OnDragOver

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 674 · prototype

```
FReply SDragAndDropVerticalBox::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568216)

<a id="sym-1572575"></a>

## SDragAndDropVerticalBox::OnDrop

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 675 · prototype

```
FReply SDragAndDropVerticalBox::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568217)

<a id="sym-1572576"></a>

## SDragAndDropVerticalBox::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 677 · prototype

```
int32 SDragAndDropVerticalBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568218)

<a id="sym-1572577"></a>

## SDragAndDropVerticalBox::ZoneFromPointerPosition

Source/Runtime/SlateCore/Public/Widgets/SBoxPanel.h, строка 710 · prototype

```
EItemDropZone SDragAndDropVerticalBox::ZoneFromPointerPosition(FVector2f LocalPointerPos,const FGeometry & CurrentGeometry,const FGeometry & StartGeometry) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568215)

Комментарий исходника

```
@return the zone (above, below) based on where the user is hovering over
```

<a id="sym-1572578"></a>

## SCompoundWidget::GetContentScale

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 32 · function

```
FVector2D SCompoundWidget::GetContentScale() const
```

Возвращает результат ContentScaleAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ContentScaleAttribute.Get()
```

<a id="sym-1572579"></a>

## SCompoundWidget::SetContentScale

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 42 · function

```
void SCompoundWidget::SetContentScale(TAttribute<FVector2D> InContentScale)
```

AST · строки 42–45

```
44 Вызывает ContentScaleAttribute.Assign(*this, MoveTemp(InContentScale))
```

<a id="sym-1572580"></a>

## SCompoundWidget::GetColorAndOpacity

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 50 · function

```
FLinearColor SCompoundWidget::GetColorAndOpacity() const
```

Возвращает результат ColorAndOpacityAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает ColorAndOpacityAttribute.Get()
```

<a id="sym-1572581"></a>

## SCompoundWidget::SetColorAndOpacity

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 60 · function

```
void SCompoundWidget::SetColorAndOpacity(TAttribute<FLinearColor> InColorAndOpacity)
```

AST · строки 60–63

```
62 Вызывает ColorAndOpacityAttribute.Assign(*this, MoveTemp(InColorAndOpacity))
```

<a id="sym-1572582"></a>

## SCompoundWidget::SetForegroundColor

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 70 · function

```
void SCompoundWidget::SetForegroundColor(TAttribute<FSlateColor> InForegroundColor)
```

AST · строки 70–73

```
72 Вызывает ForegroundColorAttribute.Assign(*this, MoveTemp(InForegroundColor))
```

<a id="sym-1572583"></a>

## SCompoundWidget::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 78 · prototype

```
int32 SCompoundWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568220)

Комментарий исходника

```
SWidgetOverrides
```

<a id="sym-1572584"></a>

## SCompoundWidget::GetChildren

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 79 · prototype

```
FChildren * SCompoundWidget::GetChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568221)

<a id="sym-1572585"></a>

## SCompoundWidget::OnArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 80 · prototype

```
void SCompoundWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568223)

<a id="sym-1572586"></a>

## SCompoundWidget::GetForegroundColor

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 81 · prototype

```
FSlateColor SCompoundWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568224)

<a id="sym-1572587"></a>

## SCompoundWidget::SetVisibility

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 84 · prototype

```
void SCompoundWidget::SetVisibility(TAttribute<EVisibility> InVisibility)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568227)

<a id="sym-1572588"></a>

## SCompoundWidget::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 88 · prototype

```
FVector2D SCompoundWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568222)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1572589"></a>

## SCompoundWidget::GetContentScaleAttribute

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 92 · function

```
TSlateAttributeRef<FVector2D> SCompoundWidget::GetContentScaleAttribute() const
```

AST · строки 92–92

```
92 Возвращает TSlateAttributeRef<FVector2D>(SharedThis(this), ContentScaleAttribute)
```

<a id="sym-1572590"></a>

## SCompoundWidget::GetColorAndOpacityAttribute

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 95 · function

```
TSlateAttributeRef<FLinearColor> SCompoundWidget::GetColorAndOpacityAttribute() const
```

AST · строки 95–95

```
95 Возвращает TSlateAttributeRef<FLinearColor>{SharedThis(this), ColorAndOpacityAttribute}
```

<a id="sym-1572591"></a>

## SCompoundWidget::GetForegroundColorAttribute

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 98 · function

```
TSlateAttributeRef<FSlateColor> SCompoundWidget::GetForegroundColorAttribute() const
```

AST · строки 98–98

```
98 Возвращает TSlateAttributeRef<FSlateColor>{SharedThis(this), ForegroundColorAttribute}
```

<a id="sym-1572592"></a>

## SCompoundWidget::SCompoundWidget

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 103 · prototype

```
SCompoundWidget::SCompoundWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568225)

Комментарий исходника

```
Disallow public construction
```

<a id="sym-1572593"></a>

## SCompoundWidget::~SCompoundWidget

Source/Runtime/SlateCore/Public/Widgets/SCompoundWidget.h, строка 104 · prototype

```
SCompoundWidget::~SCompoundWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568226)

<a id="sym-1572594"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1572595"></a>

## SLeafWidget::SLeafWidget

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 31 · prototype

```
SLeafWidget::SLeafWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568228)

<a id="sym-1572596"></a>

## SLeafWidget::~SLeafWidget

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 33 · prototype

```
SLeafWidget::~SLeafWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568229)

<a id="sym-1572597"></a>

## SLeafWidget::SetVisibility

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 35 · prototype

```
void SLeafWidget::SetVisibility(TAttribute<EVisibility> InVisibility)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568230)

<a id="sym-1572598"></a>

## SLeafWidget::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 51 · prototype

```
int32 SLeafWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572599"></a>

## SLeafWidget::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 60 · prototype

```
FVector2D SLeafWidget::ComputeDesiredSize(float) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572600"></a>

## SLeafWidget::GetChildren

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 67 · prototype

```
FChildren * SLeafWidget::GetChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568231)

Комментарий исходника

```
Overwritten from SWidget.

Leaf widgets never have children.
```

<a id="sym-1572601"></a>

## SLeafWidget::OnArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SLeafWidget.h, строка 69 · prototype

```
void SLeafWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568232)

<a id="sym-1572602"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 25 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1572603"></a>

## SOverlay::FOverlaySlot::FOverlaySlot

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 52 · function

```
SOverlay::FOverlaySlot::FOverlaySlot(int32 InZOrder)
```

AST · строки 52–55

```
53 Инициализирует — : TBasicLayoutWidgetSlot<FOverlaySlot>(HAlign_Fill, VAlign_Fill) , ZOrder(InZOrder)
55 Пустое тело функции.
```

<a id="sym-1572604"></a>

## SOverlay::FOverlaySlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 57 · prototype

```
SOverlay::FOverlaySlot::SLATE_SLOT_BEGIN_ARGS(FOverlaySlot,TBasicLayoutWidgetSlot<FOverlaySlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1572605"></a>

## SOverlay::FOverlaySlot::GetZOrder

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 63 · function

```
int32 SOverlay::FOverlaySlot::GetZOrder() const
```

AST · строки 63–66

```
65 Возвращает ZOrder
```

<a id="sym-1572606"></a>

## SOverlay::FOverlaySlot::SetZOrder

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 68 · prototype

```
UE_API void SOverlay::FOverlaySlot::SetZOrder(int32 InOrder)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568248)

<a id="sym-1572607"></a>

## SOverlay::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 78 · function

```
SOverlay::SLATE_BEGIN_ARGS(SOverlay)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1572608"></a>

## SOverlay::SLATE_SLOT_ARGUMENT

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 82 · prototype

```
SOverlay::SLATE_SLOT_ARGUMENT(SOverlay::FOverlaySlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1572609"></a>

## SOverlay::~SOverlay

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 86 · prototype

```
SOverlay::~SOverlay()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568250)

<a id="sym-1572610"></a>

## SOverlay::Construct

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 93 · prototype

```
void SOverlay::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget.

@param	InArgs	The declaration data for this widget
```

<a id="sym-1572611"></a>

## SOverlay::GetNumWidgets

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 96 · prototype

```
int32 SOverlay::GetNumWidgets() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568263)

Комментарий исходника

```
Returns the number of child widgets
```

<a id="sym-1572612"></a>

## SOverlay::RemoveSlot

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 103 · prototype

```
bool SOverlay::RemoveSlot(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568264)

Комментарий исходника

```
Removes a widget from this overlay.

@param	Widget	The widget content to remove
```

<a id="sym-1572613"></a>

## SOverlay::AddSlot

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 107 · prototype

```
FScopedWidgetSlotArguments SOverlay::AddSlot(int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568258)

Комментарий исходника

```
Adds a slot at the specified location (ignores Z-order)
```

<a id="sym-1572614"></a>

## SOverlay::HasSlotWithZOrder

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 110 · prototype

```
bool SOverlay::HasSlotWithZOrder(int32 ZOrder) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568259)

Комментарий исходника

```
Returns true if there is a child slot with the specified z-order
```

<a id="sym-1572615"></a>

## SOverlay::RemoveSlot

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 113 · prototype

```
void SOverlay::RemoveSlot(int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568261)

Комментарий исходника

```
Removes a slot at the specified location
```

<a id="sym-1572616"></a>

## SOverlay::ClearChildren

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 116 · prototype

```
void SOverlay::ClearChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568262)

Комментарий исходника

```
Removes all children from the overlay
```

<a id="sym-1572617"></a>

## SOverlay::Slot

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 122 · prototype

```
FOverlaySlot::FSlotArguments SOverlay::Slot(int32 ZOrder=0)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568251)

Комментарий исходника

```
@param ZOrder Default z-order of the slot
@return a new slot. Slots contain children for SOverlay
```

<a id="sym-1572618"></a>

## SOverlay::OnArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 125 · prototype

```
void SOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568254)

Комментарий исходника

```
~ Begin of SWidget interface
```

<a id="sym-1572619"></a>

## SOverlay::GetChildren

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 126 · prototype

```
FChildren * SOverlay::GetChildren()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568256)

<a id="sym-1572620"></a>

## SOverlay::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 127 · prototype

```
int32 SOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568257)

<a id="sym-1572621"></a>

## SOverlay::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 132 · prototype

```
FVector2D SOverlay::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568255)

Комментарий исходника

```
~ Begin SWidget overrides.
```

<a id="sym-1572622"></a>

## SOverlay::GetChildIndexByZOrder

Source/Runtime/SlateCore/Public/Widgets/SOverlay.h, строка 136 · prototype

```
int32 SOverlay::GetChildIndexByZOrder(int32 ZOrder) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568260)

Комментарий исходника

```
Returns the index of the child slot at the specified z-order
```

<a id="sym-1572623"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1572624"></a>

## SPanel::OnArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 40 · prototype

```
void SPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572625"></a>

## SPanel::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 48 · prototype

```
FVector2D SPanel::ComputeDesiredSize(float) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572626"></a>

## SPanel::GetChildren

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 57 · prototype

```
FChildren * SPanel::GetChildren()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572627"></a>

## SPanel::Construct

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 65 · function

```
void SPanel::Construct()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1572628"></a>

## SPanel::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 71 · prototype

```
int32 SPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568267)

<a id="sym-1572629"></a>

## SPanel::PaintArrangedChildren

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 78 · prototype

```
int32 SPanel::PaintArrangedChildren(const FPaintArgs & Args,const FArrangedChildren & ArrangedChildren,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568268)

Комментарий исходника

```
Just like OnPaint, but takes already arranged children. Can be handy for writing custom SPanels.
```

<a id="sym-1572630"></a>

## SPanel::SPanel

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 83 · prototype

```
SPanel::SPanel()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568265)

Комментарий исходника

```
Hidden default constructor.
```

<a id="sym-1572631"></a>

## SPanel::~SPanel

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 84 · prototype

```
SPanel::~SPanel()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568266)

<a id="sym-1572632"></a>

## SPanel::SetVisibility

Source/Runtime/SlateCore/Public/Widgets/SPanel.h, строка 87 · prototype

```
void SPanel::SetVisibility(TAttribute<EVisibility> InVisibility)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568269)

<a id="sym-1572633"></a>

## SUserWidget::FArguments::FArguments

Source/Runtime/SlateCore/Public/Widgets/SUserWidget.h, строка 64 · function

```
FORCENOINLINE SUserWidget::FArguments::FArguments()
```

Границы Ctags · строки 64–68

```
68 Пустое тело функции.
```

<a id="sym-1572634"></a>

## SUserWidget::Construct

Source/Runtime/SlateCore/Public/Widgets/SUserWidget.h, строка 77 · function

```
void SUserWidget::Construct(const FArguments & InArgs)
```

AST · строки 77–85

```
79 Операция — this->ChildSlot .HAlign( InArgs._HAlign ) .VAlign( InArgs._VAlign ) [ InArgs._Content.Widget ]
```

<a id="sym-1572635"></a>

## SUserWidget::operator new

Source/Runtime/SlateCore/Public/Widgets/SUserWidget.h, строка 89 · function

```
void * SUserWidget::operator new(const size_t InSize)
```

Возвращает результат FMemory::Malloc с аргументами InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FMemory::Malloc(InSize)
```

<a id="sym-1572636"></a>

## SUserWidget::operator delete

Source/Runtime/SlateCore/Public/Widgets/SUserWidget.h, строка 96 · function

```
void SUserWidget::operator delete(void * InMem)
```

Передаёт управление FMemory::Free с аргументами InMem. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает FMemory::Free(InMem)
```

<a id="sym-1572637"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 72 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-1572638"></a>

## FPopupLayer::FPopupLayer

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 90 · function

```
FPopupLayer::FPopupLayer(const TSharedRef<SWidget> & InitHostWidget,const TSharedRef<SWidget> & InitPopupContent)
```

AST · строки 90–94

```
91 Инициализирует — : HostWidget(InitHostWidget) , PopupContent(InitPopupContent)
93 Пустое тело функции.
```

<a id="sym-1572639"></a>

## FPopupLayer::~FPopupLayer

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 96 · prototype

```
FPopupLayer::~FPopupLayer()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1572640"></a>

## FPopupLayer::GetHost

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 98 · function

```
TSharedRef<SWidget> FPopupLayer::GetHost()
```

AST · строки 98–98

```
98 Возвращает HostWidget
```

<a id="sym-1572641"></a>

## FPopupLayer::GetContent

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 99 · function

```
TSharedRef<SWidget> FPopupLayer::GetContent()
```

AST · строки 99–99

```
99 Возвращает PopupContent
```

<a id="sym-1572642"></a>

## FPopupLayer::GetAbsoluteClientRect

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 100 · prototype

```
FSlateRect FPopupLayer::GetAbsoluteClientRect()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572643"></a>

## FPopupLayer::Remove

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 102 · prototype

```
void FPopupLayer::Remove()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572644"></a>

## SetWidgetAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 115 · prototype

```
bool SetWidgetAttribute(SWidget & ThisWidget,TAttribute<TargetValueType> & TargetValue,const TAttribute<SourceValueType> & SourceValue,EInvalidateWidgetReason BaseInvalidationReason)
```

[Разбор связанной реализации](symbols-1573.md#sym-1572877)

Комментарий исходника

```
Performs the attribute assignment and invalidates the widget minimally based on what actually changed.  So if the boundness of the attribute didn't change
volatility won't need to be recalculated.  Returns true if the value changed.
```

<a id="sym-1572645"></a>

## SWidget::Paint

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 294 · prototype

```
int32 SWidget::Paint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568396)

Комментарий исходника

```
Called to tell a widget to paint itself (and it's children).

The widget should respond by populating the OutDrawElements array with FDrawElements
that represent it and any of its children.

@param Args              All the arguments necessary to paint this widget (@todo umg: move all params into this struct)
@param AllottedGeometry  The FGeometry that describes an area in which the widget should appear.
@param MyCullingRect    The clipping rectangle allocated for this widget and its children.
@param OutDrawElements   A list of FDrawElements to populate with the output.
@param LayerId           The Layer onto which this widget should be rendered.
@param InColorAndOpacity Color and Opacity to be applied to all the descendants of the widget being painted
@param bParentEnabled	True if the parent of this widget is enabled.
@return The maximum layer ID attained by this widget or any of its children.
```

<a id="sym-1572646"></a>

## SWidget::Tick

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 303 · prototype

```
void SWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568332)

Комментарий исходника

```
Ticks this widget with Geometry.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-1572647"></a>

## SWidget::OnFocusReceived

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 316 · prototype

```
FReply SWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568292)

Комментарий исходника

```
Called when focus is given to this widget.  This event does not bubble.

@param MyGeometry The Geometry of the widget receiving the event
@param  InFocusEvent  The FocusEvent
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572648"></a>

## SWidget::OnFocusLost

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 323 · prototype

```
void SWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568293)

Комментарий исходника

```
Called when this widget loses focus.  This event does not bubble.

@param InFocusEvent The FocusEvent
```

<a id="sym-1572649"></a>

## SWidget::OnFocusChanging

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 326 · prototype

```
void SWidget::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568294)

Комментарий исходника

```
Called whenever a focus path is changing on all the widgets within the old and new focus paths
```

<a id="sym-1572650"></a>

## SWidget::OnKeyChar

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 335 · prototype

```
FReply SWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568295)

Комментарий исходника

```
Called after a character is entered while this widget has keyboard focus

@param MyGeometry The Geometry of the widget receiving the event
@param  InCharacterEvent  Character event
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572651"></a>

## SWidget::OnPreviewKeyDown

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 348 · prototype

```
FReply SWidget::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568296)

Комментарий исходника

```
Called after a key is pressed when this widget or a child of this widget has focus
If a widget handles this event, OnKeyDown will *not* be passed to the focused widget.

This event is primarily to allow parent widgets to consume an event before a child widget processes
it and it should be used only when there is no better design alternative.

@param MyGeometry The Geometry of the widget receiving the event
@param InKeyEvent  Key event
@return Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572652"></a>

## SWidget::OnKeyDown

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 357 · prototype

```
FReply SWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568297)

Комментарий исходника

```
Called after a key is pressed when this widget has focus (this event bubbles if not handled)

@param MyGeometry The Geometry of the widget receiving the event
@param InKeyEvent  Key event
@return Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572653"></a>

## SWidget::OnKeyUp

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 366 · prototype

```
FReply SWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568298)

Комментарий исходника

```
Called after a key is released when this widget has focus

@param MyGeometry The Geometry of the widget receiving the event
@param InKeyEvent  Key event
@return Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572654"></a>

## SWidget::OnAnalogValueChanged

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 375 · prototype

```
FReply SWidget::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568299)

Комментарий исходника

```
Called when an analog value changes on a button that supports analog

@param MyGeometry The Geometry of the widget receiving the event
@param InAnalogInputEvent Analog input event
@return Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572655"></a>

## SWidget::OnMouseButtonDown

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 388 · prototype

```
FReply SWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568301)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1572656"></a>

## SWidget::OnPreviewMouseButtonDown

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 397 · prototype

```
FReply SWidget::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568300)

Комментарий исходника

```
Just like OnMouseButtonDown, but tunnels instead of bubbling.
If this event is handled, OnMouseButtonDown will not be sent.

Use this event sparingly as preview events generally make UIs more
difficult to reason about.
```

<a id="sym-1572657"></a>

## SWidget::OnMouseButtonUp

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 406 · prototype

```
FReply SWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568302)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was release within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1572658"></a>

## SWidget::OnMouseMove

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 415 · prototype

```
FReply SWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568303)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse moved within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1572659"></a>

## SWidget::OnMouseEnter

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 423 · prototype

```
void SWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568305)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has entered it. This event is uses a custom bubble strategy.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
```

<a id="sym-1572660"></a>

## SWidget::OnMouseLeave

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 430 · prototype

```
void SWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568306)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has left it. This event is uses a custom bubble strategy.

@param MouseEvent Information about the input event
```

<a id="sym-1572661"></a>

## SWidget::OnMouseWheel

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 438 · prototype

```
FReply SWidget::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568307)

Комментарий исходника

```
Called when the mouse wheel is spun. This event is bubbled.

@param  MouseEvent  Mouse event
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572662"></a>

## SWidget::OnCursorQuery

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 445 · prototype

```
FCursorReply SWidget::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568308)

Комментарий исходника

```
The system asks each widget under the mouse to provide a cursor. This event is bubbled.

@return FCursorReply::Unhandled() if the event is not handled; return FCursorReply::Cursor() otherwise.
```

<a id="sym-1572663"></a>

## SWidget::OnMapCursor

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 452 · prototype

```
TOptional<TSharedRef<SWidget>> SWidget::OnMapCursor(const FCursorReply & CursorReply) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568309)

Комментарий исходника

```
After OnCursorQuery has specified a cursor type the system asks each widget under the mouse to map that cursor to a widget. This event is bubbled.

@return TOptional<TSharedRef<SWidget>>() if you don't have a mapping otherwise return the Widget to show.
```

<a id="sym-1572664"></a>

## SWidget::OnMouseButtonDoubleClick

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 461 · prototype

```
FReply SWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568304)

Комментарий исходника

```
Called when a mouse button is double clicked.  Override this in derived classes.

@param  InMyGeometry  Widget geometry
@param  InMouseEvent  Mouse button event
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572665"></a>

## SWidget::OnVisualizeTooltip

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 471 · prototype

```
bool SWidget::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568310)

Комментарий исходника

```
Called when Slate wants to visualize tooltip.
If nobody handles this event, Slate will use default tooltip visualization.
If you override this event, you should probably return true.

@param  TooltipContent    The TooltipContent that I may want to visualize.
@return true if this widget visualized the tooltip content; i.e., the event is handled.
```

<a id="sym-1572666"></a>

## SWidget::OnVisualizePopup

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 482 · prototype

```
TSharedPtr<FPopupLayer> SWidget::OnVisualizePopup(const TSharedRef<SWidget> & PopupContent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568311)

Комментарий исходника

```
Visualize a new pop-up if possible.  If it's not possible for this widget to host the pop-up
content you'll get back an invalid pointer to the layer.  The returned FPopupLayer allows you
to remove the pop-up when you're done with it

@param PopupContent The widget to try and host overlaid on top of the widget.

@return a valid FPopupLayer if this widget supported hosting it.  You can call Remove() on this to destroy the pop-up.
```

<a id="sym-1572667"></a>

## SWidget::OnDragDetected

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 497 · prototype

```
FReply SWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568312)

Комментарий исходника

```
Called when Slate detects that a widget started to be dragged.
Usage:
A widget can ask Slate to detect a drag.
OnMouseDown() reply with FReply::Handled().DetectDrag( SharedThis(this) ).
Slate will either send an OnDragDetected() event or do nothing.
If the user releases a mouse button or leaves the widget before
a drag is triggered (maybe user started at the very edge) then no event will be
sent.

@param  InMyGeometry  Widget geometry
@param  InMouseEvent  MouseMove that triggered the drag
```

<a id="sym-1572668"></a>

## SWidget::OnDragEnter

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 520 · prototype

```
void SWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568313)

Комментарий исходника

```
Called during drag and drop when the drag enters a widget.

Enter/Leave events in slate are meant as lightweight notifications.
So we do not want to capture mouse or set focus in response to these.
However, OnDragEnter must also support external APIs (e.g. OLE Drag/Drop)
Those require that we let them know whether we can handle the content
being dragged OnDragEnter.

The concession is to return a can_handled/cannot_handle
boolean rather than a full FReply.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether the contents of the DragDropEvent can potentially be processed by this widget.
```

<a id="sym-1572669"></a>

## SWidget::OnDragLeave

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 527 · prototype

```
void SWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568314)

Комментарий исходника

```
Called during drag and drop when the drag leaves a widget.

@param DragDropEvent   The drag and drop event.
```

<a id="sym-1572670"></a>

## SWidget::OnDragOver

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 536 · prototype

```
FReply SWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568315)

Комментарий исходника

```
Called during drag and drop when the the mouse is being dragged over a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.
@return A reply that indicated whether this event was handled.
```

<a id="sym-1572671"></a>

## SWidget::OnDrop

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 545 · prototype

```
FReply SWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568316)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.
@return A reply that indicated whether this event was handled.
```

<a id="sym-1572672"></a>

## SWidget::OnTouchGesture

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 557 · prototype

```
FReply SWidget::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568317)

Комментарий исходника

```
Called when the user performs a gesture on trackpad. This event is bubbled.

@param  GestureEvent  gesture event
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1572673"></a>

## SWidget::OnTouchStarted

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 564 · prototype

```
FReply SWidget::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568318)

Комментарий исходника

```
Called when a touchpad touch is started (finger down)

@param InTouchEvent	The touch event generated
```

<a id="sym-1572674"></a>

## SWidget::OnTouchMoved

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 571 · prototype

```
FReply SWidget::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568319)

Комментарий исходника

```
Called when a touchpad touch is moved  (finger moved)

@param InTouchEvent	The touch event generated
```

<a id="sym-1572675"></a>

## SWidget::OnTouchEnded

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 578 · prototype

```
FReply SWidget::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568320)

Комментарий исходника

```
Called when a touchpad touch is ended (finger lifted)

@param InTouchEvent	The touch event generated
```

<a id="sym-1572676"></a>

## SWidget::OnTouchForceChanged

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 585 · prototype

```
FReply SWidget::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568321)

Комментарий исходника

```
Called when a touchpad touch force changes

@param InTouchEvent	The touch event generated
```

<a id="sym-1572677"></a>

## SWidget::OnTouchFirstMove

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 592 · prototype

```
FReply SWidget::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568322)

Комментарий исходника

```
Called when a touchpad touch first moves after TouchStarted

@param InTouchEvent	The touch event generated
```

<a id="sym-1572678"></a>

## SWidget::OnMotionDetected

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 600 · prototype

```
FReply SWidget::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568323)

Комментарий исходника

```
Called when motion is detected (controller or device)
e.g. Someone tilts or shakes their controller.

@param InMotionEvent	The motion event generated
```

<a id="sym-1572679"></a>

## SWidget::OnQueryShowFocus

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 607 · prototype

```
TOptional<bool> SWidget::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568324)

Комментарий исходника

```
Called to determine if we should render the focus brush.

@param InFocusCause	The cause of focus
```

<a id="sym-1572680"></a>

## SWidget::OnQueryPopupMethod

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 619 · prototype

```
FPopupMethodReply SWidget::OnQueryPopupMethod() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568325)

Комментарий исходника

```
Popups can manifest in a NEW OS WINDOW or via an OVERLAY in an existing window.
This can be set explicitly on SMenuAnchor, or can be determined by a scoping widget.
A scoping widget can reply to OnQueryPopupMethod() to drive all its descendants'
poup methods.

e.g. Fullscreen games cannot summon a new window, so game SViewports will reply with
     EPopupMethod::UserCurrentWindow. This makes all the menu anchors within them
     use the current window.
```

<a id="sym-1572681"></a>

## SWidget::TranslateMouseCoordinateForCustomHitTestChild

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 621 · prototype

```
TOptional<FVirtualPointerPosition> SWidget::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & MyGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568326)

<a id="sym-1572682"></a>

## SWidget::OnFinishedPointerInput

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 627 · prototype

```
void SWidget::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568327)

Комментарий исходника

```
All the pointer (mouse, touch, stylus, etc.) events from this frame have been routed.
This is a widget's chance to act on any accumulated data.
```

<a id="sym-1572683"></a>

## SWidget::OnFinishedKeyInput

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 633 · prototype

```
void SWidget::OnFinishedKeyInput()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568328)

Комментарий исходника

```
All the key (keyboard, gamepay, joystick, etc.) input from this frame has been routed.
This is a widget's chance to act on any accumulated data.
```

<a id="sym-1572684"></a>

## SWidget::OnNavigation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 641 · prototype

```
FNavigationReply SWidget::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568329)

Комментарий исходника

```
Called when navigation is requested
e.g. Left Joystick, Direction Pad, Arrow Keys can generate navigation events.

@param InNavigationEvent	The navigation event generated
```

<a id="sym-1572685"></a>

## SWidget::OnNavigation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 646 · prototype

```
FNavigationReply SWidget::OnNavigation(const FGeometry & MyGeometry,const EUINavigation Type)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568330)

Комментарий исходника

```
Helper function to preview Navigation Replies without an explicit Navigation Event
```

<a id="sym-1572686"></a>

## SWidget::GetWindowZoneOverride

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 655 · prototype

```
EWindowZone::Type SWidget::GetWindowZoneOverride() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568331)

Комментарий исходника

```
Called when the mouse is moved over the widget's window, to determine if we should report whether
OS-specific features should be active at this location (such as a title bar grip, system menu, etc.)
Usually you should not need to override this function.

@return	The window "zone" the cursor is over, or EWindowZone::Unspecified if no special behavior is needed
```

<a id="sym-1572687"></a>

## SWidget::CreateAccessibleWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 658 · prototype

```
TSharedRef<class FSlateAccessibleWidget> SWidget::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568419)

<a id="sym-1572688"></a>

## SWidget::NeedsPrepass

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 666 · function

```
bool SWidget::NeedsPrepass() const
```

AST · строки 666–666

```
666 Возвращает bNeedsPrepass
```

<a id="sym-1572689"></a>

## SWidget::SlatePrepass

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 669 · prototype

```
void SWidget::SlatePrepass()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568333)

Комментарий исходника

```
UE_DEPRECATED(4.20, "SlatePrepass requires a layout scale to be accurate.")
```

<a id="sym-1572690"></a>

## SWidget::SlatePrepass

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 675 · prototype

```
void SWidget::SlatePrepass(float InLayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568334)

Комментарий исходника

```
Descends to leaf-most widgets in the hierarchy and gathers desired sizes on the way up.
i.e. Caches the desired size of all of this widget's children recursively, then caches desired size for itself.
```

<a id="sym-1572691"></a>

## SWidget::SetCanTick

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 677 · function

```
void SWidget::SetCanTick(bool bInCanTick)
```

AST · строки 677–677

```
677 Операция — bInCanTick ? AddUpdateFlags(EWidgetUpdateFlags::NeedsTick) : RemoveUpdateFlags(EWidgetUpdateFlags::NeedsTick)
```

<a id="sym-1572692"></a>

## SWidget::GetCanTick

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 678 · function

```
bool SWidget::GetCanTick() const
```

Возвращает результат HasAnyUpdateFlags с аргументами EWidgetUpdateFlags::NeedsTick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–678

```
678 Возвращает HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsTick)
```

<a id="sym-1572693"></a>

## SWidget::HasRegisteredSlateAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 681 · function

```
bool SWidget::HasRegisteredSlateAttribute() const
```

AST · строки 681–681

```
681 Возвращает bHasRegisteredSlateAttribute
```

<a id="sym-1572694"></a>

## SWidget::IsAttributesUpdatesEnabled

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 683 · function

```
bool SWidget::IsAttributesUpdatesEnabled() const
```

AST · строки 683–683

```
683 Возвращает bEnabledAttributesUpdate
```

<a id="sym-1572695"></a>

## SWidget::UpdateAllAttributes

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 686 · function

```
void SWidget::UpdateAllAttributes()
```

Передаёт управление FSlateAttributeMetaData::UpdateAllAttributes с аргументами *this, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidation. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает FSlateAttributeMetaData::UpdateAllAttributes(*this, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidation)
```

<a id="sym-1572696"></a>

## SWidget::GetPersistentState

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 691 · function

```
const FSlateWidgetPersistentState & SWidget::GetPersistentState() const
```

Границы Ctags · строки 691–691

```
691 Возвращает PersistentState
```

<a id="sym-1572697"></a>

## SWidget::GetProxyHandle

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 692 · function

```
const FWidgetProxyHandle SWidget::GetProxyHandle() const
```

AST · строки 692–692

```
692 Возвращает FastPathProxyHandle
```

<a id="sym-1572698"></a>

## SWidget::GetDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 695 · prototype

```
UE::Slate::FDeprecateVector2DResult SWidget::GetDesiredSize() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568336)

Комментарий исходника

```
@return the DesiredSize that was computed the last time CacheDesiredSize() was called.
```

<a id="sym-1572699"></a>

## SWidget::AssignParentWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 697 · prototype

```
void SWidget::AssignParentWidget(TSharedPtr<SWidget> InParent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568337)

<a id="sym-1572700"></a>

## SWidget::ConditionallyDetatchParentWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 698 · prototype

```
bool SWidget::ConditionallyDetatchParentWidget(SWidget * InExpectedParent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568338)

<a id="sym-1572701"></a>

## SWidget::ValidatePathToChild

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 701 · function

```
bool SWidget::ValidatePathToChild(SWidget * InChild)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 701–701

```
701 Возвращает true
```

<a id="sym-1572702"></a>

## SWidget::IsParentValid

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 703 · function

```
bool SWidget::IsParentValid() const
```

Возвращает результат ParentWidgetPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–703

```
703 Возвращает ParentWidgetPtr.IsValid()
```

<a id="sym-1572703"></a>

## SWidget::GetParentWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 704 · function

```
TSharedPtr<SWidget> SWidget::GetParentWidget() const
```

Возвращает результат ParentWidgetPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–704

```
704 Возвращает ParentWidgetPtr.Pin()
```

<a id="sym-1572704"></a>

## SWidget::Advanced_GetPaintParentWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 706 · function

```
TSharedPtr<SWidget> SWidget::Advanced_GetPaintParentWidget() const
```

Возвращает результат PersistentState.PaintParent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–706

```
706 Возвращает PersistentState.PaintParent.Pin()
```

<a id="sym-1572705"></a>

## SWidget::CalculateCullingAndClippingRules

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 712 · prototype

```
FSlateRect SWidget::CalculateCullingAndClippingRules(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,bool & bClipToBounds,bool & bAlwaysClip,bool & bIntersectClipBounds) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568394)

Комментарий исходника

```
Calculates what if any clipping state changes need to happen when drawing this widget.
@return the culling rect that should be used going forward.
```

<a id="sym-1572706"></a>

## SWidget::GetHitTestBoundingRect

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 717 · prototype

```
FSlateRect SWidget::GetHitTestBoundingRect() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568395)

Комментарий исходника

```
@return the SlateRect that FHittestGrid would use to test for hit bounds
```

<a id="sym-1572707"></a>

## SWidget::HasAnyUpdateFlags

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 719 · function

```
bool SWidget::HasAnyUpdateFlags(EWidgetUpdateFlags FlagsToCheck) const
```

Возвращает результат EnumHasAnyFlags с аргументами UpdateFlags, FlagsToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–722

```
721 Возвращает EnumHasAnyFlags(UpdateFlags, FlagsToCheck)
```

<a id="sym-1572708"></a>

## SWidget::IsProjectContent

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 728 · function

```
bool SWidget::IsProjectContent() const
```

AST · строки 728–731

```
730 Возвращает bIsProjectContent
```

<a id="sym-1572709"></a>

## SWidget::SetVolatilePrepass

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 734 · function

```
void SWidget::SetVolatilePrepass(bool bVolatile)
```

AST · строки 734–734

```
734 Операция — bVolatile ? AddUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePrepass) : RemoveUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePrepass)
```

<a id="sym-1572710"></a>

## SWidget::SetIsProjectContent

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 740 · function

```
void SWidget::SetIsProjectContent(bool bInIsProjectContent)
```

Выполняет присваивание bIsProjectContent из bInIsProjectContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 740–743

```
742 Записывает в bIsProjectContent значение bInIsProjectContent
```

<a id="sym-1572711"></a>

## SWidget::SetIsProjectContentParent

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 748 · function

```
void SWidget::SetIsProjectContentParent(bool bInIsProjectContent)
```

Выполняет присваивание bIsProjectContentParent из bInIsProjectContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 748–751

```
750 Записывает в bIsProjectContentParent значение bInIsProjectContent
```

<a id="sym-1572712"></a>

## SWidget::CustomPrepass

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 753 · function

```
bool SWidget::CustomPrepass(float LayoutScaleMultiplier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 753–753

```
753 Возвращает false
```

<a id="sym-1572713"></a>

## SWidget::CacheDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 759 · prototype

```
void SWidget::CacheDesiredSize(float InLayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568348)

Комментарий исходника

```
The system calls this method. It performs a breadth-first traversal of every visible widget and asks
each widget to cache how big it needs to be in order to present all of its content.
```

<a id="sym-1572714"></a>

## SWidget::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 774 · prototype

```
FVector2D SWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Явное объявление · строки 774–774

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572715"></a>

## SWidget::SetFastPathProxyHandle

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 778 · function

```
void SWidget::SetFastPathProxyHandle(const FWidgetProxyHandle & Handle)
```

Выполняет присваивание FastPathProxyHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 778–778

```
778 Записывает в FastPathProxyHandle значение Handle
```

<a id="sym-1572716"></a>

## SWidget::SetFastPathProxyHandle

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 779 · prototype

```
void SWidget::SetFastPathProxyHandle(const FWidgetProxyHandle & Handle,FSlateInvalidationWidgetVisibility Visibility,bool bParentVolatile)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568341)

<a id="sym-1572717"></a>

## SWidget::SetFastPathSortOrder

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 780 · prototype

```
void SWidget::SetFastPathSortOrder(const FSlateInvalidationWidgetSortOrder SortOrder)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568340)

<a id="sym-1572718"></a>

## SWidget::UpdateFastPathVisibility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 782 · prototype

```
void SWidget::UpdateFastPathVisibility(FSlateInvalidationWidgetVisibility ParentVisibility,FHittestGrid * ParentHittestGrid)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568342)

<a id="sym-1572719"></a>

## SWidget::UpdateFastPathWidgetRemoved

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 783 · prototype

```
void SWidget::UpdateFastPathWidgetRemoved(FHittestGrid * ParentHittestGrid)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568344)

<a id="sym-1572720"></a>

## SWidget::UpdateFastPathVolatility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 784 · prototype

```
void SWidget::UpdateFastPathVolatility(bool bParentVolatile)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568346)

<a id="sym-1572721"></a>

## SWidget::SetDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 790 · function

```
void SWidget::SetDesiredSize(const FVector2D & InDesiredSize)
```

AST · строки 790–794

```
792 Записывает в DesiredSize значение FVector2f(InDesiredSize)
793 Записывает в bDesiredSizeSet значение true
```

<a id="sym-1572722"></a>

## SWidget::CreateStatID

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 797 · prototype

```
void SWidget::CreateStatID() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568284)

<a id="sym-1572723"></a>

## SWidget::AddUpdateFlags

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 800 · function

```
void SWidget::AddUpdateFlags(EWidgetUpdateFlags FlagsToAdd)
```

AST · строки 800–805

```
802 Объявляет — EWidgetUpdateFlags Previous = UpdateFlags;
803 Обновляет UpdateFlags операцией |= с FlagsToAdd
804 Вызывает FastPathProxyHandle.UpdateWidgetFlags(this, Previous, UpdateFlags)
```

<a id="sym-1572724"></a>

## SWidget::RemoveUpdateFlags

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 807 · function

```
void SWidget::RemoveUpdateFlags(EWidgetUpdateFlags FlagsToRemove)
```

AST · строки 807–812

```
809 Объявляет — EWidgetUpdateFlags Previous = UpdateFlags;
810 Обновляет UpdateFlags операцией &= с (~FlagsToRemove)
811 Вызывает FastPathProxyHandle.UpdateWidgetFlags(this, Previous, UpdateFlags)
```

<a id="sym-1572725"></a>

## SWidget::UpdateWidgetProxy

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 814 · prototype

```
void SWidget::UpdateWidgetProxy(int32 NewLayerId,FSlateCachedElementsHandle & CacheHandle)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568339)

<a id="sym-1572726"></a>

## SWidget::Debug_GetWidgetInfoTraced

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 818 · function

```
uint8 SWidget::Debug_GetWidgetInfoTraced() const
```

AST · строки 818–821

```
820 Возвращает Debug_LastTraceInfoSent
```

<a id="sym-1572727"></a>

## SWidget::Debug_SetWidgetInfoTraced

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 823 · function

```
void SWidget::Debug_SetWidgetInfoTraced(uint8 InDebug_LastTraceInfoSent) const
```

Выполняет присваивание Debug_LastTraceInfoSent из InDebug_LastTraceInfoSent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 823–826

```
825 Записывает в Debug_LastTraceInfoSent значение InDebug_LastTraceInfoSent
```

<a id="sym-1572728"></a>

## SWidget::Debug_GetLastPaintFrame

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 830 · function

```
uint32 SWidget::Debug_GetLastPaintFrame() const
```

AST · строки 830–833

```
832 Возвращает LastPaintFrame
```

<a id="sym-1572729"></a>

## SWidget::Debug_GetLastPrepassFrame

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 834 · function

```
uint32 SWidget::Debug_GetLastPrepassFrame() const
```

AST · строки 834–837

```
836 Возвращает LastPrepassFrame
```

<a id="sym-1572730"></a>

## SWidget::Debug_UpdateLastPaintFrame

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 839 · function

```
void SWidget::Debug_UpdateLastPaintFrame()
```

Выполняет присваивание LastPaintFrame из GFrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 839–842

```
841 Записывает в LastPaintFrame значение GFrameNumber
```

<a id="sym-1572731"></a>

## SWidget::Debug_UpdateLastPrepassFrame

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 843 · function

```
void SWidget::Debug_UpdateLastPrepassFrame()
```

Выполняет присваивание LastPrepassFrame из GFrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 843–846

```
845 Записывает в LastPrepassFrame значение GFrameNumber
```

<a id="sym-1572732"></a>

## SWidget::GetStatID

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 851 · function

```
TStatId SWidget::GetStatID(bool bForDeferredUse=false) const
```

AST · строки 851–873

```
853 Ветка препроцессора — #if STATS
855   Если (bForDeferredUse || FThreadStats::IsCollectingData())
857     Если (!StatID.IsValidStat())
859       Вызывает CreateStatID()
861     Возвращает StatID
863   Возвращает TStatId()
864   Ветка препроцессора — #elif ENABLE_STATNAMEDEVENTS
865     Если (!StatID.IsValidStat() && (bForDeferredUse || GCycleStatsShouldEmitNamedEvents))
867       Вызывает CreateStatID()
869     Возвращает StatID
870     Ветка препроцессора — #else
871       Возвращает TStatId()
```

<a id="sym-1572733"></a>

## SWidget::GetRelativeLayoutScale

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 876 · prototype

```
float SWidget::GetRelativeLayoutScale(const int32 ChildIndex,float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568398)

Комментарий исходника

```
What is the Child's scale relative to this widget.
```

<a id="sym-1572734"></a>

## SWidget::ArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 892 · prototype

```
void SWidget::ArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,bool bUpdateAttributes=false) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568399)

Комментарий исходника

```
Non-virtual entry point for arrange children. ensures common work is executed before calling the virtual
ArrangeChildren function.
Compute the Geometry of all the children and add populate the ArrangedChildren list with their values.
Each type of Layout panel should arrange children based on desired behavior.

Optionally, update the collapsed attributes (attributes that affect the visibility) of the children before executing the virtual ArrangeChildren function.
The visibility attribute is updated once per frame (see SlatePrepass).
Use the option when you are calling ArrangeChildren outside of the regular SWidget Paint/Tick.

@param AllottedGeometry    The geometry allotted for this widget by its parent.
@param ArrangedChildren    The array to which to add the WidgetGeometries that represent the arranged children.
@param bUpdateAttributes   Update the collapsed attributes.
```

<a id="sym-1572735"></a>

## SWidget::GetChildren

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 899 · prototype

```
FChildren * SWidget::GetChildren()
```

Явное объявление · строки 899–899

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572736"></a>

## SWidget::GetAllChildren

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 907 · function

```
FChildren * SWidget::GetAllChildren()
```

Возвращает результат GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–907

```
907 Возвращает GetChildren()
```

<a id="sym-1572737"></a>

## SWidget::Debug_GetChildrenForReflector

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 914 · function

```
FChildren * SWidget::Debug_GetChildrenForReflector()
```

Возвращает результат GetAllChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–914

```
914 Возвращает GetAllChildren()
```

<a id="sym-1572738"></a>

## SWidget::CanSupportFocus

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 922 · function

```
bool SWidget::CanSupportFocus() const
```

AST · строки 922–922

```
922 Возвращает bCanSupportFocus
```

<a id="sym-1572739"></a>

## SWidget::SupportsKeyboardFocus

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 929 · prototype

```
bool SWidget::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568349)

Комментарий исходника

```
Checks to see if this widget supports keyboard focus.  Override this in derived classes.

@return  True if this widget can take keyboard focus
```

<a id="sym-1572740"></a>

## SWidget::HasKeyboardFocus

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 936 · prototype

```
bool SWidget::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568350)

Комментарий исходника

```
Checks to see if this widget currently has the keyboard focus

@return  True if this widget has keyboard focus
```

<a id="sym-1572741"></a>

## SWidget::HasUserFocus

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 943 · prototype

```
TOptional<EFocusCause> SWidget::HasUserFocus(int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568351)

Комментарий исходника

```
Gets whether or not the specified users has this widget focused, and if so the type of focus.

@return The optional will be set with the focus cause, if unset this widget doesn't have focus.
```

<a id="sym-1572742"></a>

## SWidget::HasAnyUserFocus

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 950 · prototype

```
TOptional<EFocusCause> SWidget::HasAnyUserFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568352)

Комментарий исходника

```
Gets whether or not any users have this widget focused, and if so the type of focus (first one found).

@return The optional will be set with the focus cause, if unset this widget doesn't have focus.
```

<a id="sym-1572743"></a>

## SWidget::HasUserFocusedDescendants

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 957 · prototype

```
bool SWidget::HasUserFocusedDescendants(int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568353)

Комментарий исходника

```
Gets whether or not the specified users has this widget or any descendant focused.

@return The optional will be set with the focus cause, if unset this widget doesn't have focus.
```

<a id="sym-1572744"></a>

## SWidget::HasFocusedDescendants

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 962 · prototype

```
bool SWidget::HasFocusedDescendants() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568354)

Комментарий исходника

```
@return Whether this widget has any descendants with keyboard focus
```

<a id="sym-1572745"></a>

## SWidget::HasAnyUserFocusOrFocusedDescendants

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 967 · prototype

```
bool SWidget::HasAnyUserFocusOrFocusedDescendants() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568355)

Комментарий исходника

```
@return whether or not any users have this widget focused, or any descendant focused.
```

<a id="sym-1572746"></a>

## SWidget::HasMouseCapture

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 974 · prototype

```
bool SWidget::HasMouseCapture() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568357)

Комментарий исходника

```
Checks to see if this widget is the current mouse captor

@return  True if this widget has captured the mouse
```

<a id="sym-1572747"></a>

## SWidget::HasMouseCaptureByUser

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 981 · prototype

```
bool SWidget::HasMouseCaptureByUser(int32 UserIndex,TOptional<int32> PointerIndex=TOptional<int32> ()) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568358)

Комментарий исходника

```
Checks to see if this widget has mouse capture from the provided user.

@return  True if this widget has captured the mouse
```

<a id="sym-1572748"></a>

## SWidget::OnMouseCaptureLost

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 985 · prototype

```
void SWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568359)

Комментарий исходника

```
Called when this widget had captured the mouse, but that capture has been revoked for some reason.
```

<a id="sym-1572749"></a>

## SWidget::SetEnabled

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 992 · function

```
void SWidget::SetEnabled(TAttribute<bool> InEnabledState)
```

AST · строки 992–995

```
994 Вызывает EnabledStateAttribute.Assign(*this, MoveTemp(InEnabledState))
```

<a id="sym-1572750"></a>

## SWidget::IsEnabled

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 998 · function

```
bool SWidget::IsEnabled() const
```

Возвращает результат EnabledStateAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 998–1001

```
1000 Возвращает EnabledStateAttribute.Get()
```

<a id="sym-1572751"></a>

## SWidget::IsInteractable

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1004 · function

```
bool SWidget::IsInteractable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1004–1007

```
1006 Возвращает false
```

<a id="sym-1572752"></a>

## SWidget::GetToolTip

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1010 · prototype

```
TSharedPtr<IToolTip> SWidget::GetToolTip()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568380)

Комментарий исходника

```
@return The tool tip associated with this widget; Invalid reference if there is not one
```

<a id="sym-1572753"></a>

## SWidget::OnToolTipClosing

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1013 · prototype

```
void SWidget::OnToolTipClosing()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568381)

Комментарий исходника

```
Called when a tooltip displayed from this widget is being closed
```

<a id="sym-1572754"></a>

## SWidget::EnableToolTipForceField

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1021 · prototype

```
void SWidget::EnableToolTipForceField(const bool bEnableForceField)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568382)

Комментарий исходника

```
Sets whether this widget is a "tool tip force field".  That is, tool-tips should never spawn over the area
occupied by this widget, and will instead be repelled to an outside edge

@param	bEnableForceField	True to enable tool tip force field for this widget
```

<a id="sym-1572755"></a>

## SWidget::HasToolTipForceField

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1024 · function

```
bool SWidget::HasToolTipForceField() const
```

AST · строки 1024–1027

```
1026 Возвращает bToolTipForceFieldEnabled
```

<a id="sym-1572756"></a>

## SWidget::SetToolTipForceFieldExpansion

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1030 · prototype

```
void SWidget::SetToolTipForceFieldExpansion(const TAttribute<TOptional<FSlateRect>> & InExpansionRect)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568383)

Комментарий исходника

```
Sets a custom repel zone for the tooltip, bToolTipForceFieldEnabled must be true
```

<a id="sym-1572757"></a>

## SWidget::GetToolTipForceFieldExpansion

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1033 · prototype

```
TOptional<FSlateRect> SWidget::GetToolTipForceFieldExpansion() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568384)

Комментарий исходника

```
@return FSlateRect that combines all FSlateToolTipForceFieldExpansionMetaData attribute values
```

<a id="sym-1572758"></a>

## SWidget::IsHovered

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1039 · function

```
bool SWidget::IsHovered() const
```

Возвращает результат HoveredAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает HoveredAttribute.Get()
```

<a id="sym-1572759"></a>

## SWidget::IsDirectlyHovered

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1045 · prototype

```
bool SWidget::IsDirectlyHovered() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568385)

Комментарий исходника

```
@return True if this widget is directly hovered
```

<a id="sym-1572760"></a>

## SWidget::SetHover

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1053 · function

```
void SWidget::SetHover(TAttribute<bool> InHovered)
```

AST · строки 1053–1057

```
1055 Записывает в bIsHoveredAttributeSet значение InHovered.IsSet()
1056 Вызывает HoveredAttribute.Assign(*this, MoveTemp(InHovered))
```

<a id="sym-1572761"></a>

## SWidget::GetVisibility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1065 · function

```
EVisibility SWidget::GetVisibility() const
```

Возвращает результат VisibilityAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1065

```
1065 Возвращает VisibilityAttribute.Get()
```

<a id="sym-1572762"></a>

## SWidget::SetVisibility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1068 · prototype

```
void SWidget::SetVisibility(TAttribute<EVisibility> InVisibility)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568386)

Комментарий исходника

```
@param InVisibility  should this widget be
```

<a id="sym-1572763"></a>

## SWidget::GetAccessibleText

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1077 · prototype

```
FText SWidget::GetAccessibleText(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568422)

Комментарий исходника

```
Get the text that should be reported to the user when attempting to access this widget.

@param AccessibleType Whether the widget is being accessed directly or through a summary query.
@return The text that should be conveyed to the user describing this widget.
```

<a id="sym-1572764"></a>

## SWidget::GetAccessibleSummary

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1084 · prototype

```
FText SWidget::GetAccessibleSummary() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568424)

Комментарий исходника

```
Traverse all child widgets and concat their results of GetAccessibleText(Summary).

@return The combined text of all child widget's summary text.
```

<a id="sym-1572765"></a>

## SWidget::IsAccessible

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1092 · prototype

```
bool SWidget::IsAccessible() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568425)

Комментарий исходника

```
Whether this widget is considered accessible or not. A widget is accessible if its behavior
is set to something other than NotAccessible, and all of its parent widgets support accessible children.

@return true if an accessible widget should be created for this widget.
```

<a id="sym-1572766"></a>

## SWidget::GetAccessibleBehavior

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1100 · prototype

```
EAccessibleBehavior SWidget::GetAccessibleBehavior(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568426)

Комментарий исходника

```
Get the behavior describing how the accessible text of this widget should be retrieved.

@param AccessibleType Whether the widget is being accessed directly or through a summary query.
@return The accessible behavior of the widget.
```

<a id="sym-1572767"></a>

## SWidget::CanChildrenBeAccessible

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1107 · prototype

```
bool SWidget::CanChildrenBeAccessible() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568427)

Комментарий исходника

```
Checks whether this widget allows its children to be accessible or not.

@return true if children can be accessible.
```

<a id="sym-1572768"></a>

## SWidget::SetAccessibleBehavior

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1116 · prototype

```
void SWidget::SetAccessibleBehavior(EAccessibleBehavior InBehavior,const TAttribute<FText> & InText=TAttribute<FText> (),EAccessibleType AccessibleType=EAccessibleType::Main)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568420)

Комментарий исходника

```
Set a new accessible behavior, and if the behavior is custom, new accessible text to go along with it.

@param InBehavior The new behavior for the widget. If the new behavior is custom, InText should also be set.
@param InText, If the new behavior is custom, this will be the custom text assigned to the widget.
@param AccessibleType Whether the widget is being accessed directly or through a summary query.
```

<a id="sym-1572769"></a>

## SWidget::SetCanChildrenBeAccessible

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1124 · prototype

```
void SWidget::SetCanChildrenBeAccessible(bool InCanChildrenBeAccessible)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568421)

Комментарий исходника

```
Sets whether children are allowed to be accessible or not.
Warning: Calling this function after accessibility is enabled will cause the accessibility tree to become unsynced.

@param InCanChildrenBeAccessible Whether children should be accessible or not.
```

<a id="sym-1572770"></a>

## SWidget::GetDefaultAccessibleText

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1131 · prototype

```
TOptional<FText> SWidget::GetDefaultAccessibleText(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568423)

Комментарий исходника

```
Assign AccessibleText with a default value that can be used when AccessibleBehavior is set to Auto or Custom.

@param AccessibleType Whether the widget is being accessed directly or through a summary query.
```

<a id="sym-1572771"></a>

## SWidget::IsVolatile

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1135 · function

```
bool SWidget::IsVolatile() const
```

AST · строки 1135–1135

```
1135 Возвращает bCachedVolatile
```

<a id="sym-1572772"></a>

## SWidget::IsVolatileIndirectly

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1141 · function

```
bool SWidget::IsVolatileIndirectly() const
```

AST · строки 1141–1141

```
1141 Возвращает bInheritedVolatility
```

<a id="sym-1572773"></a>

## SWidget::ForceVolatile

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1148 · function

```
void SWidget::ForceVolatile(bool bForce)
```

AST · строки 1148–1155

```
1150 Если (bForceVolatile != bForce)
1152   Записывает в bForceVolatile значение bForce
1153   Вызывает Invalidate(EInvalidateWidgetReason::PaintAndVolatility)
```

<a id="sym-1572774"></a>

## SWidget::ShouldInvalidatePrepassDueToVolatility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1157 · function

```
bool SWidget::ShouldInvalidatePrepassDueToVolatility()
```

AST · строки 1157–1157

```
1157 Возвращает bVolatilityAlwaysInvalidatesPrepass
```

<a id="sym-1572775"></a>

## SWidget::Invalidate

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1163 · prototype

```
void SWidget::Invalidate(EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568389)

Комментарий исходника

```
Invalidates the widget from the view of a layout caching widget that may own this widget.
will force the owning widget to redraw and cache children on the next paint pass.
```

<a id="sym-1572776"></a>

## SWidget::CacheVolatility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1169 · function

```
void SWidget::CacheVolatility()
```

AST · строки 1169–1172

```
1171 Записывает в bCachedVolatile значение bForceVolatile || ComputeVolatility()
```

<a id="sym-1572777"></a>

## SWidget::MarkPrepassAsDirty

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1178 · function

```
void SWidget::MarkPrepassAsDirty()
```

Выполняет присваивание bNeedsPrepass из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1178–1178

```
1178 Записывает в bNeedsPrepass значение true
```

<a id="sym-1572778"></a>

## SWidget::IsChildWidgetCulled

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1188 · prototype

```
bool SWidget::IsChildWidgetCulled(const FSlateRect & MyCullingRect,const FArrangedWidget & ArrangedChild) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568428)

Комментарий исходника

```
Tests if an arranged widget should be culled.
@param MyCullingRect the culling rect of the widget currently doing the culling.
@param ArrangedChild the arranged widget in the widget currently attempting to cull children.
```

<a id="sym-1572779"></a>

## SWidget::InvalidateChildRemovedFromTree

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1200 · prototype

```
void SWidget::InvalidateChildRemovedFromTree(SWidget & Child)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568335)

Комментарий исходника

```
Called when a child is removed from the tree parent's widget tree either by removing it from a slot. This can also be called manually if you've got some non-slot based what of no longer reporting children
An example of a widget that needs manual calling is SWidgetSwitcher.  It keeps all its children but only arranges and paints a single "active" one.  Once a child becomes inactive, its cached data should be removed.
```

<a id="sym-1572780"></a>

## SWidget::Advanced_InvalidateVolatility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1205 · function

```
bool SWidget::Advanced_InvalidateVolatility()
```

AST · строки 1205–1210

```
1207 Объявляет — const bool bWasDirectlyVolatile = IsVolatile();
1208 Вызывает CacheVolatility()
1209 Возвращает bWasDirectlyVolatile != IsVolatile()
```

<a id="sym-1572781"></a>

## SWidget::GetRenderOpacity

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1214 · function

```
float SWidget::GetRenderOpacity() const
```

AST · строки 1214–1217

```
1216 Возвращает RenderOpacity
```

<a id="sym-1572782"></a>

## SWidget::SetRenderOpacity

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1220 · function

```
void SWidget::SetRenderOpacity(float InRenderOpacity)
```

AST · строки 1220–1227

```
1222 Если (RenderOpacity != InRenderOpacity)
1224   Записывает в RenderOpacity значение InRenderOpacity
1225   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1572783"></a>

## SWidget::SetTag

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1229 · function

```
void SWidget::SetTag(FName InTag)
```

Выполняет присваивание Tag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1229–1232

```
1231 Записывает в Tag значение InTag
```

<a id="sym-1572784"></a>

## SWidget::GetRenderTransform

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1235 · function

```
const TOptional<FSlateRenderTransform> & SWidget::GetRenderTransform() const
```

Возвращает результат RenderTransformAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1235–1238

```
1237 Возвращает RenderTransformAttribute.Get()
```

<a id="sym-1572785"></a>

## SWidget::GetRenderTransformWithRespectToFlowDirection

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1240 · function

```
TOptional<FSlateRenderTransform> SWidget::GetRenderTransformWithRespectToFlowDirection() const
```

AST · строки 1240–1257

```
1242 Если (LIKELY(GSlateFlowDirection == EFlowDirection::LeftToRight))
1244   Возвращает RenderTransformAttribute.Get()
1246 Иначе
1249   Объявляет — TOptional<FSlateRenderTransform> Transform = RenderTransformAttribute.Get();
1250   Если (Transform.IsSet())
1252     Объявляет — FVector2D Translation = Transform.GetValue().GetTranslation();
1253     Вызывает Transform.GetValue().SetTranslation(FVector2D(-Translation.X, Translation.Y))
1255   Возвращает Transform
```

<a id="sym-1572786"></a>

## SWidget::GetRenderTransformPivotWithRespectToFlowDirection

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1259 · function

```
UE::Slate::FDeprecateVector2DResult SWidget::GetRenderTransformPivotWithRespectToFlowDirection() const
```

AST · строки 1259–1272

```
1261 Объявляет — FVector2f TransformPivot = UE::Slate::CastToVector2f(RenderTransformPivotAttribute.Get());
1262 Если (LIKELY(GSlateFlowDirection == EFlowDirection::LeftToRight))
1264   Возвращает TransformPivot
1266 Иначе
1269   Записывает в TransformPivot.X значение 0.5f + (0.5f - TransformPivot.X)
1270   Возвращает TransformPivot
```

<a id="sym-1572787"></a>

## SWidget::SetRenderTransform

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1275 · function

```
void SWidget::SetRenderTransform(TAttribute<TOptional<FSlateRenderTransform>> InTransform)
```

AST · строки 1275–1278

```
1277 Вызывает RenderTransformAttribute.Assign(*this, MoveTemp(InTransform))
```

<a id="sym-1572788"></a>

## SWidget::GetRenderTransformPivot

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1281 · function

```
UE::Slate::FDeprecateVector2DResult SWidget::GetRenderTransformPivot() const
```

AST · строки 1281–1285

```
1283 Объявляет — FVector2f TransformPivot = UE::Slate::CastToVector2f(RenderTransformPivotAttribute.Get());
1284 Возвращает TransformPivot
```

<a id="sym-1572789"></a>

## SWidget::SetRenderTransformPivot

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1288 · function

```
void SWidget::SetRenderTransformPivot(TAttribute<FVector2D> InTransformPivot)
```

AST · строки 1288–1291

```
1290 Вызывает RenderTransformPivotAttribute.Assign(*this, MoveTemp(InTransformPivot))
```

<a id="sym-1572790"></a>

## SWidget::SetClipping

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1296 · prototype

```
void SWidget::SetClipping(EWidgetClipping InClipping)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568387)

Комментарий исходника

```
Sets the clipping to bounds rules for this widget.
```

<a id="sym-1572791"></a>

## SWidget::GetClipping

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1299 · function

```
EWidgetClipping SWidget::GetClipping() const
```

AST · строки 1299–1302

```
1301 Возвращает Clipping
```

<a id="sym-1572792"></a>

## SWidget::SetPixelSnapping

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1307 · prototype

```
void SWidget::SetPixelSnapping(EWidgetPixelSnapping InPixelSnappingMethod)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568388)

Комментарий исходника

```
Sets the pixel snapping method for this widget.
```

<a id="sym-1572793"></a>

## SWidget::GetPixelSnapping

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1310 · function

```
EWidgetPixelSnapping SWidget::GetPixelSnapping() const
```

AST · строки 1310–1313

```
1312 Возвращает PixelSnappingMethod
```

<a id="sym-1572794"></a>

## SWidget::SetCullingBoundsExtension

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1319 · function

```
void SWidget::SetCullingBoundsExtension(const FMargin & InCullingBoundsExtension)
```

AST · строки 1319–1327

```
1321 Если (CullingBoundsExtension != InCullingBoundsExtension)
1323   Записывает в CullingBoundsExtension значение InCullingBoundsExtension
1325   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1572795"></a>

## SWidget::GetCullingBoundsExtension

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1330 · function

```
FMargin SWidget::GetCullingBoundsExtension() const
```

AST · строки 1330–1333

```
1332 Возвращает CullingBoundsExtension
```

<a id="sym-1572796"></a>

## SWidget::SetFlowDirectionPreference

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1339 · function

```
void SWidget::SetFlowDirectionPreference(EFlowDirectionPreference InFlowDirectionPreference)
```

AST · строки 1339–1346

```
1341 Если (FlowDirectionPreference != InFlowDirectionPreference)
1343   Записывает в FlowDirectionPreference значение InFlowDirectionPreference
1344   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1572797"></a>

## SWidget::GetFlowDirectionPreference

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1349 · function

```
EFlowDirectionPreference SWidget::GetFlowDirectionPreference() const
```

AST · строки 1349–1352

```
1351 Возвращает FlowDirectionPreference
```

<a id="sym-1572798"></a>

## SWidget::ComputeFlowDirection

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1356 · function

```
EFlowDirection SWidget::ComputeFlowDirection() const
```

AST · строки 1356–1369

```
1358 Выбор ветви — switch (FlowDirectionPreference)
1360   Ветка EFlowDirectionPreference::Culture
1361     Возвращает FLayoutLocalization::GetLocalizedLayoutDirection()
1362   Ветка EFlowDirectionPreference::LeftToRight
1363     Возвращает EFlowDirection::LeftToRight
1364   Ветка EFlowDirectionPreference::RightToLeft
1365     Возвращает EFlowDirection::RightToLeft
1368 Возвращает GSlateFlowDirection
```

<a id="sym-1572799"></a>

## SWidget::SetToolTipText

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1373 · prototype

```
void SWidget::SetToolTipText(const TAttribute<FText> & ToolTipText)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568377)

Комментарий исходника

```
Set the tool tip that should appear when this widget is hovered.
```

<a id="sym-1572800"></a>

## SWidget::SetToolTipText

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1376 · prototype

```
void SWidget::SetToolTipText(const FText & InToolTipText)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568378)

Комментарий исходника

```
Set the tool tip that should appear when this widget is hovered.
```

<a id="sym-1572801"></a>

## SWidget::SetToolTip

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1379 · prototype

```
void SWidget::SetToolTip(const TAttribute<TSharedPtr<IToolTip>> & InToolTip)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568379)

Комментарий исходника

```
Set the tool tip that should appear when this widget is hovered.
```

<a id="sym-1572802"></a>

## SWidget::SetCursor

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1382 · prototype

```
void SWidget::SetCursor(const TAttribute<TOptional<EMouseCursor::Type>> & InCursor)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568390)

Комментарий исходника

```
Set the cursor that should appear when this widget is hovered
```

<a id="sym-1572803"></a>

## SWidget::SetDebugInfo

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1387 · prototype

```
void SWidget::SetDebugInfo(const ANSICHAR * InType,const ANSICHAR * InFile,int32 OnLine,size_t InAllocSize)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568392)

Комментарий исходника

```
Used by Slate to set the runtime debug info about this widget.
```

<a id="sym-1572804"></a>

## SWidget::GetCursor

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1390 · prototype

```
TOptional<EMouseCursor::Type> SWidget::GetCursor() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568391)

Комментарий исходника

```
The cursor to show when the mouse is hovering over this widget.
```

<a id="sym-1572805"></a>

## SWidget::GetMetaData

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1398 · function

```
TSharedPtr<MetaDataType> SWidget::GetMetaData() const
```

AST · строки 1398–1411

```
1400 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
1401   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateGetMetaData)
1403 Перебор — for (const auto& MetaDataEntry : MetaData)
1405   Если (MetaDataEntry->IsOfType<MetaDataType>())
1407     Возвращает StaticCastSharedRef<MetaDataType>(MetaDataEntry)
1410 Возвращает TSharedPtr<MetaDataType>()
```

<a id="sym-1572806"></a>

## SWidget::GetAllMetaData

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1418 · function

```
TArray<TSharedRef<MetaDataType>> SWidget::GetAllMetaData() const
```

AST · строки 1418–1432

```
1420 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
1421   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateGetMetaData)
1423 Объявляет — TArray<TSharedRef<MetaDataType>> FoundMetaData;
1424 Перебор — for (const auto& MetaDataEntry : MetaData)
1426   Если (MetaDataEntry->IsOfType<MetaDataType>())
1428     Вызывает FoundMetaData.Add(StaticCastSharedRef<MetaDataType>(MetaDataEntry))
1431 Возвращает FoundMetaData
```

<a id="sym-1572807"></a>

## SWidget::AddMetadata

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1439 · function

```
void SWidget::AddMetadata(const TSharedRef<MetaDataType> & AddMe)
```

Передаёт управление AddMetadataInternal с аргументами AddMe. Сам вызов записан как отдельная инструкция.

AST · строки 1439–1442

```
1441 Вызывает AddMetadataInternal(AddMe)
```

<a id="sym-1572808"></a>

## SWidget::RemoveMetaData

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1449 · function

```
int32 SWidget::RemoveMetaData(const TSharedRef<MetaDataType> & RemoveMe)
```

AST · строки 1449–1462

```
1451 Объявляет — int32 Index = MetaData.Find(RemoveMe);
1452 Если (Index == INDEX_NONE)
1454   Возвращает 0
1457 Вызывает checkf(Index != 0 || !HasRegisteredSlateAttribute(), TEXT("The first slot is reserved for SlateAttribute"))
1458 Вызывает MetaData.RemoveAtSwap(Index, 1)
1460 Вызывает OnRemovedMetadata(RemoveMe)
1461 Возвращает 1
```

<a id="sym-1572809"></a>

## SWidget::FindOrAddMetaData

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1469 · function

```
TSharedRef<MetaDataType> SWidget::FindOrAddMetaData()
```

AST · строки 1469–1479

```
1471 Если (TSharedPtr<MetaDataType> FoundMetaData = GetMetaData<MetaDataType>())
1473   Возвращает FoundMetaData.ToSharedRef()
1476 Объявляет — TSharedRef<MetaDataType> NewMetaData = MakeShared<MetaDataType>();
1477 Вызывает AddMetadataInternal(NewMetaData)
1478 Возвращает NewMetaData
```

<a id="sym-1572810"></a>

## SWidget::OnAddedMetadata

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1482 · function

```
void SWidget::OnAddedMetadata(const TSharedRef<ISlateMetaData> & AddedMetaData)
```

AST · строки 1482–1484

```
1483 Пустое тело функции.
```

<a id="sym-1572811"></a>

## SWidget::OnRemovedMetadata

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1486 · function

```
void SWidget::OnRemovedMetadata(const TSharedRef<ISlateMetaData> & RemovedMetaData)
```

AST · строки 1486–1488

```
1487 Пустое тело функции.
```

<a id="sym-1572812"></a>

## SWidget::AddMetadataInternal

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1492 · prototype

```
void SWidget::AddMetadataInternal(const TSharedRef<ISlateMetaData> & AddMe)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568413)

<a id="sym-1572813"></a>

## SWidget::RemoveAllMetaData

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1495 · function

```
int32 SWidget::RemoveAllMetaData()
```

AST · строки 1495–1509

```
1497 Объявляет — int32 NumBefore = MetaData.Num();
1498 Цикл — for (int32 Index = NumBefore - 1; Index >= 0; --Index)
1500   Объявляет — const auto& MetaDataEntry = MetaData[Index];
1501   Если (MetaDataEntry->IsOfType<MetaDataType>())
1503     Вызывает checkf(Index != 0 || !HasRegisteredSlateAttribute(), TEXT("The first slot is reserved for SlateAttribute"))
1504     Вызывает MetaData.RemoveAtSwap(Index)
1505     Вызывает OnRemovedMetadata(MetaDataEntry)
1508 Возвращает NumBefore - MetaData.Num()
```

<a id="sym-1572814"></a>

## SWidget::RemoveMetaData

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1512 · function

```
bool SWidget::RemoveMetaData()
```

AST · строки 1512–1526

```
1514 Цикл — for (int32 Index = MetaData.Num() - 1; Index >= 0; --Index)
1516   Объявляет — const auto& MetaDataEntry = MetaData[Index];
1517   Если (MetaDataEntry->IsOfType<MetaDataType>())
1519     Вызывает checkf(Index != 0 || !HasRegisteredSlateAttribute(), TEXT("The first slot is reserved for SlateAttribute"))
1520     Вызывает MetaData.RemoveAtSwap(Index)
1521     Вызывает OnRemovedMetadata(MetaDataEntry)
1522     Возвращает true
1525 Возвращает false
```

<a id="sym-1572815"></a>

## SWidget::SetOnMouseButtonDown

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1531 · prototype

```
void SWidget::SetOnMouseButtonDown(FPointerEventHandler EventHandler)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568407)

Комментарий исходника

```
See OnMouseButtonDown event
```

<a id="sym-1572816"></a>

## SWidget::SetOnMouseButtonUp

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1534 · prototype

```
void SWidget::SetOnMouseButtonUp(FPointerEventHandler EventHandler)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568408)

Комментарий исходника

```
See OnMouseButtonUp event
```

<a id="sym-1572817"></a>

## SWidget::SetOnMouseMove

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1537 · prototype

```
void SWidget::SetOnMouseMove(FPointerEventHandler EventHandler)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568409)

Комментарий исходника

```
See OnMouseMove event
```

<a id="sym-1572818"></a>

## SWidget::SetOnMouseDoubleClick

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1540 · prototype

```
void SWidget::SetOnMouseDoubleClick(FPointerEventHandler EventHandler)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568410)

Комментарий исходника

```
See OnMouseDoubleClick event
```

<a id="sym-1572819"></a>

## SWidget::SetOnMouseEnter

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1543 · prototype

```
void SWidget::SetOnMouseEnter(FNoReplyPointerEventHandler EventHandler)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568411)

Комментарий исходника

```
See OnMouseEnter event
```

<a id="sym-1572820"></a>

## SWidget::SetOnMouseLeave

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1546 · prototype

```
void SWidget::SetOnMouseLeave(FSimpleNoReplyPointerEventHandler EventHandler)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568412)

Комментарий исходника

```
See OnMouseLeave event
```

<a id="sym-1572821"></a>

## SWidget::ToString

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1553 · prototype

```
FString SWidget::ToString() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568365)

Комментарий исходника

```
@return A String representation of the widget
```

<a id="sym-1572822"></a>

## SWidget::GetTypeAsString

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1556 · prototype

```
FString SWidget::GetTypeAsString() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568366)

Комментарий исходника

```
@return A String of the widget's type
```

<a id="sym-1572823"></a>

## SWidget::GetType

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1559 · prototype

```
FName SWidget::GetType() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568367)

Комментарий исходника

```
@return The widget's type as an FName ID
```

<a id="sym-1572824"></a>

## SWidget::IsTableView

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1561 · function

```
bool SWidget::IsTableView() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1561–1561

```
1561 Возвращает false
```

<a id="sym-1572825"></a>

## SWidget::GetReadableLocation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1564 · prototype

```
FString SWidget::GetReadableLocation() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568368)

Комментарий исходника

```
@return A String of the widget's code location in readable format "BaseFileName(LineNumber)"
```

<a id="sym-1572826"></a>

## SWidget::GetCreatedInLocation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1567 · prototype

```
FName SWidget::GetCreatedInLocation() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568369)

Комментарий исходника

```
@return An FName of the widget's code location (full path with number == line number of the file)
```

<a id="sym-1572827"></a>

## SWidget::GetTag

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1570 · prototype

```
FName SWidget::GetTag() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568370)

Комментарий исходника

```
@return The name this widget was tagged with
```

<a id="sym-1572828"></a>

## SWidget::GetAllocSize

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1573 · function

```
size_t SWidget::GetAllocSize() const
```

AST · строки 1573–1573

```
1573 Возвращает AllocSize
```

<a id="sym-1572829"></a>

## SWidget::GetId

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1578 · function

```
uint64 SWidget::GetId() const
```

AST · строки 1578–1578

```
1578 Возвращает UniqueIdentifier
```

<a id="sym-1572830"></a>

## SWidget::GetForegroundColor

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1582 · prototype

```
FSlateColor SWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568371)

Комментарий исходника

```
@return the Foreground color that this widget sets; unset options if the widget does not set a foreground color
```

<a id="sym-1572831"></a>

## SWidget::GetDisabledForegroundColor

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1585 · prototype

```
FSlateColor SWidget::GetDisabledForegroundColor() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568372)

Комментарий исходника

```
@return the Foreground color that this widget sets when this widget or any of its ancestors are disabled; unset options if the widget does not set a foreground color
```

<a id="sym-1572832"></a>

## SWidget::GetCachedGeometry

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1588 · prototype

```
const FGeometry & SWidget::GetCachedGeometry() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568373)

Комментарий исходника

```
UE_DEPRECATED(4.23, "GetCachedGeometry has been deprecated, use GetTickSpaceGeometry instead")
```

<a id="sym-1572833"></a>

## SWidget::GetTickSpaceGeometry

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1599 · prototype

```
const FGeometry & SWidget::GetTickSpaceGeometry() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568374)

Комментарий исходника

```
Gets the last geometry used to Tick the widget.  This data may not exist yet if this call happens prior to
the widget having been ticked/painted, or it may be out of date, or a frame behind.

We recommend not to use this data unless there's no other way to solve your problem.  Normally in Slate we
try and handle these issues by making a dependent widget part of the hierarchy, as to avoid frame behind
or what are referred to as hysteresis problems, both caused by depending on geometry from the previous frame
being used to advise how to layout a dependent object the current frame.
```

<a id="sym-1572834"></a>

## SWidget::GetPaintSpaceGeometry

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1605 · prototype

```
const FGeometry & SWidget::GetPaintSpaceGeometry() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568375)

Комментарий исходника

```
Gets the last geometry used to Tick the widget.  This data may not exist yet if this call happens prior to
the widget having been ticked/painted, or it may be out of date, or a frame behind.
```

<a id="sym-1572835"></a>

## SWidget::GetCurrentClippingState

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1608 · function

```
const TOptional<FSlateClippingState> & SWidget::GetCurrentClippingState() const
```

Границы Ctags · строки 1608–1608

```
1608 Возвращает PersistentState.InitialClipState
```

<a id="sym-1572836"></a>

## SWidget::Advanced_IsWindow

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1611 · function

```
bool SWidget::Advanced_IsWindow() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1611–1611

```
1611 Возвращает false
```

<a id="sym-1572837"></a>

## SWidget::Advanced_IsInvalidationRoot

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1612 · function

```
bool SWidget::Advanced_IsInvalidationRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1612–1612

```
1612 Возвращает false
```

<a id="sym-1572838"></a>

## SWidget::Advanced_AsInvalidationRoot

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1613 · function

```
const FSlateInvalidationRoot * SWidget::Advanced_AsInvalidationRoot() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1613–1613

```
1613 Возвращает nullptr
```

<a id="sym-1572839"></a>

## SWidget::SupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1619 · prototype

```
bool SWidget::SupportsInvalidation() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568414)

Комментарий исходника

```
Returns true if this widget's class supports invalidation. This value never changes.
```

<a id="sym-1572840"></a>

## SWidget::SupportsInvalidationRecursive

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1652 · prototype

```
bool SWidget::SupportsInvalidationRecursive(EInvalidationStrategy InInvalidationStrategy) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568415)

Комментарий исходника

```
Returns true if this widget and all of its children support invalidation.
This value is cached, and will be reused if InInvalidationStrategy is set to UseCachedValue.
```

<a id="sym-1572841"></a>

## SWidget::SetSelfAndParentsAsNotSupportingInvalidation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1655 · prototype

```
void SWidget::SetSelfAndParentsAsNotSupportingInvalidation()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568416)

Комментарий исходника

```
Fast path to invalidate all ancestors when a descendant widget is not supporting invalidation.
```

<a id="sym-1572842"></a>

## SWidget::InvalidateCachedSupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1658 · prototype

```
void SWidget::InvalidateCachedSupportsInvalidation()
```

Комментарий исходника

```
Sets this widget and its ancestors as needing to have their SupportsInvalidationRecursive refreshed.
```

<a id="sym-1572843"></a>

## SWidget::SetClassSupportsInvalidation

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1661 · prototype

```
void SWidget::SetClassSupportsInvalidation(bool bClassSupportsInvalidation)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568418)

Комментарий исходника

```
Store the value from the TWidgetTypeTraits<>::SupportsInvalidation just after the widget is created
```

<a id="sym-1572844"></a>

## SWidget::Debug_GetCachedInvalidationResult

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1664 · function

```
ECachedInvalidationResult SWidget::Debug_GetCachedInvalidationResult() const
```

AST · строки 1664–1664

```
1664 Возвращает CachedSupportsInvalidationRecursive
```

<a id="sym-1572845"></a>

## SWidget::SWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1675 · prototype

```
SWidget::SWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568288)

Комментарий исходника

```
Hidden default constructor.

Use SNew(WidgetClassName) to instantiate new widgets.

@see SNew
```

<a id="sym-1572846"></a>

## SWidget::SWidgetConstruct

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1678 · prototype

```
void SWidget::SWidgetConstruct(const FSlateBaseNamedArgs & Args)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568290)

Комментарий исходника

```
Construct a SWidget based on initial parameters.
```

<a id="sym-1572847"></a>

## SWidget::IsConstructed

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1681 · function

```
bool SWidget::IsConstructed() const
```

AST · строки 1681–1681

```
1681 Возвращает bIsDeclarativeSyntaxConstructionCompleted
```

<a id="sym-1572848"></a>

## SWidget::FindChildGeometries

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1692 · prototype

```
bool SWidget::FindChildGeometries(const FGeometry & MyGeometry,const TSet<TSharedRef<SWidget>> & WidgetsToFind,TMap<TSharedRef<SWidget>,FArrangedWidget> & OutResult) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568360)

Комментарий исходника

```
Find the geometry of a descendant widget. This method assumes that WidgetsToFind are a descendants of this widget.
Note that not all widgets are guaranteed to be found; OutResult will contain null entries for missing widgets.

@param MyGeometry      The geometry of this widget.
@param WidgetsToFind   The widgets whose geometries we wish to discover.
@param OutResult       A map of widget references to their respective geometries.
@return True if all the WidgetGeometries were found. False otherwise.
```

<a id="sym-1572849"></a>

## SWidget::FindChildGeometries_Helper

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1701 · prototype

```
void SWidget::FindChildGeometries_Helper(const FGeometry & MyGeometry,const TSet<TSharedRef<SWidget>> & WidgetsToFind,TMap<TSharedRef<SWidget>,FArrangedWidget> & OutResult) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568361)

Комментарий исходника

```
Actual implementation of FindChildGeometries.

@param MyGeometry      The geometry of this widget.
@param WidgetsToFind   The widgets whose geometries we wish to discover.
@param OutResult       A map of widget references to their respective geometries.
```

<a id="sym-1572850"></a>

## SWidget::FindChildGeometry

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1710 · prototype

```
FGeometry SWidget::FindChildGeometry(const FGeometry & MyGeometry,TSharedRef<SWidget> WidgetToFind) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568362)

Комментарий исходника

```
Find the geometry of a descendant widget. This method assumes that WidgetToFind is a descendant of this widget.

@param MyGeometry   The geometry of this widget.
@param WidgetToFind The widget whose geometry we wish to discover.
@return the geometry of WidgetToFind.
```

<a id="sym-1572851"></a>

## SWidget::FindChildUnderMouse

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1713 · prototype

```
int32 SWidget::FindChildUnderMouse(const FArrangedChildren & Children,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568363)

Комментарий исходника

```
@return The index of the child that the mouse is currently hovering
```

<a id="sym-1572852"></a>

## SWidget::FindChildUnderPosition

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1716 · prototype

```
int32 SWidget::FindChildUnderPosition(const FArrangedChildren & Children,const UE::Slate::FDeprecateVector2DParameter & ArrangedSpacePosition)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568364)

Комментарий исходника

```
@return The index of the child that is under the specified position
```

<a id="sym-1572853"></a>

## SWidget::ShouldBeEnabled

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1724 · function

```
bool SWidget::ShouldBeEnabled(bool InParentEnabled) const
```

AST · строки 1724–1728

```
1727 Возвращает InParentEnabled && IsEnabled()
```

<a id="sym-1572854"></a>

## SWidget::GetFocusBrush

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1731 · prototype

```
const FSlateBrush * SWidget::GetFocusBrush() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568356)

Комментарий исходника

```
@return a brush to draw focus, nullptr if no focus drawing is desired
```

<a id="sym-1572855"></a>

## SWidget::ComputeVolatility

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1737 · function

```
bool SWidget::ComputeVolatility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1737–1737

```
1737 Возвращает false
```

<a id="sym-1572856"></a>

## SWidget::AccessWidgetVisibilityAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1744 · function

```
TAttribute<EVisibility> SWidget::AccessWidgetVisibilityAttribute(const TSharedRef<SWidget> & Widget)
```

AST · строки 1744–1747

```
1746 Возвращает Widget->VisibilityAttribute.ToAttribute(Widget.Get())
```

<a id="sym-1572857"></a>

## SWidget::OnClippingChanged

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1753 · prototype

```
void SWidget::OnClippingChanged()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568393)

Комментарий исходника

```
Called when clipping is changed.  Should be used to forward clipping states onto potentially
hidden children that actually are responsible for clipping the content.
```

<a id="sym-1572858"></a>

## SWidget::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1771 · prototype

```
int32 SWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 1771–1771

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572859"></a>

## SWidget::OnArrangeChildren

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1780 · prototype

```
void SWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Явное объявление · строки 1780–1780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1572860"></a>

## SWidget::Prepass_Internal

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1782 · prototype

```
void SWidget::Prepass_Internal(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568400)

<a id="sym-1572861"></a>

## SWidget::GetPrepassLayoutScaleMultiplier

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1785 · function

```
float SWidget::GetPrepassLayoutScaleMultiplier() const
```

Выбирает возвращаемое выражение по условию bPrepassLayoutScaleMultiplierSet. При истинном условии вычисляется PrepassLayoutScaleMultiplierValue, при ложном — 1.0f.

AST · строки 1785–1788

```
1787 Возвращает bPrepassLayoutScaleMultiplierSet ? PrepassLayoutScaleMultiplierValue : 1.0f
```

<a id="sym-1572862"></a>

## SWidget::Prepass_ChildLoop

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1790 · prototype

```
void SWidget::Prepass_ChildLoop(float InLayoutScaleMultiplier,FChildren * MyChildren)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568401)

<a id="sym-1572863"></a>

## SWidget::RegisterActiveTimer

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1816 · prototype

```
TSharedRef<FActiveTimerHandle> SWidget::RegisterActiveTimer(float TickPeriod,FWidgetActiveTimerDelegate TickFunction)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568403)

Комментарий исходника

```
Registers an "active timer" delegate that will execute at some regular interval. TickFunction will not be called until the specified interval has elapsed once.
A widget can register as many delegates as it needs. Be careful when registering to avoid duplicate active timers.

An active timer can be UnRegistered in one of three ways:
  1. Call UnRegisterActiveTimer using the active timer handle that is returned here.
  2. Have your delegate return EActiveTimerReturnType::Stop.
  3. Destroying the widget

Active Timers
--------------
Slate may go to sleep when there is no user interaction for some time to save power.
However, some UI elements may need to "drive" the UI even when the user is not providing any input
(ie, animations, viewport rendering, async polling, etc). A widget notifies Slate of this by
registering an "Active Timer" that is executed at a specified frequency to drive the UI.
In this way, slate can go to sleep when there is no input and no active timer needs to fire.
When any active timer needs to fire, all of Slate will do a Tick and Paint pass.

@param Period The time period to wait between each execution of the timer. Pass zero to fire the timer once per frame.
                     If an interval is missed, the delegate is NOT called more than once.
@param TimerFunction The active timer delegate to call every Period seconds.
@return An active timer handle that can be used to UnRegister later.
```

<a id="sym-1572864"></a>

## SWidget::UnRegisterActiveTimer

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1821 · prototype

```
void SWidget::UnRegisterActiveTimer(const TSharedRef<FActiveTimerHandle> & ActiveTimerHandle)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568404)

Комментарий исходника

```
Unregisters an active timer handle. This is optional, as the delegate can UnRegister itself by returning EActiveTimerReturnType::Stop.
```

<a id="sym-1572865"></a>

## SWidget::HasActiveTimers

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1824 · function

```
bool SWidget::HasActiveTimers() const
```

AST · строки 1824–1827

```
1826 Возвращает bHasActiveTimers
```

<a id="sym-1572866"></a>

## SWidget::ExecuteActiveTimers

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1832 · prototype

```
void SWidget::ExecuteActiveTimers(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568405)

Комментарий исходника

```
Iterates over the active timer handles on the widget and executes them if their interval has elapsed.
```

<a id="sym-1572867"></a>

## SWidget::SetAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1840 · function

```
bool SWidget::SetAttribute(TAttribute<TargetValueType> & TargetValue,const TAttribute<SourceValueType> & SourceValue,EInvalidateWidgetReason BaseInvalidationReason)
```

Возвращает результат SetWidgetAttribute с аргументами *this, TargetValue, SourceValue, BaseInvalidationReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1840–1843

```
1842 Возвращает SetWidgetAttribute(*this, TargetValue, SourceValue, BaseInvalidationReason)
```

<a id="sym-1572868"></a>

## SWidget::GetEnabledStateAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1846 · function

```
TSlateAttributeRef<bool> SWidget::GetEnabledStateAttribute() const
```

AST · строки 1846–1846

```
1846 Возвращает TSlateAttributeRef<bool>(SharedThis(this), EnabledStateAttribute)
```

<a id="sym-1572869"></a>

## SWidget::GetHoveredAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1848 · function

```
TSlateAttributeRef<bool> SWidget::GetHoveredAttribute() const
```

AST · строки 1848–1848

```
1848 Возвращает TSlateAttributeRef<bool>(SharedThis(this), HoveredAttribute)
```

<a id="sym-1572870"></a>

## SWidget::GetVisibilityAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1850 · function

```
TSlateAttributeRef<EVisibility> SWidget::GetVisibilityAttribute() const
```

AST · строки 1850–1850

```
1850 Возвращает TSlateAttributeRef<EVisibility>(SharedThis(this), VisibilityAttribute)
```

<a id="sym-1572871"></a>

## SWidget::GetRenderTransformAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1852 · function

```
TSlateAttributeRef<TOptional<FSlateRenderTransform>> SWidget::GetRenderTransformAttribute() const
```

AST · строки 1852–1852

```
1852 Возвращает TSlateAttributeRef<TOptional<FSlateRenderTransform>>(SharedThis(this), RenderTransformAttribute)
```

<a id="sym-1572872"></a>

## SWidget::GetRenderTransformPivotAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1854 · function

```
TSlateAttributeRef<FVector2D> SWidget::GetRenderTransformPivotAttribute() const
```

AST · строки 1854–1854

```
1854 Возвращает TSlateAttributeRef<FVector2D>(SharedThis(this), RenderTransformPivotAttribute)
```

<a id="sym-1572873"></a>

## SWidget::~SWidget

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 1858 · prototype

```
SWidget::~SWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568289)

Комментарий исходника

```
Dtor ensures that active timer handles are UnRegistered with the SlateApplication.
```

<a id="sym-1572874"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 2073 · function

```
FArrangedWidget FGeometry::MakeChild(const TSharedRef<SWidget> & ChildWidget,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & LayoutTransform) const
```

AST · строки 2073–2087

```
2077 Объявляет — const TOptional<FSlateRenderTransform> RenderTransform = ChildWidget->GetRenderTransformWithRespectToFlowDirection();
2078 Если (RenderTransform.IsSet() )
2080   Объявляет — const FVector2f RenderTransformPivot = UE::Slate::CastToVector2f(ChildWidget->GetRenderTransformPivotWithRespectToFlowDirection());
2081   Возвращает FArrangedWidget(ChildWidget, MakeChild(InLocalSize, LayoutTransform, RenderTransform.GetValue(), RenderTransformPivot))
2083 Иначе
2085   Возвращает FArrangedWidget(ChildWidget, MakeChild(InLocalSize, LayoutTransform))
```

<a id="sym-1572875"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 2089 · function

```
FArrangedWidget FGeometry::MakeChild(const TSharedRef<SWidget> & ChildWidget,const FLayoutGeometry & LayoutGeometry) const
```

AST · строки 2089–2092

```
2091 Возвращает MakeChild(ChildWidget, FVector2f(LayoutGeometry.GetSizeInLocalSpace()), LayoutGeometry.GetLocalToParentTransform())
```

<a id="sym-1572876"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 2094 · function

```
FArrangedWidget FGeometry::MakeChild(const TSharedRef<SWidget> & ChildWidget,const UE::Slate::FDeprecateVector2DParameter & ChildOffset,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,float ChildScale) const
```

AST · строки 2094–2099

```
2098 Возвращает MakeChild(ChildWidget, UE::Slate::CastToVector2f(InLocalSize), FSlateLayoutTransform(ChildScale, TransformPoint(ChildScale, UE::Slate::CastToVector2f(ChildOffset))))
```

<a id="sym-1572877"></a>

## SetWidgetAttribute

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 2102 · function

```
bool SetWidgetAttribute(SWidget & ThisWidget,TAttribute<TargetValueType> & TargetValue,const TAttribute<SourceValueType> & SourceValue,EInvalidateWidgetReason BaseInvalidationReason)
```

AST · строки 2102–2121

```
2104 Если (!TargetValue.IdenticalTo(SourceValue))
2106   Объявляет — const bool bWasBound = TargetValue.IsBound();
2107   Объявляет — const bool bBoundnessChanged = bWasBound != SourceValue.IsBound();
2108   Записывает в TargetValue значение SourceValue
2110   Объявляет — EInvalidateWidgetReason InvalidateReason = BaseInvalidationReason;
2111   Если (bBoundnessChanged)
2113     Обновляет InvalidateReason операцией |= с EInvalidateWidgetReason::PaintAndVolatility
2116   Вызывает ThisWidget.Invalidate(InvalidateReason)
2117   Возвращает true
2120 Возвращает false
```

<a id="sym-1572878"></a>

## LexToString

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 2126 · function

```
const TCHAR * LexToString(SWidget::EInvalidationStrategy Strategy)
```

AST с фрагментами · строки 2126–2137

```
2128 Операция — #define INVALIDATION_STRATEGY_LEXTOSTRING(Name) case SWidget::EInvalidationStrategy::Name: return TEXT(#Name);
2129 Выбор ветви — switch (Strategy)
2131   Вызывает INVALIDATION_STRATEGY_LEXTOSTRING(UseCachedValue)
2132   Вызывает INVALIDATION_STRATEGY_LEXTOSTRING(RecomputeSelf)
2133   Ветка default
2134     Возвращает TEXT("Unknown")
2136 Операция — #undef INVALIDATION_STRATEGY_LEXTOSTRING
```

<a id="sym-1572879"></a>

## LexToString

Source/Runtime/SlateCore/Public/Widgets/SWidget.h, строка 2139 · function

```
const TCHAR * LexToString(SWidget::ECachedInvalidationResult Result)
```

AST с фрагментами · строки 2139–2154

```
2141 Операция — #define INVALIDATION_RESULT_LEXTOSTRING(Name) case SWidget::ECachedInvalidationResult::Name: return TEXT(#Name);
2142 Выбор ветви — switch (Result)
2144   Вызывает INVALIDATION_RESULT_LEXTOSTRING(NeedsRefresh)
2145   Вызывает INVALIDATION_RESULT_LEXTOSTRING(Refreshing)
2146   Вызывает INVALIDATION_RESULT_LEXTOSTRING(SupportsInvalidation)
2147   Вызывает INVALIDATION_RESULT_LEXTOSTRING(ClassNotSupportingInvalidation)
2148   Вызывает INVALIDATION_RESULT_LEXTOSTRING(ChildrenNotSupportingInvalidation)
2149   Вызывает INVALIDATION_RESULT_LEXTOSTRING(InvalidParent)
2150   Ветка default
2151     Возвращает TEXT("Unknown")
2153 Операция — #undef INVALIDATION_RESULT_LEXTOSTRING
```

<a id="sym-1572880"></a>

## FScopeCycleCounterSWidget::FScopeCycleCounterSWidget

Source/Runtime/SlateCore/Public/Widgets/SWidgetUtils.h, строка 16 · function

```
FScopeCycleCounterSWidget::FScopeCycleCounterSWidget(const SWidget * Widget)
```

AST · строки 16–40

```
18 Если (Widget)
20   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
21     Объявляет — const bool bCpuChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel);
22     Ветка препроцессора — #else
23       Объявляет — const bool bCpuChannelEnabled = false;
25   Объявляет — bool bStarted = false;
26   Объявляет — TStatId WidgetStatId = Widget->GetStatID(bCpuChannelEnabled);
27   Если (FThreadStats::IsCollectingData(WidgetStatId))
29     Вызывает Start(WidgetStatId)
30     Записывает в bStarted значение true
33   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
34     Если (!bStarted && bCpuChannelEnabled && WidgetStatId.IsValidStat())
36       Вызывает StartTrace(WidgetStatId.GetName(), WidgetStatId.GetStatDescriptionWIDE())
```

<a id="sym-1572881"></a>

## FScopeCycleCounterSWidget::~FScopeCycleCounterSWidget

Source/Runtime/SlateCore/Public/Widgets/SWidgetUtils.h, строка 45 · function

```
FScopeCycleCounterSWidget::~FScopeCycleCounterSWidget()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Stop()
```

<a id="sym-1572882"></a>

## FScopeCycleCounterSWidget::FScopeCycleCounterSWidget

Source/Runtime/SlateCore/Public/Widgets/SWidgetUtils.h, строка 63 · function

```
FScopeCycleCounterSWidget::FScopeCycleCounterSWidget(const SWidget * Widget)
```

AST · строки 63–77

```
64 Инициализирует — : ScopeCycleCounter(Widget ? Widget->GetStatID().StatString : nullptr)
66 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
67   Если (GCycleStatsShouldEmitNamedEvents && UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel) && Widget)
69     Объявляет — const TStatId StatId = Widget->GetStatID();
70     Если (StatId.IsValidStat())
72       Записывает в bPop значение true
73       Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(StatId.StatString)
```

<a id="sym-1572883"></a>

## FScopeCycleCounterSWidget::~FScopeCycleCounterSWidget

Source/Runtime/SlateCore/Public/Widgets/SWidgetUtils.h, строка 79 · function

```
FScopeCycleCounterSWidget::~FScopeCycleCounterSWidget()
```

AST · строки 79–87

```
81 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
82   Если (bPop)
84     Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-1572884"></a>

## DECLARE_DELEGATE

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 46 · prototype

```
DECLARE_DELEGATE(FOnWindowActivated)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWindowActivated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1572885"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 47 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWindowActivatedEvent)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowActivatedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1572886"></a>

## DECLARE_DELEGATE

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 50 · prototype

```
DECLARE_DELEGATE(FOnWindowDeactivated)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWindowDeactivated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1572887"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 51 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWindowDeactivatedEvent)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowDeactivatedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1572888"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 54 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWindowClosed,const TSharedRef<SWindow> &)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWindowClosed,const TSharedRef<SWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1572889"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 55 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWindowClosedEvent,const TSharedRef<SWindow> &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowClosedEvent,const TSharedRef<SWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1572890"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 58 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWindowMoved,const TSharedRef<SWindow> &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWindowMoved,const TSharedRef<SWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1572891"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 61 · prototype

```
DECLARE_DELEGATE_OneParam(FRequestDestroyWindowOverride,const TSharedRef<SWindow> &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequestDestroyWindowOverride,const TSharedRef<SWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1572892"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 64 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FOnSwitchWorldHack,int32)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnSwitchWorldHack,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1572893"></a>

## FWindowTransparency::FWindowTransparency

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 103 · function

```
FWindowTransparency::FWindowTransparency(EWindowTransparency In)
```

AST · строки 103–103

```
103 Инициализирует — : Value(In)
103 Пустое тело функции.
```

<a id="sym-1572894"></a>

## FOverlayPopupLayer::FOverlayPopupLayer

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 114 · prototype

```
FOverlayPopupLayer::FOverlayPopupLayer(const TSharedRef<SWindow> & InitHostWindow,const TSharedRef<SWidget> & InitPopupContent,TSharedPtr<SOverlay> InitOverlay)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568429)

<a id="sym-1572895"></a>

## FOverlayPopupLayer::Remove

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 116 · prototype

```
void FOverlayPopupLayer::Remove()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568430)

<a id="sym-1572896"></a>

## FOverlayPopupLayer::GetAbsoluteClientRect

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 117 · prototype

```
FSlateRect FOverlayPopupLayer::GetAbsoluteClientRect()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568431)

<a id="sym-1572897"></a>

## FPopupLayerSlot::FPopupLayerSlot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 132 · function

```
FPopupLayerSlot::FPopupLayerSlot()
```

AST · строки 132–140

```
133 Инициализирует — : TSlotBase<FPopupLayerSlot>() , DesktopPosition_Attribute(FVector2D::ZeroVector) , WidthOverride_Attribute() , HeightOverride_Attribute() , Scale_Attribute(1.0f) , Clamp_Attribute(false) , ClampBuffer_Attribute(FVector2D::ZeroVector)
140 Пустое тело функции.
```

<a id="sym-1572898"></a>

## FPopupLayerSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 142 · function

```
FPopupLayerSlot::SLATE_SLOT_BEGIN_ARGS(FPopupLayerSlot,TSlotBase<FPopupLayerSlot>)
```

Границы Ctags · строки 142–184

```
159 Если (InArgs._DesktopPosition.IsSet())
161   Вызывает SetDesktopPosition(MoveTemp(InArgs._DesktopPosition))
163 Если (InArgs._WidthOverride.IsSet())
165   Вызывает SetWidthOverride(MoveTemp(InArgs._WidthOverride))
167 Если (InArgs._HeightOverride.IsSet())
169   Вызывает SetHeightOverride(MoveTemp(InArgs._HeightOverride))
171 Если (InArgs._Scale.IsSet())
173   Вызывает SetScale(MoveTemp(InArgs._Scale))
175 Если (InArgs._ClampToWindow.IsSet())
177   Вызывает SetClampToWindow(MoveTemp(InArgs._ClampToWindow))
179 Если (InArgs._ClampBuffer.IsSet())
181   Вызывает SetClampBuffer(MoveTemp(InArgs._ClampBuffer))
183 Вызывает TSlotBase<FPopupLayerSlot>::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1572899"></a>

## FPopupLayerSlot::SetDesktopPosition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 187 · function

```
void FPopupLayerSlot::SetDesktopPosition(TAttribute<FVector2D> InDesktopPosition)
```

AST · строки 187–190

```
189 Записывает в DesktopPosition_Attribute значение MoveTemp(InDesktopPosition)
```

<a id="sym-1572900"></a>

## FPopupLayerSlot::SetWidthOverride

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 193 · function

```
void FPopupLayerSlot::SetWidthOverride(TAttribute<float> InWidthOverride)
```

AST · строки 193–196

```
195 Записывает в WidthOverride_Attribute значение MoveTemp(InWidthOverride)
```

<a id="sym-1572901"></a>

## FPopupLayerSlot::SetHeightOverride

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 199 · function

```
void FPopupLayerSlot::SetHeightOverride(TAttribute<float> InHeightOverride)
```

AST · строки 199–202

```
201 Записывает в HeightOverride_Attribute значение MoveTemp(InHeightOverride)
```

<a id="sym-1572902"></a>

## FPopupLayerSlot::SetScale

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 205 · function

```
void FPopupLayerSlot::SetScale(TAttribute<float> InScale)
```

AST · строки 205–208

```
207 Записывает в Scale_Attribute значение MoveTemp(InScale)
```

<a id="sym-1572903"></a>

## FPopupLayerSlot::SetClampToWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 211 · function

```
void FPopupLayerSlot::SetClampToWindow(TAttribute<bool> InClamp_Attribute)
```

AST · строки 211–214

```
213 Записывает в Clamp_Attribute значение MoveTemp(InClamp_Attribute)
```

<a id="sym-1572904"></a>

## FPopupLayerSlot::SetClampBuffer

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 217 · function

```
void FPopupLayerSlot::SetClampBuffer(TAttribute<FVector2D> InClampBuffer_Attribute)
```

AST · строки 217–220

```
219 Записывает в ClampBuffer_Attribute значение MoveTemp(InClampBuffer_Attribute)
```

<a id="sym-1572905"></a>

## SWindow::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 247 · function

```
SWindow::SLATE_BEGIN_ARGS(SWindow)
```

AST · строки 247–278

```
248 Инициализирует — : _Type( EWindowType::Normal ) , _Style( &FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window") ) , _Title() , _bDragAnywhere( false ) , _AutoCenter( EAutoCenter::PreferredWorkArea ) , _ScreenPosition( FVector2f::ZeroVector ) , _ClientSize( FVector2f::ZeroVector ) , _AdjustInitialSizeAndPositionForDPIScale(true) , _SupportsTransparency( EWindowTransparency::None ) , _InitialOpacity( 1.0f ) , _IsInitiallyMaximized( false ) , _IsInitiallyMinimized(false) , _SizingRule( ESizingRule::UserSized ) , _IsPopupWindow( false ) , _IsTopmostWindow( false ) , _FocusWhenFirstShown(true) , _FocusUserIndex( INDEX_NONE ) , _ActivationPolicy( EWindowActivationPolicy::Always ) , _UseOSWindowBorder( false ) , _HasCloseButton( true ) , _SupportsMaximize( true ) , _SupportsMinimize( true ) , _ShouldPreserveAspectRatio( false ) , _CreateTitleBar( true ) , _SaneWindowPlacement( true ) , _LayoutBorder( _Style->BorderPadding ) , _UserResizeBorder(FMargin(5, 5, 5, 5)) , _bManualManageDPI( false ) , _CloseButtonToolTipText(NSLOCTEXT("SWindow", "Window_DefaultCloseButtonToolTip", "Close"))
277 Пустое тело функции.
```

<a id="sym-1572906"></a>

## SWindow::SLATE_ARGUMENT

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 281 · prototype

```
SWindow::SLATE_ARGUMENT(EWindowType,Type)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Type of this window
```

<a id="sym-1572907"></a>

## SWindow::~SWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 391 · prototype

```
SWindow::~SWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568572)

<a id="sym-1572908"></a>

## SWindow::Construct

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 395 · prototype

```
void SWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568442)

<a id="sym-1572909"></a>

## SWindow::MakeToolTipWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 402 · prototype

```
TSharedRef<SWindow> SWindow::MakeToolTipWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568444)

Комментарий исходника

```
Make a tool tip window

@return The new SWindow
```

<a id="sym-1572910"></a>

## SWindow::MakeCursorDecorator

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 409 · prototype

```
TSharedRef<SWindow> SWindow::MakeCursorDecorator()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568445)

Комментарий исходника

```
Make cursor decorator window

@return The new SWindow
```

<a id="sym-1572911"></a>

## SWindow::MakeStyledCursorDecorator

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 417 · prototype

```
TSharedRef<SWindow> SWindow::MakeStyledCursorDecorator(const FWindowStyle & InStyle)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568446)

Комментарий исходника

```
Make cursor decorator window with a non-default style

@param InStyle The style to use for the cursor decorator
@return The new SWindow
```

<a id="sym-1572912"></a>

## SWindow::MakeNotificationWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 424 · prototype

```
TSharedRef<SWindow> SWindow::MakeNotificationWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568443)

Комментарий исходника

```
Make a notification window

@return The new SWindow
```

<a id="sym-1572913"></a>

## SWindow::ComputeWindowSizeForContent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 430 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::ComputeWindowSizeForContent(UE::Slate::FDeprecateVector2DParameter ContentSize)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568447)

Комментарий исходника

```
@param ContentSize      The size of content that we want to accommodate 

@return The size of the window necessary to accommodate the given content
```

<a id="sym-1572914"></a>

## SWindow::GetType

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 437 · function

```
EWindowType SWindow::GetType() const
```

AST · строки 437–440

```
439 Возвращает Type
```

<a id="sym-1572915"></a>

## SWindow::GetTitle

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 447 · function

```
FText SWindow::GetTitle() const
```

Возвращает результат Title.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает Title.Get()
```

<a id="sym-1572916"></a>

## SWindow::SetTitle

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 457 · function

```
void SWindow::SetTitle(const FText & InTitle)
```

AST · строки 457–464

```
459 Записывает в Title значение InTitle
460 Если (NativeWindow.IsValid())
462   Вызывает NativeWindow->SetText( *InTitle.ToString() )
```

<a id="sym-1572917"></a>

## SWindow::PaintWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 467 · prototype

```
int32 SWindow::PaintWindow(double CurrentTime,float DeltaTime,FSlateWindowElementList & OutDrawElements,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568575)

Комментарий исходника

```
Paint the window and all of its contents. Not the same as Paint().
```

<a id="sym-1572918"></a>

## SWindow::GetTitleBarSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 474 · prototype

```
FOptionalSize SWindow::GetTitleBarSize() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568577)

Комментарий исходника

```
Returns the size of the title bar as a Slate size parameter.  Does not take into account application scale!

@return  Title bar size
```

<a id="sym-1572919"></a>

## SWindow::GetDesiredSizeDesktopPixels

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 477 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetDesiredSizeDesktopPixels() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568578)

Комментарий исходника

```
@return the desired size in desktop pixels
```

<a id="sym-1572920"></a>

## SWindow::GetInitialDesiredSizeInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 480 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetInitialDesiredSizeInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568459)

Комментарий исходника

```
@return The initially desired screen position of the slate window
```

<a id="sym-1572921"></a>

## SWindow::GetInitialDesiredPositionInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 483 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetInitialDesiredPositionInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568460)

Комментарий исходника

```
@return The initially desired size of the slate window
```

<a id="sym-1572922"></a>

## SWindow::GetWindowGeometryInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 486 · prototype

```
FGeometry SWindow::GetWindowGeometryInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568461)

Комментарий исходника

```
Get the Geometry that describes this window. Windows in Slate are unique in that they know their own geometry.
```

<a id="sym-1572923"></a>

## SWindow::GetWindowGeometryInWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 489 · prototype

```
FGeometry SWindow::GetWindowGeometryInWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568462)

Комментарий исходника

```
@return The geometry of the window in window space (i.e. position and AbsolutePosition are 0)
```

<a id="sym-1572924"></a>

## SWindow::GetLocalToScreenTransform

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 492 · prototype

```
FSlateLayoutTransform SWindow::GetLocalToScreenTransform() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568463)

Комментарий исходника

```
@return the transform from local space to screen space (desktop space).
```

<a id="sym-1572925"></a>

## SWindow::GetLocalToWindowTransform

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 495 · prototype

```
FSlateLayoutTransform SWindow::GetLocalToWindowTransform() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568464)

Комментарий исходника

```
@return the transform from local space to window space, which is basically desktop space without the offset. Essentially contains the DPI scale.
```

<a id="sym-1572926"></a>

## SWindow::GetPositionInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 498 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetPositionInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568465)

Комментарий исходника

```
@return The position of the window in screen space
```

<a id="sym-1572927"></a>

## SWindow::GetSizeInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 501 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetSizeInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568466)

Комментарий исходника

```
@return the size of the window in screen pixels
```

<a id="sym-1572928"></a>

## SWindow::GetNonMaximizedRectInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 504 · prototype

```
FSlateRect SWindow::GetNonMaximizedRectInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568467)

Комментарий исходника

```
@return the rectangle of the window for its non-maximized state
```

<a id="sym-1572929"></a>

## SWindow::GetRectInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 507 · prototype

```
FSlateRect SWindow::GetRectInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568468)

Комментарий исходника

```
@return Rectangle that this window occupies in screen space
```

<a id="sym-1572930"></a>

## SWindow::GetClientRectInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 510 · prototype

```
FSlateRect SWindow::GetClientRectInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568469)

Комментарий исходника

```
@return Rectangle of the window's usable client area in screen space.
```

<a id="sym-1572931"></a>

## SWindow::GetClientSizeInScreen

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 513 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetClientSizeInScreen() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568470)

Комментарий исходника

```
@return the size of the window's usable client area.
```

<a id="sym-1572932"></a>

## SWindow::GetClippingRectangleInWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 516 · prototype

```
FSlateRect SWindow::GetClippingRectangleInWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568471)

Комментарий исходника

```
@return a clipping rectangle that represents this window in Window Space (i.e. always starts at 0,0)
```

<a id="sym-1572933"></a>

## SWindow::GetWindowBorderSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 519 · prototype

```
FMargin SWindow::GetWindowBorderSize(bool bIncTitleBar=false) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568472)

Комментарий исходника

```
Returns the margins used for the window border. This varies based on whether it's maximized or not.
```

<a id="sym-1572934"></a>

## SWindow::GetNonMaximizedWindowBorderSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 522 · prototype

```
FMargin SWindow::GetNonMaximizedWindowBorderSize() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568473)

Комментарий исходника

```
Returns the margins used for the window border if it's not maximized
```

<a id="sym-1572935"></a>

## SWindow::MoveWindowTo

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 525 · prototype

```
void SWindow::MoveWindowTo(UE::Slate::FDeprecateVector2DParameter NewPosition)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568474)

Комментарий исходника

```
Relocate the window to a screenspace position specified by NewPosition
```

<a id="sym-1572936"></a>

## SWindow::ReshapeWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 527 · prototype

```
void SWindow::ReshapeWindow(UE::Slate::FDeprecateVector2DParameter NewPosition,UE::Slate::FDeprecateVector2DParameter NewSize)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568475)

Комментарий исходника

```
Relocate the window to a screenspace position specified by NewPosition and resize it to NewSize
```

<a id="sym-1572937"></a>

## SWindow::ReshapeWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 528 · prototype

```
void SWindow::ReshapeWindow(const FSlateRect & InNewShape)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568476)

<a id="sym-1572938"></a>

## SWindow::Resize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 534 · prototype

```
void SWindow::Resize(UE::Slate::FDeprecateVector2DParameter NewClientSize)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568477)

Комментарий исходника

```
Resize the window to be dpi scaled NewClientSize immediately

@param NewClientSize: Client size with DPI scaling already applied that does not include border or title bars.
```

<a id="sym-1572939"></a>

## SWindow::GetFullScreenInfo

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 537 · prototype

```
FSlateRect SWindow::GetFullScreenInfo() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568479)

Комментарий исходника

```
Returns the rectangle of the screen the window is associated with
```

<a id="sym-1572940"></a>

## SWindow::IsMorphing

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 540 · prototype

```
bool SWindow::IsMorphing() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568482)

Комментарий исходника

```
@return Returns true if the window is currently morphing to a new position, shape and/or opacity
```

<a id="sym-1572941"></a>

## SWindow::IsMorphingSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 542 · prototype

```
bool SWindow::IsMorphingSize() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568483)

Комментарий исходника

```
@return Returns true if the window is currently morphing and is morphing by size
```

<a id="sym-1572942"></a>

## SWindow::MorphToPosition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 544 · prototype

```
void SWindow::MorphToPosition(const FCurveSequence & Sequence,const float TargetOpacity,const UE::Slate::FDeprecateVector2DParameter & TargetPosition)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568484)

Комментарий исходника

```
Animate the window to TargetOpacity and TargetPosition over a short period of time
```

<a id="sym-1572943"></a>

## SWindow::MorphToShape

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 546 · prototype

```
void SWindow::MorphToShape(const FCurveSequence & Sequence,const float TargetOpacity,const FSlateRect & TargetShape)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568485)

Комментарий исходника

```
Animate the window to TargetOpacity and TargetShape over a short period of time
```

<a id="sym-1572944"></a>

## SWindow::UpdateMorphTargetShape

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 548 · prototype

```
void SWindow::UpdateMorphTargetShape(const FSlateRect & TargetShape)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568493)

Комментарий исходника

```
Set a new morph shape and force the morph to run for at least one frame in order to reach that target
```

<a id="sym-1572945"></a>

## SWindow::UpdateMorphTargetPosition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 550 · prototype

```
void SWindow::UpdateMorphTargetPosition(const UE::Slate::FDeprecateVector2DParameter & TargetPosition)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568494)

Комментарий исходника

```
Set a new morph position and force the morph to run for at least one frame in order to reach that target
```

<a id="sym-1572946"></a>

## SWindow::GetMorphTargetPosition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 552 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetMorphTargetPosition() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568495)

Комментарий исходника

```
@return Returns the currently set morph target position
```

<a id="sym-1572947"></a>

## SWindow::GetMorphTargetShape

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 554 · prototype

```
FSlateRect SWindow::GetMorphTargetShape() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568496)

Комментарий исходника

```
@return Returns the currently set morph target shape
```

<a id="sym-1572948"></a>

## SWindow::FlashWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 557 · prototype

```
void SWindow::FlashWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568497)

Комментарий исходника

```
Flashed the window, used for drawing attention to modal dialogs
```

<a id="sym-1572949"></a>

## SWindow::DrawAttention

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 566 · prototype

```
void SWindow::DrawAttention(const FWindowDrawAttentionParameters & Parameters)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568498)

Комментарий исходника

```
Attempts to draw the user's attention to this window in whatever way is
appropriate for the platform if this window is not the current active

@param Parameters The parameters for bouncing. Depending on the
       platform, not all parameters may be supported.
```

<a id="sym-1572950"></a>

## SWindow::BringToFront

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 575 · prototype

```
void SWindow::BringToFront(bool bForce=false)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568499)

Комментарий исходника

```
Bring the window to the front 

@param bForce	Forces the window to the top of the Z order, even if that means stealing focus from other windows
				In general do not pass force in.  It can be useful for some window types, like game windows where not forcing it to the front
				would cause mouse capture and mouse lock to happen but without the window visible
```

<a id="sym-1572951"></a>

## SWindow::HACK_ForceToFront

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 578 · prototype

```
void SWindow::HACK_ForceToFront()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568500)

Комментарий исходника

```
@hack Force a window to front even if a different application is in front.
```

<a id="sym-1572952"></a>

## SWindow::SetCachedScreenPosition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 581 · prototype

```
void SWindow::SetCachedScreenPosition(UE::Slate::FDeprecateVector2DParameter NewPosition)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568480)

Комментарий исходника

```
Sets the actual screen position of the window. THIS SHOULD ONLY BE CALLED BY THE OS
```

<a id="sym-1572953"></a>

## SWindow::SetCachedSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 584 · prototype

```
void SWindow::SetCachedSize(UE::Slate::FDeprecateVector2DParameter NewSize)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568481)

Комментарий исходника

```
Sets the actual size of the window. THIS SHOULD ONLY BE CALLED BY THE OS
```

<a id="sym-1572954"></a>

## SWindow::GetNativeWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 586 · prototype

```
TSharedPtr<FGenericWindow> SWindow::GetNativeWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568501)

<a id="sym-1572955"></a>

## SWindow::GetNativeWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 587 · prototype

```
TSharedPtr<const FGenericWindow> SWindow::GetNativeWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568502)

<a id="sym-1572956"></a>

## SWindow::GetDPIScaleFactor

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 590 · prototype

```
float SWindow::GetDPIScaleFactor() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568503)

Комментарий исходника

```
Returns the DPI scale factor of the native window
```

<a id="sym-1572957"></a>

## SWindow::SetDPIScaleFactor

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 593 · prototype

```
void SWindow::SetDPIScaleFactor(const float Factor)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568504)

Комментарий исходника

```
Overrides the DPI scale factor of the native window
```

<a id="sym-1572958"></a>

## SWindow::SetManualManageDPIChanges

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 596 · prototype

```
void SWindow::SetManualManageDPIChanges(const bool bManualDPI)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568505)

Комментарий исходника

```
Will inform the native window that we need to handle any DPI changes from within the application
```

<a id="sym-1572959"></a>

## SWindow::IsManualManageDPIChanges

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 598 · function

```
bool SWindow::IsManualManageDPIChanges() const
```

AST · строки 598–601

```
600 Возвращает bManualManageDPI
```

<a id="sym-1572960"></a>

## SWindow::IsDescendantOf

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 609 · prototype

```
bool SWindow::IsDescendantOf(const TSharedPtr<SWindow> & ParentWindow) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568506)

Комментарий исходника

```
Returns whether or not this window is a descendant of the specfied parent window

@param ParentWindow	The window to check
@return true if the window is a child of ParentWindow, false otherwise.
```

<a id="sym-1572961"></a>

## SWindow::SetNativeWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 616 · prototype

```
void SWindow::SetNativeWindow(TSharedRef<FGenericWindow> InNativeWindow)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568507)

Комментарий исходника

```
Sets the native OS window associated with this SWindow

@param InNativeWindow	The native window
```

<a id="sym-1572962"></a>

## SWindow::SetContent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 623 · prototype

```
void SWindow::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568508)

Комментарий исходника

```
Sets the widget content for this window

@param	InContent	The widget to use as content for this window
```

<a id="sym-1572963"></a>

## SWindow::GetContent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 630 · prototype

```
TSharedRef<SWidget> SWindow::GetContent()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568509)

Комментарий исходника

```
Gets the widget content for this window

@return	The widget content for this window
```

<a id="sym-1572964"></a>

## SWindow::HasOverlay

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 637 · prototype

```
bool SWindow::HasOverlay() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568510)

Комментарий исходника

```
Check whether we have a full window overlay, used to draw content over the entire window.

@return true if the window has an overlay
```

<a id="sym-1572965"></a>

## SWindow::AddOverlaySlot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 645 · prototype

```
SOverlay::FScopedWidgetSlotArguments SWindow::AddOverlaySlot(const int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568511)

Комментарий исходника

```
Adds content to draw on top of the entire window

@param	InZOrder	Z-order to use for this widget
@return The added overlay slot so that it can be configured and populated
```

<a id="sym-1572966"></a>

## SWindow::RemoveOverlaySlot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 653 · prototype

```
bool SWindow::RemoveOverlaySlot(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568512)

Комментарий исходника

```
Removes a widget that is being drawn over the entire window

@param	InContent	The widget to remove
@return	true if successful
```

<a id="sym-1572967"></a>

## SWindow::OnVisualizePopup

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 664 · prototype

```
TSharedPtr<FPopupLayer> SWindow::OnVisualizePopup(const TSharedRef<SWidget> & PopupContent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568513)

Комментарий исходника

```
Visualize a new pop-up if possible.  If it's not possible for this widget to host the pop-up
content you'll get back an invalid pointer to the layer.  The returned FPopupLayer allows you 
to remove the pop-up when you're done with it

@param PopupContent The widget to try and host overlaid on top of the widget.

@return a valid FPopupLayer if this widget supported hosting it.  You can call Remove() on this to destroy the pop-up.
```

<a id="sym-1572968"></a>

## SWindow::AddPopupLayerSlot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 668 · prototype

```
FScopedWidgetSlotArguments SWindow::AddPopupLayerSlot()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568514)

Комментарий исходника

```
Return a new slot in the popup layer. Assumes that the window has a popup layer.
```

<a id="sym-1572969"></a>

## SWindow::RemovePopupLayerSlot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 671 · prototype

```
void SWindow::RemovePopupLayerSlot(const TSharedRef<SWidget> & WidgetToRemove)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568515)

Комментарий исходника

```
Counterpart to AddPopupLayerSlot
```

<a id="sym-1572970"></a>

## SWindow::SetFullWindowOverlayContent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 678 · prototype

```
void SWindow::SetFullWindowOverlayContent(TSharedPtr<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568579)

Комментарий исходника

```
Sets a widget to use as a full window overlay, or clears an existing widget if set.  When set, this widget will be drawn on top of all other window content.

@param	InContent	The widget to use for full window overlay content, or nullptr for no overlay
```

<a id="sym-1572971"></a>

## SWindow::BeginFullWindowOverlayTransition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 684 · prototype

```
void SWindow::BeginFullWindowOverlayTransition()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568582)

Комментарий исходника

```
Begins a transition from showing regular window content to overlay content
During the transition we show both sets of content
```

<a id="sym-1572972"></a>

## SWindow::EndFullWindowOverlayTransition

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 690 · prototype

```
void SWindow::EndFullWindowOverlayTransition()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568583)

Комментарий исходника

```
Ends a transition from showing regular window content to overlay content
When this is called content occluded by the full window overlay(if there is one) will be physically hidden
```

<a id="sym-1572973"></a>

## SWindow::HasFullWindowOverlayContent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 697 · prototype

```
bool SWindow::HasFullWindowOverlayContent() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568581)

Комментарий исходника

```
Checks to see if there is content assigned as a full window overlay

@return	True if there is an overlay widget assigned
```

<a id="sym-1572974"></a>

## SWindow::SetNativeWindowButtonsVisibility

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 700 · prototype

```
void SWindow::SetNativeWindowButtonsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568584)

Комментарий исходника

```
Shows or hides native window buttons on platforms that use them
```

<a id="sym-1572975"></a>

## SWindow::AppearsInTaskbar

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 703 · prototype

```
bool SWindow::AppearsInTaskbar() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568516)

Комментарий исходника

```
@return should this window show up in the taskbar
```

<a id="sym-1572976"></a>

## SWindow::GetOnWindowActivatedEvent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 706 · function

```
FOnWindowActivatedEvent & SWindow::GetOnWindowActivatedEvent()
```

Границы Ctags · строки 706–706

```
706 Возвращает WindowActivatedEvent
```

<a id="sym-1572977"></a>

## SWindow::GetOnWindowDeactivatedEvent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 709 · function

```
FOnWindowDeactivatedEvent & SWindow::GetOnWindowDeactivatedEvent()
```

Границы Ctags · строки 709–709

```
709 Возвращает WindowDeactivatedEvent
```

<a id="sym-1572978"></a>

## SWindow::SetOnWindowClosed

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 712 · prototype

```
void SWindow::SetOnWindowClosed(const FOnWindowClosed & InDelegate)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568517)

Комментарий исходника

```
Sets the delegate to execute right before the window is closed
```

<a id="sym-1572979"></a>

## SWindow::GetOnWindowClosedEvent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 715 · function

```
FOnWindowClosedEvent & SWindow::GetOnWindowClosedEvent()
```

Границы Ctags · строки 715–715

```
715 Возвращает WindowClosedEvent
```

<a id="sym-1572980"></a>

## SWindow::SetOnWindowMoved

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 718 · prototype

```
void SWindow::SetOnWindowMoved(const FOnWindowMoved & InDelegate)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568518)

Комментарий исходника

```
Sets the delegate to execute right after the window has been moved
```

<a id="sym-1572981"></a>

## SWindow::SetRequestDestroyWindowOverride

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 721 · prototype

```
void SWindow::SetRequestDestroyWindowOverride(const FRequestDestroyWindowOverride & InDelegate)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568519)

Комментарий исходника

```
Sets the delegate to override RequestDestroyWindow
```

<a id="sym-1572982"></a>

## SWindow::RequestDestroyWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 724 · prototype

```
void SWindow::RequestDestroyWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568520)

Комментарий исходника

```
Request that this window be destroyed. The window is not destroyed immediately. Instead it is placed in a queue for destruction on next Tick
```

<a id="sym-1572983"></a>

## SWindow::DestroyWindowImmediately

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 727 · prototype

```
void SWindow::DestroyWindowImmediately()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568521)

Комментарий исходника

```
Warning: use Request Destroy Window whenever possible!  This method destroys the window immediately!
```

<a id="sym-1572984"></a>

## SWindow::NotifyWindowBeingDestroyed

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 730 · prototype

```
void SWindow::NotifyWindowBeingDestroyed()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568522)

Комментарий исходника

```
Calls the OnWindowClosed delegate when this window is about to be closed
```

<a id="sym-1572985"></a>

## SWindow::ShowWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 733 · prototype

```
void SWindow::ShowWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568523)

Комментарий исходника

```
Make the window visible
```

<a id="sym-1572986"></a>

## SWindow::HideWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 736 · prototype

```
void SWindow::HideWindow()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568524)

Комментарий исходника

```
Make the window invisible
```

<a id="sym-1572987"></a>

## SWindow::EnableWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 743 · prototype

```
void SWindow::EnableWindow(bool bEnable)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568525)

Комментарий исходника

```
Enables or disables this window and all of its children

@param bEnable	true to enable this window and its children false to diable this window and its children
```

<a id="sym-1572988"></a>

## SWindow::SetWindowMode

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 746 · prototype

```
void SWindow::SetWindowMode(EWindowMode::Type WindowMode)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568580)

Комментарий исходника

```
Toggle window between window modes (fullscreen, windowed, etc)
```

<a id="sym-1572989"></a>

## SWindow::GetWindowMode

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 749 · function

```
EWindowMode::Type SWindow::GetWindowMode() const
```

Возвращает результат NativeWindow->GetWindowMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–749

```
749 Возвращает NativeWindow->GetWindowMode()
```

<a id="sym-1572990"></a>

## SWindow::IsVisible

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 752 · prototype

```
bool SWindow::IsVisible() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568526)

Комментарий исходника

```
@return true if the window is visible, false otherwise
```

<a id="sym-1572991"></a>

## SWindow::IsWindowMaximized

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 755 · prototype

```
bool SWindow::IsWindowMaximized() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568527)

Комментарий исходника

```
@return true if the window is maximized, false otherwise
```

<a id="sym-1572992"></a>

## SWindow::IsWindowMinimized

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 758 · prototype

```
bool SWindow::IsWindowMinimized() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568528)

Комментарий исходника

```
@return true of the window is minimized (iconic), false otherwise
```

<a id="sym-1572993"></a>

## SWindow::InitialMaximize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 761 · prototype

```
void SWindow::InitialMaximize()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568529)

Комментарий исходника

```
Maximize the window if bInitiallyMaximized is set
```

<a id="sym-1572994"></a>

## SWindow::InitialMinimize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 764 · prototype

```
void SWindow::InitialMinimize()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568530)

Комментарий исходника

```
Maximize the window if bInitiallyMinimized is set
```

<a id="sym-1572995"></a>

## SWindow::SetOpacity

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 771 · prototype

```
void SWindow::SetOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568531)

Комментарий исходника

```
Sets the opacity of this window

@param	InOpacity	The new window opacity represented as a floating point scalar
```

<a id="sym-1572996"></a>

## SWindow::GetOpacity

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 774 · prototype

```
float SWindow::GetOpacity() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568532)

Комментарий исходника

```
@return the window's current opacity
```

<a id="sym-1572997"></a>

## SWindow::GetTransparencySupport

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 777 · prototype

```
EWindowTransparency SWindow::GetTransparencySupport() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568533)

Комментарий исходника

```
@return the level of transparency supported by this window
```

<a id="sym-1572998"></a>

## SWindow::ToString

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 780 · prototype

```
FString SWindow::ToString() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568534)

Комментарий исходника

```
@return A String representation of the widget
```

<a id="sym-1572999"></a>

## SWindow::SetWidgetToFocusOnActivate

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 787 · function

```
void SWindow::SetWidgetToFocusOnActivate(TSharedPtr<SWidget> InWidget)
```

Выполняет присваивание WidgetToFocusOnActivate из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 787–790

```
789 Записывает в WidgetToFocusOnActivate значение InWidget
```

<a id="sym-1573000"></a>

## SWindow::GetWidgetFocusedOnDeactivate

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 795 · function

```
TWeakPtr<SWidget> SWindow::GetWidgetFocusedOnDeactivate()
```

AST · строки 795–798

```
797 Возвращает WidgetFocusedOnDeactivate
```

